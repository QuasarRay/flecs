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
    fn ecs_vec_remove(vec: *mut ecs_vec_t, size: ecs_size_t, elem: int32_t);
    fn ecs_vec_remove_last(vec: *mut ecs_vec_t);
    fn ecs_vec_copy(
        allocator: *mut ecs_allocator_t,
        vec: *const ecs_vec_t,
        size: ecs_size_t,
    ) -> ecs_vec_t;
    fn ecs_vec_set_count(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
    );
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_get(
        vec: *const ecs_vec_t,
        size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn flecs_stack_alloc(
        stack: *mut ecs_stack_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn ecs_os_has_threading() -> bool;
    fn flecs_default_ctor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_type_info_ctor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    ) -> bool;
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
    static EcsPreUpdate: ecs_entity_t;
    fn ecs_is_fini(world: *const ecs_world_t) -> bool;
    fn ecs_is_stage(world: *const ecs_world_t) -> bool;
    fn ecs_stage_is_readonly(world: *const ecs_world_t) -> bool;
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
    fn ecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_remove_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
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
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_lookup(
        world: *const ecs_world_t,
        path: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_get_path_w_sep(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
        child: ecs_entity_t,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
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
    fn ecs_field_w_size(
        it: *const ecs_iter_t,
        size: size_t,
        index: int8_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn FlecsPipelineImport(world: *mut ecs_world_t);
    fn ecs_system_init(
        world: *mut ecs_world_t,
        desc: *const ecs_system_desc_t,
    ) -> ecs_entity_t;
    fn ecs_script_free(script: *mut ecs_script_t);
    fn ecs_script_runtime_free(runtime: *mut ecs_script_runtime_t);
    fn ecs_script_vars_pop(vars: *mut ecs_script_vars_t) -> *mut ecs_script_vars_t;
    fn ecs_script_vars_declare(
        vars: *mut ecs_script_vars_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_var_t;
    static FLECS_IDecs_i32_tID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
    fn ecs_ptr_copy_w_type_info(
        world: *const ecs_world_t,
        ti: *const ecs_type_info_t,
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ecs_ptr_copy(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn ecs_value_new(world: *const ecs_world_t, type_0: ecs_entity_t) -> ecs_value_t;
    fn ecs_value_fini(world: *const ecs_world_t, v: *mut ecs_value_t);
    fn ecs_enum_init(
        world: *mut ecs_world_t,
        desc: *const ecs_enum_desc_t,
    ) -> ecs_entity_t;
    fn ecs_vector_init(
        world: *mut ecs_world_t,
        desc: *const ecs_vector_desc_t,
    ) -> ecs_entity_t;
    fn ecs_struct_init(
        world: *mut ecs_world_t,
        desc: *const ecs_struct_desc_t,
    ) -> ecs_entity_t;
    fn ecs_opaque_init(
        world: *mut ecs_world_t,
        desc: *const ecs_opaque_desc_t,
    ) -> ecs_entity_t;
    fn ecs_import_c(
        world: *mut ecs_world_t,
        module: ecs_module_action_t,
        module_name_c: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_log_get_captured_error_pos(line: *mut int32_t, column: *mut int32_t);
    fn flecs_log_capture_push(try_0: bool);
    fn flecs_log_capture_pop() -> *mut ::core::ffi::c_char;
    fn flecs_script_state_init(state: *mut ecs_script_state_t);
    fn flecs_script_state_fini(state: *mut ecs_script_state_t);
    fn flecs_script_state_resize(
        state: *mut ecs_script_state_t,
        scope_count: int32_t,
        component_count: int32_t,
        for_count: int32_t,
        computed_count: int32_t,
    );
    fn flecs_script_runtime_get(world: *mut ecs_world_t) -> *mut ecs_script_runtime_t;
    fn flecs_script_runtime_new_shared(
        parent: *mut ecs_script_runtime_t,
    ) -> *mut ecs_script_runtime_t;
    fn flecs_script_runner_init(
        r: *mut ecs_script_runner_t,
        v: *const ecs_script_eval_visitor_t,
    );
    fn flecs_script_runner_fini(
        r: *mut ecs_script_runner_t,
        desc: *const ecs_script_eval_desc_t,
    );
    fn flecs_script_runner_run_scope(
        r: *mut ecs_script_runner_t,
        scope: *mut ecs_script_scope_t,
    ) -> flecs_script_run_status_t;
    fn flecs_script_runner_stmt_pos(
        r: *const ecs_script_runner_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_script_scope_push(
        r: *mut ecs_script_runner_t,
        scope: *mut ecs_script_scope_t,
    );
    fn flecs_script_eval_error_(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_script_node_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_script_eval_expr(
        v: *mut ecs_script_eval_visitor_t,
        expr_ptr: *mut *mut ecs_expr_node_t,
        value: *mut ecs_value_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_visit_init(
        script: *const ecs_script_impl_t,
        v: *mut ecs_script_eval_visitor_t,
        desc: *const ecs_script_eval_desc_t,
    );
    fn flecs_script_symbol_entity(
        v: *const ecs_script_eval_visitor_t,
        slot: int32_t,
    ) -> ecs_entity_t;
    fn flecs_script_scope_visited(
        v: *mut ecs_script_eval_visitor_t,
        slot: int32_t,
    ) -> bool;
    fn flecs_script_compile(v: *mut ecs_script_eval_visitor_t) -> ::core::ffi::c_int;
    static mut FLECS_IDEcsScriptTemplateRootID_: ecs_entity_t;
    fn flecs_script_ir_entry(
        ir: *const ecs_script_ir_t,
        node: *const ::core::ffi::c_void,
    ) -> *const ecs_script_ir_entry_t;
    fn flecs_script_ir_vm_init(vm: *mut ecs_script_ir_vm_t);
    fn flecs_script_ir_vm_fini(
        vm: *mut ecs_script_ir_vm_t,
        desc: *const ecs_script_eval_desc_t,
    );
    fn flecs_script_ir_vm_run(
        vm: *mut ecs_script_ir_vm_t,
        entry: *const ecs_script_ir_entry_t,
    ) -> flecs_script_run_status_t;
    fn flecs_script_ir_vm_stmt_pos(
        vm: *const ecs_script_ir_vm_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_script_pos_to_line_col(
        code: *const ::core::ffi::c_char,
        pos: *const ::core::ffi::c_char,
        line: *mut int32_t,
        column: *mut int32_t,
    );
    fn flecs_script_vars_push(
        parent: *mut ecs_script_vars_t,
        stack: *mut ecs_stack_t,
        allocator: *mut ecs_allocator_t,
    ) -> *mut ecs_script_vars_t;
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
pub type ecs_run_action_t = Option<unsafe extern "C" fn(*mut ecs_iter_t) -> ()>;
pub type ecs_poly_t = ();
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
pub type ecs_module_action_t = Option<unsafe extern "C" fn(*mut ecs_world_t) -> ()>;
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
pub struct ecs_system_desc_t {
    pub _canary: int32_t,
    pub entity: ecs_entity_t,
    pub query: ecs_query_desc_t,
    pub phase: ecs_entity_t,
    pub callback: ecs_iter_action_t,
    pub run: ecs_run_action_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub callback_ctx: *mut ::core::ffi::c_void,
    pub callback_ctx_free: ecs_ctx_free_t,
    pub run_ctx: *mut ::core::ffi::c_void,
    pub run_ctx_free: ecs_ctx_free_t,
    pub interval: ::core::ffi::c_float,
    pub rate: int32_t,
    pub tick_source: ecs_entity_t,
    pub multi_threaded: bool,
    pub immediate: bool,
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
pub struct ecs_script_var_t {
    pub name: *const ::core::ffi::c_char,
    pub value: ecs_value_t,
    pub type_info: *const ecs_type_info_t,
    pub sp: int32_t,
    pub is_const: bool,
    pub owned: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_function_ctx_t {
    pub world: *mut ecs_world_t,
    pub function: ecs_entity_t,
    pub entity: ecs_entity_t,
    pub ctx: *mut ::core::ffi::c_void,
}
pub type ecs_function_callback_t = Option<
    unsafe extern "C" fn(
        *const ecs_function_ctx_t,
        int32_t,
        *const ecs_value_t,
        *mut ecs_value_t,
    ) -> (),
>;
pub type ecs_vector_function_callback_t = Option<
    unsafe extern "C" fn(
        *const ecs_function_ctx_t,
        int32_t,
        *const ecs_value_t,
        *mut ecs_value_t,
        int32_t,
    ) -> (),
>;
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
pub struct ecs_script_future_t {
    pub type_0: ecs_entity_t,
    pub value: ecs_value_t,
    pub error: *mut ::core::ffi::c_char,
    pub error_id: ecs_entity_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub cancel: ecs_async_function_cancel_t,
    pub function_ctx: ecs_function_ctx_t,
    pub mutex: ecs_os_mutex_t,
    pub refs: int32_t,
    pub status: ecs_script_future_status_t,
}
pub type ecs_script_future_status_t = ::core::ffi::c_uint;
pub const EcsScriptFutureCancelled: ecs_script_future_status_t = 3;
pub const EcsScriptFutureRejected: ecs_script_future_status_t = 2;
pub const EcsScriptFutureResolved: ecs_script_future_status_t = 1;
pub const EcsScriptFuturePending: ecs_script_future_status_t = 0;
pub type ecs_async_function_cancel_t = Option<
    unsafe extern "C" fn(*const ecs_function_ctx_t, *mut ecs_script_future_t) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_task_t {
    pub script: *mut ecs_script_t,
    pub runner: *mut ecs_script_runner_t,
    pub vm: *mut ecs_script_ir_vm_t,
    pub v: *mut ecs_script_eval_visitor_t,
    pub async_0: *mut flecs_script_async_state_t,
    pub eval_desc: ecs_script_eval_desc_t,
    pub initial_vars: *mut ecs_script_vars_t,
    pub entity: ecs_entity_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub iterations: int32_t,
    pub completed_iterations: int32_t,
    pub running: bool,
    pub loop_0: ecs_script_task_loop_t,
    pub status: ecs_script_task_status_t,
    pub scope: *mut ecs_script_scope_t,
    pub entry: *const ecs_script_ir_entry_t,
    pub state: ecs_script_state_t,
    pub owner_instance: ecs_entity_t,
    pub owner_template: ecs_entity_t,
    pub sched_index: int32_t,
    pub bound_registered: bool,
    pub is_async_block: bool,
    pub retains_script: bool,
    pub free_pending: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_entry_t {
    pub node: *const ::core::ffi::c_void,
    pub kind: ecs_script_ir_entry_kind_t,
    pub pc: int32_t,
    pub reg_count: int32_t,
}
pub type ecs_script_ir_entry_kind_t = ::core::ffi::c_uint;
pub const EcsIrEntryAsync: ecs_script_ir_entry_kind_t = 4;
pub const EcsIrEntryFunction: ecs_script_ir_entry_kind_t = 3;
pub const EcsIrEntryEntity: ecs_script_ir_entry_kind_t = 2;
pub const EcsIrEntryTemplate: ecs_script_ir_entry_kind_t = 1;
pub const EcsIrEntryRoot: ecs_script_ir_entry_kind_t = 0;
pub type ecs_script_task_status_t = ::core::ffi::c_uint;
pub const EcsScriptTaskCancelled: ecs_script_task_status_t = 3;
pub const EcsScriptTaskError: ecs_script_task_status_t = 2;
pub const EcsScriptTaskDone: ecs_script_task_status_t = 1;
pub const EcsScriptTaskPending: ecs_script_task_status_t = 0;
pub type ecs_script_task_loop_t = ::core::ffi::c_uint;
pub const EcsScriptTaskLoopForever: ecs_script_task_loop_t = 2;
pub const EcsScriptTaskLoopCount: ecs_script_task_loop_t = 1;
pub const EcsScriptTaskLoopOnce: ecs_script_task_loop_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_async_state_t {
    pub future: *mut ecs_script_future_t,
    pub entity: ecs_entity_t,
    pub thrown: *mut ecs_script_future_t,
    pub throw_node: *const ecs_script_node_t,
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
pub struct ecs_script_ir_vm_t {
    pub v: ecs_script_eval_visitor_t,
    pub ir: *const ecs_script_ir_t,
    pub ops: *const ecs_script_ir_op_t,
    pub pc: int32_t,
    pub entry: int32_t,
    pub reg_base: int32_t,
    pub regs: *mut ecs_script_ir_reg_t,
    pub reg_count: int32_t,
    pub scratch: ecs_script_ir_arena_t,
    pub vscratch: ecs_script_ir_arena_t,
    pub owned: ecs_vec_t,
    pub frames: [*mut ecs_script_ir_frame_t; 25],
    pub frame_count: int32_t,
    pub strbufs: ecs_vec_t,
    pub cursors: ecs_vec_t,
    pub pending_marks: ecs_vec_t,
    pub last_entity: ecs_entity_t,
    pub result: *mut ecs_value_t,
    pub cond: bool,
    pub dirty: bool,
    pub can_suspend: bool,
    pub async_0: flecs_script_async_state_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_frame_t {
    pub kind: int16_t,
    pub state: int16_t,
    pub pc: int32_t,
    pub u: C2RustUnnamed_6,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub scope: C2RustUnnamed_11,
    pub entity: flecs_script_entity_state_t,
    pub with: flecs_script_with_state_t,
    pub pair_scope: flecs_script_pair_scope_state_t,
    pub if_: C2RustUnnamed_10,
    pub for_: C2RustUnnamed_9,
    pub expr: C2RustUnnamed_8,
    pub block: C2RustUnnamed_7,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub reg_base: int32_t,
    pub entry: int32_t,
    pub vars: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_8 {
    pub scratch_top: int32_t,
    pub owned_count: int32_t,
    pub heap_count: int32_t,
    pub strbuf_count: int32_t,
    pub cursor_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_9 {
    pub state: flecs_script_for_state_t,
    pub vscratch_top: int32_t,
    pub vheap_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_for_state_t {
    pub kind: flecs_script_for_kind_t,
    pub vars: *mut ecs_script_vars_t,
    pub var_base: int32_t,
    pub elem_var: int32_t,
    pub key_var: int32_t,
    pub index_var: int32_t,
    pub var_types: [ecs_entity_t; 3],
    pub index: int32_t,
    pub from: int32_t,
    pub count: int32_t,
    pub elem_size: ecs_size_t,
    pub key_size: ecs_size_t,
    pub elems: *mut ::core::ffi::c_void,
    pub collection: ecs_value_t,
    pub map_it: ecs_map_iter_t,
    pub for_slot: int32_t,
    pub force: bool,
}
pub type flecs_script_for_kind_t = ::core::ffi::c_uint;
pub const FlecsScriptForMap: flecs_script_for_kind_t = 3;
pub const FlecsScriptForVector: flecs_script_for_kind_t = 2;
pub const FlecsScriptForArray: flecs_script_for_kind_t = 1;
pub const FlecsScriptForRange: flecs_script_for_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub force: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_pair_scope_state_t {
    pub with_relationship: ecs_entity_t,
    pub second: ecs_entity_t,
    pub with_relationship_sp: int32_t,
    pub force: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_with_state_t {
    pub cursor: *mut ecs_stack_cursor_t,
    pub with_count: int32_t,
    pub force: bool,
    pub is_with_scope: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_11 {
    pub state: flecs_script_scope_state_t,
    pub var_count: int32_t,
    pub vscratch_top: int32_t,
    pub vheap_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_scope_state_t {
    pub parent: ecs_entity_t,
    pub scope_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_arena_t {
    pub data: *mut ::core::ffi::c_char,
    pub size: int32_t,
    pub top: int32_t,
    pub heap: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_reg_t {
    pub value: ecs_value_t,
    pub ti: *const ecs_type_info_t,
    pub storage: *mut ::core::ffi::c_void,
    pub owned: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_ir_op_t {
    pub kind: uint16_t,
    pub flags: uint16_t,
    pub a: int32_t,
    pub b: int32_t,
    pub c: int32_t,
    pub imm: C2RustUnnamed_12,
    pub node: *const ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_12 {
    pub i64_0: int64_t,
    pub u64_0: uint64_t,
    pub f64_0: ::core::ffi::c_double,
    pub id: ecs_id_t,
    pub entity: ecs_entity_t,
    pub ptr: *mut ::core::ffi::c_void,
    pub str_0: *const ::core::ffi::c_char,
    pub cast: flecs_expr_cast_t,
}
pub type flecs_expr_cast_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_runner_t {
    pub v: ecs_script_eval_visitor_t,
    pub frames: [*mut flecs_script_frame_t; 9],
    pub frame_storage: [flecs_script_frame_t; 16],
    pub frame_count: int32_t,
    pub last_entity: ecs_entity_t,
    pub can_suspend: bool,
    pub async_0: flecs_script_async_state_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_frame_t {
    pub node: *mut ecs_script_node_t,
    pub pc: int32_t,
    pub state: C2RustUnnamed_13,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_13 {
    pub scope: flecs_script_scope_state_t,
    pub entity: flecs_script_entity_state_t,
    pub for_: flecs_script_for_state_t,
    pub with: flecs_script_with_state_t,
    pub pair_scope: flecs_script_pair_scope_state_t,
    pub if_: C2RustUnnamed_14,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_14 {
    pub force: bool,
}
pub type ecs_async_function_callback_t = Option<
    unsafe extern "C" fn(
        *const ecs_function_ctx_t,
        int32_t,
        *const ecs_value_t,
        *mut ecs_script_future_t,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsScriptTask {
    pub tasks: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_task_desc_t {
    pub entity: ecs_entity_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub loop_0: ecs_script_task_loop_t,
    pub iterations: int32_t,
}
pub const FlecsScriptRunDone: flecs_script_run_status_t = 0;
pub type flecs_script_run_status_t = ::core::ffi::c_uint;
pub const FlecsScriptRunSuspended: flecs_script_run_status_t = 2;
pub const FlecsScriptRunError: flecs_script_run_status_t = 1;
pub type EcsScriptAsyncTasks = EcsScriptTask;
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
pub struct ecs_member_value_range_t {
    pub min: ::core::ffi::c_double,
    pub max: ::core::ffi::c_double,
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
pub struct ecs_enum_constant_t {
    pub name: *const ::core::ffi::c_char,
    pub value: int64_t,
    pub value_unsigned: uint64_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_enum_desc_t {
    pub entity: ecs_entity_t,
    pub constants: [ecs_enum_constant_t; 32],
    pub underlying_type: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_vector_desc_t {
    pub entity: ecs_entity_t,
    pub type_0: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_struct_desc_t {
    pub entity: ecs_entity_t,
    pub members: [ecs_member_t; 32],
    pub create_member_entities: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_opaque_desc_t {
    pub entity: ecs_entity_t,
    pub type_0: EcsOpaque,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_symbol_slot_t {
    pub entity: ecs_entity_t,
    pub scope_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_function_calldata_t {
    pub function: ecs_entity_t,
    pub is: C2RustUnnamed_15,
    pub vector_elem_count: int32_t,
    pub async_callback: ecs_async_function_callback_t,
    pub async_cancel: ecs_async_function_cancel_t,
    pub ctx: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub callback: ecs_function_callback_t,
    pub vector_callback: ecs_vector_function_callback_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_var_node_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub type_0: *const ::core::ffi::c_char,
    pub type_is_template: bool,
    pub type_is_vector: bool,
    pub expr: *mut ecs_expr_node_t,
    pub eval_type: ecs_entity_t,
    pub eval_interface: ecs_entity_t,
    pub sp: int32_t,
    pub symbol: int32_t,
    pub computed: int32_t,
    pub base_member: int32_t,
    pub is_await: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_await_t {
    pub node: ecs_script_node_t,
    pub expr: *mut ecs_expr_node_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_catch_t {
    pub error: *const ::core::ffi::c_char,
    pub scope: *mut ecs_script_scope_t,
    pub eval_error: ecs_entity_t,
    pub error_symbol: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_try_t {
    pub node: ecs_script_node_t,
    pub try_scope: *mut ecs_script_scope_t,
    pub catches: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_async_t {
    pub node: ecs_script_node_t,
    pub scope: *mut ecs_script_scope_t,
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
pub struct ecs_expr_function_t {
    pub node: ecs_expr_node_t,
    pub left: *mut ecs_expr_node_t,
    pub args: *mut ecs_expr_initializer_t,
    pub function_name: *const ::core::ffi::c_char,
    pub calldata: ecs_function_calldata_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_task_state_t {
    pub script: ecs_entity_t,
    pub status: int32_t,
    pub line: int32_t,
    pub column: int32_t,
    pub awaiting: ecs_entity_t,
    pub iteration: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_async_block_t {
    pub entity: ecs_entity_t,
    pub scope: *mut ecs_script_scope_t,
    pub scope_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_template_member_t {
    pub index: int32_t,
    pub sp: int32_t,
    pub input: uint64_t,
    pub is_mut: bool,
    pub is_vector: bool,
    pub interface: ecs_entity_t,
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const flecs_signed_size_t__: ::core::ffi::c_int = false_0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptTaskID_: ecs_entity_t = 0;
static mut FLECS_IDEcsScriptAsyncTasksID_: ecs_entity_t = 0;
unsafe extern "C" fn flecs_script_future_lock(mut future: *mut ecs_script_future_t) {
    if (*future).mutex != 0 {
        ecs_os_api.mutex_lock_.expect("non-null function pointer")((*future).mutex);
    }
}
unsafe extern "C" fn flecs_script_future_unlock(mut future: *mut ecs_script_future_t) {
    if (*future).mutex != 0 {
        ecs_os_api.mutex_unlock_.expect("non-null function pointer")((*future).mutex);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_await_call(
    mut v: *mut ecs_script_eval_visitor_t,
    mut stmt: *const ecs_script_node_t,
    mut expr: *mut ecs_expr_node_t,
) -> *mut ecs_expr_function_t {
    let mut call: *mut ecs_expr_function_t = expr as *mut ecs_expr_function_t;
    if expr.is_null()
        || (*expr).kind as ::core::ffi::c_uint
            != EcsExprFunction as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*expr).kind as ::core::ffi::c_uint
                != EcsExprMethod as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*call).calldata.async_callback.is_none()
    {
        flecs_script_eval_error_(
            v,
            stmt,
            b"await expression must be an async function call\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null_mut::<ecs_expr_function_t>();
    }
    return call;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_future_launch(
    mut world: *mut ecs_world_t,
    mut calldata: *const ecs_function_calldata_t,
    mut type_0: ecs_entity_t,
    mut entity: ecs_entity_t,
    mut argc: int32_t,
    mut argv: *const ecs_value_t,
) -> *mut ecs_script_future_t {
    let mut future: *mut ecs_script_future_t = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(::core::mem::size_of::<ecs_script_future_t>() as ecs_size_t)
        as *mut ecs_script_future_t;
    (*future).type_0 = type_0;
    (*future).cancel = (*calldata).async_cancel;
    (*future).function_ctx = ecs_function_ctx_t {
        world: world,
        function: (*calldata).function,
        entity: entity,
        ctx: (*calldata).ctx,
    };
    (*future).refs = 2 as ::core::ffi::c_int as int32_t;
    if ecs_os_has_threading() {
        (*future).mutex = ecs_os_api.mutex_new_.expect("non-null function pointer")();
    }
    (*calldata)
        .async_callback
        .expect(
            "non-null function pointer",
        )(&raw mut (*future).function_ctx, argc, argv, future);
    return future;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_await_launch(
    mut world: *mut ecs_world_t,
    mut async_0: *mut flecs_script_async_state_t,
    mut call: *const ecs_expr_function_t,
    mut argv: *mut ecs_value_t,
) {
    (*async_0).future = flecs_script_future_launch(
        world,
        &raw const (*call).calldata,
        (*call).node.type_0,
        (*async_0).entity,
        ecs_vec_count(&raw mut (*(*call).args).elements),
        argv,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_future_status(
    mut future: *const ecs_script_future_t,
) -> ecs_script_future_status_t {
    if future.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"future != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            129 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !future.is_null() {} else {
            __assert_fail(
                b"future != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                129 as ::core::ffi::c_uint,
                b"ecs_script_future_status_t ecs_script_future_status(const ecs_script_future_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ptr: *mut ecs_script_future_t = future as uintptr_t
        as *mut ecs_script_future_t;
    flecs_script_future_lock(ptr);
    let mut status: ecs_script_future_status_t = (*ptr).status;
    flecs_script_future_unlock(ptr);
    return status;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_future_get_value(
    mut future: *const ecs_script_future_t,
) -> *const ecs_value_t {
    if ecs_script_future_status(future) as ::core::ffi::c_uint
        != EcsScriptFutureResolved as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return ::core::ptr::null::<ecs_value_t>();
    }
    return &raw const (*future).value;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_future_get_error(
    mut future: *const ecs_script_future_t,
) -> *const ::core::ffi::c_char {
    if ecs_script_future_status(future) as ::core::ffi::c_uint
        != EcsScriptFutureRejected as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return (*future).error;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_future_get_error_id(
    mut future: *const ecs_script_future_t,
) -> ecs_entity_t {
    if ecs_script_future_status(future) as ::core::ffi::c_uint
        != EcsScriptFutureRejected as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 0 as ecs_entity_t;
    }
    return (*future).error_id;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_future_cancel(mut future: *mut ecs_script_future_t) {
    if future.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"future != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            172 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !future.is_null() {} else {
            __assert_fail(
                b"future != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                172 as ::core::ffi::c_uint,
                b"void ecs_script_future_cancel(ecs_script_future_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_script_future_lock(future);
    let mut cancel: bool = (*future).status as ::core::ffi::c_uint
        == EcsScriptFuturePending as ::core::ffi::c_int as ::core::ffi::c_uint;
    if cancel {
        (*future).status = EcsScriptFutureCancelled;
    }
    flecs_script_future_unlock(future);
    if cancel as ::core::ffi::c_int != 0 && (*future).cancel.is_some() {
        (*future)
            .cancel
            .expect(
                "non-null function pointer",
            )(&raw mut (*future).function_ctx, future);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_future_retain(
    mut future: *mut ecs_script_future_t,
) -> *mut ecs_script_future_t {
    if future.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"future != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            190 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !future.is_null() {} else {
            __assert_fail(
                b"future != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                190 as ::core::ffi::c_uint,
                b"ecs_script_future_t *ecs_script_future_retain(ecs_script_future_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_script_future_lock(future);
    (*future).refs += 1;
    flecs_script_future_unlock(future);
    return future;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_future_release(
    mut future: *mut ecs_script_future_t,
) {
    if future.is_null() {
        return;
    }
    flecs_script_future_lock(future);
    (*future).refs -= 1;
    let mut refs: int32_t = (*future).refs;
    flecs_script_future_unlock(future);
    if refs != 0 {
        return;
    }
    if !(*future).value.ptr.is_null() {
        ecs_value_fini((*future).function_ctx.world, &raw mut (*future).value);
    }
    ecs_os_api
        .free_
        .expect(
            "non-null function pointer",
        )((*future).error as *mut ::core::ffi::c_void);
    if (*future).ctx_free.is_some() {
        (*future).ctx_free.expect("non-null function pointer")((*future).ctx);
    }
    if (*future).mutex != 0 {
        ecs_os_api.mutex_free_.expect("non-null function pointer")((*future).mutex);
    }
    ecs_os_api
        .free_
        .expect("non-null function pointer")(future as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_future_resolve(
    mut future: *mut ecs_script_future_t,
    mut value: *const ecs_value_t,
) -> ::core::ffi::c_int {
    if future.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"future != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            233 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !future.is_null() {} else {
            __assert_fail(
                b"future != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                233 as ::core::ffi::c_uint,
                b"int ecs_script_future_resolve(ecs_script_future_t *, const ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if value.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"value != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            234 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !value.is_null() {} else {
            __assert_fail(
                b"value != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                234 as ::core::ffi::c_uint,
                b"int ecs_script_future_resolve(ecs_script_future_t *, const ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*value).type_0 == (*future).type_0) {
        ecs_assert_log_(
            2 as int32_t,
            b"value->type == future->type\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            235 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*value).type_0 == (*future).type_0 {} else {
            __assert_fail(
                b"value->type == future->type\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                235 as ::core::ffi::c_uint,
                b"int ecs_script_future_resolve(ecs_script_future_t *, const ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*value).ptr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"value->ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            236 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !(*value).ptr.is_null() {} else {
            __assert_fail(
                b"value->ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                236 as ::core::ffi::c_uint,
                b"int ecs_script_future_resolve(ecs_script_future_t *, const ecs_value_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_script_future_lock(future);
    if (*future).status as ::core::ffi::c_uint
        != EcsScriptFuturePending as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_script_future_unlock(future);
        return -(1 as ::core::ffi::c_int);
    } else {
        (*future).value = ecs_value_new((*future).function_ctx.world, (*future).type_0);
        ecs_ptr_copy(
            (*future).function_ctx.world,
            (*future).type_0,
            (*future).value.ptr,
            (*value).ptr,
        );
        (*future).status = EcsScriptFutureResolved;
        flecs_script_future_unlock(future);
        return 0 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_future_reject(
    mut future: *mut ecs_script_future_t,
    mut error: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if error.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"error != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            258 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !error.is_null() {} else {
            __assert_fail(
                b"error != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                258 as ::core::ffi::c_uint,
                b"int ecs_script_future_reject(ecs_script_future_t *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return ecs_script_future_reject_id(future, 0 as ecs_entity_t, error);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_future_reject_id(
    mut future: *mut ecs_script_future_t,
    mut error: ecs_entity_t,
    mut msg: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if future.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"future != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            269 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !future.is_null() {} else {
            __assert_fail(
                b"future != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                269 as ::core::ffi::c_uint,
                b"int ecs_script_future_reject_id(ecs_script_future_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(error != 0 || !msg.is_null()) {
        ecs_assert_log_(
            2 as int32_t,
            b"error || msg\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            270 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if error != 0 || !msg.is_null() {} else {
            __assert_fail(
                b"error || msg\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                270 as ::core::ffi::c_uint,
                b"int ecs_script_future_reject_id(ecs_script_future_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_script_future_lock(future);
    if (*future).status as ::core::ffi::c_uint
        != EcsScriptFuturePending as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_script_future_unlock(future);
        return -(1 as ::core::ffi::c_int);
    } else {
        (*future).error = ecs_os_strdup_(
            if !msg.is_null() {
                msg
            } else {
                b"async function failed\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        (*future).error_id = error;
        (*future).status = EcsScriptFutureRejected;
        flecs_script_future_unlock(future);
        return 0 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_future_set_ctx(
    mut future: *mut ecs_script_future_t,
    mut ctx: *mut ::core::ffi::c_void,
    mut ctx_free: ecs_ctx_free_t,
) {
    if future.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"future != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            292 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !future.is_null() {} else {
            __assert_fail(
                b"future != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                292 as ::core::ffi::c_uint,
                b"void ecs_script_future_set_ctx(ecs_script_future_t *, void *, ecs_ctx_free_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_script_future_lock(future);
    if !(*future).ctx.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"future->ctx == NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            294 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*future).ctx.is_null() {} else {
            __assert_fail(
                b"future->ctx == ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                294 as ::core::ffi::c_uint,
                b"void ecs_script_future_set_ctx(ecs_script_future_t *, void *, ecs_ctx_free_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*future).ctx = ctx;
    (*future).ctx_free = ctx_free;
    flecs_script_future_unlock(future);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_future_get_ctx(
    mut future: *const ecs_script_future_t,
) -> *mut ::core::ffi::c_void {
    if future.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"future != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            305 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !future.is_null() {} else {
            __assert_fail(
                b"future != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                305 as ::core::ffi::c_uint,
                b"void *ecs_script_future_get_ctx(const ecs_script_future_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*future).ctx;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_throw_clear(
    mut state: *mut flecs_script_async_state_t,
) {
    if !(*state).thrown.is_null() {
        ecs_script_future_release((*state).thrown);
        (*state).thrown = ::core::ptr::null_mut::<ecs_script_future_t>();
    }
    (*state).throw_node = ::core::ptr::null::<ecs_script_node_t>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_async_fini(
    mut state: *mut flecs_script_async_state_t,
) {
    ecs_script_future_release((*state).future);
    (*state).future = ::core::ptr::null_mut::<ecs_script_future_t>();
    flecs_script_throw_clear(state);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_report_throw(
    mut v: *mut ecs_script_eval_visitor_t,
    mut state: *mut flecs_script_async_state_t,
) {
    let mut error_id: ecs_entity_t = (*(*state).thrown).error_id;
    let mut msg: *const ::core::ffi::c_char = (*(*state).thrown).error;
    if error_id != 0 {
        let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            (*v).world,
            0 as ecs_entity_t,
            error_id,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        flecs_script_eval_error_(
            v,
            (*state).throw_node,
            b"%s: %s\0" as *const u8 as *const ::core::ffi::c_char,
            path,
            msg,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
    } else {
        flecs_script_eval_error_(
            v,
            (*state).throw_node,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            msg,
        );
    }
    flecs_script_throw_clear(state);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_await_poll(
    mut v: *mut ecs_script_eval_visitor_t,
    mut async_0: *mut flecs_script_async_state_t,
    mut stmt: *const ecs_script_node_t,
    mut ready: *mut *mut ecs_script_future_t,
) -> ::core::ffi::c_int {
    if (*async_0).future.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"async->future != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            355 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*async_0).future.is_null() {} else {
            __assert_fail(
                b"async->future != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                355 as ::core::ffi::c_uint,
                b"int flecs_script_await_poll(ecs_script_eval_visitor_t *, flecs_script_async_state_t *, const ecs_script_node_t *, ecs_script_future_t **)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut status: ecs_script_future_status_t = ecs_script_future_status(
        (*async_0).future,
    );
    if status as ::core::ffi::c_uint
        == EcsScriptFuturePending as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return 1 as ::core::ffi::c_int;
    }
    let mut future: *mut ecs_script_future_t = (*async_0).future;
    (*async_0).future = ::core::ptr::null_mut::<ecs_script_future_t>();
    if status as ::core::ffi::c_uint
        == EcsScriptFutureRejected as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_script_throw_clear(async_0);
        (*async_0).thrown = future;
        (*async_0).throw_node = stmt;
        return -(1 as ::core::ffi::c_int);
    }
    if status as ::core::ffi::c_uint
        == EcsScriptFutureCancelled as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_script_eval_error_(
            v,
            stmt,
            b"awaited operation was cancelled\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_script_future_release(future);
        return -(1 as ::core::ffi::c_int);
    }
    *ready = future;
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_await_start(
    mut r: *mut ecs_script_runner_t,
    mut stmt: *mut ecs_script_node_t,
    mut expr_ptr: *mut *mut ecs_expr_node_t,
) -> ::core::ffi::c_int {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*r).v;
    let mut call: *mut ecs_expr_function_t = flecs_script_await_call(v, stmt, *expr_ptr);
    if call.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    let mut arg_offset: int32_t = ((*call).node.kind as ::core::ffi::c_uint
        == EcsExprMethod as ::core::ffi::c_int as ::core::ffi::c_uint)
        as ::core::ffi::c_int;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*(*call).args).elements)
        + arg_offset;
    let mut argv: *mut ecs_value_t = if count != 0 {
        alloca_allocations
            .push(
                ::std::vec::from_elem(
                    0,
                    (::core::mem::size_of::<ecs_value_t>() as ecs_size_t
                        * count as ecs_size_t) as size_t as usize,
                ),
            );
        alloca_allocations.last_mut().unwrap().as_mut_ptr() as *mut ecs_value_t
    } else {
        ::core::ptr::null_mut::<ecs_value_t>()
    };
    let mut elems: *mut ecs_expr_initializer_element_t = ecs_vec_first(
        &raw mut (*(*call).args).elements,
    ) as *mut ecs_expr_initializer_element_t;
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int as int32_t;
    while result == 0 && i < count {
        let mut arg: *mut *mut ecs_expr_node_t = if arg_offset != 0 && i == 0 {
            &raw mut (*call).left
        } else {
            &raw mut (*elems.offset((i - arg_offset) as isize)).value
        };
        *argv.offset(i as isize) = ecs_value_new((*v).world, (**arg).type_0);
        result = flecs_script_eval_expr(
            v,
            arg,
            argv.offset(i as isize) as *mut ecs_value_t,
        );
        i += 1;
    }
    if result == 0 {
        flecs_script_await_launch((*v).world, &raw mut (*r).async_0, call, argv);
    }
    loop {
        let fresh4 = i;
        i = i - 1;
        if !(fresh4 != 0) {
            break;
        }
        ecs_value_fini((*v).world, argv.offset(i as isize) as *mut ecs_value_t);
    }
    return result;
}
unsafe extern "C" fn flecs_script_await_assign_const(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_var_node_t,
    mut value: *const ecs_value_t,
) -> ::core::ffi::c_int {
    let mut var: *mut ecs_script_var_t = ecs_script_vars_declare(
        (*v).vars,
        (*node).name,
    );
    if var.is_null() {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"variable '%s' redeclared\0" as *const u8 as *const ::core::ffi::c_char,
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut ti: *const ecs_type_info_t = ecs_get_type_info(
        (*v).world,
        (*value).type_0 as ecs_id_t,
    );
    (*var).value.type_0 = (*value).type_0;
    (*var).value.ptr = flecs_stack_alloc(
        &raw mut (*(*v).r).stack,
        (*ti).size,
        (*ti).alignment,
    );
    (*var).type_info = ti;
    (*var).owned = true_0 != 0;
    flecs_type_info_ctor((*var).value.ptr, 1 as int32_t, ti);
    ecs_ptr_copy((*v).world, (*value).type_0, (*var).value.ptr, (*value).ptr);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_catch(
    mut v: *mut ecs_script_eval_visitor_t,
    mut state: *mut flecs_script_async_state_t,
    mut node: *const ecs_script_try_t,
) -> int32_t {
    if (*state).thrown.is_null() {
        return -(1 as int32_t);
    }
    let mut throw_id: ecs_entity_t = (*(*state).thrown).error_id;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*node).catches);
    let mut catches: *mut ecs_script_catch_t = ecs_vec_first(&raw const (*node).catches)
        as *mut ecs_script_catch_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if (*catches.offset(i as isize)).error.is_null() {
            break;
        }
        if !(throw_id == 0) {
            let mut e: ecs_entity_t = (*catches.offset(i as isize)).eval_error;
            if (*catches.offset(i as isize)).error_symbol != -(1 as int32_t) {
                e = flecs_script_symbol_entity(
                    v,
                    (*catches.offset(i as isize)).error_symbol,
                );
            }
            if e == throw_id {
                break;
            }
        }
        i += 1;
    }
    if i == count {
        return -(1 as int32_t);
    }
    flecs_script_throw_clear(state);
    return i;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_step_await(
    mut r: *mut ecs_script_runner_t,
    mut stmt: *mut ecs_script_node_t,
) -> ::core::ffi::c_int {
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut (*r).v;
    let mut expr: *mut *mut ecs_expr_node_t = ::core::ptr::null_mut::<
        *mut ecs_expr_node_t,
    >();
    let mut var: *mut ecs_script_var_node_t = ::core::ptr::null_mut::<
        ecs_script_var_node_t,
    >();
    if (*stmt).kind as ::core::ffi::c_uint
        == EcsAstAwait as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        expr = &raw mut (*(stmt as *mut ecs_script_await_t)).expr;
    } else {
        var = stmt as *mut ecs_script_var_node_t;
        expr = &raw mut (*var).expr;
    }
    if !(*r).can_suspend {
        flecs_script_eval_error_(
            v,
            stmt as *const ecs_script_node_t,
            b"await requires resumable script execution\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if (*r).async_0.future.is_null() && flecs_script_await_start(r, stmt, expr) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut future: *mut ecs_script_future_t = ::core::ptr::null_mut::<
        ecs_script_future_t,
    >();
    let mut result: ::core::ffi::c_int = flecs_script_await_poll(
        v,
        &raw mut (*r).async_0,
        stmt,
        &raw mut future,
    );
    if result != 0 {
        return result;
    }
    if !var.is_null() {
        result = flecs_script_await_assign_const(v, var, &raw mut (*future).value);
    }
    ecs_script_future_release(future);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_try_catch(
    mut r: *mut ecs_script_runner_t,
    mut frame: *mut flecs_script_frame_t,
) -> bool {
    if (*(*frame).node).kind as ::core::ffi::c_uint
        != EcsAstTry as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*frame).pc != 1 as int32_t
    {
        return false_0 != 0;
    }
    let mut node: *mut ecs_script_try_t = (*frame).node as *mut ecs_script_try_t;
    let mut i: int32_t = flecs_script_catch(
        &raw mut (*r).v,
        &raw mut (*r).async_0,
        node,
    );
    if i == -(1 as int32_t) {
        return false_0 != 0;
    }
    (*frame).pc = 2 as ::core::ffi::c_int as int32_t;
    flecs_script_scope_push(
        r,
        (*(ecs_vec_get(
            &raw mut (*node).catches,
            ::core::mem::size_of::<ecs_script_catch_t>() as ecs_size_t,
            i,
        ) as *mut ecs_script_catch_t))
            .scope,
    );
    return true_0 != 0;
}
unsafe extern "C" fn flecs_script_task_push_this(
    mut v: *mut ecs_script_eval_visitor_t,
    mut runtime: *mut ecs_script_runtime_t,
    mut entity: ecs_entity_t,
) {
    (*v).vars = flecs_script_vars_push(
        (*v).vars,
        &raw mut (*runtime).stack,
        (*runtime).allocator,
    );
    let mut var: *mut ecs_script_var_t = ecs_script_vars_declare(
        (*v).vars,
        b"this\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*var).value.type_0 = FLECS_IDecs_entity_tID_;
    (*var).value.ptr = flecs_stack_alloc(
        &raw mut (*runtime).stack,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        ::core::mem::align_of::<ecs_entity_t>() as int64_t as ecs_size_t,
    );
    *((*var).value.ptr as *mut ecs_entity_t) = entity;
    (*var).type_info = ecs_get_type_info(
        (*v).world,
        FLECS_IDecs_entity_tID_ as ecs_id_t,
    );
    (*var).owned = true_0 != 0;
}
unsafe extern "C" fn flecs_script_task_register(mut task: *mut ecs_script_task_t) {
    let mut world: *mut ecs_world_t = (*(*task).script).world;
    if FLECS_IDEcsScriptTaskID_ == 0 {
        return;
    }
    let mut t: *mut EcsScriptTask = ecs_ensure_id(
        world,
        (*task).entity,
        FLECS_IDEcsScriptTaskID_ as ecs_id_t,
        ::core::mem::size_of::<EcsScriptTask>() as size_t,
    ) as *mut EcsScriptTask;
    ecs_vec_init_if(
        &raw mut (*t).tasks,
        ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
    );
    let mut elem: *mut *mut ecs_script_task_t = ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*t).tasks,
        ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
    ) as *mut *mut ecs_script_task_t;
    *elem = task;
    ecs_modified_id(world, (*task).entity, FLECS_IDEcsScriptTaskID_ as ecs_id_t);
}
unsafe extern "C" fn flecs_script_task_vec_remove(
    mut tasks: *mut ecs_vec_t,
    mut task: *const ecs_script_task_t,
) {
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(tasks);
    let mut array: *mut *mut ecs_script_task_t = ecs_vec_first(tasks)
        as *mut *mut ecs_script_task_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if *array.offset(i as isize) == task as *mut ecs_script_task_t {
            ecs_vec_remove(
                tasks,
                ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
                i,
            );
            return;
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_task_unbind(mut task: *mut ecs_script_task_t) {
    if !(*task).bound_registered {
        return;
    }
    (*task).bound_registered = false_0 != 0;
    let mut bound: *mut EcsScriptAsyncTasks = ecs_get_mut_id(
        (*(*task).script).world,
        (*task).entity,
        FLECS_IDEcsScriptAsyncTasksID_ as ecs_id_t,
    ) as *mut EcsScriptAsyncTasks;
    if !bound.is_null() {
        flecs_script_task_vec_remove(&raw mut (*bound).tasks, task);
    }
}
unsafe extern "C" fn flecs_script_task_unregister(mut task: *mut ecs_script_task_t) {
    let mut entity: ecs_entity_t = (*task).entity;
    if entity == 0 || (*task).is_async_block as ::core::ffi::c_int != 0 {
        return;
    }
    (*task).entity = 0 as ecs_entity_t;
    let mut world: *mut ecs_world_t = (*(*task).script).world;
    if FLECS_IDEcsScriptTaskID_ == 0 || ecs_is_fini(world) as ::core::ffi::c_int != 0
        || !ecs_is_alive(world, entity)
    {
        return;
    }
    let mut t: *mut EcsScriptTask = ecs_get_mut_id(
        world,
        entity,
        FLECS_IDEcsScriptTaskID_ as ecs_id_t,
    ) as *mut EcsScriptTask;
    if t.is_null() {
        if !ecs_is_stage(world) {
            return;
        }
        t = ecs_ensure_id(
            world,
            entity,
            FLECS_IDEcsScriptTaskID_ as ecs_id_t,
            ::core::mem::size_of::<EcsScriptTask>() as size_t,
        ) as *mut EcsScriptTask;
        if t.is_null() {
            return;
        }
    }
    flecs_script_task_vec_remove(&raw mut (*t).tasks, task);
    if ecs_vec_count(&raw mut (*t).tasks) == 0 {
        ecs_remove_id(world, entity, FLECS_IDEcsScriptTaskID_ as ecs_id_t);
    }
}
unsafe extern "C" fn flecs_script_task_alloc(
    mut impl_0: *mut ecs_script_impl_t,
) -> *mut ecs_script_task_t {
    let mut engine_size: ecs_size_t = if (*impl_0).ir_enabled as ::core::ffi::c_int != 0
    {
        ::core::mem::size_of::<ecs_script_ir_vm_t>() as ecs_size_t
    } else {
        ::core::mem::size_of::<ecs_script_runner_t>() as ecs_size_t
    };
    let mut engine_align: ecs_size_t = (if (*impl_0).ir_enabled as ::core::ffi::c_int
        != 0
    {
        ::core::mem::align_of::<ecs_script_ir_vm_t>() as int64_t
    } else {
        ::core::mem::align_of::<ecs_script_runner_t>() as int64_t
    }) as ecs_size_t;
    let mut offset: ecs_size_t = (::core::mem::size_of::<ecs_script_task_t>()
        as ecs_size_t as size_t)
        .wrapping_sub(1 as size_t)
        .wrapping_div(engine_align as size_t)
        .wrapping_add(1 as size_t)
        .wrapping_mul(engine_align as size_t) as ecs_size_t;
    let mut result: *mut ecs_script_task_t = ecs_os_api
        .malloc_
        .expect("non-null function pointer")(offset + engine_size)
        as *mut ecs_script_task_t;
    memset(
        result as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_script_task_t>() as ecs_size_t as size_t,
    );
    if (*impl_0).ir_enabled {
        (*result).vm = (result as uintptr_t).wrapping_add(offset as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_script_ir_vm_t;
        (*result).v = &raw mut (*(*result).vm).v;
        (*result).async_0 = &raw mut (*(*result).vm).async_0;
    } else {
        (*result).runner = (result as uintptr_t).wrapping_add(offset as uintptr_t)
            as *mut ::core::ffi::c_void as *mut ecs_script_runner_t;
        (*result).v = &raw mut (*(*result).runner).v;
        (*result).async_0 = &raw mut (*(*result).runner).async_0;
    }
    (*result).script = &raw mut (*impl_0).pub_0;
    (*result).sched_index = -(1 as ::core::ffi::c_int) as int32_t;
    (*impl_0).task_refcount += 1;
    (*result).eval_desc.runtime = flecs_script_runtime_new_shared(
        flecs_script_runtime_get((*impl_0).pub_0.world),
    );
    flecs_script_eval_visit_init(impl_0, (*result).v, &raw mut (*result).eval_desc);
    return result;
}
unsafe extern "C" fn flecs_script_task_dealloc(mut task: *mut ecs_script_task_t) {
    let mut v: *mut ecs_script_eval_visitor_t = (*task).v;
    while !(*v).vars.is_null() {
        (*v).vars = ecs_script_vars_pop((*v).vars);
    }
    if (*task).is_async_block {
        flecs_script_state_fini(&raw mut (*task).state);
    }
    ecs_script_runtime_free((*task).eval_desc.runtime);
    if (*task).ctx_free.is_some() {
        (*task).ctx_free.expect("non-null function pointer")((*task).ctx);
    }
    let mut impl_0: *mut ecs_script_impl_t = (*task).script as *mut ecs_script_impl_t;
    if !((*impl_0).task_refcount > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"impl->task_refcount > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            683 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*impl_0).task_refcount > 0 as int32_t {} else {
            __assert_fail(
                b"impl->task_refcount > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                683 as ::core::ffi::c_uint,
                b"void flecs_script_task_dealloc(ecs_script_task_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*impl_0).task_refcount -= 1;
    let mut release: bool = (*task).retains_script;
    ecs_os_api
        .free_
        .expect("non-null function pointer")(task as *mut ::core::ffi::c_void);
    if release {
        ecs_script_free(&raw mut (*impl_0).pub_0);
    }
}
unsafe extern "C" fn flecs_script_task_engine_init(
    mut task: *mut ecs_script_task_t,
    mut node: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if !(*task).vm.is_null() {
        flecs_script_ir_vm_init((*task).vm);
        if !(*(*task).vm).ir.is_null() {
            (*task).entry = flecs_script_ir_entry((*(*task).vm).ir, node);
        }
        if (*task).entry.is_null() {
            flecs_script_ir_vm_fini((*task).vm, &raw mut (*task).eval_desc);
            return -(1 as ::core::ffi::c_int);
        }
        (*(*task).vm).can_suspend = true_0 != 0;
    } else {
        flecs_script_runner_init((*task).runner, (*task).v);
        (*(*task).runner).can_suspend = true_0 != 0;
    }
    (*(*task).async_0).entity = (*task).entity;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_task_new(
    mut script: *const ecs_script_t,
    mut desc: *const ecs_script_task_desc_t,
) -> *mut ecs_script_task_t {
    if script.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"script != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            721 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !script.is_null() {} else {
            __assert_fail(
                b"script != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                721 as ::core::ffi::c_uint,
                b"ecs_script_task_t *ecs_script_task_new(const ecs_script_t *, const ecs_script_task_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(desc.is_null()
        || (*desc).loop_0 as ::core::ffi::c_uint
            >= EcsScriptTaskLoopOnce as ::core::ffi::c_int as ::core::ffi::c_uint
            && (*desc).loop_0 as ::core::ffi::c_uint
                <= EcsScriptTaskLoopForever as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"!desc || (desc->loop >= EcsScriptTaskLoopOnce && desc->loop <= EcsScriptTaskLoopForever)\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            724 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if desc.is_null()
            || (*desc).loop_0 as ::core::ffi::c_uint
                >= EcsScriptTaskLoopOnce as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*desc).loop_0 as ::core::ffi::c_uint
                    <= EcsScriptTaskLoopForever as ::core::ffi::c_int
                        as ::core::ffi::c_uint
        {} else {
            __assert_fail(
                b"!desc || (desc->loop >= EcsScriptTaskLoopOnce && desc->loop <= EcsScriptTaskLoopForever)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                724 as ::core::ffi::c_uint,
                b"ecs_script_task_t *ecs_script_task_new(const ecs_script_t *, const ecs_script_task_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(desc.is_null()
        || (*desc).loop_0 as ::core::ffi::c_uint
            != EcsScriptTaskLoopCount as ::core::ffi::c_int as ::core::ffi::c_uint
        || (*desc).iterations > 0 as int32_t)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"!desc || desc->loop != EcsScriptTaskLoopCount || desc->iterations > 0\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            727 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if desc.is_null()
            || (*desc).loop_0 as ::core::ffi::c_uint
                != EcsScriptTaskLoopCount as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*desc).iterations > 0 as int32_t
        {} else {
            __assert_fail(
                b"!desc || desc->loop != EcsScriptTaskLoopCount || desc->iterations > 0\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                727 as ::core::ffi::c_uint,
                b"ecs_script_task_t *ecs_script_task_new(const ecs_script_t *, const ecs_script_task_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(desc.is_null() || (*desc).entity == 0
        || ecs_is_alive((*script).world, (*desc).entity) as ::core::ffi::c_int != 0)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"!desc || !desc->entity || ecs_is_alive(script->world, desc->entity)\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            730 as int32_t,
            b"task entity is not alive\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if desc.is_null() || (*desc).entity == 0
            || ecs_is_alive((*script).world, (*desc).entity) as ::core::ffi::c_int != 0
        {} else {
            __assert_fail(
                b"!desc || !desc->entity || ecs_is_alive(script->world, desc->entity)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                730 as ::core::ffi::c_uint,
                b"ecs_script_task_t *ecs_script_task_new(const ecs_script_t *, const ecs_script_task_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut impl_0: *mut ecs_script_impl_t = script as uintptr_t
        as *mut ecs_script_impl_t;
    let mut result: *mut ecs_script_task_t = flecs_script_task_alloc(impl_0);
    if !desc.is_null() {
        (*result).entity = (*desc).entity;
        (*result).ctx = (*desc).ctx;
        (*result).ctx_free = (*desc).ctx_free;
        (*result).loop_0 = (*desc).loop_0;
        (*result).iterations = (*desc).iterations;
    }
    if (*result).entity != 0 {
        flecs_script_task_push_this(
            (*result).v,
            (*result).eval_desc.runtime,
            (*result).entity,
        );
    }
    (*result).scope = (*impl_0).root;
    if flecs_script_compile((*result).v) != 0
        || flecs_script_task_engine_init(
            result,
            (*impl_0).root as *const ::core::ffi::c_void,
        ) != 0
    {
        flecs_script_task_dealloc(result);
        return ::core::ptr::null_mut::<ecs_script_task_t>();
    }
    if (*result).entity != 0 {
        flecs_script_task_register(result);
    }
    (*result).initial_vars = (*(*result).v).vars;
    return result;
}
unsafe extern "C" fn flecs_script_task_cancel_future(mut task: *mut ecs_script_task_t) {
    let mut future: *mut ecs_script_future_t = (*(*task).async_0).future;
    (*(*task).async_0).future = ::core::ptr::null_mut::<ecs_script_future_t>();
    if !future.is_null() {
        ecs_script_future_cancel(future);
        ecs_script_future_release(future);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_task_resume(
    mut task: *mut ecs_script_task_t,
    mut result: *mut ecs_script_eval_result_t,
) -> ecs_script_task_status_t {
    if task.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"task != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            780 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !task.is_null() {} else {
            __assert_fail(
                b"task != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                780 as ::core::ffi::c_uint,
                b"ecs_script_task_status_t ecs_script_task_resume(ecs_script_task_t *, ecs_script_eval_result_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*task).running {
        ecs_assert_log_(
            1 as int32_t,
            b"!task->running\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            782 as int32_t,
            b"cannot resume a task that is already running\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*task).running {} else {
            __assert_fail(
                b"!task->running\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                782 as ::core::ffi::c_uint,
                b"ecs_script_task_status_t ecs_script_task_resume(ecs_script_task_t *, ecs_script_eval_result_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*task).status as ::core::ffi::c_uint
        != EcsScriptTaskPending as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return (*task).status;
    }
    (*task).running = true_0 != 0;
    if !result.is_null() {
        flecs_log_capture_push(true_0 != 0);
    }
    let mut world_rt: *mut ecs_script_runtime_t = flecs_script_runtime_get(
        (*(*task).v).world,
    );
    let mut prev_error: bool = (*world_rt).error;
    (*world_rt).error = false_0 != 0;
    (*world_rt).eval_depth += 1;
    let mut status: flecs_script_run_status_t = FlecsScriptRunDone;
    if !(*task).vm.is_null() {
        status = flecs_script_ir_vm_run((*task).vm, (*task).entry);
    } else {
        status = flecs_script_runner_run_scope((*task).runner, (*task).scope);
    }
    (*world_rt).eval_depth -= 1;
    let mut nested_error: bool = (*world_rt).error;
    (*world_rt).error = prev_error;
    if (*task).status as ::core::ffi::c_uint
        == EcsScriptTaskCancelled as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_script_task_cancel_future(task);
    } else if status as ::core::ffi::c_uint
        == FlecsScriptRunError as ::core::ffi::c_int as ::core::ffi::c_uint
        || nested_error as ::core::ffi::c_int != 0
    {
        (*task).status = EcsScriptTaskError;
    } else if status as ::core::ffi::c_uint
        == FlecsScriptRunDone as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        (*task).status = EcsScriptTaskDone;
    } else {
        (*task).status = EcsScriptTaskPending;
    }
    if !result.is_null() {
        (*result).error = flecs_log_capture_pop();
        flecs_log_get_captured_error_pos(
            &raw mut (*result).line,
            &raw mut (*result).column,
        );
    }
    if (*task).status as ::core::ffi::c_uint
        == EcsScriptTaskDone as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        let mut repeat: bool = (*task).loop_0 as ::core::ffi::c_uint
            == EcsScriptTaskLoopForever as ::core::ffi::c_int as ::core::ffi::c_uint;
        if (*task).loop_0 as ::core::ffi::c_uint
            != EcsScriptTaskLoopOnce as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            (*task).completed_iterations += 1;
        }
        if (*task).loop_0 as ::core::ffi::c_uint
            == EcsScriptTaskLoopCount as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            repeat = (*task).completed_iterations < (*task).iterations;
        }
        if repeat {
            if if !(*task).vm.is_null() {
                ((*(*task).vm).frame_count == 0 as int32_t) as ::core::ffi::c_int
            } else {
                ((*(*task).runner).frame_count == 0 as int32_t) as ::core::ffi::c_int
            } == 0
            {
                ecs_assert_log_(
                    7 as int32_t,
                    b"task->vm ? task->vm->frame_count == 0 : task->runner->frame_count == 0\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    836 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_1: {
                if (if !(*task).vm.is_null() {
                    ((*(*task).vm).frame_count == 0 as int32_t) as ::core::ffi::c_int
                } else {
                    ((*(*task).runner).frame_count == 0 as int32_t) as ::core::ffi::c_int
                }) != 0
                {} else {
                    __assert_fail(
                        b"task->vm ? task->vm->frame_count == 0 : task->runner->frame_count == 0\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        836 as ::core::ffi::c_uint,
                        b"ecs_script_task_status_t ecs_script_task_resume(ecs_script_task_t *, ecs_script_eval_result_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if !((*(*task).v).vars == (*task).initial_vars) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"task->v->vars == task->initial_vars\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    838 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_2: {
                if (*(*task).v).vars == (*task).initial_vars {} else {
                    __assert_fail(
                        b"task->v->vars == task->initial_vars\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        838 as ::core::ffi::c_uint,
                        b"ecs_script_task_status_t ecs_script_task_resume(ecs_script_task_t *, ecs_script_eval_result_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            (*task).status = EcsScriptTaskPending;
        }
    }
    (*task).running = false_0 != 0;
    return (*task).status;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_task_is_ready(
    mut task: *const ecs_script_task_t,
) -> bool {
    if task.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"task != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            852 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !task.is_null() {} else {
            __assert_fail(
                b"task != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                852 as ::core::ffi::c_uint,
                b"_Bool ecs_script_task_is_ready(const ecs_script_task_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut future: *mut ecs_script_future_t = (*(*task).async_0).future;
    if future.is_null() {
        return true_0 != 0;
    }
    return ecs_script_future_status(future) as ::core::ffi::c_uint
        != EcsScriptFuturePending as ::core::ffi::c_int as ::core::ffi::c_uint;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_task_cancel(mut task: *mut ecs_script_task_t) {
    if task.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"task != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            866 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !task.is_null() {} else {
            __assert_fail(
                b"task != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                866 as ::core::ffi::c_uint,
                b"void ecs_script_task_cancel(ecs_script_task_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*task).status as ::core::ffi::c_uint
        != EcsScriptTaskPending as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        return;
    }
    (*task).status = EcsScriptTaskCancelled;
    flecs_script_task_cancel_future(task);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_task_free(mut task: *mut ecs_script_task_t) {
    if task.is_null() {
        return;
    }
    flecs_script_task_unbind(task);
    if (*task).running {
        if !(*task).is_async_block {
            ecs_assert_log_(
                1 as int32_t,
                b"task->is_async_block\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                892 as int32_t,
                b"cannot free a task that is already running\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*task).is_async_block {} else {
                __assert_fail(
                    b"task->is_async_block\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    892 as ::core::ffi::c_uint,
                    b"void ecs_script_task_free(ecs_script_task_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        ecs_script_task_cancel(task);
        (*task).owner_instance = 0 as ecs_entity_t;
        (*task).owner_template = 0 as ecs_entity_t;
        (*task).free_pending = true_0 != 0;
        return;
    } else {
        ecs_script_task_cancel(task);
        flecs_script_task_unregister(task);
        flecs_script_task_sched_remove(task);
        if !(*task).vm.is_null() {
            flecs_script_ir_vm_fini((*task).vm, &raw mut (*task).eval_desc);
        } else {
            flecs_script_runner_fini((*task).runner, &raw mut (*task).eval_desc);
        }
        if !((*(*task).v).vars == (*task).initial_vars) {
            ecs_assert_log_(
                7 as int32_t,
                b"task->v->vars == task->initial_vars\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                909 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*(*task).v).vars == (*task).initial_vars {} else {
                __assert_fail(
                    b"task->v->vars == task->initial_vars\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    909 as ::core::ffi::c_uint,
                    b"void ecs_script_task_free(ecs_script_task_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        flecs_script_task_dealloc(task);
        return;
    };
}
unsafe extern "C" fn EcsScriptTask_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsScriptTask = (_dst_ptr as *mut EcsScriptTask)
            .offset(i as isize) as *mut EcsScriptTask;
        let mut src: *mut EcsScriptTask = (_src_ptr as *mut EcsScriptTask)
            .offset(i as isize) as *mut EcsScriptTask;
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*dst).tasks,
            ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
        );
        *dst = *src;
        memset(
            src as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<EcsScriptTask>() as ecs_size_t as size_t,
        );
        i += 1;
    }
}
unsafe extern "C" fn EcsScriptTask_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsScriptTask = (_ptr as *mut EcsScriptTask).offset(i as isize)
            as *mut EcsScriptTask;
        let mut t: int32_t = 0;
        let mut task_count: int32_t = ecs_vec_count(&raw mut (*ptr).tasks);
        let mut tasks: *mut *mut ecs_script_task_t = ecs_vec_first(&raw mut (*ptr).tasks)
            as *mut *mut ecs_script_task_t;
        if task_count != 0 {
            if (*ecs_get_world(
                (*(**tasks.offset(0 as ::core::ffi::c_int as isize)).script).world
                    as *const ::core::ffi::c_void,
            ))
                .flags
                & ((1 as ecs_flags32_t) << 4 as ::core::ffi::c_int
                    | (1 as ecs_flags32_t) << 3 as ::core::ffi::c_int) != 0
            {
                ecs_assert_log_(
                    1 as int32_t,
                    b"!(ecs_get_world(tasks[0]->script->world)->flags & (EcsWorldFini|EcsWorldQuit))\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    928 as int32_t,
                    b"script still has alive tasks, free tasks before ecs_fini\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if (*ecs_get_world(
                    (*(**tasks.offset(0 as ::core::ffi::c_int as isize)).script).world
                        as *const ::core::ffi::c_void,
                ))
                    .flags
                    & ((1 as ecs_flags32_t) << 4 as ::core::ffi::c_int
                        | (1 as ecs_flags32_t) << 3 as ::core::ffi::c_int) == 0
                {} else {
                    __assert_fail(
                        b"!(ecs_get_world(tasks[0]->script->world)->flags & ((1u << 4)|(1u << 3)))\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        928 as ::core::ffi::c_uint,
                        b"void EcsScriptTask_dtor(void *, int32_t, const ecs_type_info_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
        }
        t = 0 as ::core::ffi::c_int as int32_t;
        while t < task_count {
            (**tasks.offset(t as isize)).entity = 0 as ecs_entity_t;
            ecs_script_task_cancel(*tasks.offset(t as isize));
            t += 1;
        }
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*ptr).tasks,
            ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
        );
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_task_component_serialize(
    mut ser: *const ecs_serializer_t,
    mut ptr: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut data: *const EcsScriptTask = ptr as *const EcsScriptTask;
    let mut state_type: ecs_entity_t = ecs_lookup(
        (*ser).world,
        b"flecs.script.task_state_t\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if !(state_type != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"state_type != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            958 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if state_type != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"state_type != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                958 as ::core::ffi::c_uint,
                b"int flecs_script_task_component_serialize(const ecs_serializer_t *, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*data).tasks);
    let mut tasks: *mut *mut ecs_script_task_t = ecs_vec_first(&raw const (*data).tasks)
        as *mut *mut ecs_script_task_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut task: *const ecs_script_task_t = *tasks.offset(i as isize);
        let mut state: flecs_script_task_state_t = flecs_script_task_state_t {
            script: 0 as ecs_entity_t,
            status: 0,
            line: 0,
            column: 0,
            awaiting: 0,
            iteration: 0,
        };
        state.script = (*((*task).script as *mut ecs_script_impl_t)).entity;
        state.status = (*task).status as int32_t;
        state.iteration = (*task).completed_iterations;
        let mut future: *mut ecs_script_future_t = (*(*task).async_0).future;
        if !future.is_null() {
            state.awaiting = (*future).function_ctx.function;
        }
        let mut pos: *const ::core::ffi::c_char = if !(*task).vm.is_null() {
            flecs_script_ir_vm_stmt_pos((*task).vm)
        } else {
            flecs_script_runner_stmt_pos((*task).runner)
        };
        flecs_script_pos_to_line_col(
            (*(*task).script).code,
            pos,
            &raw mut state.line,
            &raw mut state.column,
        );
        (*ser)
            .value
            .expect(
                "non-null function pointer",
            )(
            ser as *const ecs_serializer_t,
            state_type,
            &raw mut state as *const ::core::ffi::c_void,
        );
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_task_component_count(
    mut ptr: *const ::core::ffi::c_void,
) -> size_t {
    let mut data: *const EcsScriptTask = ptr as *const EcsScriptTask;
    return flecs_ito_(
        ::core::mem::size_of::<size_t>() as size_t,
        flecs_signed_size_t__ != 0,
        ecs_vec_count(&raw const (*data).tasks) < 0 as int32_t,
        ecs_vec_count(&raw const (*data).tasks) as uint64_t,
        b"illegal conversion from value (ecs_vec_count(&data->tasks)) to type size_t\0"
            as *const u8 as *const ::core::ffi::c_char,
    ) as size_t;
}
unsafe extern "C" fn flecs_script_task_sched_add(mut task: *mut ecs_script_task_t) {
    let mut rt: *mut ecs_script_runtime_t = flecs_script_runtime_get(
        (*(*task).script).world,
    );
    (*task).sched_index = ecs_vec_count(&raw mut (*rt).async_tasks);
    let ref mut fresh19 = *(ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*rt).async_tasks,
        ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
    ) as *mut *mut ecs_script_task_t)
        .offset(0 as ::core::ffi::c_int as isize);
    *fresh19 = task;
}
unsafe extern "C" fn flecs_script_task_sched_remove(mut task: *mut ecs_script_task_t) {
    let mut index: int32_t = (*task).sched_index;
    if index < 0 as int32_t {
        return;
    }
    (*task).sched_index = -(1 as ::core::ffi::c_int) as int32_t;
    let mut rt: *mut ecs_script_runtime_t = flecs_script_runtime_get(
        (*(*task).script).world,
    );
    let mut tasks: *mut *mut ecs_script_task_t = ecs_vec_first(
        &raw mut (*rt).async_tasks,
    ) as *mut *mut ecs_script_task_t;
    let mut count: int32_t = ecs_vec_count(&raw mut (*rt).async_tasks);
    if !(index < count && *tasks.offset(index as isize) == task) {
        ecs_assert_log_(
            7 as int32_t,
            b"index < count && tasks[index] == task\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1017 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if index < count && *tasks.offset(index as isize) == task {} else {
            __assert_fail(
                b"index < count && tasks[index] == task\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1017 as ::core::ffi::c_uint,
                b"void flecs_script_task_sched_remove(ecs_script_task_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*rt).async_progressing {
        let ref mut fresh0 = *tasks.offset(index as isize);
        *fresh0 = ::core::ptr::null_mut::<ecs_script_task_t>();
        return;
    }
    let mut last: *mut ecs_script_task_t = *tasks
        .offset((count - 1 as int32_t) as isize);
    let ref mut fresh1 = *tasks.offset(index as isize);
    *fresh1 = last;
    if !last.is_null() {
        (*last).sched_index = index;
    }
    ecs_vec_remove_last(&raw mut (*rt).async_tasks);
}
unsafe extern "C" fn flecs_script_vars_snapshot(
    mut world: *mut ecs_world_t,
    mut src: *const ecs_script_vars_t,
    mut template: *const ecs_script_template_t,
    mut stack: *mut ecs_stack_t,
    mut allocator: *mut ecs_allocator_t,
) -> *mut ecs_script_vars_t {
    let mut parent: *mut ecs_script_vars_t = ::core::ptr::null_mut::<
        ecs_script_vars_t,
    >();
    if !(*src).parent.is_null() {
        parent = flecs_script_vars_snapshot(
            world,
            (*src).parent,
            template,
            stack,
            allocator,
        );
    }
    let mut dst: *mut ecs_script_vars_t = flecs_script_vars_push(
        parent,
        stack,
        allocator,
    );
    (*dst).world = world;
    (*dst).sp = (*src).sp;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*src).vars);
    let mut vars: *mut ecs_script_var_t = ecs_vec_first(&raw const (*src).vars)
        as *mut ecs_script_var_t;
    let mut current_block_32: u64;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut src_var: *mut ecs_script_var_t = vars.offset(i as isize)
            as *mut ecs_script_var_t;
        let mut var: *mut ecs_script_var_t = ecs_script_vars_declare(
            dst,
            (*src_var).name,
        );
        if var.is_null() {
            var = ecs_script_vars_declare(
                dst,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
        }
        if var.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"var != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1058 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !var.is_null() {} else {
                __assert_fail(
                    b"var != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1058 as ::core::ffi::c_uint,
                    b"ecs_script_vars_t *flecs_script_vars_snapshot(ecs_world_t *, const ecs_script_vars_t *, const ecs_script_template_t *, ecs_stack_t *, ecs_allocator_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*var).sp == (*src_var).sp) {
            ecs_assert_log_(
                7 as int32_t,
                b"var->sp == src_var->sp\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1059 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*var).sp == (*src_var).sp {} else {
                __assert_fail(
                    b"var->sp == src_var->sp\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1059 as ::core::ffi::c_uint,
                    b"ecs_script_vars_t *flecs_script_vars_snapshot(ecs_world_t *, const ecs_script_vars_t *, const ecs_script_template_t *, ecs_stack_t *, ecs_allocator_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut ti: *const ecs_type_info_t = (*src_var).type_info;
        if ti.is_null() && (*src_var).value.type_0 != 0 {
            ti = ecs_get_type_info(world, (*src_var).value.type_0 as ecs_id_t);
        }
        (*var).value.type_0 = (*src_var).value.type_0;
        (*var).type_info = ti;
        (*var).is_const = (*src_var).is_const;
        if !template.is_null() {
            let mut members: *const ecs_script_template_member_t = ecs_vec_first(
                &raw const (*template).members,
            ) as *const ecs_script_template_member_t;
            let mut member_count: int32_t = ecs_vec_count(
                &raw const (*template).members,
            );
            let mut m: int32_t = 0 as int32_t;
            while m < member_count {
                if (*members.offset(m as isize)).sp == (*src_var).sp
                    && (*members.offset(m as isize)).is_mut as ::core::ffi::c_int != 0
                {
                    (*var).value.ptr = (*src_var).value.ptr;
                    break;
                } else {
                    m += 1;
                }
            }
            if !(*var).value.ptr.is_null() {
                current_block_32 = 6873731126896040597;
            } else {
                current_block_32 = 7205609094909031804;
            }
        } else {
            current_block_32 = 7205609094909031804;
        }
        match current_block_32 {
            7205609094909031804 => {
                if !(*src_var).value.ptr.is_null() && !ti.is_null() {
                    (*var).value.ptr = flecs_stack_alloc(
                        stack,
                        (*ti).size,
                        (*ti).alignment,
                    );
                    flecs_type_info_ctor((*var).value.ptr, 1 as int32_t, ti);
                    ecs_ptr_copy_w_type_info(
                        world,
                        ti,
                        (*var).value.ptr,
                        (*src_var).value.ptr,
                    );
                    (*var).owned = true_0 != 0;
                }
            }
            _ => {}
        }
        i += 1;
    }
    return dst;
}
unsafe extern "C" fn flecs_script_task_state_init(
    mut task: *mut ecs_script_task_t,
    mut src: *const ecs_script_state_t,
) {
    let mut state: *mut ecs_script_state_t = &raw mut (*task).state;
    flecs_script_state_init(state);
    flecs_script_state_resize(
        state,
        ecs_vec_count(&raw const (*src).scope_slots),
        ecs_vec_count(&raw const (*src).component_slots),
        ecs_vec_count(&raw const (*src).for_slots),
        ecs_vec_count(&raw const (*src).computed),
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*state).symbol_slots,
        ::core::mem::size_of::<ecs_script_symbol_slot_t>() as ecs_size_t,
    );
    (*state).symbol_slots = ecs_vec_copy(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw const (*src).symbol_slots,
        ::core::mem::size_of::<ecs_script_symbol_slot_t>() as ecs_size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_async_spawn(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_async_t,
) -> ::core::ffi::c_int {
    let mut impl_0: *mut ecs_script_impl_t = (*v).base.script;
    let mut world: *mut ecs_world_t = (*v).world;
    let mut entity: ecs_entity_t = 0 as ecs_entity_t;
    let mut owner_instance: ecs_entity_t = 0 as ecs_entity_t;
    let mut owner_template: ecs_entity_t = 0 as ecs_entity_t;
    if !(*v).instance_template.is_null() && (*v).body_template != 0 {
        entity = if !(*v).entity.is_null() {
            (*(*v).entity).eval
        } else {
            0 as ecs_entity_t
        };
        if entity == 0 || !ecs_is_alive(world, entity) {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"async block has no template instance\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            return -(1 as ::core::ffi::c_int);
        }
        owner_instance = (*v).template_instance;
        owner_template = (*v).body_template;
        let mut root: *mut EcsScriptTemplateRoot = ecs_get_mut_id(
            world,
            owner_instance,
            ECS_PAIR
                | (FLECS_IDEcsScriptTemplateRootID_ << 32 as ::core::ffi::c_int)
                    .wrapping_add(owner_template as uint32_t as ecs_id_t),
        ) as *mut EcsScriptTemplateRoot;
        if root.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"root != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1134 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !root.is_null() {} else {
                __assert_fail(
                    b"root != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1134 as ::core::ffi::c_uint,
                    b"int flecs_script_async_spawn(ecs_script_eval_visitor_t *, ecs_script_async_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut i: int32_t = 0 as int32_t;
        while i < ecs_vec_count(&raw mut (*root).async_blocks) {
            let mut block: *mut ecs_script_async_block_t = ecs_vec_get(
                &raw mut (*root).async_blocks,
                ::core::mem::size_of::<ecs_script_async_block_t>() as ecs_size_t,
                i,
            ) as *mut ecs_script_async_block_t;
            if !ecs_is_alive(world, (*block).entity) {
                ecs_vec_remove(
                    &raw mut (*root).async_blocks,
                    ::core::mem::size_of::<ecs_script_async_block_t>() as ecs_size_t,
                    i,
                );
            } else {
                if (*block).entity == entity && (*block).scope == (*node).scope {
                    return 0 as ::core::ffi::c_int;
                }
                i += 1;
            }
        }
    } else {
        entity = (*v).script_entity;
    }
    let mut task: *mut ecs_script_task_t = flecs_script_task_alloc(impl_0);
    (*task).entity = entity;
    (*task).loop_0 = EcsScriptTaskLoopOnce;
    (*task).is_async_block = true_0 != 0;
    (*task).owner_instance = owner_instance;
    (*task).owner_template = owner_template;
    let mut rt: *mut ecs_script_runtime_t = (*task).eval_desc.runtime;
    let mut tv: *mut ecs_script_eval_visitor_t = (*task).v;
    (*tv).script_entity = (*v).script_entity;
    (*tv).script_tag = (*v).script_tag;
    (*tv).module = (*v).module;
    (*tv).symbol_offset = (*v).symbol_offset;
    (*tv).template_instance = owner_instance;
    let mut i_0: int32_t = 0;
    let mut using_count: int32_t = ecs_vec_count(&raw mut (*(*v).r).using);
    let mut using: *mut ecs_entity_t = ecs_vec_first(&raw mut (*(*v).r).using)
        as *mut ecs_entity_t;
    i_0 = 0 as ::core::ffi::c_int as int32_t;
    while i_0 < using_count {
        *(ecs_vec_append(
            (*rt).allocator as *mut ecs_allocator_t,
            &raw mut (*rt).using,
            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        ) as *mut ecs_entity_t)
            .offset(0 as ::core::ffi::c_int as isize) = *using.offset(i_0 as isize);
        i_0 += 1;
    }
    if !(*v).vars.is_null() {
        (*tv).vars = flecs_script_vars_snapshot(
            world,
            (*v).vars,
            (*v).instance_template,
            &raw mut (*rt).stack,
            (*rt).allocator,
        );
    }
    if owner_instance != 0 {
        flecs_script_task_push_this(tv, rt, entity);
    }
    flecs_script_task_state_init(task, (*v).state);
    (*tv).state = &raw mut (*task).state;
    (*task).scope = (*node).scope;
    if flecs_script_task_engine_init(task, node as *const ::core::ffi::c_void) != 0 {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"failed to create task for async block\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        flecs_script_task_dealloc(task);
        return -(1 as ::core::ffi::c_int);
    }
    (*task).initial_vars = (*tv).vars;
    if owner_template != 0 {
        let mut root_0: *mut EcsScriptTemplateRoot = ecs_ensure_id(
            world,
            owner_instance,
            ECS_PAIR
                | (FLECS_IDEcsScriptTemplateRootID_ << 32 as ::core::ffi::c_int)
                    .wrapping_add(owner_template as uint32_t as ecs_id_t),
            ::core::mem::size_of::<EcsScriptTemplateRoot>() as size_t,
        ) as *mut EcsScriptTemplateRoot;
        let ref mut fresh16 = *(ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*root_0).tasks,
            ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
        ) as *mut *mut ecs_script_task_t)
            .offset(0 as ::core::ffi::c_int as isize);
        *fresh16 = task;
        (*impl_0).refcount += 1;
        (*task).retains_script = true_0 != 0;
        let mut block_0: *mut ecs_script_async_block_t = ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*root_0).async_blocks,
            ::core::mem::size_of::<ecs_script_async_block_t>() as ecs_size_t,
        ) as *mut ecs_script_async_block_t;
        (*block_0).entity = entity;
        (*block_0).scope = (*node).scope;
        (*block_0).scope_slot = (*v).scope_slot;
        if entity != owner_instance {
            let mut bound: *mut EcsScriptAsyncTasks = ecs_ensure_id(
                world,
                entity,
                FLECS_IDEcsScriptAsyncTasksID_ as ecs_id_t,
                ::core::mem::size_of::<EcsScriptAsyncTasks>() as size_t,
            ) as *mut EcsScriptAsyncTasks;
            ecs_vec_init_if(
                &raw mut (*bound).tasks,
                ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
            );
            let ref mut fresh17 = *(ecs_vec_append(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                &raw mut (*bound).tasks,
                ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
            ) as *mut *mut ecs_script_task_t)
                .offset(0 as ::core::ffi::c_int as isize);
            *fresh17 = task;
            (*task).bound_registered = true_0 != 0;
        }
    } else {
        let ref mut fresh18 = *(ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*impl_0).async_tasks,
            ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
        ) as *mut *mut ecs_script_task_t)
            .offset(0 as ::core::ffi::c_int as isize);
        *fresh18 = task;
    }
    flecs_script_task_sched_add(task);
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_async_tasks_free(mut tasks: *mut ecs_vec_t) {
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(tasks);
    let mut array: *mut *mut ecs_script_task_t = ecs_vec_first(tasks)
        as *mut *mut ecs_script_task_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut task: *mut ecs_script_task_t = *array.offset(i as isize);
        (*task).owner_instance = 0 as ecs_entity_t;
        (*task).owner_template = 0 as ecs_entity_t;
        ecs_script_task_free(task);
        i += 1;
    }
    ecs_vec_clear(tasks);
}
unsafe extern "C" fn flecs_script_task_detach(mut task: *mut ecs_script_task_t) {
    let mut owner: *mut ecs_vec_t = ::core::ptr::null_mut::<ecs_vec_t>();
    let mut world: *mut ecs_world_t = (*(*task).script).world;
    if (*task).owner_template != 0 {
        if ecs_is_alive(world, (*task).owner_instance) as ::core::ffi::c_int != 0
            && ecs_is_alive(world, (*task).owner_template) as ::core::ffi::c_int != 0
        {
            let mut root: *mut EcsScriptTemplateRoot = ecs_get_mut_id(
                world,
                (*task).owner_instance,
                ECS_PAIR
                    | (FLECS_IDEcsScriptTemplateRootID_ << 32 as ::core::ffi::c_int)
                        .wrapping_add((*task).owner_template as uint32_t as ecs_id_t),
            ) as *mut EcsScriptTemplateRoot;
            if !root.is_null() {
                owner = &raw mut (*root).tasks;
            }
        }
    } else {
        owner = &raw mut (*((*task).script as *mut ecs_script_impl_t)).async_tasks;
    }
    (*task).owner_instance = 0 as ecs_entity_t;
    (*task).owner_template = 0 as ecs_entity_t;
    if !owner.is_null() {
        flecs_script_task_vec_remove(owner, task);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_async_cleanup(
    mut v: *mut ecs_script_eval_visitor_t,
) {
    let mut root: *mut EcsScriptTemplateRoot = ecs_get_mut_id(
        (*v).world,
        (*v).template_instance,
        ECS_PAIR
            | (FLECS_IDEcsScriptTemplateRootID_ << 32 as ::core::ffi::c_int)
                .wrapping_add((*v).body_template as uint32_t as ecs_id_t),
    ) as *mut EcsScriptTemplateRoot;
    if root.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"root != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1271 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !root.is_null() {} else {
            __assert_fail(
                b"root != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1271 as ::core::ffi::c_uint,
                b"void flecs_script_async_cleanup(ecs_script_eval_visitor_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut i: int32_t = 0 as int32_t;
    while i < ecs_vec_count(&raw mut (*root).async_blocks) {
        let mut block: ecs_script_async_block_t = *(ecs_vec_get(
            &raw mut (*root).async_blocks,
            ::core::mem::size_of::<ecs_script_async_block_t>() as ecs_size_t,
            i,
        ) as *mut ecs_script_async_block_t)
            .offset(0 as ::core::ffi::c_int as isize);
        if ecs_is_alive((*v).world, block.entity) as ::core::ffi::c_int != 0
            && flecs_script_scope_visited(v, block.scope_slot) as ::core::ffi::c_int != 0
        {
            i += 1;
        } else {
            ecs_vec_remove(
                &raw mut (*root).async_blocks,
                ::core::mem::size_of::<ecs_script_async_block_t>() as ecs_size_t,
                i,
            );
            let mut t: int32_t = 0 as int32_t;
            while t < ecs_vec_count(&raw mut (*root).tasks) {
                let mut task: *mut ecs_script_task_t = *(ecs_vec_get(
                    &raw mut (*root).tasks,
                    ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
                    t,
                ) as *mut *mut ecs_script_task_t)
                    .offset(0 as ::core::ffi::c_int as isize);
                if (*task).entity == block.entity && (*task).scope == block.scope {
                    flecs_script_task_detach(task);
                    ecs_script_task_free(task);
                    break;
                } else {
                    t += 1;
                }
            }
        }
    }
}
unsafe extern "C" fn EcsScriptAsyncTasks_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsScriptAsyncTasks = (_ptr as *mut EcsScriptAsyncTasks)
            .offset(i as isize) as *mut EcsScriptAsyncTasks;
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*ptr).tasks,
            ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
        );
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_async_tasks_on_remove(mut it: *mut ecs_iter_t) {
    let mut bound: *mut EcsScriptAsyncTasks = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsScriptAsyncTasks>() as size_t,
        0 as int8_t,
    ) as *mut EcsScriptAsyncTasks;
    let mut i: int32_t = 0 as int32_t;
    while i < (*it).count {
        let mut tasks: ecs_vec_t = (*bound.offset(i as isize)).tasks;
        memset(
            &raw mut (*bound.offset(i as isize)).tasks as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<ecs_vec_t>() as ecs_size_t as size_t,
        );
        let mut count: int32_t = ecs_vec_count(&raw mut tasks);
        let mut array: *mut *mut ecs_script_task_t = ecs_vec_first(&raw mut tasks)
            as *mut *mut ecs_script_task_t;
        let mut t: int32_t = 0 as int32_t;
        while t < count {
            (**array.offset(t as isize)).bound_registered = false_0 != 0;
            flecs_script_task_detach(*array.offset(t as isize));
            t += 1;
        }
        let mut t_0: int32_t = 0 as int32_t;
        while t_0 < count {
            ecs_script_task_free(*array.offset(t_0 as isize));
            t_0 += 1;
        }
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut tasks,
            ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_tasks_progress(
    mut world: *mut ecs_world_t,
) -> int32_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1324 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1324 as ::core::ffi::c_uint,
                b"int32_t ecs_script_tasks_progress(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void) as uintptr_t
        as *mut ecs_world_t;
    let mut rt: *mut ecs_script_runtime_t = flecs_script_runtime_get(world);
    if (*rt).async_progressing {
        return 0 as int32_t;
    }
    let mut is_readonly: bool = ecs_stage_is_readonly(world);
    let mut srs: ecs_suspend_readonly_state_t = ecs_suspend_readonly_state_t {
        is_readonly: false,
        scope: 0,
    };
    let mut real_world: *mut ecs_world_t = ::core::ptr::null_mut::<ecs_world_t>();
    if is_readonly {
        real_world = flecs_suspend_readonly(world, &raw mut srs);
        if real_world.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"real_world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1337 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !real_world.is_null() {} else {
                __assert_fail(
                    b"real_world != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1337 as ::core::ffi::c_uint,
                    b"int32_t ecs_script_tasks_progress(ecs_world_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
    }
    (*rt).async_progressing = true_0 != 0;
    let mut i: int32_t = 0;
    let mut resumed: int32_t = 0 as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < ecs_vec_count(&raw mut (*rt).async_tasks) {
        let mut task: *mut ecs_script_task_t = *(ecs_vec_get(
            &raw mut (*rt).async_tasks,
            ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
            i,
        ) as *mut *mut ecs_script_task_t)
            .offset(0 as ::core::ffi::c_int as isize);
        if !task.is_null() {
            if !((*task).status as ::core::ffi::c_uint
                != EcsScriptTaskPending as ::core::ffi::c_int as ::core::ffi::c_uint
                || !ecs_script_task_is_ready(task))
            {
                let mut impl_0: *mut ecs_script_impl_t = (*task).script
                    as *mut ecs_script_impl_t;
                (*impl_0).refcount += 1;
                let mut status: ecs_script_task_status_t = ecs_script_task_resume(
                    task,
                    ::core::ptr::null_mut::<ecs_script_eval_result_t>(),
                );
                resumed += 1;
                if (*task).free_pending {
                    ecs_script_task_free(task);
                } else if status as ::core::ffi::c_uint
                    != EcsScriptTaskPending as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    flecs_script_task_detach(task);
                    ecs_script_task_free(task);
                }
                ecs_script_free(&raw mut (*impl_0).pub_0);
            }
        }
        i += 1;
    }
    let mut tasks: *mut *mut ecs_script_task_t = ecs_vec_first(
        &raw mut (*rt).async_tasks,
    ) as *mut *mut ecs_script_task_t;
    let mut count: int32_t = ecs_vec_count(&raw mut (*rt).async_tasks);
    let mut dst: int32_t = 0 as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if !(*tasks.offset(i as isize)).is_null() {
            (**tasks.offset(i as isize)).sched_index = dst;
            let fresh2 = dst;
            dst = dst + 1;
            let ref mut fresh3 = *tasks.offset(fresh2 as isize);
            *fresh3 = *tasks.offset(i as isize);
        }
        i += 1;
    }
    ecs_vec_set_count(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*rt).async_tasks,
        ::core::mem::size_of::<*mut ecs_script_task_t>() as ecs_size_t,
        dst,
    );
    (*rt).async_progressing = false_0 != 0;
    if is_readonly {
        flecs_resume_readonly(real_world, &raw mut srs);
    }
    return resumed;
}
unsafe extern "C" fn flecs_script_progress_tasks_system(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = ecs_get_world(
        (*it).world as *const ::core::ffi::c_void,
    ) as uintptr_t as *mut ecs_world_t;
    let mut rt: *mut ecs_script_runtime_t = (**(*world)
        .stages
        .offset(0 as ::core::ffi::c_int as isize))
        .runtime;
    if rt.is_null() || ecs_vec_count(&raw mut (*rt).async_tasks) == 0 {
        return;
    }
    ecs_script_tasks_progress(world);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_async_import(mut world: *mut ecs_world_t) {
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
    edesc.id = FLECS_IDEcsScriptTaskID_;
    edesc.use_low_id = true_0 != 0;
    edesc.name = b"EcsScriptTask\0" as *const u8 as *const ::core::ffi::c_char;
    edesc.symbol = b"EcsScriptTask\0" as *const u8 as *const ::core::ffi::c_char;
    desc.entity = ecs_entity_init(world, &raw mut edesc);
    desc.type_0.size = ::core::mem::size_of::<EcsScriptTask>() as ecs_size_t;
    desc.type_0.alignment = ::core::mem::align_of::<EcsScriptTask>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsScriptTaskID_ = ecs_component_init(world, &raw mut desc);
    if !(FLECS_IDEcsScriptTaskID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScriptTask) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1413 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsScriptTask\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if FLECS_IDEcsScriptTaskID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptTaskID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1413 as ::core::ffi::c_uint,
                b"void flecs_script_async_import(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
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
    edesc_0.id = FLECS_IDEcsScriptAsyncTasksID_;
    edesc_0.use_low_id = true_0 != 0;
    edesc_0.name = b"EcsScriptAsyncTasks\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_0.symbol = b"EcsScriptAsyncTasks\0" as *const u8 as *const ::core::ffi::c_char;
    desc_0.entity = ecs_entity_init(world, &raw mut edesc_0);
    desc_0.type_0.size = ::core::mem::size_of::<EcsScriptAsyncTasks>() as ecs_size_t;
    desc_0.type_0.alignment = ::core::mem::align_of::<EcsScriptAsyncTasks>() as int64_t
        as ecs_size_t;
    FLECS_IDEcsScriptAsyncTasksID_ = ecs_component_init(world, &raw mut desc_0);
    if !(FLECS_IDEcsScriptAsyncTasksID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScriptAsyncTasks) != 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            1414 as int32_t,
            b"failed to create component %s\0" as *const u8
                as *const ::core::ffi::c_char,
            b"EcsScriptAsyncTasks\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if FLECS_IDEcsScriptAsyncTasksID_ != 0 as ecs_entity_t {} else {
            __assert_fail(
                b"FLECS_IDEcsScriptAsyncTasksID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/eval/async.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1414 as ::core::ffi::c_uint,
                b"void flecs_script_async_import(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut fresh5: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsScriptAsyncTasks_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: None,
        move_0: Some(
            EcsScriptTask_move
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
        on_remove: Some(
            flecs_script_async_tasks_on_remove
                as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
        ),
        on_replace: None,
        on_validate: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        lifecycle_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx_free: None,
        binding_ctx_free: None,
        lifecycle_ctx_free: None,
    };
    ecs_set_hooks_id(world, FLECS_IDEcsScriptAsyncTasksID_, &raw mut fresh5);
    ecs_add_id(
        world,
        FLECS_IDEcsScriptAsyncTasksID_,
        ECS_PAIR
            | (EcsOnInstantiate << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsDontInherit as uint32_t as ecs_id_t),
    );
    ecs_import_c(
        world,
        Some(FlecsPipelineImport as unsafe extern "C" fn(*mut ecs_world_t) -> ()),
        b"FlecsPipeline\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut fresh6: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"ProgressTasks\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh7: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0,
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh6),
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [ecs_term_t {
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
            }; 32],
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
        phase: EcsPreUpdate,
        callback: Some(
            flecs_script_progress_tasks_system
                as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
        ),
        run: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx_free: None,
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx_free: None,
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx_free: None,
        interval: 0.,
        rate: 0,
        tick_source: 0,
        multi_threaded: false,
        immediate: 1 as ::core::ffi::c_int != 0,
    };
    ecs_system_init(world, &raw mut fresh7);
    let mut fresh8: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsScriptTask_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: None,
        move_0: Some(
            EcsScriptTask_move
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
    ecs_set_hooks_id(world, FLECS_IDEcsScriptTaskID_, &raw mut fresh8);
    ecs_add_id(
        world,
        FLECS_IDEcsScriptTaskID_,
        ECS_PAIR
            | (EcsOnInstantiate << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsDontInherit as uint32_t as ecs_id_t),
    );
    let mut fresh9: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"task_status_t\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh10: ecs_enum_desc_t = ecs_enum_desc_t {
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh9),
        constants: [
            ecs_enum_constant_t {
                name: b"Pending\0" as *const u8 as *const ::core::ffi::c_char,
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: b"Done\0" as *const u8 as *const ::core::ffi::c_char,
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: b"Error\0" as *const u8 as *const ::core::ffi::c_char,
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: b"Cancelled\0" as *const u8 as *const ::core::ffi::c_char,
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
            ecs_enum_constant_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                value: 0,
                value_unsigned: 0,
                constant: 0,
            },
        ],
        underlying_type: 0,
    };
    let mut status_type: ecs_entity_t = ecs_enum_init(world, &raw mut fresh10);
    let mut fresh11: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"task_state_t\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh12: ecs_struct_desc_t = ecs_struct_desc_t {
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh11),
        members: [
            ecs_member_t {
                name: b"script\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_entity_tID_,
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
                name: b"status\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: status_type,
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
                name: b"line\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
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
                name: b"column\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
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
                name: b"awaiting\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_entity_tID_,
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
                name: b"iteration\0" as *const u8 as *const ::core::ffi::c_char,
                type_0: FLECS_IDecs_i32_tID_,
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
    let mut state_type: ecs_entity_t = ecs_struct_init(world, &raw mut fresh12);
    let mut fresh13: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"task_state_vec_t\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh14: ecs_vector_desc_t = ecs_vector_desc_t {
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh13),
        type_0: state_type,
    };
    let mut state_vec: ecs_entity_t = ecs_vector_init(world, &raw mut fresh14);
    let mut fresh15: ecs_opaque_desc_t = ecs_opaque_desc_t {
        entity: FLECS_IDEcsScriptTaskID_,
        type_0: EcsOpaque {
            as_type: state_vec,
            serialize: Some(
                flecs_script_task_component_serialize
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
            count: Some(
                flecs_script_task_component_count
                    as unsafe extern "C" fn(*const ::core::ffi::c_void) -> size_t,
            ),
            resize: None,
        },
    };
    ecs_opaque_init(world, &raw mut fresh15);
}

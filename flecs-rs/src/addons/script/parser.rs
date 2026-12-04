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
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn ecs_vec_last(vec: *const ecs_vec_t, size: ecs_size_t) -> *mut ::core::ffi::c_void;
    fn flecs_balloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_allocator_get(a: *mut ecs_allocator_t, size: ecs_size_t)
        -> *mut ecs_block_allocator_t;
    fn ecs_strbuf_appendstr(buffer: *mut ecs_strbuf_t, str: *const ::core::ffi::c_char);
    fn ecs_strbuf_appendch(buffer: *mut ecs_strbuf_t, ch: ::core::ffi::c_char);
    fn ecs_strbuf_appendstrn(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
        n: int32_t,
    );
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    fn ecs_strbuf_written(buffer: *const ecs_strbuf_t) -> int32_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    static ECS_AUTO_OVERRIDE: ecs_id_t;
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
    fn ecs_parser_warning_(
        name: *const ::core::ffi::c_char,
        expr: *const ::core::ffi::c_char,
        column: int64_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_script_free(script: *mut ecs_script_t);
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
    fn flecs_tokenizer_line(
        parser: *mut ecs_parser_t,
        ptr: *const ::core::ffi::c_char,
        out: *mut ecs_token_t,
        stmt_end: bool,
    ) -> *const ::core::ffi::c_char;
    fn flecs_token_kind_str(kind: ecs_token_kind_t) -> *const ::core::ffi::c_char;
    fn flecs_token(
        parser: *mut ecs_parser_t,
        ptr: *const ::core::ffi::c_char,
        out: *mut ecs_token_t,
        is_lookahead: bool,
    ) -> *const ::core::ffi::c_char;
    fn flecs_token_restore(parser: *mut ecs_parser_t, token_cur: *const ::core::ffi::c_char);
    fn flecs_parser_skip_newlines(
        parser: *mut ecs_parser_t,
        pos: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn flecs_parser_errpos(parser: *const ecs_parser_t, pos: *const ::core::ffi::c_char)
        -> int64_t;
    fn flecs_parser_stmt_end(
        parser: *const ecs_parser_t,
        pos: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn flecs_script_insert_entity(
        parser: *mut ecs_parser_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_entity_t;
    fn flecs_script_insert_pair_scope(
        parser: *mut ecs_parser_t,
        first: *const ::core::ffi::c_char,
        second: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_pair_scope_t;
    fn flecs_script_insert_with(parser: *mut ecs_parser_t) -> *mut ecs_script_with_t;
    fn flecs_script_insert_using(
        parser: *mut ecs_parser_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_using_t;
    fn flecs_script_insert_module(
        parser: *mut ecs_parser_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_module_t;
    fn flecs_script_insert_template(
        parser: *mut ecs_parser_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_template_node_t;
    fn flecs_script_insert_annot(
        parser: *mut ecs_parser_t,
        name: *const ::core::ffi::c_char,
        expr: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_annot_t;
    fn flecs_script_insert_var(
        parser: *mut ecs_parser_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_var_node_t;
    fn flecs_script_insert_await(parser: *mut ecs_parser_t) -> *mut ecs_script_await_t;
    fn flecs_script_insert_continue(parser: *mut ecs_parser_t) -> *mut ecs_script_continue_t;
    fn flecs_script_insert_try(parser: *mut ecs_parser_t) -> *mut ecs_script_try_t;
    fn flecs_script_try_add_catch(
        parser: *mut ecs_parser_t,
        stmt: *mut ecs_script_try_t,
    ) -> *mut ecs_script_catch_t;
    fn flecs_script_insert_tag(
        parser: *mut ecs_parser_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_tag_t;
    fn flecs_script_insert_pair_tag(
        parser: *mut ecs_parser_t,
        first: *const ::core::ffi::c_char,
        second: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_tag_t;
    fn flecs_script_insert_component(
        parser: *mut ecs_parser_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_component_t;
    fn flecs_script_insert_pair_component(
        parser: *mut ecs_parser_t,
        first: *const ::core::ffi::c_char,
        second: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_component_t;
    fn flecs_script_insert_if(parser: *mut ecs_parser_t) -> *mut ecs_script_if_t;
    fn flecs_script_insert_async(parser: *mut ecs_parser_t) -> *mut ecs_script_async_t;
    fn flecs_script_insert_while(parser: *mut ecs_parser_t) -> *mut ecs_script_while_t;
    fn flecs_script_insert_assign(
        parser: *mut ecs_parser_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_assign_t;
    fn flecs_script_insert_for(parser: *mut ecs_parser_t) -> *mut ecs_script_for_t;
    fn flecs_script_insert_include(
        parser: *mut ecs_parser_t,
        filename: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_include_t;
    fn flecs_script_insert_function(
        parser: *mut ecs_parser_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_function_node_t;
    fn flecs_expr_visit_free(script: *mut ecs_script_t, node: *mut ecs_expr_node_t);
    fn flecs_script_parse_expr(
        parser: *mut ecs_parser_t,
        pos: *const ::core::ffi::c_char,
        left_oper: ecs_token_kind_t,
        out: *mut *mut ecs_expr_node_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_script_parse_initializer(
        parser: *mut ecs_parser_t,
        pos: *const ::core::ffi::c_char,
        until: ::core::ffi::c_char,
        node_out: *mut *mut ecs_expr_node_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_script_new(world: *mut ecs_world_t) -> *mut ecs_script_t;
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
pub type ecs_hash_value_action_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_void) -> uint64_t>;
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
pub type ecs_xtor_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, int32_t, *const ecs_type_info_t) -> ()>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_token_t {
    pub value: *const ::core::ffi::c_char,
    pub kind: ecs_token_kind_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_tokenizer_t {
    pub count: int32_t,
    pub stack: [ecs_token_t; 32],
    pub tokens: *mut ecs_token_t,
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
pub struct ecs_script_tag_t {
    pub node: ecs_script_node_t,
    pub id: ecs_script_id_t,
    pub component_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_pair_scope_t {
    pub node: ecs_script_node_t,
    pub id: ecs_script_id_t,
    pub scope: *mut ecs_script_scope_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_include_t {
    pub node: ecs_script_node_t,
    pub filename: *const ::core::ffi::c_char,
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
pub struct ecs_script_catch_t {
    pub error: *const ::core::ffi::c_char,
    pub scope: *mut ecs_script_scope_t,
    pub eval_error: ecs_entity_t,
    pub error_symbol: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_assign_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub expr: *mut ecs_expr_node_t,
    pub eval_type: ecs_entity_t,
    pub component: ecs_entity_t,
    pub global: ecs_entity_t,
    pub offset: int32_t,
    pub sp: int32_t,
    pub parent: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_while_t {
    pub node: ecs_script_node_t,
    pub expr: *mut ecs_expr_node_t,
    pub scope: *mut ecs_script_scope_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_async_t {
    pub node: ecs_script_node_t,
    pub scope: *mut ecs_script_scope_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_await_t {
    pub node: ecs_script_node_t,
    pub expr: *mut ecs_expr_node_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_continue_t {
    pub node: ecs_script_node_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_function_node_t {
    pub node: ecs_script_node_t,
    pub return_type_node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub return_type: *const ::core::ffi::c_char,
    pub params: ecs_vec_t,
    pub body: *mut ecs_script_scope_t,
    pub return_expr: *mut ecs_expr_node_t,
    pub eval_return_type: ecs_entity_t,
    pub symbol: int32_t,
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
pub struct ecs_script_fn_param_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub type_0: *const ::core::ffi::c_char,
    pub eval_type: ecs_entity_t,
    pub sp: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_for_t {
    pub node: ecs_script_node_t,
    pub loop_vars: [*const ::core::ffi::c_char; 3],
    pub loop_var_sp: [int32_t; 3],
    pub loop_var_count: int32_t,
    pub from: *mut ecs_expr_node_t,
    pub to: *mut ecs_expr_node_t,
    pub expr: *mut ecs_expr_node_t,
    pub scope: *mut ecs_script_scope_t,
    pub for_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_expr_range_t {
    pub node: ecs_expr_node_t,
    pub from: *mut ecs_expr_node_t,
    pub to: *mut ecs_expr_node_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_if_t {
    pub node: ecs_script_node_t,
    pub if_true: *mut ecs_script_scope_t,
    pub if_false: *mut ecs_script_scope_t,
    pub expr: *mut ecs_expr_node_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_module_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub eval: ecs_entity_t,
    pub symbol: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_using_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub eval: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_with_t {
    pub node: ecs_script_node_t,
    pub expressions: *mut ecs_script_scope_t,
    pub scope: *mut ecs_script_scope_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_annot_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub expr: *const ::core::ffi::c_char,
}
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
pub const ECS_PARSER_MAX_RECURSION_DEPTH: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
unsafe extern "C" fn flecs_script_scope(
    mut parser: *mut ecs_parser_t,
    mut scope: *mut ecs_script_scope_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut current_block: u64;
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    if scope.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"scope != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            26 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !scope.is_null() {
        } else {
            __assert_fail(
                b"scope != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                26 as ::core::ffi::c_uint,
                b"const char *flecs_script_scope(ecs_parser_t *, ecs_script_scope_t *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*pos.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int == '{' as i32) {
        ecs_assert_log_(
            7 as int32_t,
            b"pos[-1] == '{'\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            27 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if *pos.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int == '{' as i32 {
        } else {
            __assert_fail(
                b"pos[-1] == '{'\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                27 as ::core::ffi::c_uint,
                b"const char *flecs_script_scope(ecs_parser_t *, ecs_script_scope_t *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*parser).scope_depth as ::core::ffi::c_int >= ECS_PARSER_MAX_RECURSION_DEPTH {
        ecs_parser_error_(
            (*parser).name,
            (*parser).code,
            flecs_parser_errpos(parser, pos),
            b"maximum scope nesting depth exceeded\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    (*parser).scope_depth += 1;
    (*scope).open = pos.offset(-(1 as ::core::ffi::c_int as isize));
    let mut prev: *mut ecs_script_scope_t = (*parser).scope;
    (*parser).scope = scope;
    let mut token_stack_count: int32_t = (*tokenizer).count;
    loop {
        (*tokenizer).count = token_stack_count;
        let mut lookahead: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut lookahead_pos: *const ::core::ffi::c_char = pos;
        let mut lookahead_count: int32_t = (*tokenizer).count;
        let mut lookahead_token: ecs_token_t = ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        };
        let mut old_lh_token_cur: *const ::core::ffi::c_char = (*parser).token_cur;
        lookahead = flecs_token(
            parser,
            pos,
            &raw mut lookahead_token,
            1 as ::core::ffi::c_int != 0,
        );
        if lookahead.is_null() {
            current_block = 14774675094780667406;
            break;
        }
        if !((*tokenizer).count < 32 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                50 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if (*tokenizer).count < 32 as int32_t {
            } else {
                __assert_fail(
                    b"tokenizer->count < (32)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    50 as ::core::ffi::c_uint,
                    b"const char *flecs_script_scope(ecs_parser_t *, ecs_script_scope_t *, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let fresh56 = (*tokenizer).count;
        (*tokenizer).count = (*tokenizer).count + 1;
        (*tokenizer).stack[fresh56 as usize] = lookahead_token;
        match lookahead_token.kind as ::core::ffi::c_uint {
            125 => {
                pos = lookahead;
                (*parser).token_keep = (*parser).token_cur;
                current_block = 15420650442532950366;
                break;
            }
            0 => {
                ecs_parser_error_(
                    (*parser).name,
                    (*parser).code,
                    flecs_parser_errpos(parser, pos.offset(-(1 as ::core::ffi::c_int as isize))),
                    b"unexpected end of script\0" as *const u8 as *const ::core::ffi::c_char,
                );
                current_block = 14774675094780667406;
                break;
            }
            _ => {
                if pos <= lookahead_pos {
                    (*tokenizer).count = lookahead_count;
                }
                flecs_token_restore(parser, old_lh_token_cur);
                pos = flecs_script_stmt_w_separator(parser, pos);
                if pos.is_null() {
                    current_block = 14774675094780667406;
                    break;
                }
            }
        }
    }
    match current_block {
        14774675094780667406 => {
            (*parser).scope = prev;
            (*parser).scope_depth -= 1;
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        _ => {
            (*parser).scope = prev;
            (*parser).scope_depth -= 1;
            if !(*pos.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                == '}' as i32)
            {
                ecs_assert_log_(
                    7 as int32_t,
                    b"pos[-1] == '}'\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    62 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_2: {
                if *pos.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                    == '}' as i32
                {
                } else {
                    __assert_fail(
                        b"pos[-1] == '}'\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        62 as ::core::ffi::c_uint,
                        b"const char *flecs_script_scope(ecs_parser_t *, ecs_script_scope_t *, const char *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            (*scope).node.end = pos;
            return pos;
        }
    };
}
unsafe extern "C" fn flecs_script_entity_scope(
    mut parser: *mut ecs_parser_t,
    mut entity: *mut ecs_script_entity_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    if entity.is_null() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return flecs_script_scope(parser, (*entity).scope, pos);
}
unsafe extern "C" fn flecs_script_entity_template(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut scope: *mut ecs_script_scope_t = (*parser).scope;
    let mut parent: *mut ecs_script_scope_t = (*scope).parent;
    let mut entity: *mut ecs_script_entity_t = ::core::ptr::null_mut::<ecs_script_entity_t>();
    if !parent.is_null() {
        let mut stmts: *mut *mut ecs_script_node_t =
            ecs_vec_first(&raw mut (*parent).stmts) as *mut *mut ecs_script_node_t;
        let mut i: int32_t = ecs_vec_count(&raw mut (*parent).stmts);
        loop {
            let fresh90 = i;
            i = i - 1;
            if !(fresh90 != 0) {
                break;
            }
            if !((**stmts.offset(i as isize)).kind as ::core::ffi::c_uint
                == EcsAstEntity as ::core::ffi::c_int as ::core::ffi::c_uint
                && (*(*stmts.offset(i as isize) as *mut ecs_script_entity_t)).scope == scope)
            {
                continue;
            }
            entity = *stmts.offset(i as isize) as *mut ecs_script_entity_t;
            break;
        }
    }
    if entity.is_null() {
        ecs_parser_error_(
            (*parser).name,
            (*parser).code,
            flecs_parser_errpos(parser, pos.offset(-(1 as ::core::ffi::c_int as isize))),
            b"template without a name must be declared in an entity scope\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (*entity).name.is_null() || !(*entity).name_expr.is_null() {
        ecs_parser_error_(
            (*parser).name,
            (*parser).code,
            flecs_parser_errpos(parser, pos.offset(-(1 as ::core::ffi::c_int as isize))),
            b"template without a name must be declared in the scope of an entity with a static name\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    if (*entity).base_count > 1 as int32_t {
        ecs_parser_error_(
            (*parser).name,
            (*parser).code,
            flecs_parser_errpos(parser, pos.offset(-(1 as ::core::ffi::c_int as isize))),
            b"multiple template bases are not supported\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    (*parser).scope = parent;
    let mut template: *mut ecs_script_template_node_t =
        flecs_script_insert_template(parser, (*entity).name);
    (*parser).scope = scope;
    if (*entity).base_count != 0 {
        let mut base: *mut ecs_script_tag_t = *(ecs_vec_first(&raw mut (*scope).stmts)
            as *mut *mut ecs_script_tag_t)
            .offset(0 as ::core::ffi::c_int as isize);
        (*template).base = (*base).id.second;
    }
    return flecs_script_scope(parser, (*template).scope, pos);
}
unsafe extern "C" fn flecs_script_base_list(
    mut parser: *mut ecs_parser_t,
    mut entity: *mut ecs_script_entity_t,
    mut base: *const ::core::ffi::c_char,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut current_block: u64;
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    let mut prev: *mut ecs_script_scope_t = (*parser).scope;
    (*parser).scope = (*entity).scope;
    flecs_script_insert_pair_tag(
        parser,
        b"IsA\0" as *const u8 as *const ::core::ffi::c_char,
        base,
    );
    (*entity).base_count += 1;
    let mut token_stack_count: int32_t = (*tokenizer).count;
    loop {
        (*tokenizer).count = token_stack_count;
        let mut lookahead: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut lookahead_pos: *const ::core::ffi::c_char = pos;
        let mut lookahead_count: int32_t = (*tokenizer).count;
        let mut lookahead_token: ecs_token_t = ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        };
        let mut old_lh_token_cur: *const ::core::ffi::c_char = (*parser).token_cur;
        lookahead = flecs_token(
            parser,
            pos,
            &raw mut lookahead_token,
            1 as ::core::ffi::c_int != 0,
        );
        if lookahead.is_null() {
            current_block = 3674100449958314521;
            break;
        }
        if !((*tokenizer).count < 32 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                168 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*tokenizer).count < 32 as int32_t {
            } else {
                __assert_fail(
                    b"tokenizer->count < (32)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    168 as ::core::ffi::c_uint,
                    b"const char *flecs_script_base_list(ecs_parser_t *, ecs_script_entity_t *, const char *, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let fresh57 = (*tokenizer).count;
        (*tokenizer).count = (*tokenizer).count + 1;
        (*tokenizer).stack[fresh57 as usize] = lookahead_token;
        match lookahead_token.kind as ::core::ffi::c_uint {
            44 => {
                pos = lookahead;
                (*parser).token_keep = (*parser).token_cur;
                pos = flecs_parser_skip_newlines(parser, pos);
                let mut lookahead_0: *const ::core::ffi::c_char =
                    ::core::ptr::null::<::core::ffi::c_char>();
                let mut lookahead_pos_0: *const ::core::ffi::c_char = pos;
                let mut lookahead_count_0: int32_t = (*tokenizer).count;
                let mut lookahead_token_0: ecs_token_t = ecs_token_t {
                    value: ::core::ptr::null::<::core::ffi::c_char>(),
                    kind: EcsTokEnd,
                };
                let mut old_lh_token_cur_0: *const ::core::ffi::c_char = (*parser).token_cur;
                lookahead_0 = flecs_token(
                    parser,
                    pos,
                    &raw mut lookahead_token_0,
                    1 as ::core::ffi::c_int != 0,
                );
                if lookahead_0.is_null() {
                    current_block = 3674100449958314521;
                    break;
                }
                if !((*tokenizer).count < 32 as int32_t) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        167 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_0: {
                    if (*tokenizer).count < 32 as int32_t {
                    } else {
                        __assert_fail(
                            b"tokenizer->count < (32)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            167 as ::core::ffi::c_uint,
                            b"const char *flecs_script_base_list(ecs_parser_t *, ecs_script_entity_t *, const char *, const char *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let fresh58 = (*tokenizer).count;
                (*tokenizer).count = (*tokenizer).count + 1;
                (*tokenizer).stack[fresh58 as usize] = lookahead_token_0;
                match lookahead_token_0.kind as ::core::ffi::c_uint {
                    140 => {
                        pos = lookahead_0;
                        (*parser).token_keep = (*parser).token_cur;
                        flecs_script_insert_pair_tag(
                            parser,
                            b"IsA\0" as *const u8 as *const ::core::ffi::c_char,
                            (*(*tokenizer).tokens.offset(1 as ::core::ffi::c_int as isize)).value,
                        );
                        (*entity).base_count += 1;
                        continue;
                    }
                    _ => {
                        if pos <= lookahead_pos_0 {
                            (*tokenizer).count = lookahead_count_0;
                        }
                        flecs_token_restore(parser, old_lh_token_cur_0);
                    }
                }
            }
            _ => {}
        }
        if pos <= lookahead_pos {
            (*tokenizer).count = lookahead_count;
        }
        flecs_token_restore(parser, old_lh_token_cur);
        current_block = 3934796541983872331;
        break;
    }
    match current_block {
        3674100449958314521 => {
            (*parser).scope = prev;
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        _ => {
            (*parser).scope = prev;
            return pos;
        }
    };
}
unsafe extern "C" fn flecs_script_pair(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
    mut first: *mut *const ::core::ffi::c_char,
    mut second: *mut *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    if !((*tokenizer).count < 32 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            202 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*tokenizer).count < 32 as int32_t {
        } else {
            __assert_fail(
                b"tokenizer->count < (32)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                202 as ::core::ffi::c_uint,
                b"const char *flecs_script_pair(ecs_parser_t *, const char *, const char **, const char **)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let fresh59 = (*tokenizer).count;
    (*tokenizer).count = (*tokenizer).count + 1;
    let mut t: *mut ecs_token_t = (&raw mut (*tokenizer).stack as *mut ecs_token_t)
        .offset(fresh59 as isize) as *mut ecs_token_t;
    pos = flecs_token(parser, pos, t, false_0 != 0);
    if !pos.is_null() {
        match (*t).kind as ::core::ffi::c_uint {
            140 | 141 => {
                *first = (*(*tokenizer).tokens.offset(0 as ::core::ffi::c_int as isize)).value;
                if !((*tokenizer).count < 32 as int32_t) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        201 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_0: {
                    if (*tokenizer).count < 32 as int32_t {
                    } else {
                        __assert_fail(
                            b"tokenizer->count < (32)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            201 as ::core::ffi::c_uint,
                            b"const char *flecs_script_pair(ecs_parser_t *, const char *, const char **, const char **)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let fresh60 = (*tokenizer).count;
                (*tokenizer).count = (*tokenizer).count + 1;
                let mut t_0: *mut ecs_token_t = (&raw mut (*tokenizer).stack as *mut ecs_token_t)
                    .offset(fresh60 as isize)
                    as *mut ecs_token_t;
                pos = flecs_token(parser, pos, t_0, 0 as ::core::ffi::c_int != 0);
                if !pos.is_null() {
                    match (*t_0).kind as ::core::ffi::c_uint {
                        44 => {
                            if !((*tokenizer).count < 32 as int32_t) {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    200 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label_1: {
                                if (*tokenizer).count < 32 as int32_t {
                                } else {
                                    __assert_fail(
                                        b"tokenizer->count < (32)\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        200 as ::core::ffi::c_uint,
                                        b"const char *flecs_script_pair(ecs_parser_t *, const char *, const char **, const char **)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            let fresh61 = (*tokenizer).count;
                            (*tokenizer).count = (*tokenizer).count + 1;
                            let mut t_1: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                                as *mut ecs_token_t)
                                .offset(fresh61 as isize)
                                as *mut ecs_token_t;
                            pos = flecs_token(parser, pos, t_1, 0 as ::core::ffi::c_int != 0);
                            if !pos.is_null() {
                                match (*t_1).kind as ::core::ffi::c_uint {
                                    140 | 141 => {
                                        *second = (*(*tokenizer)
                                            .tokens
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .value;
                                        if !((*tokenizer).count < 32 as int32_t) {
                                            ecs_assert_log_(
                                                7 as int32_t,
                                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                199 as int32_t,
                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                            );
                                            ecs_os_api.abort_.expect("non-null function pointer")();
                                        }
                                        '_c2rust_label_2: {
                                            if (*tokenizer).count < 32 as int32_t {
                                            } else {
                                                __assert_fail(
                                                    b"tokenizer->count < (32)\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    199 as ::core::ffi::c_uint,
                                                    b"const char *flecs_script_pair(ecs_parser_t *, const char *, const char **, const char **)\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                );
                                            }
                                        };
                                        let fresh62 = (*tokenizer).count;
                                        (*tokenizer).count = (*tokenizer).count + 1;
                                        let mut t_2: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                                            as *mut ecs_token_t)
                                            .offset(fresh62 as isize)
                                            as *mut ecs_token_t;
                                        pos = flecs_token(
                                            parser,
                                            pos,
                                            t_2,
                                            0 as ::core::ffi::c_int != 0,
                                        );
                                        if !pos.is_null() {
                                            match (*t_2).kind as ::core::ffi::c_uint {
                                                41 => return pos,
                                                _ => {
                                                    if !(*t_2).value.is_null() {
                                                        ecs_parser_error_(
                                                            (*parser).name,
                                                            (*parser).code,
                                                            flecs_parser_errpos(
                                                                parser,
                                                                pos.offset(
                                                                    -(1 as ::core::ffi::c_int
                                                                        as isize),
                                                                ),
                                                            ),
                                                            b"unexpected %s'%s'\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            flecs_token_kind_str((*t_2).kind),
                                                            (*t_2).value,
                                                        );
                                                    } else {
                                                        ecs_parser_error_(
                                                            (*parser).name,
                                                            (*parser).code,
                                                            flecs_parser_errpos(
                                                                parser,
                                                                pos.offset(
                                                                    -(1 as ::core::ffi::c_int
                                                                        as isize),
                                                                ),
                                                            ),
                                                            b"unexpected %s\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            flecs_token_kind_str((*t_2).kind),
                                                        );
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    _ => {
                                        if !(*t_1).value.is_null() {
                                            ecs_parser_error_(
                                                (*parser).name,
                                                (*parser).code,
                                                flecs_parser_errpos(
                                                    parser,
                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                ),
                                                b"unexpected %s'%s'\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                flecs_token_kind_str((*t_1).kind),
                                                (*t_1).value,
                                            );
                                        } else {
                                            ecs_parser_error_(
                                                (*parser).name,
                                                (*parser).code,
                                                flecs_parser_errpos(
                                                    parser,
                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                ),
                                                b"unexpected %s\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                flecs_token_kind_str((*t_1).kind),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            if !(*t_0).value.is_null() {
                                ecs_parser_error_(
                                    (*parser).name,
                                    (*parser).code,
                                    flecs_parser_errpos(
                                        parser,
                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                    ),
                                    b"unexpected %s'%s'\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    flecs_token_kind_str((*t_0).kind),
                                    (*t_0).value,
                                );
                            } else {
                                ecs_parser_error_(
                                    (*parser).name,
                                    (*parser).code,
                                    flecs_parser_errpos(
                                        parser,
                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                    ),
                                    b"unexpected %s\0" as *const u8 as *const ::core::ffi::c_char,
                                    flecs_token_kind_str((*t_0).kind),
                                );
                            }
                        }
                    }
                }
            }
            _ => {
                if !(*t).value.is_null() {
                    ecs_parser_error_(
                        (*parser).name,
                        (*parser).code,
                        flecs_parser_errpos(
                            parser,
                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                        ),
                        b"unexpected %s'%s'\0" as *const u8 as *const ::core::ffi::c_char,
                        flecs_token_kind_str((*t).kind),
                        (*t).value,
                    );
                } else {
                    ecs_parser_error_(
                        (*parser).name,
                        (*parser).code,
                        flecs_parser_errpos(
                            parser,
                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                        ),
                        b"unexpected %s\0" as *const u8 as *const ::core::ffi::c_char,
                        flecs_token_kind_str((*t).kind),
                    );
                }
            }
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_script_with_expr(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut tag: *mut ecs_script_tag_t = ::core::ptr::null_mut::<ecs_script_tag_t>();
    let mut current_block: u64;
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    let mut first: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut second: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if !((*tokenizer).count < 32 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            232 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*tokenizer).count < 32 as int32_t {
        } else {
            __assert_fail(
                b"tokenizer->count < (32)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                232 as ::core::ffi::c_uint,
                b"const char *flecs_script_with_expr(ecs_parser_t *, const char *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let fresh92 = (*tokenizer).count;
    (*tokenizer).count = (*tokenizer).count + 1;
    let mut t: *mut ecs_token_t = (&raw mut (*tokenizer).stack as *mut ecs_token_t)
        .offset(fresh92 as isize) as *mut ecs_token_t;
    pos = flecs_token(parser, pos, t, false_0 != 0);
    if !pos.is_null() {
        match (*t).kind as ::core::ffi::c_uint {
            140 => {
                first = (*(*tokenizer).tokens.offset(0 as ::core::ffi::c_int as isize)).value;
                current_block = 6057473163062296781;
            }
            40 => {
                pos = flecs_script_pair(parser, pos, &raw mut first, &raw mut second);
                if pos.is_null() {
                    current_block = 9628820577390583856;
                } else {
                    current_block = 6057473163062296781;
                }
            }
            _ => {
                if !(*t).value.is_null() {
                    ecs_parser_error_(
                        (*parser).name,
                        (*parser).code,
                        flecs_parser_errpos(
                            parser,
                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                        ),
                        b"unexpected %s'%s'\0" as *const u8 as *const ::core::ffi::c_char,
                        flecs_token_kind_str((*t).kind),
                        (*t).value,
                    );
                } else {
                    ecs_parser_error_(
                        (*parser).name,
                        (*parser).code,
                        flecs_parser_errpos(
                            parser,
                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                        ),
                        b"unexpected %s\0" as *const u8 as *const ::core::ffi::c_char,
                        flecs_token_kind_str((*t).kind),
                    );
                }
                current_block = 9628820577390583856;
            }
        }
        match current_block {
            9628820577390583856 => {}
            _ => {
                let mut lookahead: *const ::core::ffi::c_char =
                    ::core::ptr::null::<::core::ffi::c_char>();
                let mut lookahead_pos: *const ::core::ffi::c_char = pos;
                let mut lookahead_count: int32_t = (*tokenizer).count;
                let mut lookahead_token: ecs_token_t = ecs_token_t {
                    value: ::core::ptr::null::<::core::ffi::c_char>(),
                    kind: EcsTokEnd,
                };
                let mut old_lh_token_cur: *const ::core::ffi::c_char = (*parser).token_cur;
                lookahead = flecs_token(parser, pos, &raw mut lookahead_token, true_0 != 0);
                if !lookahead.is_null() {
                    if !((*tokenizer).count < 32 as int32_t) {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            249 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_0: {
                        if (*tokenizer).count < 32 as int32_t {
                        } else {
                            __assert_fail(
                                b"tokenizer->count < (32)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                249 as ::core::ffi::c_uint,
                                b"const char *flecs_script_with_expr(ecs_parser_t *, const char *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let fresh93 = (*tokenizer).count;
                    (*tokenizer).count = (*tokenizer).count + 1;
                    (*tokenizer).stack[fresh93 as usize] = lookahead_token;
                    match lookahead_token.kind as ::core::ffi::c_uint {
                        40 => {
                            pos = lookahead;
                            (*parser).token_keep = (*parser).token_cur;
                            let mut INITIALIZER: *mut ecs_expr_node_t =
                                ::core::ptr::null_mut::<ecs_expr_node_t>();
                            let mut init_significant_newline: bool = (*parser).significant_newline;
                            if ')' as i32 != '\n' as i32 {
                                (*parser).significant_newline = 0 as ::core::ffi::c_int != 0;
                            }
                            (*parser).expr_pos = if ')' as i32 == '\n' as i32 {
                                pos
                            } else {
                                pos.offset(-(1 as ::core::ffi::c_int as isize))
                            };
                            pos = flecs_script_parse_initializer(
                                parser,
                                pos,
                                ')' as i32 as ::core::ffi::c_char,
                                &raw mut INITIALIZER,
                            );
                            if !pos.is_null() {
                                (*parser).significant_newline = init_significant_newline;
                                (*parser).expr_end = if ')' as i32 == '\n' as i32 {
                                    flecs_parser_stmt_end(parser, pos)
                                } else {
                                    pos
                                };
                                if !INITIALIZER.is_null() && (*INITIALIZER).end.is_null() {
                                    (*INITIALIZER).end = (*parser).expr_end;
                                }
                                let mut component: *mut ecs_script_component_t =
                                    flecs_script_insert_pair_component(parser, first, second);
                                (*component).node.kind = EcsAstWithComponent;
                                (*component).expr = INITIALIZER;
                                return pos;
                            }
                        }
                        _ => {
                            if pos <= lookahead_pos {
                                (*tokenizer).count = lookahead_count;
                            }
                            flecs_token_restore(parser, old_lh_token_cur);
                            tag = flecs_script_insert_pair_tag(parser, first, second);
                            (*tag).node.kind = EcsAstWithTag;
                            return pos;
                        }
                    }
                }
            }
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_script_with(
    mut parser: *mut ecs_parser_t,
    mut with: *mut ecs_script_with_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    let mut token_stack_count: int32_t = (*tokenizer).count;
    loop {
        (*tokenizer).count = token_stack_count;
        let mut old_scope: *mut ecs_script_scope_t = (*parser).scope;
        (*parser).scope = (*with).expressions;
        pos = flecs_script_with_expr(parser, pos);
        (*parser).scope = old_scope;
        if pos.is_null() {
            break;
        }
        pos = flecs_parser_skip_newlines(parser, pos);
        if !((*tokenizer).count < 32 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                285 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*tokenizer).count < 32 as int32_t {
            } else {
                __assert_fail(
                    b"tokenizer->count < (32)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    285 as ::core::ffi::c_uint,
                    b"const char *flecs_script_with(ecs_parser_t *, ecs_script_with_t *, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let fresh91 = (*tokenizer).count;
        (*tokenizer).count = (*tokenizer).count + 1;
        let mut t: *mut ecs_token_t = (&raw mut (*tokenizer).stack as *mut ecs_token_t)
            .offset(fresh91 as isize) as *mut ecs_token_t;
        pos = flecs_token(parser, pos, t, 0 as ::core::ffi::c_int != 0);
        if pos.is_null() {
            break;
        }
        match (*t).kind as ::core::ffi::c_uint {
            44 => {
                pos = flecs_parser_skip_newlines(parser, pos);
            }
            123 => return flecs_script_scope(parser, (*with).scope, pos),
            _ => {
                if !(*t).value.is_null() {
                    ecs_parser_error_(
                        (*parser).name,
                        (*parser).code,
                        flecs_parser_errpos(
                            parser,
                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                        ),
                        b"unexpected %s'%s'\0" as *const u8 as *const ::core::ffi::c_char,
                        flecs_token_kind_str((*t).kind),
                        (*t).value,
                    );
                    break;
                } else {
                    ecs_parser_error_(
                        (*parser).name,
                        (*parser).code,
                        flecs_parser_errpos(
                            parser,
                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                        ),
                        b"unexpected %s\0" as *const u8 as *const ::core::ffi::c_char,
                        flecs_token_kind_str((*t).kind),
                    );
                    break;
                }
            }
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_script_paren_expr(
    mut parser: *mut ecs_parser_t,
    mut kind: *const ::core::ffi::c_char,
    mut entity: *mut ecs_script_entity_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    let mut INITIALIZER: *mut ecs_expr_node_t = ::core::ptr::null_mut::<ecs_expr_node_t>();
    let mut init_significant_newline: bool = (*parser).significant_newline;
    if ')' as i32 != '\n' as i32 {
        (*parser).significant_newline = false_0 != 0;
    }
    (*parser).expr_pos = if ')' as i32 == '\n' as i32 {
        pos
    } else {
        pos.offset(-(1 as ::core::ffi::c_int as isize))
    };
    pos = flecs_script_parse_initializer(
        parser,
        pos,
        ')' as i32 as ::core::ffi::c_char,
        &raw mut INITIALIZER,
    );
    if !pos.is_null() {
        (*parser).significant_newline = init_significant_newline;
        (*parser).expr_end = if ')' as i32 == '\n' as i32 {
            flecs_parser_stmt_end(parser, pos)
        } else {
            pos
        };
        if !INITIALIZER.is_null() && (*INITIALIZER).end.is_null() {
            (*INITIALIZER).end = (*parser).expr_end;
        }
        (*entity).kind_w_expr = 1 as ::core::ffi::c_int != 0;
        let mut old_scope: *mut ecs_script_scope_t = (*parser).scope;
        (*parser).scope = (*entity).scope;
        let mut component: *mut ecs_script_component_t =
            flecs_script_insert_component(parser, kind);
        (*component).expr = INITIALIZER;
        (*parser).scope = old_scope;
        let mut stmt_end: *const ::core::ffi::c_char = pos;
        pos = flecs_parser_skip_newlines(parser, pos);
        let mut lookahead: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut lookahead_pos: *const ::core::ffi::c_char = pos;
        let mut lookahead_count: int32_t = (*tokenizer).count;
        let mut lookahead_token: ecs_token_t = ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        };
        let mut old_lh_token_cur: *const ::core::ffi::c_char = (*parser).token_cur;
        lookahead = flecs_token(
            parser,
            pos,
            &raw mut lookahead_token,
            1 as ::core::ffi::c_int != 0,
        );
        if !lookahead.is_null() {
            if !((*tokenizer).count < 32 as int32_t) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    314 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if (*tokenizer).count < 32 as int32_t {
                } else {
                    __assert_fail(
                        b"tokenizer->count < (32)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        314 as ::core::ffi::c_uint,
                        b"const char *flecs_script_paren_expr(ecs_parser_t *, const char *, ecs_script_entity_t *, const char *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let fresh55 = (*tokenizer).count;
            (*tokenizer).count = (*tokenizer).count + 1;
            (*tokenizer).stack[fresh55 as usize] = lookahead_token;
            match lookahead_token.kind as ::core::ffi::c_uint {
                123 => {
                    pos = lookahead;
                    (*parser).token_keep = (*parser).token_cur;
                    return flecs_script_entity_scope(parser, entity, pos);
                }
                _ => {}
            }
            if pos <= lookahead_pos {
                (*tokenizer).count = lookahead_count;
            }
            flecs_token_restore(parser, old_lh_token_cur);
            pos = stmt_end;
            return pos;
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_script_if_stmt(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    let mut EXPR: *mut ecs_expr_node_t = ::core::ptr::null_mut::<ecs_expr_node_t>();
    let mut expr_significant_newline: bool = (*parser).significant_newline;
    (*parser).significant_newline = false_0 != 0;
    (*parser).expr_pos = pos;
    pos = flecs_script_parse_expr(parser, pos, EcsTokEnd, &raw mut EXPR);
    if !pos.is_null() {
        (*parser).significant_newline = expr_significant_newline;
        (*parser).expr_end = pos;
        pos = flecs_parser_skip_newlines(parser, pos);
        if !((*tokenizer).count < 32 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                372 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*tokenizer).count < 32 as int32_t {
            } else {
                __assert_fail(
                    b"tokenizer->count < (32)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    372 as ::core::ffi::c_uint,
                    b"const char *flecs_script_if_stmt(ecs_parser_t *, const char *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        let fresh87 = (*tokenizer).count;
        (*tokenizer).count = (*tokenizer).count + 1;
        let mut t: *mut ecs_token_t = (&raw mut (*tokenizer).stack as *mut ecs_token_t)
            .offset(fresh87 as isize) as *mut ecs_token_t;
        pos = flecs_token(parser, pos, t, 0 as ::core::ffi::c_int != 0);
        if !pos.is_null() {
            match (*t).kind as ::core::ffi::c_uint {
                123 => {
                    let mut stmt: *mut ecs_script_if_t = flecs_script_insert_if(parser);
                    (*stmt).expr = EXPR;
                    pos = flecs_script_scope(parser, (*stmt).if_true, pos);
                    if !pos.is_null() {
                        let mut stmt_end: *const ::core::ffi::c_char = pos;
                        pos = flecs_parser_skip_newlines(parser, pos);
                        let mut lookahead: *const ::core::ffi::c_char =
                            ::core::ptr::null::<::core::ffi::c_char>();
                        let mut lookahead_pos: *const ::core::ffi::c_char = pos;
                        let mut lookahead_count: int32_t = (*tokenizer).count;
                        let mut lookahead_token: ecs_token_t = ecs_token_t {
                            value: ::core::ptr::null::<::core::ffi::c_char>(),
                            kind: EcsTokEnd,
                        };
                        let mut old_lh_token_cur: *const ::core::ffi::c_char = (*parser).token_cur;
                        lookahead = flecs_token(
                            parser,
                            pos,
                            &raw mut lookahead_token,
                            1 as ::core::ffi::c_int != 0,
                        );
                        if !lookahead.is_null() {
                            if !((*tokenizer).count < 32 as int32_t) {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    369 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label_0: {
                                if (*tokenizer).count < 32 as int32_t {
                                } else {
                                    __assert_fail(
                                        b"tokenizer->count < (32)\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        369 as ::core::ffi::c_uint,
                                        b"const char *flecs_script_if_stmt(ecs_parser_t *, const char *)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            let fresh88 = (*tokenizer).count;
                            (*tokenizer).count = (*tokenizer).count + 1;
                            (*tokenizer).stack[fresh88 as usize] = lookahead_token;
                            match lookahead_token.kind as ::core::ffi::c_uint {
                                152 => {
                                    pos = lookahead;
                                    (*parser).token_keep = (*parser).token_cur;
                                    pos = flecs_parser_skip_newlines(parser, pos);
                                    if !((*tokenizer).count < 32 as int32_t) {
                                        ecs_assert_log_(
                                            7 as int32_t,
                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            368 as int32_t,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        );
                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                    }
                                    '_c2rust_label_1: {
                                        if (*tokenizer).count < 32 as int32_t {
                                        } else {
                                            __assert_fail(
                                                b"tokenizer->count < (32)\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                368 as ::core::ffi::c_uint,
                                                b"const char *flecs_script_if_stmt(ecs_parser_t *, const char *)\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    };
                                    let fresh89 = (*tokenizer).count;
                                    (*tokenizer).count = (*tokenizer).count + 1;
                                    let mut t_0: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                                        as *mut ecs_token_t)
                                        .offset(fresh89 as isize)
                                        as *mut ecs_token_t;
                                    pos =
                                        flecs_token(parser, pos, t_0, 0 as ::core::ffi::c_int != 0);
                                    if !pos.is_null() {
                                        match (*t_0).kind as ::core::ffi::c_uint {
                                            151 => {
                                                (*parser).scope_depth += 1;
                                                let mut old_scope: *mut ecs_script_scope_t =
                                                    (*parser).scope;
                                                (*parser).scope = (*stmt).if_false;
                                                pos = flecs_script_if_stmt(parser, pos);
                                                (*parser).scope = old_scope;
                                                (*parser).scope_depth -= 1;
                                                if !pos.is_null() {
                                                    return pos;
                                                }
                                            }
                                            123 => {
                                                return flecs_script_scope(
                                                    parser,
                                                    (*stmt).if_false,
                                                    pos,
                                                );
                                            }
                                            _ => {
                                                if !(*t_0).value.is_null() {
                                                    ecs_parser_error_(
                                                        (*parser).name,
                                                        (*parser).code,
                                                        flecs_parser_errpos(
                                                            parser,
                                                            pos.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            ),
                                                        ),
                                                        b"unexpected %s'%s'\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        flecs_token_kind_str((*t_0).kind),
                                                        (*t_0).value,
                                                    );
                                                } else {
                                                    ecs_parser_error_(
                                                        (*parser).name,
                                                        (*parser).code,
                                                        flecs_parser_errpos(
                                                            parser,
                                                            pos.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            ),
                                                        ),
                                                        b"unexpected %s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        flecs_token_kind_str((*t_0).kind),
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                                _ => {
                                    if pos <= lookahead_pos {
                                        (*tokenizer).count = lookahead_count;
                                    }
                                    flecs_token_restore(parser, old_lh_token_cur);
                                    pos = stmt_end;
                                    return pos;
                                }
                            }
                        }
                    }
                }
                _ => {
                    if !(*t).value.is_null() {
                        ecs_parser_error_(
                            (*parser).name,
                            (*parser).code,
                            flecs_parser_errpos(
                                parser,
                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                            ),
                            b"unexpected %s'%s'\0" as *const u8 as *const ::core::ffi::c_char,
                            flecs_token_kind_str((*t).kind),
                            (*t).value,
                        );
                    } else {
                        ecs_parser_error_(
                            (*parser).name,
                            (*parser).code,
                            flecs_parser_errpos(
                                parser,
                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                            ),
                            b"unexpected %s\0" as *const u8 as *const ::core::ffi::c_char,
                            flecs_token_kind_str((*t).kind),
                        );
                    }
                }
            }
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_script_for_in(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
    mut stmt: *mut ecs_script_for_t,
) -> *const ::core::ffi::c_char {
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    let mut EXPR: *mut ecs_expr_node_t = ::core::ptr::null_mut::<ecs_expr_node_t>();
    let mut expr_significant_newline: bool = (*parser).significant_newline;
    (*parser).significant_newline = false_0 != 0;
    (*parser).expr_pos = pos;
    pos = flecs_script_parse_expr(parser, pos, EcsTokEnd, &raw mut EXPR);
    if !pos.is_null() {
        (*parser).significant_newline = expr_significant_newline;
        (*parser).expr_end = pos;
        (*stmt).expr = EXPR;
        pos = flecs_parser_skip_newlines(parser, pos);
        if !((*tokenizer).count < 32 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                419 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*tokenizer).count < 32 as int32_t {
            } else {
                __assert_fail(
                    b"tokenizer->count < (32)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    419 as ::core::ffi::c_uint,
                    b"const char *flecs_script_for_in(ecs_parser_t *, const char *, ecs_script_for_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let fresh85 = (*tokenizer).count;
        (*tokenizer).count = (*tokenizer).count + 1;
        let mut t: *mut ecs_token_t = (&raw mut (*tokenizer).stack as *mut ecs_token_t)
            .offset(fresh85 as isize) as *mut ecs_token_t;
        pos = flecs_token(parser, pos, t, 0 as ::core::ffi::c_int != 0);
        if !pos.is_null() {
            match (*t).kind as ::core::ffi::c_uint {
                135 => {
                    (*stmt).from = EXPR;
                    (*stmt).expr = ::core::ptr::null_mut::<ecs_expr_node_t>();
                    let mut EXPR_0: *mut ecs_expr_node_t =
                        ::core::ptr::null_mut::<ecs_expr_node_t>();
                    let mut expr_significant_newline_0: bool = (*parser).significant_newline;
                    (*parser).significant_newline = 0 as ::core::ffi::c_int != 0;
                    (*parser).expr_pos = pos;
                    pos = flecs_script_parse_expr(parser, pos, EcsTokEnd, &raw mut EXPR_0);
                    if !pos.is_null() {
                        (*parser).significant_newline = expr_significant_newline_0;
                        (*parser).expr_end = pos;
                        (*stmt).to = EXPR_0;
                        pos = flecs_parser_skip_newlines(parser, pos);
                        if !((*tokenizer).count < 32 as int32_t) {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                402 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_0: {
                            if (*tokenizer).count < 32 as int32_t {
                            } else {
                                __assert_fail(
                                    b"tokenizer->count < (32)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    402 as ::core::ffi::c_uint,
                                    b"const char *flecs_script_for_in(ecs_parser_t *, const char *, ecs_script_for_t *)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        let fresh86 = (*tokenizer).count;
                        (*tokenizer).count = (*tokenizer).count + 1;
                        let mut t_0: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                            as *mut ecs_token_t)
                            .offset(fresh86 as isize)
                            as *mut ecs_token_t;
                        pos = flecs_token(parser, pos, t_0, 0 as ::core::ffi::c_int != 0);
                        if !pos.is_null() {
                            match (*t_0).kind as ::core::ffi::c_uint {
                                123 => return flecs_script_scope(parser, (*stmt).scope, pos),
                                _ => {
                                    if !(*t_0).value.is_null() {
                                        ecs_parser_error_(
                                            (*parser).name,
                                            (*parser).code,
                                            flecs_parser_errpos(
                                                parser,
                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                            ),
                                            b"unexpected %s'%s'\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            flecs_token_kind_str((*t_0).kind),
                                            (*t_0).value,
                                        );
                                    } else {
                                        ecs_parser_error_(
                                            (*parser).name,
                                            (*parser).code,
                                            flecs_parser_errpos(
                                                parser,
                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                            ),
                                            b"unexpected %s\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            flecs_token_kind_str((*t_0).kind),
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
                123 => {
                    if (*EXPR).kind as ::core::ffi::c_uint
                        == EcsExprRange as ::core::ffi::c_int as ::core::ffi::c_uint
                    {
                        let mut range: *mut ecs_expr_range_t = EXPR as *mut ecs_expr_range_t;
                        (*stmt).from = (*range).from;
                        (*stmt).to = (*range).to;
                        (*range).from = ::core::ptr::null_mut::<ecs_expr_node_t>();
                        (*range).to = ::core::ptr::null_mut::<ecs_expr_node_t>();
                        (*stmt).expr = ::core::ptr::null_mut::<ecs_expr_node_t>();
                        flecs_expr_visit_free(&raw mut (*(*parser).script).pub_0, EXPR);
                    }
                    return flecs_script_scope(parser, (*stmt).scope, pos);
                }
                _ => {
                    if !(*t).value.is_null() {
                        ecs_parser_error_(
                            (*parser).name,
                            (*parser).code,
                            flecs_parser_errpos(
                                parser,
                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                            ),
                            b"unexpected %s'%s'\0" as *const u8 as *const ::core::ffi::c_char,
                            flecs_token_kind_str((*t).kind),
                            (*t).value,
                        );
                    } else {
                        ecs_parser_error_(
                            (*parser).name,
                            (*parser).code,
                            flecs_parser_errpos(
                                parser,
                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                            ),
                            b"unexpected %s\0" as *const u8 as *const ::core::ffi::c_char,
                            flecs_token_kind_str((*t).kind),
                        );
                    }
                }
            }
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_script_parse_var(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
    mut kind: ecs_script_node_kind_t,
) -> *const ::core::ffi::c_char {
    let mut current_block: u64;
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    if !((*tokenizer).count < 32 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                as *const ::core::ffi::c_char,
            557 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*tokenizer).count < 32 as int32_t {
        } else {
            __assert_fail(
                b"tokenizer->count < (32)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                557 as ::core::ffi::c_uint,
                b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let fresh65 = (*tokenizer).count;
    (*tokenizer).count = (*tokenizer).count + 1;
    let mut t: *mut ecs_token_t = (&raw mut (*tokenizer).stack as *mut ecs_token_t)
        .offset(fresh65 as isize) as *mut ecs_token_t;
    pos = flecs_token(parser, pos, t, false_0 != 0);
    if !pos.is_null() {
        match (*t).kind as ::core::ffi::c_uint {
            140 => {
                let mut var: *mut ecs_script_var_node_t = flecs_script_insert_var(
                    parser,
                    (*(*tokenizer).tokens.offset(0 as ::core::ffi::c_int as isize)).value,
                );
                (*var).node.kind = kind;
                let mut is_prop: bool = kind as ::core::ffi::c_uint
                    == EcsAstProp as ::core::ffi::c_int as ::core::ffi::c_uint;
                let mut is_mut: bool = kind as ::core::ffi::c_uint
                    == EcsAstMut as ::core::ffi::c_int as ::core::ffi::c_uint
                    || kind as ::core::ffi::c_uint
                        == EcsAstExportMut as ::core::ffi::c_int as ::core::ffi::c_uint;
                let mut kind_str: *const ::core::ffi::c_char = if is_prop as ::core::ffi::c_int != 0
                {
                    b"prop\0" as *const u8 as *const ::core::ffi::c_char
                } else if is_mut as ::core::ffi::c_int != 0 {
                    b"mut\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"const\0" as *const u8 as *const ::core::ffi::c_char
                };
                if !((*tokenizer).count < 32 as int32_t) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        502 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_0: {
                    if (*tokenizer).count < 32 as int32_t {
                    } else {
                        __assert_fail(
                            b"tokenizer->count < (32)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            502 as ::core::ffi::c_uint,
                            b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let fresh66 = (*tokenizer).count;
                (*tokenizer).count = (*tokenizer).count + 1;
                let mut t_0: *mut ecs_token_t = (&raw mut (*tokenizer).stack as *mut ecs_token_t)
                    .offset(fresh66 as isize)
                    as *mut ecs_token_t;
                pos = flecs_token(parser, pos, t_0, 0 as ::core::ffi::c_int != 0);
                if !pos.is_null() {
                    match (*t_0).kind as ::core::ffi::c_uint {
                        61 => {
                            let mut lookahead: *const ::core::ffi::c_char =
                                ::core::ptr::null::<::core::ffi::c_char>();
                            let mut lookahead_pos: *const ::core::ffi::c_char = pos;
                            let mut lookahead_count: int32_t = (*tokenizer).count;
                            let mut lookahead_token: ecs_token_t = ecs_token_t {
                                value: ::core::ptr::null::<::core::ffi::c_char>(),
                                kind: EcsTokEnd,
                            };
                            let mut old_lh_token_cur: *const ::core::ffi::c_char =
                                (*parser).token_cur;
                            lookahead = flecs_token(
                                parser,
                                pos,
                                &raw mut lookahead_token,
                                1 as ::core::ffi::c_int != 0,
                            );
                            if !lookahead.is_null() {
                                if !((*tokenizer).count < 32 as int32_t) {
                                    ecs_assert_log_(
                                        7 as int32_t,
                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        451 as int32_t,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    );
                                    ecs_os_api.abort_.expect("non-null function pointer")();
                                }
                                '_c2rust_label_1: {
                                    if (*tokenizer).count < 32 as int32_t {
                                    } else {
                                        __assert_fail(
                                            b"tokenizer->count < (32)\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            451 as ::core::ffi::c_uint,
                                            b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                };
                                let fresh67 = (*tokenizer).count;
                                (*tokenizer).count = (*tokenizer).count + 1;
                                (*tokenizer).stack[fresh67 as usize] = lookahead_token;
                                match lookahead_token.kind as ::core::ffi::c_uint {
                                    159 => {
                                        pos = lookahead;
                                        (*parser).token_keep = (*parser).token_cur;
                                        let mut EXPR: *mut ecs_expr_node_t =
                                            ::core::ptr::null_mut::<ecs_expr_node_t>();
                                        let mut expr_significant_newline: bool =
                                            (*parser).significant_newline;
                                        (*parser).significant_newline =
                                            0 as ::core::ffi::c_int != 0;
                                        (*parser).expr_pos = pos;
                                        pos = flecs_script_parse_expr(
                                            parser,
                                            pos,
                                            EcsTokEnd,
                                            &raw mut EXPR,
                                        );
                                        if !pos.is_null() {
                                            (*parser).significant_newline =
                                                expr_significant_newline;
                                            (*parser).expr_end = pos;
                                            (*var).is_await = 1 as ::core::ffi::c_int != 0;
                                            (*var).expr = EXPR;
                                            return pos;
                                        }
                                    }
                                    _ => {
                                        if pos <= lookahead_pos {
                                            (*tokenizer).count = lookahead_count;
                                        }
                                        flecs_token_restore(parser, old_lh_token_cur);
                                        let mut lookahead_0: *const ::core::ffi::c_char =
                                            ::core::ptr::null::<::core::ffi::c_char>();
                                        let mut lookahead_pos_0: *const ::core::ffi::c_char = pos;
                                        let mut lookahead_count_0: int32_t = (*tokenizer).count;
                                        let mut lookahead_token_0: ecs_token_t = ecs_token_t {
                                            value: ::core::ptr::null::<::core::ffi::c_char>(),
                                            kind: EcsTokEnd,
                                        };
                                        let mut old_lh_token_cur_0: *const ::core::ffi::c_char =
                                            (*parser).token_cur;
                                        lookahead_0 = flecs_token(
                                            parser,
                                            pos,
                                            &raw mut lookahead_token_0,
                                            1 as ::core::ffi::c_int != 0,
                                        );
                                        if !lookahead_0.is_null() {
                                            if !((*tokenizer).count < 32 as int32_t) {
                                                ecs_assert_log_(
                                                    7 as int32_t,
                                                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    459 as int32_t,
                                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                                );
                                                ecs_os_api
                                                    .abort_
                                                    .expect("non-null function pointer")(
                                                );
                                            }
                                            '_c2rust_label_2: {
                                                if (*tokenizer).count < 32 as int32_t {
                                                } else {
                                                    __assert_fail(
                                                        b"tokenizer->count < (32)\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        459 as ::core::ffi::c_uint,
                                                        b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                    );
                                                }
                                            };
                                            let fresh68 = (*tokenizer).count;
                                            (*tokenizer).count = (*tokenizer).count + 1;
                                            (*tokenizer).stack[fresh68 as usize] =
                                                lookahead_token_0;
                                            match lookahead_token_0.kind as ::core::ffi::c_uint {
                                                140 => {
                                                    let mut lookahead_start: *const ::core::ffi::c_char = pos;
                                                    pos = lookahead_0;
                                                    let mut lookahead_1: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                        ::core::ffi::c_char,
                                                    >();
                                                    let mut lookahead_pos_1: *const ::core::ffi::c_char = pos;
                                                    let mut lookahead_count_1: int32_t =
                                                        (*tokenizer).count;
                                                    let mut lookahead_token_1: ecs_token_t =
                                                        ecs_token_t {
                                                            value: ::core::ptr::null::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            kind: EcsTokEnd,
                                                        };
                                                    let mut old_lh_token_cur_1: *const ::core::ffi::c_char = (*parser)
                                                        .token_cur;
                                                    lookahead_1 = flecs_token(
                                                        parser,
                                                        pos,
                                                        &raw mut lookahead_token_1,
                                                        1 as ::core::ffi::c_int != 0,
                                                    );
                                                    if !lookahead_1.is_null() {
                                                        if !((*tokenizer).count < 32 as int32_t) {
                                                            ecs_assert_log_(
                                                                7 as int32_t,
                                                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                459 as int32_t,
                                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                                            );
                                                            ecs_os_api.abort_.expect(
                                                                "non-null function pointer",
                                                            )(
                                                            );
                                                        }
                                                        '_c2rust_label_3: {
                                                            if (*tokenizer).count < 32 as int32_t {
                                                            } else {
                                                                __assert_fail(
                                                                    b"tokenizer->count < (32)\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                    459 as ::core::ffi::c_uint,
                                                                    b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                );
                                                            }
                                                        };
                                                        let fresh69 = (*tokenizer).count;
                                                        (*tokenizer).count = (*tokenizer).count + 1;
                                                        (*tokenizer).stack[fresh69 as usize] =
                                                            lookahead_token_1;
                                                        match lookahead_token_1.kind
                                                            as ::core::ffi::c_uint
                                                        {
                                                            58 => {
                                                                pos = lookahead_start;
                                                                ecs_parser_error_(
                                                                    (*parser).name,
                                                                    (*parser).code,
                                                                    flecs_parser_errpos(
                                                                        parser,
                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                    ),
                                                                    b"'%s %s = %s: ...' is invalid, did you mean '%s %s: %s = ...' instead?\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                    kind_str,
                                                                    (*var).name,
                                                                    (*(*tokenizer)
                                                                        .tokens
                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                        .value,
                                                                    kind_str,
                                                                    (*var).name,
                                                                    (*(*tokenizer)
                                                                        .tokens
                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                        .value,
                                                                );
                                                                current_block =
                                                                    10255637101609975896;
                                                            }
                                                            _ => {
                                                                if pos <= lookahead_pos_1 {
                                                                    (*tokenizer).count =
                                                                        lookahead_count_1;
                                                                }
                                                                flecs_token_restore(
                                                                    parser,
                                                                    old_lh_token_cur_1,
                                                                );
                                                                if pos == lookahead_0 {
                                                                    pos = lookahead_start;
                                                                }
                                                                current_block = 6281126495347172768;
                                                            }
                                                        }
                                                    } else {
                                                        current_block = 10255637101609975896;
                                                    }
                                                }
                                                _ => {
                                                    current_block = 6281126495347172768;
                                                }
                                            }
                                            match current_block {
                                                10255637101609975896 => {}
                                                _ => {
                                                    if pos <= lookahead_pos_0 {
                                                        (*tokenizer).count = lookahead_count_0;
                                                    }
                                                    flecs_token_restore(parser, old_lh_token_cur_0);
                                                    let mut EXPR_0: *mut ecs_expr_node_t =
                                                        ::core::ptr::null_mut::<ecs_expr_node_t>();
                                                    let mut expr_significant_newline_0: bool =
                                                        (*parser).significant_newline;
                                                    (*parser).significant_newline =
                                                        0 as ::core::ffi::c_int != 0;
                                                    (*parser).expr_pos = pos;
                                                    pos = flecs_script_parse_expr(
                                                        parser,
                                                        pos,
                                                        EcsTokEnd,
                                                        &raw mut EXPR_0,
                                                    );
                                                    if !pos.is_null() {
                                                        (*parser).significant_newline =
                                                            expr_significant_newline_0;
                                                        (*parser).expr_end = pos;
                                                        (*var).expr = EXPR_0;
                                                        return pos;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        58 => {
                            let mut lookahead_2: *const ::core::ffi::c_char =
                                ::core::ptr::null::<::core::ffi::c_char>();
                            let mut lookahead_pos_2: *const ::core::ffi::c_char = pos;
                            let mut lookahead_count_2: int32_t = (*tokenizer).count;
                            let mut lookahead_token_2: ecs_token_t = ecs_token_t {
                                value: ::core::ptr::null::<::core::ffi::c_char>(),
                                kind: EcsTokEnd,
                            };
                            let mut old_lh_token_cur_2: *const ::core::ffi::c_char =
                                (*parser).token_cur;
                            lookahead_2 = flecs_token(
                                parser,
                                pos,
                                &raw mut lookahead_token_2,
                                1 as ::core::ffi::c_int != 0,
                            );
                            if !lookahead_2.is_null() {
                                if !((*tokenizer).count < 32 as int32_t) {
                                    ecs_assert_log_(
                                        7 as int32_t,
                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        490 as int32_t,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    );
                                    ecs_os_api.abort_.expect("non-null function pointer")();
                                }
                                '_c2rust_label_4: {
                                    if (*tokenizer).count < 32 as int32_t {
                                    } else {
                                        __assert_fail(
                                            b"tokenizer->count < (32)\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            490 as ::core::ffi::c_uint,
                                            b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                };
                                let fresh70 = (*tokenizer).count;
                                (*tokenizer).count = (*tokenizer).count + 1;
                                (*tokenizer).stack[fresh70 as usize] = lookahead_token_2;
                                match lookahead_token_2.kind as ::core::ffi::c_uint {
                                    155 => {
                                        if !is_prop {
                                            ecs_parser_error_(
                                                (*parser).name,
                                                (*parser).code,
                                                flecs_parser_errpos(
                                                    parser,
                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                ),
                                                b"'%s %s: template ...' is invalid, template types are only allowed for prop variables\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                kind_str,
                                                (*var).name,
                                            );
                                            current_block = 10255637101609975896;
                                        } else {
                                            pos = lookahead_2;
                                            (*parser).token_keep = (*parser).token_cur;
                                            (*var).type_is_template = 1 as ::core::ffi::c_int != 0;
                                            let mut lookahead_3: *const ::core::ffi::c_char =
                                                ::core::ptr::null::<::core::ffi::c_char>();
                                            let mut lookahead_pos_3: *const ::core::ffi::c_char =
                                                pos;
                                            let mut lookahead_count_3: int32_t = (*tokenizer).count;
                                            let mut lookahead_token_3: ecs_token_t = ecs_token_t {
                                                value: ::core::ptr::null::<::core::ffi::c_char>(),
                                                kind: EcsTokEnd,
                                            };
                                            let mut old_lh_token_cur_3: *const ::core::ffi::c_char =
                                                (*parser).token_cur;
                                            lookahead_3 = flecs_token(
                                                parser,
                                                pos,
                                                &raw mut lookahead_token_3,
                                                1 as ::core::ffi::c_int != 0,
                                            );
                                            if !lookahead_3.is_null() {
                                                if !((*tokenizer).count < 32 as int32_t) {
                                                    ecs_assert_log_(
                                                        7 as int32_t,
                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        482 as int32_t,
                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                    );
                                                    ecs_os_api
                                                        .abort_
                                                        .expect("non-null function pointer")(
                                                    );
                                                }
                                                '_c2rust_label_5: {
                                                    if (*tokenizer).count < 32 as int32_t {
                                                    } else {
                                                        __assert_fail(
                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            482 as ::core::ffi::c_uint,
                                                            b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                };
                                                let fresh71 = (*tokenizer).count;
                                                (*tokenizer).count = (*tokenizer).count + 1;
                                                (*tokenizer).stack[fresh71 as usize] =
                                                    lookahead_token_3;
                                                match lookahead_token_3.kind as ::core::ffi::c_uint
                                                {
                                                    140 => {
                                                        (*var).type_0 =
                                                            (*(*tokenizer).tokens.offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .value;
                                                        pos = lookahead_3;
                                                        (*parser).token_keep = (*parser).token_cur;
                                                    }
                                                    _ => {}
                                                }
                                                if pos <= lookahead_pos_3 {
                                                    (*tokenizer).count = lookahead_count_3;
                                                }
                                                flecs_token_restore(parser, old_lh_token_cur_3);
                                                let mut lookahead_4: *const ::core::ffi::c_char =
                                                    ::core::ptr::null::<::core::ffi::c_char>();
                                                let mut lookahead_pos_4: *const ::core::ffi::c_char = pos;
                                                let mut lookahead_count_4: int32_t =
                                                    (*tokenizer).count;
                                                let mut lookahead_token_4: ecs_token_t =
                                                    ecs_token_t {
                                                        value: ::core::ptr::null::<
                                                            ::core::ffi::c_char,
                                                        >(
                                                        ),
                                                        kind: EcsTokEnd,
                                                    };
                                                let mut old_lh_token_cur_4: *const ::core::ffi::c_char = (*parser)
                                                    .token_cur;
                                                lookahead_4 = flecs_token(
                                                    parser,
                                                    pos,
                                                    &raw mut lookahead_token_4,
                                                    1 as ::core::ffi::c_int != 0,
                                                );
                                                if !lookahead_4.is_null() {
                                                    if !((*tokenizer).count < 32 as int32_t) {
                                                        ecs_assert_log_(
                                                            7 as int32_t,
                                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            487 as int32_t,
                                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                                        );
                                                        ecs_os_api
                                                            .abort_
                                                            .expect("non-null function pointer")(
                                                        );
                                                    }
                                                    '_c2rust_label_6: {
                                                        if (*tokenizer).count < 32 as int32_t {
                                                        } else {
                                                            __assert_fail(
                                                                b"tokenizer->count < (32)\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                487 as ::core::ffi::c_uint,
                                                                b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                            );
                                                        }
                                                    };
                                                    let fresh72 = (*tokenizer).count;
                                                    (*tokenizer).count = (*tokenizer).count + 1;
                                                    (*tokenizer).stack[fresh72 as usize] =
                                                        lookahead_token_4;
                                                    match lookahead_token_4.kind
                                                        as ::core::ffi::c_uint
                                                    {
                                                        91 => {
                                                            let mut lookahead_start_0: *const ::core::ffi::c_char = pos;
                                                            pos = lookahead_4;
                                                            let mut lookahead_5: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                                ::core::ffi::c_char,
                                                            >();
                                                            let mut lookahead_pos_5: *const ::core::ffi::c_char = pos;
                                                            let mut lookahead_count_5: int32_t =
                                                                (*tokenizer).count;
                                                            let mut lookahead_token_5: ecs_token_t =
                                                                ecs_token_t {
                                                                    value: ::core::ptr::null::<
                                                                        ::core::ffi::c_char,
                                                                    >(
                                                                    ),
                                                                    kind: EcsTokEnd,
                                                                };
                                                            let mut old_lh_token_cur_5: *const ::core::ffi::c_char = (*parser)
                                                                .token_cur;
                                                            lookahead_5 = flecs_token(
                                                                parser,
                                                                pos,
                                                                &raw mut lookahead_token_5,
                                                                1 as ::core::ffi::c_int != 0,
                                                            );
                                                            if !lookahead_5.is_null() {
                                                                if !((*tokenizer).count
                                                                    < 32 as int32_t)
                                                                {
                                                                    ecs_assert_log_(
                                                                        7 as int32_t,
                                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        487 as int32_t,
                                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                                    );
                                                                    ecs_os_api.abort_.expect(
                                                                        "non-null function pointer",
                                                                    )(
                                                                    );
                                                                }
                                                                '_c2rust_label_7: {
                                                                    if (*tokenizer).count
                                                                        < 32 as int32_t
                                                                    {
                                                                    } else {
                                                                        __assert_fail(
                                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                                as *const ::core::ffi::c_char,
                                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            487 as ::core::ffi::c_uint,
                                                                            b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                        );
                                                                    }
                                                                };
                                                                let fresh73 = (*tokenizer).count;
                                                                (*tokenizer).count =
                                                                    (*tokenizer).count + 1;
                                                                (*tokenizer).stack
                                                                    [fresh73 as usize] =
                                                                    lookahead_token_5;
                                                                match lookahead_token_5.kind
                                                                    as ::core::ffi::c_uint
                                                                {
                                                                    93 => {
                                                                        pos = lookahead_start_0;
                                                                        pos = lookahead_5;
                                                                        (*parser).token_keep =
                                                                            (*parser).token_cur;
                                                                        (*var).type_is_vector = 1
                                                                            as ::core::ffi::c_int
                                                                            != 0;
                                                                    }
                                                                    _ => {}
                                                                }
                                                                if pos <= lookahead_pos_5 {
                                                                    (*tokenizer).count =
                                                                        lookahead_count_5;
                                                                }
                                                                flecs_token_restore(
                                                                    parser,
                                                                    old_lh_token_cur_5,
                                                                );
                                                                if pos == lookahead_4 {
                                                                    pos = lookahead_start_0;
                                                                }
                                                                current_block = 355541881813056170;
                                                            } else {
                                                                current_block =
                                                                    10255637101609975896;
                                                            }
                                                        }
                                                        _ => {
                                                            current_block = 355541881813056170;
                                                        }
                                                    }
                                                    match current_block {
                                                        10255637101609975896 => {}
                                                        _ => {
                                                            if pos <= lookahead_pos_4 {
                                                                (*tokenizer).count =
                                                                    lookahead_count_4;
                                                            }
                                                            flecs_token_restore(
                                                                parser,
                                                                old_lh_token_cur_4,
                                                            );
                                                            current_block = 6893286596494697181;
                                                        }
                                                    }
                                                } else {
                                                    current_block = 10255637101609975896;
                                                }
                                            } else {
                                                current_block = 10255637101609975896;
                                            }
                                        }
                                    }
                                    _ => {
                                        if pos <= lookahead_pos_2 {
                                            (*tokenizer).count = lookahead_count_2;
                                        }
                                        flecs_token_restore(parser, old_lh_token_cur_2);
                                        let mut lookahead_6: *const ::core::ffi::c_char =
                                            ::core::ptr::null::<::core::ffi::c_char>();
                                        let mut lookahead_pos_6: *const ::core::ffi::c_char = pos;
                                        let mut lookahead_count_6: int32_t = (*tokenizer).count;
                                        let mut lookahead_token_6: ecs_token_t = ecs_token_t {
                                            value: ::core::ptr::null::<::core::ffi::c_char>(),
                                            kind: EcsTokEnd,
                                        };
                                        let mut old_lh_token_cur_6: *const ::core::ffi::c_char =
                                            (*parser).token_cur;
                                        lookahead_6 = flecs_token(
                                            parser,
                                            pos,
                                            &raw mut lookahead_token_6,
                                            1 as ::core::ffi::c_int != 0,
                                        );
                                        if !lookahead_6.is_null() {
                                            if !((*tokenizer).count < 32 as int32_t) {
                                                ecs_assert_log_(
                                                    7 as int32_t,
                                                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    498 as int32_t,
                                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                                );
                                                ecs_os_api
                                                    .abort_
                                                    .expect("non-null function pointer")(
                                                );
                                            }
                                            '_c2rust_label_8: {
                                                if (*tokenizer).count < 32 as int32_t {
                                                } else {
                                                    __assert_fail(
                                                        b"tokenizer->count < (32)\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        498 as ::core::ffi::c_uint,
                                                        b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                    );
                                                }
                                            };
                                            let fresh74 = (*tokenizer).count;
                                            (*tokenizer).count = (*tokenizer).count + 1;
                                            (*tokenizer).stack[fresh74 as usize] =
                                                lookahead_token_6;
                                            match lookahead_token_6.kind as ::core::ffi::c_uint {
                                                140 => {
                                                    pos = lookahead_6;
                                                    (*parser).token_keep = (*parser).token_cur;
                                                    (*var).type_0 = (*(*tokenizer)
                                                        .tokens
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                    .value;
                                                    current_block = 6893286596494697181;
                                                }
                                                _ => {
                                                    if pos <= lookahead_pos_6 {
                                                        (*tokenizer).count = lookahead_count_6;
                                                    }
                                                    flecs_token_restore(parser, old_lh_token_cur_6);
                                                    current_block = 4651416121007961713;
                                                }
                                            }
                                        } else {
                                            current_block = 10255637101609975896;
                                        }
                                    }
                                }
                                match current_block {
                                    10255637101609975896 => {}
                                    _ => {
                                        match current_block {
                                            6893286596494697181 => {
                                                let mut lookahead_7: *const ::core::ffi::c_char =
                                                    ::core::ptr::null::<::core::ffi::c_char>();
                                                let mut lookahead_pos_7: *const ::core::ffi::c_char = pos;
                                                let mut lookahead_count_7: int32_t =
                                                    (*tokenizer).count;
                                                let mut lookahead_token_7: ecs_token_t =
                                                    ecs_token_t {
                                                        value: ::core::ptr::null::<
                                                            ::core::ffi::c_char,
                                                        >(
                                                        ),
                                                        kind: EcsTokEnd,
                                                    };
                                                let mut old_lh_token_cur_7: *const ::core::ffi::c_char = (*parser)
                                                    .token_cur;
                                                lookahead_7 = flecs_token(
                                                    parser,
                                                    pos,
                                                    &raw mut lookahead_token_7,
                                                    1 as ::core::ffi::c_int != 0,
                                                );
                                                if !lookahead_7.is_null() {
                                                    if !((*tokenizer).count < 32 as int32_t) {
                                                        ecs_assert_log_(
                                                            7 as int32_t,
                                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            550 as int32_t,
                                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                                        );
                                                        ecs_os_api
                                                            .abort_
                                                            .expect("non-null function pointer")(
                                                        );
                                                    }
                                                    '_c2rust_label_9: {
                                                        if (*tokenizer).count < 32 as int32_t {
                                                        } else {
                                                            __assert_fail(
                                                                b"tokenizer->count < (32)\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                550 as ::core::ffi::c_uint,
                                                                b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                            );
                                                        }
                                                    };
                                                    let fresh75 = (*tokenizer).count;
                                                    (*tokenizer).count = (*tokenizer).count + 1;
                                                    (*tokenizer).stack[fresh75 as usize] =
                                                        lookahead_token_7;
                                                    match lookahead_token_7.kind
                                                        as ::core::ffi::c_uint
                                                    {
                                                        61 => {
                                                            pos = lookahead_7;
                                                            (*parser).token_keep =
                                                                (*parser).token_cur;
                                                            let mut lookahead_8: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                                ::core::ffi::c_char,
                                                            >();
                                                            let mut lookahead_pos_8: *const ::core::ffi::c_char = pos;
                                                            let mut lookahead_count_8: int32_t =
                                                                (*tokenizer).count;
                                                            let mut lookahead_token_8: ecs_token_t =
                                                                ecs_token_t {
                                                                    value: ::core::ptr::null::<
                                                                        ::core::ffi::c_char,
                                                                    >(
                                                                    ),
                                                                    kind: EcsTokEnd,
                                                                };
                                                            let mut old_lh_token_cur_8: *const ::core::ffi::c_char = (*parser)
                                                                .token_cur;
                                                            lookahead_8 = flecs_token(
                                                                parser,
                                                                pos,
                                                                &raw mut lookahead_token_8,
                                                                1 as ::core::ffi::c_int != 0,
                                                            );
                                                            if !lookahead_8.is_null() {
                                                                if !((*tokenizer).count
                                                                    < 32 as int32_t)
                                                                {
                                                                    ecs_assert_log_(
                                                                        7 as int32_t,
                                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        516 as int32_t,
                                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                                    );
                                                                    ecs_os_api.abort_.expect(
                                                                        "non-null function pointer",
                                                                    )(
                                                                    );
                                                                }
                                                                '_c2rust_label_10: {
                                                                    if (*tokenizer).count
                                                                        < 32 as int32_t
                                                                    {
                                                                    } else {
                                                                        __assert_fail(
                                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                                as *const ::core::ffi::c_char,
                                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            516 as ::core::ffi::c_uint,
                                                                            b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                        );
                                                                    }
                                                                };
                                                                let fresh76 = (*tokenizer).count;
                                                                (*tokenizer).count =
                                                                    (*tokenizer).count + 1;
                                                                (*tokenizer).stack
                                                                    [fresh76 as usize] =
                                                                    lookahead_token_8;
                                                                match lookahead_token_8.kind
                                                                    as ::core::ffi::c_uint
                                                                {
                                                                    159 => {
                                                                        ecs_parser_error_(
                                                                            (*parser).name,
                                                                            (*parser).code,
                                                                            flecs_parser_errpos(
                                                                                parser,
                                                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                            ),
                                                                            b"'%s %s: %s = await ...' is invalid, await variables derive their type from the awaited expression, use '%s %s = await ...' instead\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            kind_str,
                                                                            (*var).name,
                                                                            (*var).type_0,
                                                                            kind_str,
                                                                            (*var).name,
                                                                        );
                                                                    }
                                                                    _ => {
                                                                        if pos <= lookahead_pos_8 {
                                                                            (*tokenizer).count =
                                                                                lookahead_count_8;
                                                                        }
                                                                        flecs_token_restore(
                                                                            parser,
                                                                            old_lh_token_cur_8,
                                                                        );
                                                                        let mut lookahead_9: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                                            ::core::ffi::c_char,
                                                                        >();
                                                                        let mut lookahead_pos_9: *const ::core::ffi::c_char = pos;
                                                                        let mut lookahead_count_9: int32_t = (*tokenizer).count;
                                                                        let mut lookahead_token_9: ecs_token_t = ecs_token_t {
                                                                            value: ::core::ptr::null::<::core::ffi::c_char>(),
                                                                            kind: EcsTokEnd,
                                                                        };
                                                                        let mut old_lh_token_cur_9: *const ::core::ffi::c_char = (*parser)
                                                                            .token_cur;
                                                                        lookahead_9 = flecs_token(
                                                                            parser,
                                                                            pos,
                                                                            &raw mut lookahead_token_9,
                                                                            1 as ::core::ffi::c_int != 0,
                                                                        );
                                                                        if !lookahead_9.is_null() {
                                                                            if !((*tokenizer).count
                                                                                < 32 as int32_t)
                                                                            {
                                                                                ecs_assert_log_(
                                                                                    7 as int32_t,
                                                                                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                    526 as int32_t,
                                                                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                                                                );
                                                                                ecs_os_api.abort_.expect("non-null function pointer")();
                                                                            }
                                                                            '_c2rust_label_11: {
                                                                                if (*tokenizer)
                                                                                    .count
                                                                                    < 32 as int32_t
                                                                                {
                                                                                } else {
                                                                                    __assert_fail(
                                                                                        b"tokenizer->count < (32)\0" as *const u8
                                                                                            as *const ::core::ffi::c_char,
                                                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                                        526 as ::core::ffi::c_uint,
                                                                                        b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                                    );
                                                                                }
                                                                            };
                                                                            let fresh77 =
                                                                                (*tokenizer).count;
                                                                            (*tokenizer).count =
                                                                                (*tokenizer).count
                                                                                    + 1;
                                                                            (*tokenizer).stack
                                                                                [fresh77
                                                                                    as usize] =
                                                                                lookahead_token_9;
                                                                            match lookahead_token_9.kind as ::core::ffi::c_uint {
                                                                                123 | 91 | 148 => {
                                                                                    let mut EXPR_1: *mut ecs_expr_node_t = ::core::ptr::null_mut::<
                                                                                        ecs_expr_node_t,
                                                                                    >();
                                                                                    let mut expr_significant_newline_1: bool = (*parser)
                                                                                        .significant_newline;
                                                                                    (*parser).significant_newline = 0 as ::core::ffi::c_int
                                                                                        != 0;
                                                                                    (*parser).expr_pos = pos;
                                                                                    pos = flecs_script_parse_expr(
                                                                                        parser,
                                                                                        pos,
                                                                                        EcsTokEnd,
                                                                                        &raw mut EXPR_1,
                                                                                    );
                                                                                    if !pos.is_null() {
                                                                                        (*parser).significant_newline = expr_significant_newline_1;
                                                                                        (*parser).expr_end = pos;
                                                                                        (*var).expr = EXPR_1;
                                                                                        return pos;
                                                                                    }
                                                                                }
                                                                                _ => {
                                                                                    if pos <= lookahead_pos_9 {
                                                                                        (*tokenizer).count = lookahead_count_9;
                                                                                    }
                                                                                    flecs_token_restore(parser, old_lh_token_cur_9);
                                                                                    let mut lookahead_10: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                                                        ::core::ffi::c_char,
                                                                                    >();
                                                                                    let mut lookahead_pos_10: *const ::core::ffi::c_char = pos;
                                                                                    let mut lookahead_count_10: int32_t = (*tokenizer).count;
                                                                                    let mut lookahead_token_10: ecs_token_t = ecs_token_t {
                                                                                        value: ::core::ptr::null::<::core::ffi::c_char>(),
                                                                                        kind: EcsTokEnd,
                                                                                    };
                                                                                    let mut old_lh_token_cur_10: *const ::core::ffi::c_char = (*parser)
                                                                                        .token_cur;
                                                                                    lookahead_10 = flecs_token(
                                                                                        parser,
                                                                                        pos,
                                                                                        &raw mut lookahead_token_10,
                                                                                        1 as ::core::ffi::c_int != 0,
                                                                                    );
                                                                                    if !lookahead_10.is_null() {
                                                                                        if !((*tokenizer).count < 32 as int32_t) {
                                                                                            ecs_assert_log_(
                                                                                                7 as int32_t,
                                                                                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                                                    as *const ::core::ffi::c_char,
                                                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                                533 as int32_t,
                                                                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                                                                            );
                                                                                            ecs_os_api.abort_.expect("non-null function pointer")();
                                                                                        }
                                                                                        '_c2rust_label_12: {
                                                                                            if (*tokenizer).count < 32 as int32_t {} else {
                                                                                                __assert_fail(
                                                                                                    b"tokenizer->count < (32)\0" as *const u8
                                                                                                        as *const ::core::ffi::c_char,
                                                                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                                    533 as ::core::ffi::c_uint,
                                                                                                    b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                                );
                                                                                            }
                                                                                        };
                                                                                        let fresh78 = (*tokenizer).count;
                                                                                        (*tokenizer).count = (*tokenizer).count + 1;
                                                                                        (*tokenizer).stack[fresh78 as usize] = lookahead_token_10;
                                                                                        match lookahead_token_10.kind as ::core::ffi::c_uint {
                                                                                            140 => {
                                                                                                let mut lookahead_start_1: *const ::core::ffi::c_char = pos;
                                                                                                pos = lookahead_10;
                                                                                                let mut lookahead_11: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                                                                    ::core::ffi::c_char,
                                                                                                >();
                                                                                                let mut lookahead_pos_11: *const ::core::ffi::c_char = pos;
                                                                                                let mut lookahead_count_11: int32_t = (*tokenizer).count;
                                                                                                let mut lookahead_token_11: ecs_token_t = ecs_token_t {
                                                                                                    value: ::core::ptr::null::<::core::ffi::c_char>(),
                                                                                                    kind: EcsTokEnd,
                                                                                                };
                                                                                                let mut old_lh_token_cur_11: *const ::core::ffi::c_char = (*parser)
                                                                                                    .token_cur;
                                                                                                lookahead_11 = flecs_token(
                                                                                                    parser,
                                                                                                    pos,
                                                                                                    &raw mut lookahead_token_11,
                                                                                                    1 as ::core::ffi::c_int != 0,
                                                                                                );
                                                                                                if !lookahead_11.is_null() {
                                                                                                    if !((*tokenizer).count < 32 as int32_t) {
                                                                                                        ecs_assert_log_(
                                                                                                            7 as int32_t,
                                                                                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                                                                as *const ::core::ffi::c_char,
                                                                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                                                            533 as int32_t,
                                                                                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                                                                                        );
                                                                                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                                                                                    }
                                                                                                    '_c2rust_label_13: {
                                                                                                        if (*tokenizer).count < 32 as int32_t {} else {
                                                                                                            __assert_fail(
                                                                                                                b"tokenizer->count < (32)\0" as *const u8
                                                                                                                    as *const ::core::ffi::c_char,
                                                                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                                                533 as ::core::ffi::c_uint,
                                                                                                                b"const char *flecs_script_parse_var(ecs_parser_t *, const char *, ecs_script_node_kind_t)\0"
                                                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                                            );
                                                                                                        }
                                                                                                    };
                                                                                                    let fresh79 = (*tokenizer).count;
                                                                                                    (*tokenizer).count = (*tokenizer).count + 1;
                                                                                                    (*tokenizer).stack[fresh79 as usize] = lookahead_token_11;
                                                                                                    match lookahead_token_11.kind as ::core::ffi::c_uint {
                                                                                                        40 => {
                                                                                                            pos = lookahead_start_1;
                                                                                                            let mut EXPR_2: *mut ecs_expr_node_t = ::core::ptr::null_mut::<
                                                                                                                ecs_expr_node_t,
                                                                                                            >();
                                                                                                            let mut expr_significant_newline_2: bool = (*parser)
                                                                                                                .significant_newline;
                                                                                                            (*parser).significant_newline = 0 as ::core::ffi::c_int
                                                                                                                != 0;
                                                                                                            (*parser).expr_pos = pos;
                                                                                                            pos = flecs_script_parse_expr(
                                                                                                                parser,
                                                                                                                pos,
                                                                                                                EcsTokEnd,
                                                                                                                &raw mut EXPR_2,
                                                                                                            );
                                                                                                            if pos.is_null() {
                                                                                                                current_block = 10255637101609975896;
                                                                                                            } else {
                                                                                                                (*parser).significant_newline = expr_significant_newline_2;
                                                                                                                (*parser).expr_end = pos;
                                                                                                                (*var).expr = EXPR_2;
                                                                                                                return pos;
                                                                                                            }
                                                                                                        }
                                                                                                        _ => {
                                                                                                            if pos <= lookahead_pos_11 {
                                                                                                                (*tokenizer).count = lookahead_count_11;
                                                                                                            }
                                                                                                            flecs_token_restore(parser, old_lh_token_cur_11);
                                                                                                            if pos == lookahead_10 {
                                                                                                                pos = lookahead_start_1;
                                                                                                            }
                                                                                                            current_block = 7591354809551635686;
                                                                                                        }
                                                                                                    }
                                                                                                } else {
                                                                                                    current_block = 10255637101609975896;
                                                                                                }
                                                                                            }
                                                                                            _ => {
                                                                                                current_block = 7591354809551635686;
                                                                                            }
                                                                                        }
                                                                                        match current_block {
                                                                                            10255637101609975896 => {}
                                                                                            _ => {
                                                                                                if pos <= lookahead_pos_10 {
                                                                                                    (*tokenizer).count = lookahead_count_10;
                                                                                                }
                                                                                                flecs_token_restore(parser, old_lh_token_cur_10);
                                                                                                let mut INITIALIZER: *mut ecs_expr_node_t = ::core::ptr::null_mut::<
                                                                                                    ecs_expr_node_t,
                                                                                                >();
                                                                                                let mut init_significant_newline: bool = (*parser)
                                                                                                    .significant_newline;
                                                                                                if '\n' as i32 != '\n' as i32 {
                                                                                                    (*parser).significant_newline = 0 as ::core::ffi::c_int
                                                                                                        != 0;
                                                                                                }
                                                                                                (*parser).expr_pos = if '\n' as i32 == '\n' as i32 {
                                                                                                    pos
                                                                                                } else {
                                                                                                    pos.offset(-(1 as ::core::ffi::c_int as isize))
                                                                                                };
                                                                                                pos = flecs_script_parse_initializer(
                                                                                                    parser,
                                                                                                    pos,
                                                                                                    '\n' as i32 as ::core::ffi::c_char,
                                                                                                    &raw mut INITIALIZER,
                                                                                                );
                                                                                                if !pos.is_null() {
                                                                                                    (*parser).significant_newline = init_significant_newline;
                                                                                                    (*parser).expr_end = if '\n' as i32 == '\n' as i32 {
                                                                                                        flecs_parser_stmt_end(parser, pos)
                                                                                                    } else {
                                                                                                        pos
                                                                                                    };
                                                                                                    if !INITIALIZER.is_null() && (*INITIALIZER).end.is_null() {
                                                                                                        (*INITIALIZER).end = (*parser).expr_end;
                                                                                                    }
                                                                                                    (*var).expr = INITIALIZER;
                                                                                                    return pos;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                current_block =
                                                                    10255637101609975896;
                                                            } else {
                                                                current_block =
                                                                    10255637101609975896;
                                                            }
                                                        }
                                                        59 | 10 | 0 | 125 => {
                                                            if is_prop {
                                                                return pos;
                                                            }
                                                            current_block = 15605369199999130895;
                                                        }
                                                        _ => {
                                                            current_block = 15605369199999130895;
                                                        }
                                                    }
                                                    match current_block {
                                                        10255637101609975896 => {}
                                                        _ => {
                                                            if pos <= lookahead_pos_7 {
                                                                (*tokenizer).count =
                                                                    lookahead_count_7;
                                                            }
                                                            flecs_token_restore(
                                                                parser,
                                                                old_lh_token_cur_7,
                                                            );
                                                            current_block = 4651416121007961713;
                                                        }
                                                    }
                                                } else {
                                                    current_block = 10255637101609975896;
                                                }
                                            }
                                            _ => {}
                                        }
                                        match current_block {
                                            10255637101609975896 => {}
                                            _ => {
                                                ecs_parser_error_(
                                                    (*parser).name,
                                                    (*parser).code,
                                                    flecs_parser_errpos(
                                                        parser,
                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                    ),
                                                    b"expected type name followed by '=', did you mean '%s %s = ...' or '%s %s: type = ...' instead?\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    kind_str,
                                                    (*var).name,
                                                    kind_str,
                                                    (*var).name,
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        _ => {
                            if !(*t_0).value.is_null() {
                                ecs_parser_error_(
                                    (*parser).name,
                                    (*parser).code,
                                    flecs_parser_errpos(
                                        parser,
                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                    ),
                                    b"unexpected %s'%s'\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    flecs_token_kind_str((*t_0).kind),
                                    (*t_0).value,
                                );
                            } else {
                                ecs_parser_error_(
                                    (*parser).name,
                                    (*parser).code,
                                    flecs_parser_errpos(
                                        parser,
                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                    ),
                                    b"unexpected %s\0" as *const u8 as *const ::core::ffi::c_char,
                                    flecs_token_kind_str((*t_0).kind),
                                );
                            }
                        }
                    }
                }
            }
            _ => {
                if !(*t).value.is_null() {
                    ecs_parser_error_(
                        (*parser).name,
                        (*parser).code,
                        flecs_parser_errpos(
                            parser,
                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                        ),
                        b"unexpected %s'%s'\0" as *const u8 as *const ::core::ffi::c_char,
                        flecs_token_kind_str((*t).kind),
                        (*t).value,
                    );
                } else {
                    ecs_parser_error_(
                        (*parser).name,
                        (*parser).code,
                        flecs_parser_errpos(
                            parser,
                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                        ),
                        b"unexpected %s\0" as *const u8 as *const ::core::ffi::c_char,
                        flecs_token_kind_str((*t).kind),
                    );
                }
            }
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_script_fn_params(
    mut parser: *mut ecs_parser_t,
    mut fn_0: *mut ecs_script_function_node_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    let mut token_stack_count: int32_t = (*tokenizer).count;
    loop {
        (*tokenizer).count = token_stack_count;
        let mut lookahead: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut lookahead_pos: *const ::core::ffi::c_char = pos;
        let mut lookahead_count: int32_t = (*tokenizer).count;
        let mut lookahead_token: ecs_token_t = ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        };
        let mut old_lh_token_cur: *const ::core::ffi::c_char = (*parser).token_cur;
        lookahead = flecs_token(
            parser,
            pos,
            &raw mut lookahead_token,
            1 as ::core::ffi::c_int != 0,
        );
        if lookahead.is_null() {
            break;
        }
        if !((*tokenizer).count < 32 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                602 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*tokenizer).count < 32 as int32_t {
            } else {
                __assert_fail(
                    b"tokenizer->count < (32)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    602 as ::core::ffi::c_uint,
                    b"const char *flecs_script_fn_params(ecs_parser_t *, ecs_script_function_node_t *, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let fresh80 = (*tokenizer).count;
        (*tokenizer).count = (*tokenizer).count + 1;
        (*tokenizer).stack[fresh80 as usize] = lookahead_token;
        match lookahead_token.kind as ::core::ffi::c_uint {
            41 => {
                pos = lookahead;
                (*parser).token_keep = (*parser).token_cur;
                return pos;
            }
            140 => {
                pos = lookahead;
                (*parser).token_keep = (*parser).token_cur;
                if !((*tokenizer).count < 32 as int32_t) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        600 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_0: {
                    if (*tokenizer).count < 32 as int32_t {
                    } else {
                        __assert_fail(
                            b"tokenizer->count < (32)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            600 as ::core::ffi::c_uint,
                            b"const char *flecs_script_fn_params(ecs_parser_t *, ecs_script_function_node_t *, const char *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let fresh81 = (*tokenizer).count;
                (*tokenizer).count = (*tokenizer).count + 1;
                let mut t: *mut ecs_token_t = (&raw mut (*tokenizer).stack as *mut ecs_token_t)
                    .offset(fresh81 as isize)
                    as *mut ecs_token_t;
                pos = flecs_token(parser, pos, t, 0 as ::core::ffi::c_int != 0);
                if pos.is_null() {
                    break;
                }
                match (*t).kind as ::core::ffi::c_uint {
                    58 => {
                        if !((*tokenizer).count < 32 as int32_t) {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                600 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_1: {
                            if (*tokenizer).count < 32 as int32_t {
                            } else {
                                __assert_fail(
                                    b"tokenizer->count < (32)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    600 as ::core::ffi::c_uint,
                                    b"const char *flecs_script_fn_params(ecs_parser_t *, ecs_script_function_node_t *, const char *)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        let fresh82 = (*tokenizer).count;
                        (*tokenizer).count = (*tokenizer).count + 1;
                        let mut t_0: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                            as *mut ecs_token_t)
                            .offset(fresh82 as isize)
                            as *mut ecs_token_t;
                        pos = flecs_token(parser, pos, t_0, 0 as ::core::ffi::c_int != 0);
                        if pos.is_null() {
                            break;
                        }
                        match (*t_0).kind as ::core::ffi::c_uint {
                            140 => {
                                let mut p: *mut ecs_script_fn_param_t = ecs_vec_append(
                                    &raw mut (*(*parser).script).allocator,
                                    &raw mut (*fn_0).params,
                                    ::core::mem::size_of::<ecs_script_fn_param_t>() as ecs_size_t,
                                )
                                    as *mut ecs_script_fn_param_t;
                                memset(
                                    p as *mut ::core::ffi::c_void,
                                    0 as ::core::ffi::c_int,
                                    ::core::mem::size_of::<ecs_script_fn_param_t>() as ecs_size_t
                                        as size_t,
                                );
                                (*p).node = ecs_script_node_t {
                                    kind: EcsAstScope,
                                    alloc_size: 0,
                                    pos: (*parser).pos,
                                    end: ::core::ptr::null::<::core::ffi::c_char>(),
                                    input: 0,
                                    direct_input: 0,
                                    internal: 0,
                                    direct_internal: 0,
                                    skip: false,
                                    region: 0,
                                };
                                (*p).sp = -(1 as ::core::ffi::c_int) as int32_t;
                                (*p).name =
                                    (*(*tokenizer).tokens.offset(0 as ::core::ffi::c_int as isize))
                                        .value;
                                (*p).type_0 =
                                    (*(*tokenizer).tokens.offset(2 as ::core::ffi::c_int as isize))
                                        .value;
                                let mut lookahead_0: *const ::core::ffi::c_char =
                                    ::core::ptr::null::<::core::ffi::c_char>();
                                let mut lookahead_pos_0: *const ::core::ffi::c_char = pos;
                                let mut lookahead_count_0: int32_t = (*tokenizer).count;
                                let mut lookahead_token_0: ecs_token_t = ecs_token_t {
                                    value: ::core::ptr::null::<::core::ffi::c_char>(),
                                    kind: EcsTokEnd,
                                };
                                let mut old_lh_token_cur_0: *const ::core::ffi::c_char =
                                    (*parser).token_cur;
                                lookahead_0 = flecs_token(
                                    parser,
                                    pos,
                                    &raw mut lookahead_token_0,
                                    1 as ::core::ffi::c_int != 0,
                                );
                                if lookahead_0.is_null() {
                                    break;
                                }
                                if !((*tokenizer).count < 32 as int32_t) {
                                    ecs_assert_log_(
                                        7 as int32_t,
                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        592 as int32_t,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    );
                                    ecs_os_api.abort_.expect("non-null function pointer")();
                                }
                                '_c2rust_label_2: {
                                    if (*tokenizer).count < 32 as int32_t {
                                    } else {
                                        __assert_fail(
                                            b"tokenizer->count < (32)\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            592 as ::core::ffi::c_uint,
                                            b"const char *flecs_script_fn_params(ecs_parser_t *, ecs_script_function_node_t *, const char *)\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                };
                                let fresh83 = (*tokenizer).count;
                                (*tokenizer).count = (*tokenizer).count + 1;
                                (*tokenizer).stack[fresh83 as usize] = lookahead_token_0;
                                match lookahead_token_0.kind as ::core::ffi::c_uint {
                                    44 => {
                                        pos = lookahead_0;
                                        (*parser).token_keep = (*parser).token_cur;
                                    }
                                    _ => {
                                        if pos <= lookahead_pos_0 {
                                            (*tokenizer).count = lookahead_count_0;
                                        }
                                        flecs_token_restore(parser, old_lh_token_cur_0);
                                        let mut lookahead_1: *const ::core::ffi::c_char =
                                            ::core::ptr::null::<::core::ffi::c_char>();
                                        let mut lookahead_pos_1: *const ::core::ffi::c_char = pos;
                                        let mut lookahead_count_1: int32_t = (*tokenizer).count;
                                        let mut lookahead_token_1: ecs_token_t = ecs_token_t {
                                            value: ::core::ptr::null::<::core::ffi::c_char>(),
                                            kind: EcsTokEnd,
                                        };
                                        let mut old_lh_token_cur_1: *const ::core::ffi::c_char =
                                            (*parser).token_cur;
                                        lookahead_1 = flecs_token(
                                            parser,
                                            pos,
                                            &raw mut lookahead_token_1,
                                            1 as ::core::ffi::c_int != 0,
                                        );
                                        if lookahead_1.is_null() {
                                            break;
                                        }
                                        if !((*tokenizer).count < 32 as int32_t) {
                                            ecs_assert_log_(
                                                7 as int32_t,
                                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                597 as int32_t,
                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                            );
                                            ecs_os_api.abort_.expect("non-null function pointer")();
                                        }
                                        '_c2rust_label_3: {
                                            if (*tokenizer).count < 32 as int32_t {
                                            } else {
                                                __assert_fail(
                                                    b"tokenizer->count < (32)\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    597 as ::core::ffi::c_uint,
                                                    b"const char *flecs_script_fn_params(ecs_parser_t *, ecs_script_function_node_t *, const char *)\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                );
                                            }
                                        };
                                        let fresh84 = (*tokenizer).count;
                                        (*tokenizer).count = (*tokenizer).count + 1;
                                        (*tokenizer).stack[fresh84 as usize] = lookahead_token_1;
                                        match lookahead_token_1.kind as ::core::ffi::c_uint {
                                            41 => {
                                                pos = lookahead_1;
                                                (*parser).token_keep = (*parser).token_cur;
                                                return pos;
                                            }
                                            _ => {}
                                        }
                                        if pos <= lookahead_pos_1 {
                                            (*tokenizer).count = lookahead_count_1;
                                        }
                                        flecs_token_restore(parser, old_lh_token_cur_1);
                                        ecs_parser_error_(
                                            (*parser).name,
                                            (*parser).code,
                                            flecs_parser_errpos(
                                                parser,
                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                            ),
                                            b"expected ',' or ')' after parameter\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        break;
                                    }
                                }
                            }
                            _ => {
                                if !(*t_0).value.is_null() {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s'%s'\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_0).kind),
                                        (*t_0).value,
                                    );
                                    break;
                                } else {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_0).kind),
                                    );
                                    break;
                                }
                            }
                        }
                    }
                    _ => {
                        if !(*t).value.is_null() {
                            ecs_parser_error_(
                                (*parser).name,
                                (*parser).code,
                                flecs_parser_errpos(
                                    parser,
                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                ),
                                b"unexpected %s'%s'\0" as *const u8 as *const ::core::ffi::c_char,
                                flecs_token_kind_str((*t).kind),
                                (*t).value,
                            );
                            break;
                        } else {
                            ecs_parser_error_(
                                (*parser).name,
                                (*parser).code,
                                flecs_parser_errpos(
                                    parser,
                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                ),
                                b"unexpected %s\0" as *const u8 as *const ::core::ffi::c_char,
                                flecs_token_kind_str((*t).kind),
                            );
                            break;
                        }
                    }
                }
            }
            _ => {
                if pos <= lookahead_pos {
                    (*tokenizer).count = lookahead_count;
                }
                flecs_token_restore(parser, old_lh_token_cur);
                ecs_parser_error_(
                    (*parser).name,
                    (*parser).code,
                    flecs_parser_errpos(parser, pos.offset(-(1 as ::core::ffi::c_int as isize))),
                    b"expected parameter or ')'\0" as *const u8 as *const ::core::ffi::c_char,
                );
                break;
            }
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_script_fn_body(
    mut parser: *mut ecs_parser_t,
    mut fn_0: *mut ecs_script_function_node_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut current_block: u64;
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    let mut token_stack_count: int32_t = (*tokenizer).count;
    loop {
        (*tokenizer).count = token_stack_count;
        pos = flecs_parser_skip_newlines(parser, pos);
        let mut lookahead: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
        let mut lookahead_pos: *const ::core::ffi::c_char = pos;
        let mut lookahead_count: int32_t = (*tokenizer).count;
        let mut lookahead_token: ecs_token_t = ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        };
        let mut old_lh_token_cur: *const ::core::ffi::c_char = (*parser).token_cur;
        lookahead = flecs_token(
            parser,
            pos,
            &raw mut lookahead_token,
            1 as ::core::ffi::c_int != 0,
        );
        if lookahead.is_null() {
            current_block = 5633297266006361140;
            break;
        }
        if !((*tokenizer).count < 32 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                638 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*tokenizer).count < 32 as int32_t {
            } else {
                __assert_fail(
                    b"tokenizer->count < (32)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    638 as ::core::ffi::c_uint,
                    b"const char *flecs_script_fn_body(ecs_parser_t *, ecs_script_function_node_t *, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let fresh63 = (*tokenizer).count;
        (*tokenizer).count = (*tokenizer).count + 1;
        (*tokenizer).stack[fresh63 as usize] = lookahead_token;
        match lookahead_token.kind as ::core::ffi::c_uint {
            125 => {
                ecs_parser_error_(
                    (*parser).name,
                    (*parser).code,
                    flecs_parser_errpos(parser, pos.offset(-(1 as ::core::ffi::c_int as isize))),
                    b"function body must end with an expression\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                current_block = 5633297266006361140;
                break;
            }
            59 => {
                pos = lookahead;
                (*parser).token_keep = (*parser).token_cur;
            }
            147 => {
                (*parser).stmt_pos = pos;
                pos = lookahead;
                (*parser).token_keep = (*parser).token_cur;
                let mut old_scope: *mut ecs_script_scope_t = (*parser).scope;
                (*parser).scope = (*fn_0).body;
                pos = flecs_script_parse_var(parser, pos, EcsAstConst);
                (*parser).scope = old_scope;
                if pos.is_null() {
                    current_block = 5633297266006361140;
                    break;
                }
            }
            _ => {
                if pos <= lookahead_pos {
                    (*tokenizer).count = lookahead_count;
                }
                flecs_token_restore(parser, old_lh_token_cur);
                current_block = 17788412896529399552;
                break;
            }
        }
    }
    match current_block {
        17788412896529399552 => {
            let mut EXPR: *mut ecs_expr_node_t = ::core::ptr::null_mut::<ecs_expr_node_t>();
            let mut expr_significant_newline: bool = (*parser).significant_newline;
            (*parser).significant_newline = false_0 != 0;
            (*parser).expr_pos = pos;
            pos = flecs_script_parse_expr(parser, pos, EcsTokEnd, &raw mut EXPR);
            if !pos.is_null() {
                (*parser).significant_newline = expr_significant_newline;
                (*parser).expr_end = pos;
                (*fn_0).return_expr = EXPR;
                pos = flecs_parser_skip_newlines(parser, pos);
                let mut lookahead_0: *const ::core::ffi::c_char =
                    ::core::ptr::null::<::core::ffi::c_char>();
                let mut lookahead_pos_0: *const ::core::ffi::c_char = pos;
                let mut lookahead_count_0: int32_t = (*tokenizer).count;
                let mut lookahead_token_0: ecs_token_t = ecs_token_t {
                    value: ::core::ptr::null::<::core::ffi::c_char>(),
                    kind: EcsTokEnd,
                };
                let mut old_lh_token_cur_0: *const ::core::ffi::c_char = (*parser).token_cur;
                lookahead_0 = flecs_token(parser, pos, &raw mut lookahead_token_0, true_0 != 0);
                if !lookahead_0.is_null() {
                    if !((*tokenizer).count < 32 as int32_t) {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            651 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_0: {
                        if (*tokenizer).count < 32 as int32_t {
                        } else {
                            __assert_fail(
                                b"tokenizer->count < (32)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                651 as ::core::ffi::c_uint,
                                b"const char *flecs_script_fn_body(ecs_parser_t *, ecs_script_function_node_t *, const char *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let fresh64 = (*tokenizer).count;
                    (*tokenizer).count = (*tokenizer).count + 1;
                    (*tokenizer).stack[fresh64 as usize] = lookahead_token_0;
                    match lookahead_token_0.kind as ::core::ffi::c_uint {
                        125 => {
                            pos = lookahead_0;
                            (*parser).token_keep = (*parser).token_cur;
                            return pos;
                        }
                        _ => {}
                    }
                    if pos <= lookahead_pos_0 {
                        (*tokenizer).count = lookahead_count_0;
                    }
                    flecs_token_restore(parser, old_lh_token_cur_0);
                    ecs_parser_error_(
                        (*parser).name,
                        (*parser).code,
                        flecs_parser_errpos(
                            parser,
                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                        ),
                        b"expected '}' after function body\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
        }
        _ => {}
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
unsafe extern "C" fn flecs_script_last_stmt_kind(mut scope: *mut ecs_script_scope_t) -> int32_t {
    let mut count: int32_t = ecs_vec_count(&raw mut (*scope).stmts);
    if count == 0 {
        return -(1 as int32_t);
    }
    return (**(ecs_vec_last(
        &raw mut (*scope).stmts,
        ::core::mem::size_of::<*mut ecs_script_node_t>() as ecs_size_t,
    ) as *mut *mut ecs_script_node_t)
        .offset(0 as ::core::ffi::c_int as isize))
    .kind as int32_t;
}
unsafe extern "C" fn flecs_script_stmt_parse(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut current_block: u64;
    let mut _tokenizer: ecs_tokenizer_t = ecs_tokenizer_t {
        count: 0,
        stack: [ecs_token_t {
            value: ::core::ptr::null::<::core::ffi::c_char>(),
            kind: EcsTokEnd,
        }; 32],
        tokens: ::core::ptr::null_mut::<ecs_token_t>(),
    };
    memset(
        &raw mut _tokenizer as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_tokenizer_t>() as ecs_size_t as size_t,
    );
    _tokenizer.tokens = &raw mut _tokenizer.stack as *mut ecs_token_t;
    let mut tokenizer: *mut ecs_tokenizer_t = &raw mut _tokenizer;
    let mut component_first: *const ::core::ffi::c_char =
        ::core::ptr::null::<::core::ffi::c_char>();
    let mut component_second: *const ::core::ffi::c_char =
        ::core::ptr::null::<::core::ffi::c_char>();
    let mut component_collection: bool = false_0 != 0;
    let mut component_partial: bool = false_0 != 0;
    let mut component_index: *mut ecs_expr_node_t = ::core::ptr::null_mut::<ecs_expr_node_t>();
    (*parser).stmt_pos = ::core::ptr::null::<::core::ffi::c_char>();
    let mut lookahead: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut lookahead_pos: *const ::core::ffi::c_char = pos;
    let mut lookahead_count: int32_t = (*tokenizer).count;
    let mut lookahead_token: ecs_token_t = ecs_token_t {
        value: ::core::ptr::null::<::core::ffi::c_char>(),
        kind: EcsTokEnd,
    };
    let mut old_lh_token_cur: *const ::core::ffi::c_char = (*parser).token_cur;
    lookahead = flecs_token(parser, pos, &raw mut lookahead_token, true_0 != 0);
    if !lookahead.is_null() {
        if !((*tokenizer).count < 32 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                687 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*tokenizer).count < 32 as int32_t {
            } else {
                __assert_fail(
                    b"tokenizer->count < (32)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    687 as ::core::ffi::c_uint,
                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let fresh1 = (*tokenizer).count;
        (*tokenizer).count = (*tokenizer).count + 1;
        (*tokenizer).stack[fresh1 as usize] = lookahead_token;
        match lookahead_token.kind as ::core::ffi::c_uint {
            59 | 10 | 0 => return pos,
            _ => {}
        }
        if pos <= lookahead_pos {
            (*tokenizer).count = lookahead_count;
        }
        flecs_token_restore(parser, old_lh_token_cur);
        if !((*tokenizer).count < 32 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                712 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*tokenizer).count < 32 as int32_t {
            } else {
                __assert_fail(
                    b"tokenizer->count < (32)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    712 as ::core::ffi::c_uint,
                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let fresh2 = (*tokenizer).count;
        (*tokenizer).count = (*tokenizer).count + 1;
        let mut t: *mut ecs_token_t = (&raw mut (*tokenizer).stack as *mut ecs_token_t)
            .offset(fresh2 as isize) as *mut ecs_token_t;
        pos = flecs_token(parser, pos, t, false_0 != 0);
        if !pos.is_null() {
            match (*t).kind as ::core::ffi::c_uint {
                140 | 141 => {
                    let mut lookahead_0: *const ::core::ffi::c_char =
                        ::core::ptr::null::<::core::ffi::c_char>();
                    let mut lookahead_pos_0: *const ::core::ffi::c_char = pos;
                    let mut lookahead_count_0: int32_t = (*tokenizer).count;
                    let mut lookahead_token_0: ecs_token_t = ecs_token_t {
                        value: ::core::ptr::null::<::core::ffi::c_char>(),
                        kind: EcsTokEnd,
                    };
                    let mut old_lh_token_cur_0: *const ::core::ffi::c_char = (*parser).token_cur;
                    lookahead_0 = flecs_token(parser, pos, &raw mut lookahead_token_0, true_0 != 0);
                    if !lookahead_0.is_null() {
                        if !((*tokenizer).count < 32 as int32_t) {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                758 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_1: {
                            if (*tokenizer).count < 32 as int32_t {
                            } else {
                                __assert_fail(
                                    b"tokenizer->count < (32)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    758 as ::core::ffi::c_uint,
                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        let fresh3 = (*tokenizer).count;
                        (*tokenizer).count = (*tokenizer).count + 1;
                        (*tokenizer).stack[fresh3 as usize] = lookahead_token_0;
                        match lookahead_token_0.kind as ::core::ffi::c_uint {
                            124 => {
                                pos = lookahead_0;
                                (*parser).token_keep = (*parser).token_cur;
                                if strcmp(
                                    (*(*tokenizer).tokens.offset(0 as ::core::ffi::c_int as isize))
                                        .value,
                                    b"auto_override\0" as *const u8 as *const ::core::ffi::c_char,
                                ) != 0
                                {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"invalid flag '%s'\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*(*tokenizer)
                                            .tokens
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .value,
                                    );
                                    current_block = 8939572165788924813;
                                } else {
                                    if !((*tokenizer).count < 32 as int32_t) {
                                        ecs_assert_log_(
                                            7 as int32_t,
                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            1198 as int32_t,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        );
                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                    }
                                    '_c2rust_label_36: {
                                        if (*tokenizer).count < 32 as int32_t {
                                        } else {
                                            __assert_fail(
                                                b"tokenizer->count < (32)\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                1198 as ::core::ffi::c_uint,
                                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    };
                                    let fresh39 = (*tokenizer).count;
                                    (*tokenizer).count = (*tokenizer).count + 1;
                                    let mut t_25: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                                        as *mut ecs_token_t)
                                        .offset(fresh39 as isize)
                                        as *mut ecs_token_t;
                                    pos = flecs_token(parser, pos, t_25, false_0 != 0);
                                    if pos.is_null() {
                                        current_block = 8939572165788924813;
                                    } else {
                                        match (*t_25).kind as ::core::ffi::c_uint {
                                            40 => {
                                                pos = flecs_script_pair(
                                                    parser,
                                                    pos,
                                                    &raw mut component_first,
                                                    &raw mut component_second,
                                                );
                                                if pos.is_null() {
                                                    current_block = 8939572165788924813;
                                                } else {
                                                    current_block = 8631050617313284628;
                                                }
                                            }
                                            140 => {
                                                component_first = (*(*tokenizer)
                                                    .tokens
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                .value;
                                                current_block = 8631050617313284628;
                                            }
                                            _ => {
                                                if !(*t_25).value.is_null() {
                                                    ecs_parser_error_(
                                                        (*parser).name,
                                                        (*parser).code,
                                                        flecs_parser_errpos(
                                                            parser,
                                                            pos.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            ),
                                                        ),
                                                        b"unexpected %s'%s'\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        flecs_token_kind_str((*t_25).kind),
                                                        (*t_25).value,
                                                    );
                                                } else {
                                                    ecs_parser_error_(
                                                        (*parser).name,
                                                        (*parser).code,
                                                        flecs_parser_errpos(
                                                            parser,
                                                            pos.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            ),
                                                        ),
                                                        b"unexpected %s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        flecs_token_kind_str((*t_25).kind),
                                                    );
                                                }
                                                current_block = 8939572165788924813;
                                            }
                                        }
                                        match current_block {
                                            8939572165788924813 => {}
                                            _ => {
                                                let mut tag_0: *mut ecs_script_tag_t =
                                                    flecs_script_insert_pair_tag(
                                                        parser,
                                                        component_first,
                                                        component_second,
                                                    );
                                                (*tag_0).id.flag = ECS_AUTO_OVERRIDE;
                                                let mut lookahead_10: *const ::core::ffi::c_char =
                                                    ::core::ptr::null::<::core::ffi::c_char>();
                                                let mut lookahead_pos_10: *const ::core::ffi::c_char = pos;
                                                let mut lookahead_count_10: int32_t =
                                                    (*tokenizer).count;
                                                let mut lookahead_token_10: ecs_token_t =
                                                    ecs_token_t {
                                                        value: ::core::ptr::null::<
                                                            ::core::ffi::c_char,
                                                        >(
                                                        ),
                                                        kind: EcsTokEnd,
                                                    };
                                                let mut old_lh_token_cur_10: *const ::core::ffi::c_char = (*parser)
                                                    .token_cur;
                                                lookahead_10 = flecs_token(
                                                    parser,
                                                    pos,
                                                    &raw mut lookahead_token_10,
                                                    true_0 != 0,
                                                );
                                                if !lookahead_10.is_null() {
                                                    if !((*tokenizer).count < 32 as int32_t) {
                                                        ecs_assert_log_(
                                                            7 as int32_t,
                                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            1214 as int32_t,
                                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                                        );
                                                        ecs_os_api
                                                            .abort_
                                                            .expect("non-null function pointer")(
                                                        );
                                                    }
                                                    '_c2rust_label_37: {
                                                        if (*tokenizer).count < 32 as int32_t {
                                                        } else {
                                                            __assert_fail(
                                                                b"tokenizer->count < (32)\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                1214 as ::core::ffi::c_uint,
                                                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                            );
                                                        }
                                                    };
                                                    let fresh40 = (*tokenizer).count;
                                                    (*tokenizer).count = (*tokenizer).count + 1;
                                                    (*tokenizer).stack[fresh40 as usize] =
                                                        lookahead_token_10;
                                                    match lookahead_token_10.kind
                                                        as ::core::ffi::c_uint
                                                    {
                                                        58 => {
                                                            pos = lookahead_10;
                                                            (*parser).token_keep =
                                                                (*parser).token_cur;
                                                            let mut lookahead_11: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                                ::core::ffi::c_char,
                                                            >();
                                                            let mut lookahead_pos_11: *const ::core::ffi::c_char = pos;
                                                            let mut lookahead_count_11: int32_t =
                                                                (*tokenizer).count;
                                                            let mut lookahead_token_11: ecs_token_t = ecs_token_t {
                                                                value: ::core::ptr::null::<::core::ffi::c_char>(),
                                                                kind: EcsTokEnd,
                                                            };
                                                            let mut old_lh_token_cur_11: *const ::core::ffi::c_char = (*parser)
                                                                .token_cur;
                                                            lookahead_11 = flecs_token(
                                                                parser,
                                                                pos,
                                                                &raw mut lookahead_token_11,
                                                                1 as ::core::ffi::c_int != 0,
                                                            );
                                                            if !lookahead_11.is_null() {
                                                                if !((*tokenizer).count
                                                                    < 32 as int32_t)
                                                                {
                                                                    ecs_assert_log_(
                                                                        7 as int32_t,
                                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        1211 as int32_t,
                                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                                    );
                                                                    ecs_os_api.abort_.expect(
                                                                        "non-null function pointer",
                                                                    )(
                                                                    );
                                                                }
                                                                '_c2rust_label_38: {
                                                                    if (*tokenizer).count
                                                                        < 32 as int32_t
                                                                    {
                                                                    } else {
                                                                        __assert_fail(
                                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                                as *const ::core::ffi::c_char,
                                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            1211 as ::core::ffi::c_uint,
                                                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                        );
                                                                    }
                                                                };
                                                                let fresh41 = (*tokenizer).count;
                                                                (*tokenizer).count =
                                                                    (*tokenizer).count + 1;
                                                                (*tokenizer).stack
                                                                    [fresh41 as usize] =
                                                                    lookahead_token_11;
                                                                match lookahead_token_11.kind
                                                                    as ::core::ffi::c_uint
                                                                {
                                                                    123 => {
                                                                        current_block =
                                                                            10576676780660459648;
                                                                    }
                                                                    _ => {
                                                                        if pos <= lookahead_pos_11 {
                                                                            (*tokenizer).count =
                                                                                lookahead_count_11;
                                                                        }
                                                                        flecs_token_restore(
                                                                            parser,
                                                                            old_lh_token_cur_11,
                                                                        );
                                                                        ecs_parser_error_(
                                                                            (*parser).name,
                                                                            (*parser).code,
                                                                            flecs_parser_errpos(
                                                                                parser,
                                                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                            ),
                                                                            b"expected '{' after ':'\0" as *const u8
                                                                                as *const ::core::ffi::c_char,
                                                                        );
                                                                        current_block =
                                                                            8939572165788924813;
                                                                    }
                                                                }
                                                            } else {
                                                                current_block = 8939572165788924813;
                                                            }
                                                        }
                                                        _ => {
                                                            if pos <= lookahead_pos_10 {
                                                                (*tokenizer).count =
                                                                    lookahead_count_10;
                                                            }
                                                            flecs_token_restore(
                                                                parser,
                                                                old_lh_token_cur_10,
                                                            );
                                                            return pos;
                                                        }
                                                    }
                                                } else {
                                                    current_block = 8939572165788924813;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            58 => {
                                pos = lookahead_0;
                                (*parser).token_keep = (*parser).token_cur;
                                component_first =
                                    (*(*tokenizer).tokens.offset(0 as ::core::ffi::c_int as isize))
                                        .value;
                                let mut lookahead_14: *const ::core::ffi::c_char =
                                    ::core::ptr::null::<::core::ffi::c_char>();
                                let mut lookahead_pos_14: *const ::core::ffi::c_char = pos;
                                let mut lookahead_count_14: int32_t = (*tokenizer).count;
                                let mut lookahead_token_14: ecs_token_t = ecs_token_t {
                                    value: ::core::ptr::null::<::core::ffi::c_char>(),
                                    kind: EcsTokEnd,
                                };
                                let mut old_lh_token_cur_14: *const ::core::ffi::c_char =
                                    (*parser).token_cur;
                                lookahead_14 = flecs_token(
                                    parser,
                                    pos,
                                    &raw mut lookahead_token_14,
                                    true_0 != 0,
                                );
                                if !lookahead_14.is_null() {
                                    if !((*tokenizer).count < 32 as int32_t) {
                                        ecs_assert_log_(
                                            7 as int32_t,
                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            1257 as int32_t,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        );
                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                    }
                                    '_c2rust_label_42: {
                                        if (*tokenizer).count < 32 as int32_t {
                                        } else {
                                            __assert_fail(
                                                b"tokenizer->count < (32)\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                1257 as ::core::ffi::c_uint,
                                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    };
                                    let fresh45 = (*tokenizer).count;
                                    (*tokenizer).count = (*tokenizer).count + 1;
                                    (*tokenizer).stack[fresh45 as usize] = lookahead_token_14;
                                    match lookahead_token_14.kind as ::core::ffi::c_uint {
                                        91 => {
                                            current_block = 671299103530448733;
                                            match current_block {
                                                671299103530448733 => {
                                                    component_collection =
                                                        1 as ::core::ffi::c_int != 0;
                                                    current_block = 10576676780660459648;
                                                }
                                                _ => {
                                                    if pos <= lookahead_pos_14 {
                                                        (*tokenizer).count = lookahead_count_14;
                                                    }
                                                    flecs_token_restore(
                                                        parser,
                                                        old_lh_token_cur_14,
                                                    );
                                                    let mut is_inherit: bool = (*(*tokenizer)
                                                        .tokens
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .kind
                                                        as ::core::ffi::c_uint
                                                        == EcsTokString as ::core::ffi::c_int
                                                            as ::core::ffi::c_uint;
                                                    if !is_inherit {
                                                        let mut lookahead_15: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                            ::core::ffi::c_char,
                                                        >();
                                                        let mut lookahead_pos_15: *const ::core::ffi::c_char = pos;
                                                        let mut lookahead_count_15: int32_t =
                                                            (*tokenizer).count;
                                                        let mut lookahead_token_15: ecs_token_t =
                                                            ecs_token_t {
                                                                value: ::core::ptr::null::<
                                                                    ::core::ffi::c_char,
                                                                >(
                                                                ),
                                                                kind: EcsTokEnd,
                                                            };
                                                        let mut old_lh_token_cur_15: *const ::core::ffi::c_char = (*parser)
                                                            .token_cur;
                                                        lookahead_15 = flecs_token(
                                                            parser,
                                                            pos,
                                                            &raw mut lookahead_token_15,
                                                            true_0 != 0,
                                                        );
                                                        if !lookahead_15.is_null() {
                                                            if !((*tokenizer).count < 32 as int32_t)
                                                            {
                                                                ecs_assert_log_(
                                                                    7 as int32_t,
                                                                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                    1263 as int32_t,
                                                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                                                );
                                                                ecs_os_api.abort_.expect(
                                                                    "non-null function pointer",
                                                                )(
                                                                );
                                                            }
                                                            '_c2rust_label_43: {
                                                                if (*tokenizer).count
                                                                    < 32 as int32_t
                                                                {
                                                                } else {
                                                                    __assert_fail(
                                                                        b"tokenizer->count < (32)\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        1263 as ::core::ffi::c_uint,
                                                                        b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                }
                                                            };
                                                            let fresh46 = (*tokenizer).count;
                                                            (*tokenizer).count =
                                                                (*tokenizer).count + 1;
                                                            (*tokenizer).stack[fresh46 as usize] =
                                                                lookahead_token_15;
                                                            match lookahead_token_15.kind
                                                                as ::core::ffi::c_uint
                                                            {
                                                                140 => {
                                                                    let mut lookahead_start: *const ::core::ffi::c_char = pos;
                                                                    pos = lookahead_15;
                                                                    let mut lookahead_16: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                                        ::core::ffi::c_char,
                                                                    >();
                                                                    let mut lookahead_pos_16: *const ::core::ffi::c_char = pos;
                                                                    let mut lookahead_count_16: int32_t = (*tokenizer).count;
                                                                    let mut lookahead_token_16: ecs_token_t = ecs_token_t {
                                                                        value: ::core::ptr::null::<::core::ffi::c_char>(),
                                                                        kind: EcsTokEnd,
                                                                    };
                                                                    let mut old_lh_token_cur_16: *const ::core::ffi::c_char = (*parser)
                                                                        .token_cur;
                                                                    lookahead_16 = flecs_token(
                                                                        parser,
                                                                        pos,
                                                                        &raw mut lookahead_token_16,
                                                                        1 as ::core::ffi::c_int
                                                                            != 0,
                                                                    );
                                                                    if !lookahead_16.is_null() {
                                                                        if !((*tokenizer).count
                                                                            < 32 as int32_t)
                                                                        {
                                                                            ecs_assert_log_(
                                                                                7 as int32_t,
                                                                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                1263 as int32_t,
                                                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                                                            );
                                                                            ecs_os_api.abort_.expect("non-null function pointer")();
                                                                        }
                                                                        '_c2rust_label_44: {
                                                                            if (*tokenizer).count
                                                                                < 32 as int32_t
                                                                            {
                                                                            } else {
                                                                                __assert_fail(
                                                                                    b"tokenizer->count < (32)\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                    1263 as ::core::ffi::c_uint,
                                                                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                );
                                                                            }
                                                                        };
                                                                        let fresh47 =
                                                                            (*tokenizer).count;
                                                                        (*tokenizer).count =
                                                                            (*tokenizer).count + 1;
                                                                        (*tokenizer).stack
                                                                            [fresh47 as usize] =
                                                                            lookahead_token_16;
                                                                        match lookahead_token_16
                                                                            .kind
                                                                            as ::core::ffi::c_uint
                                                                        {
                                                                            123 | 44 => {
                                                                                pos =
                                                                                    lookahead_start;
                                                                                is_inherit = *(*(*tokenizer)
                                                                                    .tokens
                                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                                    .value
                                                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                                                    as ::core::ffi::c_int != '$' as i32;
                                                                            }
                                                                            _ => {}
                                                                        }
                                                                        if pos <= lookahead_pos_16 {
                                                                            (*tokenizer).count =
                                                                                lookahead_count_16;
                                                                        }
                                                                        flecs_token_restore(
                                                                            parser,
                                                                            old_lh_token_cur_16,
                                                                        );
                                                                        if pos == lookahead_15 {
                                                                            pos = lookahead_start;
                                                                        }
                                                                        current_block =
                                                                            4013454372660911652;
                                                                    } else {
                                                                        current_block =
                                                                            8939572165788924813;
                                                                    }
                                                                }
                                                                _ => {
                                                                    current_block =
                                                                        4013454372660911652;
                                                                }
                                                            }
                                                            match current_block {
                                                                8939572165788924813 => {}
                                                                _ => {
                                                                    if pos <= lookahead_pos_15 {
                                                                        (*tokenizer).count =
                                                                            lookahead_count_15;
                                                                    }
                                                                    flecs_token_restore(
                                                                        parser,
                                                                        old_lh_token_cur_15,
                                                                    );
                                                                    current_block =
                                                                        2167274615902506048;
                                                                }
                                                            }
                                                        } else {
                                                            current_block = 8939572165788924813;
                                                        }
                                                    } else {
                                                        current_block = 2167274615902506048;
                                                    }
                                                    match current_block {
                                                        8939572165788924813 => {}
                                                        _ => {
                                                            if !is_inherit {
                                                                current_block =
                                                                    10576676780660459648;
                                                            } else {
                                                                if !((*tokenizer).count
                                                                    < 32 as int32_t)
                                                                {
                                                                    ecs_assert_log_(
                                                                        7 as int32_t,
                                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        1293 as int32_t,
                                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                                    );
                                                                    ecs_os_api.abort_.expect(
                                                                        "non-null function pointer",
                                                                    )(
                                                                    );
                                                                }
                                                                '_c2rust_label_45: {
                                                                    if (*tokenizer).count
                                                                        < 32 as int32_t
                                                                    {
                                                                    } else {
                                                                        __assert_fail(
                                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                                as *const ::core::ffi::c_char,
                                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            1293 as ::core::ffi::c_uint,
                                                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                        );
                                                                    }
                                                                };
                                                                let fresh48 = (*tokenizer).count;
                                                                (*tokenizer).count =
                                                                    (*tokenizer).count + 1;
                                                                let mut t_27: *mut ecs_token_t =
                                                                    (&raw mut (*tokenizer).stack
                                                                        as *mut ecs_token_t)
                                                                        .offset(fresh48 as isize)
                                                                        as *mut ecs_token_t;
                                                                pos = flecs_token(
                                                                    parser,
                                                                    pos,
                                                                    t_27,
                                                                    false_0 != 0,
                                                                );
                                                                if pos.is_null() {
                                                                    current_block =
                                                                        8939572165788924813;
                                                                } else {
                                                                    match (*t_27).kind
                                                                        as ::core::ffi::c_uint
                                                                    {
                                                                        140 => {
                                                                            let mut entity: *mut ecs_script_entity_t = flecs_script_insert_entity(
                                                                                parser,
                                                                                (*(*tokenizer)
                                                                                    .tokens
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .value,
                                                                            );
                                                                            if !entity.is_null() {
                                                                                if strcmp(
                                                                                    (*(*tokenizer)
                                                                                        .tokens
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .value,
                                                                                    b"Prefab\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                ) == 0
                                                                                {
                                                                                    ecs_parser_warning_(
                                                                                        (*parser).name,
                                                                                        (*parser).code,
                                                                                        flecs_parser_errpos(
                                                                                            parser,
                                                                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                        ),
                                                                                        b"'%s : Prefab' creates a live instance, not a prefab; use 'prefab %s' instead\0"
                                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                                        (*(*tokenizer)
                                                                                            .tokens
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .value,
                                                                                        (*(*tokenizer)
                                                                                            .tokens
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .value,
                                                                                    );
                                                                                }
                                                                                pos = flecs_script_base_list(
                                                                                    parser,
                                                                                    entity,
                                                                                    (*(*tokenizer)
                                                                                        .tokens
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .value,
                                                                                    pos,
                                                                                );
                                                                                if !pos.is_null() {
                                                                                    if !((*tokenizer).count < 32 as int32_t) {
                                                                                        ecs_assert_log_(
                                                                                            7 as int32_t,
                                                                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                                                as *const ::core::ffi::c_char,
                                                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                                            1292 as int32_t,
                                                                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                                                                        );
                                                                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                                                                    }
                                                                                    '_c2rust_label_46: {
                                                                                        if (*tokenizer).count < 32 as int32_t {} else {
                                                                                            __assert_fail(
                                                                                                b"tokenizer->count < (32)\0" as *const u8
                                                                                                    as *const ::core::ffi::c_char,
                                                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                                1292 as ::core::ffi::c_uint,
                                                                                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                            );
                                                                                        }
                                                                                    };
                                                                                    let fresh49 = (*tokenizer).count;
                                                                                    (*tokenizer)
                                                                                        .count =
                                                                                        (*tokenizer)
                                                                                            .count
                                                                                            + 1;
                                                                                    let mut t_28: *mut ecs_token_t = (&raw mut (*tokenizer)
                                                                                        .stack as *mut ecs_token_t)
                                                                                        .offset(fresh49 as isize) as *mut ecs_token_t;
                                                                                    pos = flecs_token(
                                                                                        parser,
                                                                                        pos,
                                                                                        t_28,
                                                                                        0 as ::core::ffi::c_int != 0,
                                                                                    );
                                                                                    if !pos
                                                                                        .is_null()
                                                                                    {
                                                                                        match (*t_28).kind as ::core::ffi::c_uint {
                                                                                            123 => return flecs_script_entity_scope(parser, entity, pos),
                                                                                            _ => {
                                                                                                if !(*t_28).value.is_null() {
                                                                                                    ecs_parser_error_(
                                                                                                        (*parser).name,
                                                                                                        (*parser).code,
                                                                                                        flecs_parser_errpos(
                                                                                                            parser,
                                                                                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                                        ),
                                                                                                        b"unexpected %s'%s'\0" as *const u8
                                                                                                            as *const ::core::ffi::c_char,
                                                                                                        flecs_token_kind_str((*t_28).kind),
                                                                                                        (*t_28).value,
                                                                                                    );
                                                                                                } else {
                                                                                                    ecs_parser_error_(
                                                                                                        (*parser).name,
                                                                                                        (*parser).code,
                                                                                                        flecs_parser_errpos(
                                                                                                            parser,
                                                                                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                                        ),
                                                                                                        b"unexpected %s\0" as *const u8
                                                                                                            as *const ::core::ffi::c_char,
                                                                                                        flecs_token_kind_str((*t_28).kind),
                                                                                                    );
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                        _ => {
                                                                            if !(*t_27)
                                                                                .value
                                                                                .is_null()
                                                                            {
                                                                                ecs_parser_error_(
                                                                                    (*parser).name,
                                                                                    (*parser).code,
                                                                                    flecs_parser_errpos(
                                                                                        parser,
                                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                    ),
                                                                                    b"unexpected %s'%s'\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    flecs_token_kind_str((*t_27).kind),
                                                                                    (*t_27).value,
                                                                                );
                                                                            } else {
                                                                                ecs_parser_error_(
                                                                                    (*parser).name,
                                                                                    (*parser).code,
                                                                                    flecs_parser_errpos(
                                                                                        parser,
                                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                    ),
                                                                                    b"unexpected %s\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    flecs_token_kind_str((*t_27).kind),
                                                                                );
                                                                            }
                                                                        }
                                                                    }
                                                                    current_block =
                                                                        8939572165788924813;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        123 | 148 => {
                                            current_block = 10576676780660459648;
                                        }
                                        _ => {
                                            current_block = 10771577056827685507;
                                            match current_block {
                                                671299103530448733 => {
                                                    component_collection =
                                                        1 as ::core::ffi::c_int != 0;
                                                    current_block = 10576676780660459648;
                                                }
                                                _ => {
                                                    if pos <= lookahead_pos_14 {
                                                        (*tokenizer).count = lookahead_count_14;
                                                    }
                                                    flecs_token_restore(
                                                        parser,
                                                        old_lh_token_cur_14,
                                                    );
                                                    let mut is_inherit: bool = (*(*tokenizer)
                                                        .tokens
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .kind
                                                        as ::core::ffi::c_uint
                                                        == EcsTokString as ::core::ffi::c_int
                                                            as ::core::ffi::c_uint;
                                                    if !is_inherit {
                                                        let mut lookahead_15: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                            ::core::ffi::c_char,
                                                        >();
                                                        let mut lookahead_pos_15: *const ::core::ffi::c_char = pos;
                                                        let mut lookahead_count_15: int32_t =
                                                            (*tokenizer).count;
                                                        let mut lookahead_token_15: ecs_token_t =
                                                            ecs_token_t {
                                                                value: ::core::ptr::null::<
                                                                    ::core::ffi::c_char,
                                                                >(
                                                                ),
                                                                kind: EcsTokEnd,
                                                            };
                                                        let mut old_lh_token_cur_15: *const ::core::ffi::c_char = (*parser)
                                                            .token_cur;
                                                        lookahead_15 = flecs_token(
                                                            parser,
                                                            pos,
                                                            &raw mut lookahead_token_15,
                                                            true_0 != 0,
                                                        );
                                                        if !lookahead_15.is_null() {
                                                            if !((*tokenizer).count < 32 as int32_t)
                                                            {
                                                                ecs_assert_log_(
                                                                    7 as int32_t,
                                                                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                    1263 as int32_t,
                                                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                                                );
                                                                ecs_os_api.abort_.expect(
                                                                    "non-null function pointer",
                                                                )(
                                                                );
                                                            }
                                                            '_c2rust_label_43: {
                                                                if (*tokenizer).count
                                                                    < 32 as int32_t
                                                                {
                                                                } else {
                                                                    __assert_fail(
                                                                        b"tokenizer->count < (32)\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        1263 as ::core::ffi::c_uint,
                                                                        b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                }
                                                            };
                                                            let fresh46 = (*tokenizer).count;
                                                            (*tokenizer).count =
                                                                (*tokenizer).count + 1;
                                                            (*tokenizer).stack[fresh46 as usize] =
                                                                lookahead_token_15;
                                                            match lookahead_token_15.kind
                                                                as ::core::ffi::c_uint
                                                            {
                                                                140 => {
                                                                    let mut lookahead_start: *const ::core::ffi::c_char = pos;
                                                                    pos = lookahead_15;
                                                                    let mut lookahead_16: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                                        ::core::ffi::c_char,
                                                                    >();
                                                                    let mut lookahead_pos_16: *const ::core::ffi::c_char = pos;
                                                                    let mut lookahead_count_16: int32_t = (*tokenizer).count;
                                                                    let mut lookahead_token_16: ecs_token_t = ecs_token_t {
                                                                        value: ::core::ptr::null::<::core::ffi::c_char>(),
                                                                        kind: EcsTokEnd,
                                                                    };
                                                                    let mut old_lh_token_cur_16: *const ::core::ffi::c_char = (*parser)
                                                                        .token_cur;
                                                                    lookahead_16 = flecs_token(
                                                                        parser,
                                                                        pos,
                                                                        &raw mut lookahead_token_16,
                                                                        1 as ::core::ffi::c_int
                                                                            != 0,
                                                                    );
                                                                    if !lookahead_16.is_null() {
                                                                        if !((*tokenizer).count
                                                                            < 32 as int32_t)
                                                                        {
                                                                            ecs_assert_log_(
                                                                                7 as int32_t,
                                                                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                1263 as int32_t,
                                                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                                                            );
                                                                            ecs_os_api.abort_.expect("non-null function pointer")();
                                                                        }
                                                                        '_c2rust_label_44: {
                                                                            if (*tokenizer).count
                                                                                < 32 as int32_t
                                                                            {
                                                                            } else {
                                                                                __assert_fail(
                                                                                    b"tokenizer->count < (32)\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                    1263 as ::core::ffi::c_uint,
                                                                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                );
                                                                            }
                                                                        };
                                                                        let fresh47 =
                                                                            (*tokenizer).count;
                                                                        (*tokenizer).count =
                                                                            (*tokenizer).count + 1;
                                                                        (*tokenizer).stack
                                                                            [fresh47 as usize] =
                                                                            lookahead_token_16;
                                                                        match lookahead_token_16
                                                                            .kind
                                                                            as ::core::ffi::c_uint
                                                                        {
                                                                            123 | 44 => {
                                                                                pos =
                                                                                    lookahead_start;
                                                                                is_inherit = *(*(*tokenizer)
                                                                                    .tokens
                                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                                    .value
                                                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                                                    as ::core::ffi::c_int != '$' as i32;
                                                                            }
                                                                            _ => {}
                                                                        }
                                                                        if pos <= lookahead_pos_16 {
                                                                            (*tokenizer).count =
                                                                                lookahead_count_16;
                                                                        }
                                                                        flecs_token_restore(
                                                                            parser,
                                                                            old_lh_token_cur_16,
                                                                        );
                                                                        if pos == lookahead_15 {
                                                                            pos = lookahead_start;
                                                                        }
                                                                        current_block =
                                                                            4013454372660911652;
                                                                    } else {
                                                                        current_block =
                                                                            8939572165788924813;
                                                                    }
                                                                }
                                                                _ => {
                                                                    current_block =
                                                                        4013454372660911652;
                                                                }
                                                            }
                                                            match current_block {
                                                                8939572165788924813 => {}
                                                                _ => {
                                                                    if pos <= lookahead_pos_15 {
                                                                        (*tokenizer).count =
                                                                            lookahead_count_15;
                                                                    }
                                                                    flecs_token_restore(
                                                                        parser,
                                                                        old_lh_token_cur_15,
                                                                    );
                                                                    current_block =
                                                                        2167274615902506048;
                                                                }
                                                            }
                                                        } else {
                                                            current_block = 8939572165788924813;
                                                        }
                                                    } else {
                                                        current_block = 2167274615902506048;
                                                    }
                                                    match current_block {
                                                        8939572165788924813 => {}
                                                        _ => {
                                                            if !is_inherit {
                                                                current_block =
                                                                    10576676780660459648;
                                                            } else {
                                                                if !((*tokenizer).count
                                                                    < 32 as int32_t)
                                                                {
                                                                    ecs_assert_log_(
                                                                        7 as int32_t,
                                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        1293 as int32_t,
                                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                                    );
                                                                    ecs_os_api.abort_.expect(
                                                                        "non-null function pointer",
                                                                    )(
                                                                    );
                                                                }
                                                                '_c2rust_label_45: {
                                                                    if (*tokenizer).count
                                                                        < 32 as int32_t
                                                                    {
                                                                    } else {
                                                                        __assert_fail(
                                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                                as *const ::core::ffi::c_char,
                                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            1293 as ::core::ffi::c_uint,
                                                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                        );
                                                                    }
                                                                };
                                                                let fresh48 = (*tokenizer).count;
                                                                (*tokenizer).count =
                                                                    (*tokenizer).count + 1;
                                                                let mut t_27: *mut ecs_token_t =
                                                                    (&raw mut (*tokenizer).stack
                                                                        as *mut ecs_token_t)
                                                                        .offset(fresh48 as isize)
                                                                        as *mut ecs_token_t;
                                                                pos = flecs_token(
                                                                    parser,
                                                                    pos,
                                                                    t_27,
                                                                    false_0 != 0,
                                                                );
                                                                if pos.is_null() {
                                                                    current_block =
                                                                        8939572165788924813;
                                                                } else {
                                                                    match (*t_27).kind
                                                                        as ::core::ffi::c_uint
                                                                    {
                                                                        140 => {
                                                                            let mut entity: *mut ecs_script_entity_t = flecs_script_insert_entity(
                                                                                parser,
                                                                                (*(*tokenizer)
                                                                                    .tokens
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .value,
                                                                            );
                                                                            if !entity.is_null() {
                                                                                if strcmp(
                                                                                    (*(*tokenizer)
                                                                                        .tokens
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .value,
                                                                                    b"Prefab\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                ) == 0
                                                                                {
                                                                                    ecs_parser_warning_(
                                                                                        (*parser).name,
                                                                                        (*parser).code,
                                                                                        flecs_parser_errpos(
                                                                                            parser,
                                                                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                        ),
                                                                                        b"'%s : Prefab' creates a live instance, not a prefab; use 'prefab %s' instead\0"
                                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                                        (*(*tokenizer)
                                                                                            .tokens
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .value,
                                                                                        (*(*tokenizer)
                                                                                            .tokens
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .value,
                                                                                    );
                                                                                }
                                                                                pos = flecs_script_base_list(
                                                                                    parser,
                                                                                    entity,
                                                                                    (*(*tokenizer)
                                                                                        .tokens
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .value,
                                                                                    pos,
                                                                                );
                                                                                if !pos.is_null() {
                                                                                    if !((*tokenizer).count < 32 as int32_t) {
                                                                                        ecs_assert_log_(
                                                                                            7 as int32_t,
                                                                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                                                as *const ::core::ffi::c_char,
                                                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                                            1292 as int32_t,
                                                                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                                                                        );
                                                                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                                                                    }
                                                                                    '_c2rust_label_46: {
                                                                                        if (*tokenizer).count < 32 as int32_t {} else {
                                                                                            __assert_fail(
                                                                                                b"tokenizer->count < (32)\0" as *const u8
                                                                                                    as *const ::core::ffi::c_char,
                                                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                                1292 as ::core::ffi::c_uint,
                                                                                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                            );
                                                                                        }
                                                                                    };
                                                                                    let fresh49 = (*tokenizer).count;
                                                                                    (*tokenizer)
                                                                                        .count =
                                                                                        (*tokenizer)
                                                                                            .count
                                                                                            + 1;
                                                                                    let mut t_28: *mut ecs_token_t = (&raw mut (*tokenizer)
                                                                                        .stack as *mut ecs_token_t)
                                                                                        .offset(fresh49 as isize) as *mut ecs_token_t;
                                                                                    pos = flecs_token(
                                                                                        parser,
                                                                                        pos,
                                                                                        t_28,
                                                                                        0 as ::core::ffi::c_int != 0,
                                                                                    );
                                                                                    if !pos
                                                                                        .is_null()
                                                                                    {
                                                                                        match (*t_28).kind as ::core::ffi::c_uint {
                                                                                            123 => return flecs_script_entity_scope(parser, entity, pos),
                                                                                            _ => {
                                                                                                if !(*t_28).value.is_null() {
                                                                                                    ecs_parser_error_(
                                                                                                        (*parser).name,
                                                                                                        (*parser).code,
                                                                                                        flecs_parser_errpos(
                                                                                                            parser,
                                                                                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                                        ),
                                                                                                        b"unexpected %s'%s'\0" as *const u8
                                                                                                            as *const ::core::ffi::c_char,
                                                                                                        flecs_token_kind_str((*t_28).kind),
                                                                                                        (*t_28).value,
                                                                                                    );
                                                                                                } else {
                                                                                                    ecs_parser_error_(
                                                                                                        (*parser).name,
                                                                                                        (*parser).code,
                                                                                                        flecs_parser_errpos(
                                                                                                            parser,
                                                                                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                                        ),
                                                                                                        b"unexpected %s\0" as *const u8
                                                                                                            as *const ::core::ffi::c_char,
                                                                                                        flecs_token_kind_str((*t_28).kind),
                                                                                                    );
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                        _ => {
                                                                            if !(*t_27)
                                                                                .value
                                                                                .is_null()
                                                                            {
                                                                                ecs_parser_error_(
                                                                                    (*parser).name,
                                                                                    (*parser).code,
                                                                                    flecs_parser_errpos(
                                                                                        parser,
                                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                    ),
                                                                                    b"unexpected %s'%s'\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    flecs_token_kind_str((*t_27).kind),
                                                                                    (*t_27).value,
                                                                                );
                                                                            } else {
                                                                                ecs_parser_error_(
                                                                                    (*parser).name,
                                                                                    (*parser).code,
                                                                                    flecs_parser_errpos(
                                                                                        parser,
                                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                    ),
                                                                                    b"unexpected %s\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    flecs_token_kind_str((*t_27).kind),
                                                                                );
                                                                            }
                                                                        }
                                                                    }
                                                                    current_block =
                                                                        8939572165788924813;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    current_block = 8939572165788924813;
                                }
                            }
                            91 => {
                                pos = lookahead_0;
                                (*parser).token_keep = (*parser).token_cur;
                                component_first =
                                    (*(*tokenizer).tokens.offset(0 as ::core::ffi::c_int as isize))
                                        .value;
                                let mut lookahead_12: *const ::core::ffi::c_char =
                                    ::core::ptr::null::<::core::ffi::c_char>();
                                let mut lookahead_pos_12: *const ::core::ffi::c_char = pos;
                                let mut lookahead_count_12: int32_t = (*tokenizer).count;
                                let mut lookahead_token_12: ecs_token_t = ecs_token_t {
                                    value: ::core::ptr::null::<::core::ffi::c_char>(),
                                    kind: EcsTokEnd,
                                };
                                let mut old_lh_token_cur_12: *const ::core::ffi::c_char =
                                    (*parser).token_cur;
                                lookahead_12 = flecs_token(
                                    parser,
                                    pos,
                                    &raw mut lookahead_token_12,
                                    true_0 != 0,
                                );
                                if !lookahead_12.is_null() {
                                    if !((*tokenizer).count < 32 as int32_t) {
                                        ecs_assert_log_(
                                            7 as int32_t,
                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            1230 as int32_t,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        );
                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                    }
                                    '_c2rust_label_39: {
                                        if (*tokenizer).count < 32 as int32_t {
                                        } else {
                                            __assert_fail(
                                                b"tokenizer->count < (32)\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                1230 as ::core::ffi::c_uint,
                                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    };
                                    let fresh42 = (*tokenizer).count;
                                    (*tokenizer).count = (*tokenizer).count + 1;
                                    (*tokenizer).stack[fresh42 as usize] = lookahead_token_12;
                                    match lookahead_token_12.kind as ::core::ffi::c_uint {
                                        125 | 93 | 59 | 10 | 0 => {
                                            ecs_parser_error_(
                                                (*parser).name,
                                                (*parser).code,
                                                flecs_parser_errpos(
                                                    parser,
                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                ),
                                                b"expected index expression after '%s['\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                                component_first,
                                            );
                                            current_block = 8939572165788924813;
                                        }
                                        _ => {
                                            if pos <= lookahead_pos_12 {
                                                (*tokenizer).count = lookahead_count_12;
                                            }
                                            flecs_token_restore(parser, old_lh_token_cur_12);
                                            let mut EXPR_2: *mut ecs_expr_node_t =
                                                ::core::ptr::null_mut::<ecs_expr_node_t>();
                                            let mut expr_significant_newline_2: bool =
                                                (*parser).significant_newline;
                                            (*parser).significant_newline = false_0 != 0;
                                            (*parser).expr_pos = pos;
                                            pos = flecs_script_parse_expr(
                                                parser,
                                                pos,
                                                EcsTokEnd,
                                                &raw mut EXPR_2,
                                            );
                                            if pos.is_null() {
                                                current_block = 8939572165788924813;
                                            } else {
                                                (*parser).significant_newline =
                                                    expr_significant_newline_2;
                                                (*parser).expr_end = pos;
                                                component_index = EXPR_2;
                                                if !((*tokenizer).count < 32 as int32_t) {
                                                    ecs_assert_log_(
                                                        7 as int32_t,
                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        1244 as int32_t,
                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                    );
                                                    ecs_os_api
                                                        .abort_
                                                        .expect("non-null function pointer")(
                                                    );
                                                }
                                                '_c2rust_label_40: {
                                                    if (*tokenizer).count < 32 as int32_t {
                                                    } else {
                                                        __assert_fail(
                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            1244 as ::core::ffi::c_uint,
                                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                };
                                                let fresh43 = (*tokenizer).count;
                                                (*tokenizer).count = (*tokenizer).count + 1;
                                                let mut t_26: *mut ecs_token_t =
                                                    (&raw mut (*tokenizer).stack
                                                        as *mut ecs_token_t)
                                                        .offset(fresh43 as isize)
                                                        as *mut ecs_token_t;
                                                pos = flecs_token(parser, pos, t_26, false_0 != 0);
                                                if pos.is_null() {
                                                    current_block = 8939572165788924813;
                                                } else {
                                                    match (*t_26).kind as ::core::ffi::c_uint {
                                                        93 => {
                                                            let mut lookahead_13: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                                ::core::ffi::c_char,
                                                            >();
                                                            let mut lookahead_pos_13: *const ::core::ffi::c_char = pos;
                                                            let mut lookahead_count_13: int32_t =
                                                                (*tokenizer).count;
                                                            let mut lookahead_token_13: ecs_token_t = ecs_token_t {
                                                                value: ::core::ptr::null::<::core::ffi::c_char>(),
                                                                kind: EcsTokEnd,
                                                            };
                                                            let mut old_lh_token_cur_13: *const ::core::ffi::c_char = (*parser)
                                                                .token_cur;
                                                            lookahead_13 = flecs_token(
                                                                parser,
                                                                pos,
                                                                &raw mut lookahead_token_13,
                                                                1 as ::core::ffi::c_int != 0,
                                                            );
                                                            if !lookahead_13.is_null() {
                                                                if !((*tokenizer).count
                                                                    < 32 as int32_t)
                                                                {
                                                                    ecs_assert_log_(
                                                                        7 as int32_t,
                                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        1241 as int32_t,
                                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                                    );
                                                                    ecs_os_api.abort_.expect(
                                                                        "non-null function pointer",
                                                                    )(
                                                                    );
                                                                }
                                                                '_c2rust_label_41: {
                                                                    if (*tokenizer).count
                                                                        < 32 as int32_t
                                                                    {
                                                                    } else {
                                                                        __assert_fail(
                                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                                as *const ::core::ffi::c_char,
                                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            1241 as ::core::ffi::c_uint,
                                                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                        );
                                                                    }
                                                                };
                                                                let fresh44 = (*tokenizer).count;
                                                                (*tokenizer).count =
                                                                    (*tokenizer).count + 1;
                                                                (*tokenizer).stack
                                                                    [fresh44 as usize] =
                                                                    lookahead_token_13;
                                                                match lookahead_token_13.kind
                                                                    as ::core::ffi::c_uint
                                                                {
                                                                    58 => {
                                                                        pos = lookahead_13;
                                                                        (*parser).token_keep =
                                                                            (*parser).token_cur;
                                                                        current_block =
                                                                            10576676780660459648;
                                                                    }
                                                                    _ => {
                                                                        if pos <= lookahead_pos_13 {
                                                                            (*tokenizer).count =
                                                                                lookahead_count_13;
                                                                        }
                                                                        flecs_token_restore(
                                                                            parser,
                                                                            old_lh_token_cur_13,
                                                                        );
                                                                        current_block =
                                                                            16252628208356625456;
                                                                    }
                                                                }
                                                            } else {
                                                                current_block = 8939572165788924813;
                                                            }
                                                        }
                                                        _ => {
                                                            if !(*t_26).value.is_null() {
                                                                ecs_parser_error_(
                                                                    (*parser).name,
                                                                    (*parser).code,
                                                                    flecs_parser_errpos(
                                                                        parser,
                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                    ),
                                                                    b"unexpected %s'%s'\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    flecs_token_kind_str((*t_26).kind),
                                                                    (*t_26).value,
                                                                );
                                                            } else {
                                                                ecs_parser_error_(
                                                                    (*parser).name,
                                                                    (*parser).code,
                                                                    flecs_parser_errpos(
                                                                        parser,
                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                    ),
                                                                    b"unexpected %s\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    flecs_token_kind_str((*t_26).kind),
                                                                );
                                                            }
                                                            current_block = 8939572165788924813;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    current_block = 8939572165788924813;
                                }
                            }
                            40 => {
                                pos = lookahead_0;
                                (*parser).token_keep = (*parser).token_cur;
                                return flecs_script_paren_expr(
                                    parser,
                                    (*(*tokenizer).tokens.offset(0 as ::core::ffi::c_int as isize))
                                        .value,
                                    flecs_script_insert_entity(
                                        parser,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    ),
                                    pos,
                                );
                            }
                            61 => {
                                pos = lookahead_0;
                                (*parser).token_keep = (*parser).token_cur;
                                if !(*parser).async_scope {
                                    component_first = (*(*tokenizer)
                                        .tokens
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .value;
                                    component_partial = true_0 != 0;
                                    current_block = 1300462363407293231;
                                } else {
                                    let mut stmt_2: *mut ecs_script_assign_t =
                                        flecs_script_insert_assign(
                                            parser,
                                            (*(*tokenizer)
                                                .tokens
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .value,
                                        );
                                    let mut EXPR_1: *mut ecs_expr_node_t =
                                        ::core::ptr::null_mut::<ecs_expr_node_t>();
                                    let mut expr_significant_newline_1: bool =
                                        (*parser).significant_newline;
                                    (*parser).significant_newline = false_0 != 0;
                                    (*parser).expr_pos = pos;
                                    pos = flecs_script_parse_expr(
                                        parser,
                                        pos,
                                        EcsTokEnd,
                                        &raw mut EXPR_1,
                                    );
                                    if pos.is_null() {
                                        current_block = 8939572165788924813;
                                    } else {
                                        (*parser).significant_newline = expr_significant_newline_1;
                                        (*parser).expr_end = pos;
                                        (*stmt_2).expr = EXPR_1;
                                        return pos;
                                    }
                                }
                            }
                            140 | 141 => {
                                pos = lookahead_0;
                                (*parser).token_keep = (*parser).token_cur;
                                let mut entity_0: *mut ecs_script_entity_t =
                                    flecs_script_insert_entity(
                                        parser,
                                        (*(*tokenizer)
                                            .tokens
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .value,
                                    );
                                if entity_0.is_null() {
                                    current_block = 8939572165788924813;
                                } else {
                                    (*entity_0).kind = (*(*tokenizer)
                                        .tokens
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .value;
                                    let mut lookahead_17: *const ::core::ffi::c_char =
                                        ::core::ptr::null::<::core::ffi::c_char>();
                                    let mut lookahead_pos_17: *const ::core::ffi::c_char = pos;
                                    let mut lookahead_count_17: int32_t = (*tokenizer).count;
                                    let mut lookahead_token_17: ecs_token_t = ecs_token_t {
                                        value: ::core::ptr::null::<::core::ffi::c_char>(),
                                        kind: EcsTokEnd,
                                    };
                                    let mut old_lh_token_cur_17: *const ::core::ffi::c_char =
                                        (*parser).token_cur;
                                    lookahead_17 = flecs_token(
                                        parser,
                                        pos,
                                        &raw mut lookahead_token_17,
                                        true_0 != 0,
                                    );
                                    if !lookahead_17.is_null() {
                                        if !((*tokenizer).count < 32 as int32_t) {
                                            ecs_assert_log_(
                                                7 as int32_t,
                                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                1318 as int32_t,
                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                            );
                                            ecs_os_api.abort_.expect("non-null function pointer")();
                                        }
                                        '_c2rust_label_47: {
                                            if (*tokenizer).count < 32 as int32_t {
                                            } else {
                                                __assert_fail(
                                                    b"tokenizer->count < (32)\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    1318 as ::core::ffi::c_uint,
                                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                );
                                            }
                                        };
                                        let fresh50 = (*tokenizer).count;
                                        (*tokenizer).count = (*tokenizer).count + 1;
                                        (*tokenizer).stack[fresh50 as usize] = lookahead_token_17;
                                        match lookahead_token_17.kind as ::core::ffi::c_uint {
                                            58 => {
                                                pos = lookahead_17;
                                                (*parser).token_keep = (*parser).token_cur;
                                                if !((*tokenizer).count < 32 as int32_t) {
                                                    ecs_assert_log_(
                                                        7 as int32_t,
                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        1317 as int32_t,
                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                    );
                                                    ecs_os_api
                                                        .abort_
                                                        .expect("non-null function pointer")(
                                                    );
                                                }
                                                '_c2rust_label_48: {
                                                    if (*tokenizer).count < 32 as int32_t {
                                                    } else {
                                                        __assert_fail(
                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            1317 as ::core::ffi::c_uint,
                                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                };
                                                let fresh51 = (*tokenizer).count;
                                                (*tokenizer).count = (*tokenizer).count + 1;
                                                let mut t_29: *mut ecs_token_t =
                                                    (&raw mut (*tokenizer).stack
                                                        as *mut ecs_token_t)
                                                        .offset(fresh51 as isize)
                                                        as *mut ecs_token_t;
                                                pos = flecs_token(
                                                    parser,
                                                    pos,
                                                    t_29,
                                                    0 as ::core::ffi::c_int != 0,
                                                );
                                                if pos.is_null() {
                                                    current_block = 8939572165788924813;
                                                } else {
                                                    match (*t_29).kind as ::core::ffi::c_uint {
                                                        140 => {
                                                            pos = flecs_script_base_list(
                                                                parser,
                                                                entity_0,
                                                                (*(*tokenizer).tokens.offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .value,
                                                                pos,
                                                            );
                                                            if pos.is_null() {
                                                                current_block = 8939572165788924813;
                                                            } else {
                                                                current_block = 1795244607339817274;
                                                            }
                                                        }
                                                        _ => {
                                                            if !(*t_29).value.is_null() {
                                                                ecs_parser_error_(
                                                                    (*parser).name,
                                                                    (*parser).code,
                                                                    flecs_parser_errpos(
                                                                        parser,
                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                    ),
                                                                    b"unexpected %s'%s'\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    flecs_token_kind_str((*t_29).kind),
                                                                    (*t_29).value,
                                                                );
                                                            } else {
                                                                ecs_parser_error_(
                                                                    (*parser).name,
                                                                    (*parser).code,
                                                                    flecs_parser_errpos(
                                                                        parser,
                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                    ),
                                                                    b"unexpected %s\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    flecs_token_kind_str((*t_29).kind),
                                                                );
                                                            }
                                                            current_block = 8939572165788924813;
                                                        }
                                                    }
                                                }
                                            }
                                            _ => {
                                                if pos <= lookahead_pos_17 {
                                                    (*tokenizer).count = lookahead_count_17;
                                                }
                                                flecs_token_restore(parser, old_lh_token_cur_17);
                                                current_block = 1795244607339817274;
                                            }
                                        }
                                        match current_block {
                                            8939572165788924813 => {}
                                            _ => {
                                                let mut lookahead_18: *const ::core::ffi::c_char =
                                                    ::core::ptr::null::<::core::ffi::c_char>();
                                                let mut lookahead_pos_18: *const ::core::ffi::c_char = pos;
                                                let mut lookahead_count_18: int32_t =
                                                    (*tokenizer).count;
                                                let mut lookahead_token_18: ecs_token_t =
                                                    ecs_token_t {
                                                        value: ::core::ptr::null::<
                                                            ::core::ffi::c_char,
                                                        >(
                                                        ),
                                                        kind: EcsTokEnd,
                                                    };
                                                let mut old_lh_token_cur_18: *const ::core::ffi::c_char = (*parser)
                                                    .token_cur;
                                                lookahead_18 = flecs_token(
                                                    parser,
                                                    pos,
                                                    &raw mut lookahead_token_18,
                                                    true_0 != 0,
                                                );
                                                if !lookahead_18.is_null() {
                                                    if !((*tokenizer).count < 32 as int32_t) {
                                                        ecs_assert_log_(
                                                            7 as int32_t,
                                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            1325 as int32_t,
                                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                                        );
                                                        ecs_os_api
                                                            .abort_
                                                            .expect("non-null function pointer")(
                                                        );
                                                    }
                                                    '_c2rust_label_49: {
                                                        if (*tokenizer).count < 32 as int32_t {
                                                        } else {
                                                            __assert_fail(
                                                                b"tokenizer->count < (32)\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                1325 as ::core::ffi::c_uint,
                                                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                            );
                                                        }
                                                    };
                                                    let fresh52 = (*tokenizer).count;
                                                    (*tokenizer).count = (*tokenizer).count + 1;
                                                    (*tokenizer).stack[fresh52 as usize] =
                                                        lookahead_token_18;
                                                    match lookahead_token_18.kind
                                                        as ::core::ffi::c_uint
                                                    {
                                                        40 => {
                                                            pos = lookahead_18;
                                                            (*parser).token_keep =
                                                                (*parser).token_cur;
                                                            return flecs_script_paren_expr(
                                                                parser,
                                                                (*(*tokenizer).tokens.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .value,
                                                                entity_0,
                                                                pos,
                                                            );
                                                        }
                                                        _ => {}
                                                    }
                                                    if pos <= lookahead_pos_18 {
                                                        (*tokenizer).count = lookahead_count_18;
                                                    }
                                                    flecs_token_restore(
                                                        parser,
                                                        old_lh_token_cur_18,
                                                    );
                                                    let mut stmt_end_3: *const ::core::ffi::c_char =
                                                        pos;
                                                    pos = flecs_parser_skip_newlines(parser, pos);
                                                    let mut lookahead_19: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                        ::core::ffi::c_char,
                                                    >();
                                                    let mut lookahead_pos_19: *const ::core::ffi::c_char = pos;
                                                    let mut lookahead_count_19: int32_t =
                                                        (*tokenizer).count;
                                                    let mut lookahead_token_19: ecs_token_t =
                                                        ecs_token_t {
                                                            value: ::core::ptr::null::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            kind: EcsTokEnd,
                                                        };
                                                    let mut old_lh_token_cur_19: *const ::core::ffi::c_char = (*parser)
                                                        .token_cur;
                                                    lookahead_19 = flecs_token(
                                                        parser,
                                                        pos,
                                                        &raw mut lookahead_token_19,
                                                        true_0 != 0,
                                                    );
                                                    if !lookahead_19.is_null() {
                                                        if !((*tokenizer).count < 32 as int32_t) {
                                                            ecs_assert_log_(
                                                                7 as int32_t,
                                                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                1332 as int32_t,
                                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                                            );
                                                            ecs_os_api.abort_.expect(
                                                                "non-null function pointer",
                                                            )(
                                                            );
                                                        }
                                                        '_c2rust_label_50: {
                                                            if (*tokenizer).count < 32 as int32_t {
                                                            } else {
                                                                __assert_fail(
                                                                    b"tokenizer->count < (32)\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                    1332 as ::core::ffi::c_uint,
                                                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                );
                                                            }
                                                        };
                                                        let fresh53 = (*tokenizer).count;
                                                        (*tokenizer).count = (*tokenizer).count + 1;
                                                        (*tokenizer).stack[fresh53 as usize] =
                                                            lookahead_token_19;
                                                        match lookahead_token_19.kind
                                                            as ::core::ffi::c_uint
                                                        {
                                                            123 => {
                                                                pos = lookahead_19;
                                                                (*parser).token_keep =
                                                                    (*parser).token_cur;
                                                                return flecs_script_entity_scope(
                                                                    parser, entity_0, pos,
                                                                );
                                                            }
                                                            _ => {}
                                                        }
                                                        if pos <= lookahead_pos_19 {
                                                            (*tokenizer).count = lookahead_count_19;
                                                        }
                                                        flecs_token_restore(
                                                            parser,
                                                            old_lh_token_cur_19,
                                                        );
                                                        pos = stmt_end_3;
                                                        return pos;
                                                    } else {
                                                        current_block = 8939572165788924813;
                                                    }
                                                } else {
                                                    current_block = 8939572165788924813;
                                                }
                                            }
                                        }
                                    } else {
                                        current_block = 8939572165788924813;
                                    }
                                }
                            }
                            _ => {
                                if pos <= lookahead_pos_0 {
                                    (*tokenizer).count = lookahead_count_0;
                                }
                                flecs_token_restore(parser, old_lh_token_cur_0);
                                let mut stmt_end: *const ::core::ffi::c_char = pos;
                                pos = flecs_parser_skip_newlines(parser, pos);
                                let mut lookahead_1: *const ::core::ffi::c_char =
                                    ::core::ptr::null::<::core::ffi::c_char>();
                                let mut lookahead_pos_1: *const ::core::ffi::c_char = pos;
                                let mut lookahead_count_1: int32_t = (*tokenizer).count;
                                let mut lookahead_token_1: ecs_token_t = ecs_token_t {
                                    value: ::core::ptr::null::<::core::ffi::c_char>(),
                                    kind: EcsTokEnd,
                                };
                                let mut old_lh_token_cur_1: *const ::core::ffi::c_char =
                                    (*parser).token_cur;
                                lookahead_1 = flecs_token(
                                    parser,
                                    pos,
                                    &raw mut lookahead_token_1,
                                    true_0 != 0,
                                );
                                if !lookahead_1.is_null() {
                                    if !((*tokenizer).count < 32 as int32_t) {
                                        ecs_assert_log_(
                                            7 as int32_t,
                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            766 as int32_t,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        );
                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                    }
                                    '_c2rust_label_2: {
                                        if (*tokenizer).count < 32 as int32_t {
                                        } else {
                                            __assert_fail(
                                                b"tokenizer->count < (32)\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                766 as ::core::ffi::c_uint,
                                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    };
                                    let fresh4 = (*tokenizer).count;
                                    (*tokenizer).count = (*tokenizer).count + 1;
                                    (*tokenizer).stack[fresh4 as usize] = lookahead_token_1;
                                    match lookahead_token_1.kind as ::core::ffi::c_uint {
                                        123 => {
                                            pos = lookahead_1;
                                            (*parser).token_keep = (*parser).token_cur;
                                            return flecs_script_entity_scope(
                                                parser,
                                                flecs_script_insert_entity(
                                                    parser,
                                                    (*(*tokenizer)
                                                        .tokens
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .value,
                                                ),
                                                pos,
                                            );
                                        }
                                        _ => {}
                                    }
                                    if pos <= lookahead_pos_1 {
                                        (*tokenizer).count = lookahead_count_1;
                                    }
                                    flecs_token_restore(parser, old_lh_token_cur_1);
                                    pos = stmt_end;
                                    current_block = 16252628208356625456;
                                } else {
                                    current_block = 8939572165788924813;
                                }
                            }
                        }
                        match current_block {
                            8939572165788924813 => {}
                            10576676780660459648 => {}
                            1300462363407293231 => {}
                            _ => {
                                let mut tag: *mut ecs_script_tag_t = flecs_script_insert_tag(
                                    parser,
                                    (*(*tokenizer).tokens.offset(0 as ::core::ffi::c_int as isize))
                                        .value,
                                );
                                (*tag).id.index_expr = component_index;
                                return pos;
                            }
                        }
                    } else {
                        current_block = 8939572165788924813;
                    }
                }
                123 => {
                    return flecs_script_entity_scope(
                        parser,
                        flecs_script_insert_entity(
                            parser,
                            b"_\0" as *const u8 as *const ::core::ffi::c_char,
                        ),
                        pos,
                    );
                }
                40 => {
                    pos = flecs_script_pair(
                        parser,
                        pos,
                        &raw mut component_first,
                        &raw mut component_second,
                    );
                    if pos.is_null() {
                        current_block = 8939572165788924813;
                    } else {
                        let mut lookahead_7: *const ::core::ffi::c_char =
                            ::core::ptr::null::<::core::ffi::c_char>();
                        let mut lookahead_pos_7: *const ::core::ffi::c_char = pos;
                        let mut lookahead_count_7: int32_t = (*tokenizer).count;
                        let mut lookahead_token_7: ecs_token_t = ecs_token_t {
                            value: ::core::ptr::null::<::core::ffi::c_char>(),
                            kind: EcsTokEnd,
                        };
                        let mut old_lh_token_cur_7: *const ::core::ffi::c_char =
                            (*parser).token_cur;
                        lookahead_7 =
                            flecs_token(parser, pos, &raw mut lookahead_token_7, true_0 != 0);
                        if !lookahead_7.is_null() {
                            if !((*tokenizer).count < 32 as int32_t) {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    1159 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label_33: {
                                if (*tokenizer).count < 32 as int32_t {
                                } else {
                                    __assert_fail(
                                        b"tokenizer->count < (32)\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        1159 as ::core::ffi::c_uint,
                                        b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            let fresh36 = (*tokenizer).count;
                            (*tokenizer).count = (*tokenizer).count + 1;
                            (*tokenizer).stack[fresh36 as usize] = lookahead_token_7;
                            match lookahead_token_7.kind as ::core::ffi::c_uint {
                                58 => {
                                    pos = lookahead_7;
                                    (*parser).token_keep = (*parser).token_cur;
                                    current_block = 10576676780660459648;
                                }
                                _ => {
                                    if pos <= lookahead_pos_7 {
                                        (*tokenizer).count = lookahead_count_7;
                                    }
                                    flecs_token_restore(parser, old_lh_token_cur_7);
                                    let mut lookahead_8: *const ::core::ffi::c_char =
                                        ::core::ptr::null::<::core::ffi::c_char>();
                                    let mut lookahead_pos_8: *const ::core::ffi::c_char = pos;
                                    let mut lookahead_count_8: int32_t = (*tokenizer).count;
                                    let mut lookahead_token_8: ecs_token_t = ecs_token_t {
                                        value: ::core::ptr::null::<::core::ffi::c_char>(),
                                        kind: EcsTokEnd,
                                    };
                                    let mut old_lh_token_cur_8: *const ::core::ffi::c_char =
                                        (*parser).token_cur;
                                    lookahead_8 = flecs_token(
                                        parser,
                                        pos,
                                        &raw mut lookahead_token_8,
                                        true_0 != 0,
                                    );
                                    if !lookahead_8.is_null() {
                                        if !((*tokenizer).count < 32 as int32_t) {
                                            ecs_assert_log_(
                                                7 as int32_t,
                                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                1166 as int32_t,
                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                            );
                                            ecs_os_api.abort_.expect("non-null function pointer")();
                                        }
                                        '_c2rust_label_34: {
                                            if (*tokenizer).count < 32 as int32_t {
                                            } else {
                                                __assert_fail(
                                                    b"tokenizer->count < (32)\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    1166 as ::core::ffi::c_uint,
                                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                );
                                            }
                                        };
                                        let fresh37 = (*tokenizer).count;
                                        (*tokenizer).count = (*tokenizer).count + 1;
                                        (*tokenizer).stack[fresh37 as usize] = lookahead_token_8;
                                        match lookahead_token_8.kind as ::core::ffi::c_uint {
                                            61 => {
                                                pos = lookahead_8;
                                                (*parser).token_keep = (*parser).token_cur;
                                                component_partial = 1 as ::core::ffi::c_int != 0;
                                                current_block = 1300462363407293231;
                                            }
                                            _ => {
                                                if pos <= lookahead_pos_8 {
                                                    (*tokenizer).count = lookahead_count_8;
                                                }
                                                flecs_token_restore(parser, old_lh_token_cur_8);
                                                let mut stmt_end_2: *const ::core::ffi::c_char =
                                                    pos;
                                                pos = flecs_parser_skip_newlines(parser, pos);
                                                let mut lookahead_9: *const ::core::ffi::c_char =
                                                    ::core::ptr::null::<::core::ffi::c_char>();
                                                let mut lookahead_pos_9: *const ::core::ffi::c_char = pos;
                                                let mut lookahead_count_9: int32_t =
                                                    (*tokenizer).count;
                                                let mut lookahead_token_9: ecs_token_t =
                                                    ecs_token_t {
                                                        value: ::core::ptr::null::<
                                                            ::core::ffi::c_char,
                                                        >(
                                                        ),
                                                        kind: EcsTokEnd,
                                                    };
                                                let mut old_lh_token_cur_9: *const ::core::ffi::c_char = (*parser)
                                                    .token_cur;
                                                lookahead_9 = flecs_token(
                                                    parser,
                                                    pos,
                                                    &raw mut lookahead_token_9,
                                                    true_0 != 0,
                                                );
                                                if !lookahead_9.is_null() {
                                                    if !((*tokenizer).count < 32 as int32_t) {
                                                        ecs_assert_log_(
                                                            7 as int32_t,
                                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            1174 as int32_t,
                                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                                        );
                                                        ecs_os_api
                                                            .abort_
                                                            .expect("non-null function pointer")(
                                                        );
                                                    }
                                                    '_c2rust_label_35: {
                                                        if (*tokenizer).count < 32 as int32_t {
                                                        } else {
                                                            __assert_fail(
                                                                b"tokenizer->count < (32)\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                1174 as ::core::ffi::c_uint,
                                                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                            );
                                                        }
                                                    };
                                                    let fresh38 = (*tokenizer).count;
                                                    (*tokenizer).count = (*tokenizer).count + 1;
                                                    (*tokenizer).stack[fresh38 as usize] =
                                                        lookahead_token_9;
                                                    match lookahead_token_9.kind
                                                        as ::core::ffi::c_uint
                                                    {
                                                        123 => {
                                                            pos = lookahead_9;
                                                            (*parser).token_keep =
                                                                (*parser).token_cur;
                                                            let mut ps: *mut ecs_script_pair_scope_t = flecs_script_insert_pair_scope(
                                                                parser,
                                                                component_first,
                                                                component_second,
                                                            );
                                                            return flecs_script_scope(
                                                                parser,
                                                                (*ps).scope,
                                                                pos,
                                                            );
                                                        }
                                                        _ => {}
                                                    }
                                                    if pos <= lookahead_pos_9 {
                                                        (*tokenizer).count = lookahead_count_9;
                                                    }
                                                    flecs_token_restore(parser, old_lh_token_cur_9);
                                                    pos = stmt_end_2;
                                                    flecs_script_insert_pair_tag(
                                                        parser,
                                                        component_first,
                                                        component_second,
                                                    );
                                                    return pos;
                                                } else {
                                                    current_block = 8939572165788924813;
                                                }
                                            }
                                        }
                                    } else {
                                        current_block = 8939572165788924813;
                                    }
                                }
                            }
                        } else {
                            current_block = 8939572165788924813;
                        }
                    }
                }
                64 => {
                    if !((*tokenizer).count < 32 as int32_t) {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            788 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_3: {
                        if (*tokenizer).count < 32 as int32_t {
                        } else {
                            __assert_fail(
                                b"tokenizer->count < (32)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                788 as ::core::ffi::c_uint,
                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let fresh5 = (*tokenizer).count;
                    (*tokenizer).count = (*tokenizer).count + 1;
                    let mut t_0: *mut ecs_token_t =
                        (&raw mut (*tokenizer).stack as *mut ecs_token_t).offset(fresh5 as isize)
                            as *mut ecs_token_t;
                    pos = flecs_token(parser, pos, t_0, false_0 != 0);
                    if pos.is_null() {
                        current_block = 8939572165788924813;
                    } else {
                        match (*t_0).kind as ::core::ffi::c_uint {
                            140 => {
                                let mut value: ecs_token_t = ecs_token_t {
                                    value: ::core::ptr::null::<::core::ffi::c_char>(),
                                    kind: EcsTokEnd,
                                };
                                pos = flecs_tokenizer_line(
                                    parser,
                                    pos,
                                    &raw mut value,
                                    0 as ::core::ffi::c_int != 0,
                                );
                                flecs_script_insert_annot(
                                    parser,
                                    (*(*tokenizer).tokens.offset(1 as ::core::ffi::c_int as isize))
                                        .value,
                                    value.value,
                                );
                                return pos;
                            }
                            _ => {
                                if !(*t_0).value.is_null() {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s'%s'\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_0).kind),
                                        (*t_0).value,
                                    );
                                } else {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_0).kind),
                                    );
                                }
                            }
                        }
                        current_block = 8939572165788924813;
                    }
                }
                143 => {
                    let mut with: *mut ecs_script_with_t = flecs_script_insert_with(parser);
                    pos = flecs_script_with(parser, with, pos);
                    return pos;
                }
                156 => {
                    if (*parser).scope != (*(*parser).script).root {
                        ecs_parser_error_(
                            (*parser).name,
                            (*parser).code,
                            flecs_parser_errpos(
                                parser,
                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                            ),
                            b"'module' must be declared in the root scope of a script\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    } else if ecs_vec_count(&raw mut (*(*parser).scope).stmts) != 0 {
                        ecs_parser_error_(
                            (*parser).name,
                            (*parser).code,
                            flecs_parser_errpos(
                                parser,
                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                            ),
                            b"'module' must be the first statement of a script\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    } else {
                        if !((*tokenizer).count < 32 as int32_t) {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                834 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_5: {
                            if (*tokenizer).count < 32 as int32_t {
                            } else {
                                __assert_fail(
                                    b"tokenizer->count < (32)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    834 as ::core::ffi::c_uint,
                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        let fresh7 = (*tokenizer).count;
                        (*tokenizer).count = (*tokenizer).count + 1;
                        let mut t_2: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                            as *mut ecs_token_t)
                            .offset(fresh7 as isize)
                            as *mut ecs_token_t;
                        pos = flecs_token(parser, pos, t_2, false_0 != 0);
                        if !pos.is_null() {
                            match (*t_2).kind as ::core::ffi::c_uint {
                                140 => {
                                    flecs_script_insert_module(
                                        parser,
                                        (*(*tokenizer)
                                            .tokens
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .value,
                                    );
                                    return pos;
                                }
                                _ => {
                                    if !(*t_2).value.is_null() {
                                        ecs_parser_error_(
                                            (*parser).name,
                                            (*parser).code,
                                            flecs_parser_errpos(
                                                parser,
                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                            ),
                                            b"unexpected %s'%s'\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            flecs_token_kind_str((*t_2).kind),
                                            (*t_2).value,
                                        );
                                    } else {
                                        ecs_parser_error_(
                                            (*parser).name,
                                            (*parser).code,
                                            flecs_parser_errpos(
                                                parser,
                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                            ),
                                            b"unexpected %s\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            flecs_token_kind_str((*t_2).kind),
                                        );
                                    }
                                }
                            }
                        }
                    }
                    current_block = 8939572165788924813;
                }
                144 => {
                    if (*parser).scope != (*(*parser).script).root {
                        ecs_parser_error_(
                            (*parser).name,
                            (*parser).code,
                            flecs_parser_errpos(
                                parser,
                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                            ),
                            b"'using' must be declared in the root scope of a script\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    } else {
                        let mut last: int32_t = flecs_script_last_stmt_kind((*parser).scope);
                        if last != -(1 as int32_t)
                            && last != EcsAstModule as ::core::ffi::c_int as int32_t
                            && last != EcsAstInclude as ::core::ffi::c_int as int32_t
                            && last != EcsAstUsing as ::core::ffi::c_int as int32_t
                        {
                            ecs_parser_error_(
                                (*parser).name,
                                (*parser).code,
                                flecs_parser_errpos(
                                    parser,
                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                ),
                                b"'using' must be declared before other statements\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        } else {
                            if !((*tokenizer).count < 32 as int32_t) {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    817 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label_4: {
                                if (*tokenizer).count < 32 as int32_t {
                                } else {
                                    __assert_fail(
                                        b"tokenizer->count < (32)\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        817 as ::core::ffi::c_uint,
                                        b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            let fresh6 = (*tokenizer).count;
                            (*tokenizer).count = (*tokenizer).count + 1;
                            let mut t_1: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                                as *mut ecs_token_t)
                                .offset(fresh6 as isize)
                                as *mut ecs_token_t;
                            pos = flecs_token(parser, pos, t_1, false_0 != 0);
                            if !pos.is_null() {
                                match (*t_1).kind as ::core::ffi::c_uint {
                                    140 => {
                                        flecs_script_insert_using(
                                            parser,
                                            (*(*tokenizer)
                                                .tokens
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .value,
                                        );
                                        return pos;
                                    }
                                    _ => {
                                        if !(*t_1).value.is_null() {
                                            ecs_parser_error_(
                                                (*parser).name,
                                                (*parser).code,
                                                flecs_parser_errpos(
                                                    parser,
                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                ),
                                                b"unexpected %s'%s'\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                flecs_token_kind_str((*t_1).kind),
                                                (*t_1).value,
                                            );
                                        } else {
                                            ecs_parser_error_(
                                                (*parser).name,
                                                (*parser).code,
                                                flecs_parser_errpos(
                                                    parser,
                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                ),
                                                b"unexpected %s\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                flecs_token_kind_str((*t_1).kind),
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                    current_block = 8939572165788924813;
                }
                155 => {
                    let mut stmt_end_0: *const ::core::ffi::c_char = pos;
                    pos = flecs_parser_skip_newlines(parser, pos);
                    let mut lookahead_2: *const ::core::ffi::c_char =
                        ::core::ptr::null::<::core::ffi::c_char>();
                    let mut lookahead_pos_2: *const ::core::ffi::c_char = pos;
                    let mut lookahead_count_2: int32_t = (*tokenizer).count;
                    let mut lookahead_token_2: ecs_token_t = ecs_token_t {
                        value: ::core::ptr::null::<::core::ffi::c_char>(),
                        kind: EcsTokEnd,
                    };
                    let mut old_lh_token_cur_2: *const ::core::ffi::c_char = (*parser).token_cur;
                    lookahead_2 = flecs_token(parser, pos, &raw mut lookahead_token_2, true_0 != 0);
                    if !lookahead_2.is_null() {
                        if !((*tokenizer).count < 32 as int32_t) {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                842 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_6: {
                            if (*tokenizer).count < 32 as int32_t {
                            } else {
                                __assert_fail(
                                    b"tokenizer->count < (32)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    842 as ::core::ffi::c_uint,
                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        let fresh8 = (*tokenizer).count;
                        (*tokenizer).count = (*tokenizer).count + 1;
                        (*tokenizer).stack[fresh8 as usize] = lookahead_token_2;
                        match lookahead_token_2.kind as ::core::ffi::c_uint {
                            123 => {
                                pos = lookahead_2;
                                (*parser).token_keep = (*parser).token_cur;
                                return flecs_script_entity_template(parser, pos);
                            }
                            _ => {}
                        }
                        if pos <= lookahead_pos_2 {
                            (*tokenizer).count = lookahead_count_2;
                        }
                        flecs_token_restore(parser, old_lh_token_cur_2);
                        pos = stmt_end_0;
                        if !((*tokenizer).count < 32 as int32_t) {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                888 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_7: {
                            if (*tokenizer).count < 32 as int32_t {
                            } else {
                                __assert_fail(
                                    b"tokenizer->count < (32)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    888 as ::core::ffi::c_uint,
                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        let fresh9 = (*tokenizer).count;
                        (*tokenizer).count = (*tokenizer).count + 1;
                        let mut t_3: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                            as *mut ecs_token_t)
                            .offset(fresh9 as isize)
                            as *mut ecs_token_t;
                        pos = flecs_token(parser, pos, t_3, false_0 != 0);
                        if pos.is_null() {
                            current_block = 8939572165788924813;
                        } else {
                            match (*t_3).kind as ::core::ffi::c_uint {
                                140 => {
                                    let mut template: *mut ecs_script_template_node_t =
                                        flecs_script_insert_template(
                                            parser,
                                            (*(*tokenizer)
                                                .tokens
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .value,
                                        );
                                    let mut lookahead_3: *const ::core::ffi::c_char =
                                        ::core::ptr::null::<::core::ffi::c_char>();
                                    let mut lookahead_pos_3: *const ::core::ffi::c_char = pos;
                                    let mut lookahead_count_3: int32_t = (*tokenizer).count;
                                    let mut lookahead_token_3: ecs_token_t = ecs_token_t {
                                        value: ::core::ptr::null::<::core::ffi::c_char>(),
                                        kind: EcsTokEnd,
                                    };
                                    let mut old_lh_token_cur_3: *const ::core::ffi::c_char =
                                        (*parser).token_cur;
                                    lookahead_3 = flecs_token(
                                        parser,
                                        pos,
                                        &raw mut lookahead_token_3,
                                        1 as ::core::ffi::c_int != 0,
                                    );
                                    if !lookahead_3.is_null() {
                                        if !((*tokenizer).count < 32 as int32_t) {
                                            ecs_assert_log_(
                                                7 as int32_t,
                                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                879 as int32_t,
                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                            );
                                            ecs_os_api.abort_.expect("non-null function pointer")();
                                        }
                                        '_c2rust_label_8: {
                                            if (*tokenizer).count < 32 as int32_t {
                                            } else {
                                                __assert_fail(
                                                    b"tokenizer->count < (32)\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    879 as ::core::ffi::c_uint,
                                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                );
                                            }
                                        };
                                        let fresh10 = (*tokenizer).count;
                                        (*tokenizer).count = (*tokenizer).count + 1;
                                        (*tokenizer).stack[fresh10 as usize] = lookahead_token_3;
                                        match lookahead_token_3.kind as ::core::ffi::c_uint {
                                            58 => {
                                                pos = lookahead_3;
                                                (*parser).token_keep = (*parser).token_cur;
                                                let mut token_stack_count: int32_t =
                                                    (*tokenizer).count;
                                                loop {
                                                    (*tokenizer).count = token_stack_count;
                                                    pos = flecs_parser_skip_newlines(parser, pos);
                                                    if !((*tokenizer).count < 32 as int32_t) {
                                                        ecs_assert_log_(
                                                            7 as int32_t,
                                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            875 as int32_t,
                                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                                        );
                                                        ecs_os_api
                                                            .abort_
                                                            .expect("non-null function pointer")(
                                                        );
                                                    }
                                                    '_c2rust_label_9: {
                                                        if (*tokenizer).count < 32 as int32_t {
                                                        } else {
                                                            __assert_fail(
                                                                b"tokenizer->count < (32)\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                875 as ::core::ffi::c_uint,
                                                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                            );
                                                        }
                                                    };
                                                    let fresh11 = (*tokenizer).count;
                                                    (*tokenizer).count = (*tokenizer).count + 1;
                                                    let mut t_4: *mut ecs_token_t =
                                                        (&raw mut (*tokenizer).stack
                                                            as *mut ecs_token_t)
                                                            .offset(fresh11 as isize)
                                                            as *mut ecs_token_t;
                                                    pos = flecs_token(
                                                        parser,
                                                        pos,
                                                        t_4,
                                                        0 as ::core::ffi::c_int != 0,
                                                    );
                                                    if pos.is_null() {
                                                        current_block = 8939572165788924813;
                                                        break;
                                                    }
                                                    match (*t_4).kind as ::core::ffi::c_uint {
                                                        140 => {
                                                            if strcmp(
                                                                (*(*tokenizer).tokens.offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .value,
                                                                b"parent\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            ) == 0
                                                            {
                                                                if !(*template).parent.is_null() {
                                                                    ecs_parser_error_(
                                                                        (*parser).name,
                                                                        (*parser).code,
                                                                        flecs_parser_errpos(
                                                                            parser,
                                                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                        ),
                                                                        b"duplicate parent constraint\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                    );
                                                                    current_block =
                                                                        8939572165788924813;
                                                                    break;
                                                                } else {
                                                                    if !((*tokenizer).count
                                                                        < 32 as int32_t)
                                                                    {
                                                                        ecs_assert_log_(
                                                                            7 as int32_t,
                                                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                                as *const ::core::ffi::c_char,
                                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            862 as int32_t,
                                                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                                                        );
                                                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                                                    }
                                                                    '_c2rust_label_10: {
                                                                        if (*tokenizer).count
                                                                            < 32 as int32_t
                                                                        {
                                                                        } else {
                                                                            __assert_fail(
                                                                                b"tokenizer->count < (32)\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                862 as ::core::ffi::c_uint,
                                                                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                            );
                                                                        }
                                                                    };
                                                                    let fresh12 =
                                                                        (*tokenizer).count;
                                                                    (*tokenizer).count =
                                                                        (*tokenizer).count + 1;
                                                                    let mut t_5: *mut ecs_token_t =
                                                                        (&raw mut (*tokenizer).stack
                                                                            as *mut ecs_token_t)
                                                                            .offset(
                                                                                fresh12 as isize,
                                                                            )
                                                                            as *mut ecs_token_t;
                                                                    pos = flecs_token(
                                                                        parser,
                                                                        pos,
                                                                        t_5,
                                                                        0 as ::core::ffi::c_int
                                                                            != 0,
                                                                    );
                                                                    if pos.is_null() {
                                                                        current_block =
                                                                            8939572165788924813;
                                                                        break;
                                                                    }
                                                                    match (*t_5).kind
                                                                        as ::core::ffi::c_uint
                                                                    {
                                                                        140 => {
                                                                            (*template).parent = (*(*tokenizer)
                                                                                .tokens
                                                                                .offset(4 as ::core::ffi::c_int as isize))
                                                                                .value;
                                                                        }
                                                                        _ => {
                                                                            if !(*t_5)
                                                                                .value
                                                                                .is_null()
                                                                            {
                                                                                ecs_parser_error_(
                                                                                    (*parser).name,
                                                                                    (*parser).code,
                                                                                    flecs_parser_errpos(
                                                                                        parser,
                                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                    ),
                                                                                    b"unexpected %s'%s'\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    flecs_token_kind_str((*t_5).kind),
                                                                                    (*t_5).value,
                                                                                );
                                                                                current_block = 8939572165788924813;
                                                                                break;
                                                                            } else {
                                                                                ecs_parser_error_(
                                                                                    (*parser).name,
                                                                                    (*parser).code,
                                                                                    flecs_parser_errpos(
                                                                                        parser,
                                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                    ),
                                                                                    b"unexpected %s\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    flecs_token_kind_str((*t_5).kind),
                                                                                );
                                                                                current_block = 8939572165788924813;
                                                                                break;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            } else if !(*template).base.is_null() {
                                                                ecs_parser_error_(
                                                                    (*parser).name,
                                                                    (*parser).code,
                                                                    flecs_parser_errpos(
                                                                        parser,
                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                    ),
                                                                    b"multiple template bases are not supported\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                );
                                                                current_block = 8939572165788924813;
                                                                break;
                                                            } else {
                                                                (*template).base =
                                                                    (*(*tokenizer).tokens.offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .value;
                                                            }
                                                            let mut lookahead_4: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                                ::core::ffi::c_char,
                                                            >();
                                                            let mut lookahead_pos_4: *const ::core::ffi::c_char = pos;
                                                            let mut lookahead_count_4: int32_t =
                                                                (*tokenizer).count;
                                                            let mut lookahead_token_4: ecs_token_t =
                                                                ecs_token_t {
                                                                    value: ::core::ptr::null::<
                                                                        ::core::ffi::c_char,
                                                                    >(
                                                                    ),
                                                                    kind: EcsTokEnd,
                                                                };
                                                            let mut old_lh_token_cur_4: *const ::core::ffi::c_char = (*parser)
                                                                .token_cur;
                                                            lookahead_4 = flecs_token(
                                                                parser,
                                                                pos,
                                                                &raw mut lookahead_token_4,
                                                                1 as ::core::ffi::c_int != 0,
                                                            );
                                                            if lookahead_4.is_null() {
                                                                current_block = 8939572165788924813;
                                                                break;
                                                            }
                                                            if !((*tokenizer).count < 32 as int32_t)
                                                            {
                                                                ecs_assert_log_(
                                                                    7 as int32_t,
                                                                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                    874 as int32_t,
                                                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                                                );
                                                                ecs_os_api.abort_.expect(
                                                                    "non-null function pointer",
                                                                )(
                                                                );
                                                            }
                                                            '_c2rust_label_11: {
                                                                if (*tokenizer).count
                                                                    < 32 as int32_t
                                                                {
                                                                } else {
                                                                    __assert_fail(
                                                                        b"tokenizer->count < (32)\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        874 as ::core::ffi::c_uint,
                                                                        b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                }
                                                            };
                                                            let fresh13 = (*tokenizer).count;
                                                            (*tokenizer).count =
                                                                (*tokenizer).count + 1;
                                                            (*tokenizer).stack[fresh13 as usize] =
                                                                lookahead_token_4;
                                                            match lookahead_token_4.kind
                                                                as ::core::ffi::c_uint
                                                            {
                                                                44 => {
                                                                    pos = lookahead_4;
                                                                    (*parser).token_keep =
                                                                        (*parser).token_cur;
                                                                }
                                                                _ => {
                                                                    if pos <= lookahead_pos_4 {
                                                                        (*tokenizer).count =
                                                                            lookahead_count_4;
                                                                    }
                                                                    flecs_token_restore(
                                                                        parser,
                                                                        old_lh_token_cur_4,
                                                                    );
                                                                    current_block =
                                                                        12855959993683551582;
                                                                    break;
                                                                }
                                                            }
                                                        }
                                                        _ => {
                                                            if !(*t_4).value.is_null() {
                                                                ecs_parser_error_(
                                                                    (*parser).name,
                                                                    (*parser).code,
                                                                    flecs_parser_errpos(
                                                                        parser,
                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                    ),
                                                                    b"unexpected %s'%s'\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    flecs_token_kind_str((*t_4).kind),
                                                                    (*t_4).value,
                                                                );
                                                                current_block = 8939572165788924813;
                                                                break;
                                                            } else {
                                                                ecs_parser_error_(
                                                                    (*parser).name,
                                                                    (*parser).code,
                                                                    flecs_parser_errpos(
                                                                        parser,
                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                    ),
                                                                    b"unexpected %s\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    flecs_token_kind_str((*t_4).kind),
                                                                );
                                                                current_block = 8939572165788924813;
                                                                break;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            _ => {
                                                if pos <= lookahead_pos_3 {
                                                    (*tokenizer).count = lookahead_count_3;
                                                }
                                                flecs_token_restore(parser, old_lh_token_cur_3);
                                                current_block = 12855959993683551582;
                                            }
                                        }
                                        match current_block {
                                            8939572165788924813 => {}
                                            _ => {
                                                pos = flecs_parser_skip_newlines(parser, pos);
                                                if !((*tokenizer).count < 32 as int32_t) {
                                                    ecs_assert_log_(
                                                        7 as int32_t,
                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        887 as int32_t,
                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                    );
                                                    ecs_os_api
                                                        .abort_
                                                        .expect("non-null function pointer")(
                                                    );
                                                }
                                                '_c2rust_label_12: {
                                                    if (*tokenizer).count < 32 as int32_t {
                                                    } else {
                                                        __assert_fail(
                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            887 as ::core::ffi::c_uint,
                                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                };
                                                let fresh14 = (*tokenizer).count;
                                                (*tokenizer).count = (*tokenizer).count + 1;
                                                let mut t_6: *mut ecs_token_t =
                                                    (&raw mut (*tokenizer).stack
                                                        as *mut ecs_token_t)
                                                        .offset(fresh14 as isize)
                                                        as *mut ecs_token_t;
                                                pos = flecs_token(
                                                    parser,
                                                    pos,
                                                    t_6,
                                                    0 as ::core::ffi::c_int != 0,
                                                );
                                                if !pos.is_null() {
                                                    match (*t_6).kind as ::core::ffi::c_uint {
                                                        123 => {
                                                            return flecs_script_scope(
                                                                parser,
                                                                (*template).scope,
                                                                pos,
                                                            );
                                                        }
                                                        _ => {
                                                            if !(*t_6).value.is_null() {
                                                                ecs_parser_error_(
                                                                    (*parser).name,
                                                                    (*parser).code,
                                                                    flecs_parser_errpos(
                                                                        parser,
                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                    ),
                                                                    b"unexpected %s'%s'\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    flecs_token_kind_str((*t_6).kind),
                                                                    (*t_6).value,
                                                                );
                                                            } else {
                                                                ecs_parser_error_(
                                                                    (*parser).name,
                                                                    (*parser).code,
                                                                    flecs_parser_errpos(
                                                                        parser,
                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                    ),
                                                                    b"unexpected %s\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    flecs_token_kind_str((*t_6).kind),
                                                                );
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                                _ => {
                                    if !(*t_3).value.is_null() {
                                        ecs_parser_error_(
                                            (*parser).name,
                                            (*parser).code,
                                            flecs_parser_errpos(
                                                parser,
                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                            ),
                                            b"unexpected %s'%s'\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            flecs_token_kind_str((*t_3).kind),
                                            (*t_3).value,
                                        );
                                    } else {
                                        ecs_parser_error_(
                                            (*parser).name,
                                            (*parser).code,
                                            flecs_parser_errpos(
                                                parser,
                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                            ),
                                            b"unexpected %s\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            flecs_token_kind_str((*t_3).kind),
                                        );
                                    }
                                }
                            }
                            current_block = 8939572165788924813;
                        }
                    } else {
                        current_block = 8939572165788924813;
                    }
                }
                145 => return flecs_script_parse_var(parser, pos, EcsAstProp),
                146 => return flecs_script_parse_var(parser, pos, EcsAstMut),
                147 => return flecs_script_parse_var(parser, pos, EcsAstConst),
                150 => {
                    if !((*tokenizer).count < 32 as int32_t) {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            911 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_13: {
                        if (*tokenizer).count < 32 as int32_t {
                        } else {
                            __assert_fail(
                                b"tokenizer->count < (32)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                911 as ::core::ffi::c_uint,
                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let fresh15 = (*tokenizer).count;
                    (*tokenizer).count = (*tokenizer).count + 1;
                    let mut t_7: *mut ecs_token_t =
                        (&raw mut (*tokenizer).stack as *mut ecs_token_t).offset(fresh15 as isize)
                            as *mut ecs_token_t;
                    pos = flecs_token(parser, pos, t_7, false_0 != 0);
                    if pos.is_null() {
                        current_block = 8939572165788924813;
                    } else {
                        match (*t_7).kind as ::core::ffi::c_uint {
                            147 => {
                                return flecs_script_parse_var(parser, pos, EcsAstExportConst);
                            }
                            146 => {
                                return flecs_script_parse_var(parser, pos, EcsAstExportMut);
                            }
                            _ => {
                                if !(*t_7).value.is_null() {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s'%s'\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_7).kind),
                                        (*t_7).value,
                                    );
                                } else {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_7).kind),
                                    );
                                }
                            }
                        }
                        current_block = 8939572165788924813;
                    }
                }
                151 => return flecs_script_if_stmt(parser, pos),
                153 => {
                    let mut stmt: *mut ecs_script_for_t = flecs_script_insert_for(parser);
                    if !((*tokenizer).count < 32 as int32_t) {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            954 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_14: {
                        if (*tokenizer).count < 32 as int32_t {
                        } else {
                            __assert_fail(
                                b"tokenizer->count < (32)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                954 as ::core::ffi::c_uint,
                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let fresh16 = (*tokenizer).count;
                    (*tokenizer).count = (*tokenizer).count + 1;
                    let mut t_8: *mut ecs_token_t =
                        (&raw mut (*tokenizer).stack as *mut ecs_token_t).offset(fresh16 as isize)
                            as *mut ecs_token_t;
                    pos = flecs_token(parser, pos, t_8, false_0 != 0);
                    if pos.is_null() {
                        current_block = 8939572165788924813;
                    } else {
                        match (*t_8).kind as ::core::ffi::c_uint {
                            140 => {
                                (*stmt).loop_vars[0 as ::core::ffi::c_int as usize] =
                                    (*(*tokenizer).tokens.offset(1 as ::core::ffi::c_int as isize))
                                        .value;
                                (*stmt).loop_var_count = 1 as ::core::ffi::c_int as int32_t;
                                current_block = 7743659914307280874;
                            }
                            40 => {
                                let mut token_stack_count_0: int32_t = (*tokenizer).count;
                                loop {
                                    (*tokenizer).count = token_stack_count_0;
                                    if !((*tokenizer).count < 32 as int32_t) {
                                        ecs_assert_log_(
                                            7 as int32_t,
                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            940 as int32_t,
                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                        );
                                        ecs_os_api.abort_.expect("non-null function pointer")();
                                    }
                                    '_c2rust_label_15: {
                                        if (*tokenizer).count < 32 as int32_t {
                                        } else {
                                            __assert_fail(
                                                b"tokenizer->count < (32)\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                940 as ::core::ffi::c_uint,
                                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    };
                                    let fresh17 = (*tokenizer).count;
                                    (*tokenizer).count = (*tokenizer).count + 1;
                                    let mut t_9: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                                        as *mut ecs_token_t)
                                        .offset(fresh17 as isize)
                                        as *mut ecs_token_t;
                                    pos =
                                        flecs_token(parser, pos, t_9, 0 as ::core::ffi::c_int != 0);
                                    if pos.is_null() {
                                        current_block = 8939572165788924813;
                                        break;
                                    }
                                    match (*t_9).kind as ::core::ffi::c_uint {
                                        140 => {
                                            let fresh18 = (*stmt).loop_var_count;
                                            (*stmt).loop_var_count = (*stmt).loop_var_count + 1;
                                            (*stmt).loop_vars[fresh18 as usize] = (*(*tokenizer)
                                                .tokens
                                                .offset(2 as ::core::ffi::c_int as isize))
                                            .value;
                                            if (*stmt).loop_var_count == 1 as int32_t {
                                                if !((*tokenizer).count < 32 as int32_t) {
                                                    ecs_assert_log_(
                                                        7 as int32_t,
                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        943 as int32_t,
                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                    );
                                                    ecs_os_api
                                                        .abort_
                                                        .expect("non-null function pointer")(
                                                    );
                                                }
                                                '_c2rust_label_16: {
                                                    if (*tokenizer).count < 32 as int32_t {
                                                    } else {
                                                        __assert_fail(
                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            943 as ::core::ffi::c_uint,
                                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                };
                                                let fresh19 = (*tokenizer).count;
                                                (*tokenizer).count = (*tokenizer).count + 1;
                                                let mut t_10: *mut ecs_token_t =
                                                    (&raw mut (*tokenizer).stack
                                                        as *mut ecs_token_t)
                                                        .offset(fresh19 as isize)
                                                        as *mut ecs_token_t;
                                                pos = flecs_token(
                                                    parser,
                                                    pos,
                                                    t_10,
                                                    0 as ::core::ffi::c_int != 0,
                                                );
                                                if pos.is_null() {
                                                    current_block = 8939572165788924813;
                                                    break;
                                                }
                                                match (*t_10).kind as ::core::ffi::c_uint {
                                                    44 => {
                                                        continue;
                                                    }
                                                    _ => {}
                                                }
                                                if !(*t_10).value.is_null() {
                                                    ecs_parser_error_(
                                                        (*parser).name,
                                                        (*parser).code,
                                                        flecs_parser_errpos(
                                                            parser,
                                                            pos.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            ),
                                                        ),
                                                        b"unexpected %s'%s'\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        flecs_token_kind_str((*t_10).kind),
                                                        (*t_10).value,
                                                    );
                                                    current_block = 8939572165788924813;
                                                    break;
                                                } else {
                                                    ecs_parser_error_(
                                                        (*parser).name,
                                                        (*parser).code,
                                                        flecs_parser_errpos(
                                                            parser,
                                                            pos.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            ),
                                                        ),
                                                        b"unexpected %s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        flecs_token_kind_str((*t_10).kind),
                                                    );
                                                    current_block = 8939572165788924813;
                                                    break;
                                                }
                                            } else {
                                                if (*stmt).loop_var_count == 2 as int32_t {
                                                    let mut lookahead_5: *const ::core::ffi::c_char = ::core::ptr::null::<
                                                        ::core::ffi::c_char,
                                                    >();
                                                    let mut lookahead_pos_5: *const ::core::ffi::c_char = pos;
                                                    let mut lookahead_count_5: int32_t =
                                                        (*tokenizer).count;
                                                    let mut lookahead_token_5: ecs_token_t =
                                                        ecs_token_t {
                                                            value: ::core::ptr::null::<
                                                                ::core::ffi::c_char,
                                                            >(
                                                            ),
                                                            kind: EcsTokEnd,
                                                        };
                                                    let mut old_lh_token_cur_5: *const ::core::ffi::c_char = (*parser)
                                                        .token_cur;
                                                    lookahead_5 = flecs_token(
                                                        parser,
                                                        pos,
                                                        &raw mut lookahead_token_5,
                                                        1 as ::core::ffi::c_int != 0,
                                                    );
                                                    if lookahead_5.is_null() {
                                                        current_block = 8939572165788924813;
                                                        break;
                                                    }
                                                    if !((*tokenizer).count < 32 as int32_t) {
                                                        ecs_assert_log_(
                                                            7 as int32_t,
                                                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            948 as int32_t,
                                                            ::core::ptr::null::<::core::ffi::c_char>(),
                                                        );
                                                        ecs_os_api
                                                            .abort_
                                                            .expect("non-null function pointer")(
                                                        );
                                                    }
                                                    '_c2rust_label_17: {
                                                        if (*tokenizer).count < 32 as int32_t {
                                                        } else {
                                                            __assert_fail(
                                                                b"tokenizer->count < (32)\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                948 as ::core::ffi::c_uint,
                                                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                            );
                                                        }
                                                    };
                                                    let fresh20 = (*tokenizer).count;
                                                    (*tokenizer).count = (*tokenizer).count + 1;
                                                    (*tokenizer).stack[fresh20 as usize] =
                                                        lookahead_token_5;
                                                    match lookahead_token_5.kind
                                                        as ::core::ffi::c_uint
                                                    {
                                                        44 => {
                                                            pos = lookahead_5;
                                                            (*parser).token_keep =
                                                                (*parser).token_cur;
                                                            continue;
                                                        }
                                                        _ => {
                                                            if pos <= lookahead_pos_5 {
                                                                (*tokenizer).count =
                                                                    lookahead_count_5;
                                                            }
                                                            flecs_token_restore(
                                                                parser,
                                                                old_lh_token_cur_5,
                                                            );
                                                        }
                                                    }
                                                }
                                                if !((*tokenizer).count < 32 as int32_t) {
                                                    ecs_assert_log_(
                                                        7 as int32_t,
                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        951 as int32_t,
                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                    );
                                                    ecs_os_api
                                                        .abort_
                                                        .expect("non-null function pointer")(
                                                    );
                                                }
                                                '_c2rust_label_18: {
                                                    if (*tokenizer).count < 32 as int32_t {
                                                    } else {
                                                        __assert_fail(
                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            951 as ::core::ffi::c_uint,
                                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                };
                                                let fresh21 = (*tokenizer).count;
                                                (*tokenizer).count = (*tokenizer).count + 1;
                                                let mut t_11: *mut ecs_token_t =
                                                    (&raw mut (*tokenizer).stack
                                                        as *mut ecs_token_t)
                                                        .offset(fresh21 as isize)
                                                        as *mut ecs_token_t;
                                                pos = flecs_token(
                                                    parser,
                                                    pos,
                                                    t_11,
                                                    0 as ::core::ffi::c_int != 0,
                                                );
                                                if pos.is_null() {
                                                    current_block = 8939572165788924813;
                                                    break;
                                                }
                                                match (*t_11).kind as ::core::ffi::c_uint {
                                                    41 => {
                                                        current_block = 7743659914307280874;
                                                        break;
                                                    }
                                                    _ => {}
                                                }
                                                if !(*t_11).value.is_null() {
                                                    ecs_parser_error_(
                                                        (*parser).name,
                                                        (*parser).code,
                                                        flecs_parser_errpos(
                                                            parser,
                                                            pos.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            ),
                                                        ),
                                                        b"unexpected %s'%s'\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        flecs_token_kind_str((*t_11).kind),
                                                        (*t_11).value,
                                                    );
                                                    current_block = 8939572165788924813;
                                                    break;
                                                } else {
                                                    ecs_parser_error_(
                                                        (*parser).name,
                                                        (*parser).code,
                                                        flecs_parser_errpos(
                                                            parser,
                                                            pos.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            ),
                                                        ),
                                                        b"unexpected %s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        flecs_token_kind_str((*t_11).kind),
                                                    );
                                                    current_block = 8939572165788924813;
                                                    break;
                                                }
                                            }
                                        }
                                        _ => {
                                            if !(*t_9).value.is_null() {
                                                ecs_parser_error_(
                                                    (*parser).name,
                                                    (*parser).code,
                                                    flecs_parser_errpos(
                                                        parser,
                                                        pos.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ),
                                                    ),
                                                    b"unexpected %s'%s'\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    flecs_token_kind_str((*t_9).kind),
                                                    (*t_9).value,
                                                );
                                                current_block = 8939572165788924813;
                                                break;
                                            } else {
                                                ecs_parser_error_(
                                                    (*parser).name,
                                                    (*parser).code,
                                                    flecs_parser_errpos(
                                                        parser,
                                                        pos.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ),
                                                    ),
                                                    b"unexpected %s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    flecs_token_kind_str((*t_9).kind),
                                                );
                                                current_block = 8939572165788924813;
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                            _ => {
                                if !(*t_8).value.is_null() {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s'%s'\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_8).kind),
                                        (*t_8).value,
                                    );
                                } else {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_8).kind),
                                    );
                                }
                                current_block = 8939572165788924813;
                            }
                        }
                        match current_block {
                            8939572165788924813 => {}
                            _ => {
                                if !((*tokenizer).count < 32 as int32_t) {
                                    ecs_assert_log_(
                                        7 as int32_t,
                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        959 as int32_t,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    );
                                    ecs_os_api.abort_.expect("non-null function pointer")();
                                }
                                '_c2rust_label_19: {
                                    if (*tokenizer).count < 32 as int32_t {
                                    } else {
                                        __assert_fail(
                                            b"tokenizer->count < (32)\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            959 as ::core::ffi::c_uint,
                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                };
                                let fresh22 = (*tokenizer).count;
                                (*tokenizer).count = (*tokenizer).count + 1;
                                let mut t_12: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                                    as *mut ecs_token_t)
                                    .offset(fresh22 as isize)
                                    as *mut ecs_token_t;
                                pos = flecs_token(parser, pos, t_12, false_0 != 0);
                                if pos.is_null() {
                                    current_block = 8939572165788924813;
                                } else {
                                    match (*t_12).kind as ::core::ffi::c_uint {
                                        154 => return flecs_script_for_in(parser, pos, stmt),
                                        _ => {
                                            if !(*t_12).value.is_null() {
                                                ecs_parser_error_(
                                                    (*parser).name,
                                                    (*parser).code,
                                                    flecs_parser_errpos(
                                                        parser,
                                                        pos.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ),
                                                    ),
                                                    b"unexpected %s'%s'\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    flecs_token_kind_str((*t_12).kind),
                                                    (*t_12).value,
                                                );
                                            } else {
                                                ecs_parser_error_(
                                                    (*parser).name,
                                                    (*parser).code,
                                                    flecs_parser_errpos(
                                                        parser,
                                                        pos.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ),
                                                    ),
                                                    b"unexpected %s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    flecs_token_kind_str((*t_12).kind),
                                                );
                                            }
                                        }
                                    }
                                    current_block = 8939572165788924813;
                                }
                            }
                        }
                    }
                }
                157 => {
                    if (*parser).scope != (*(*parser).script).root {
                        ecs_parser_error_(
                            (*parser).name,
                            (*parser).code,
                            flecs_parser_errpos(
                                parser,
                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                            ),
                            b"'include' must be declared in the root scope of a script\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    } else {
                        let mut last_0: int32_t = flecs_script_last_stmt_kind((*parser).scope);
                        if last_0 != -(1 as int32_t)
                            && last_0 != EcsAstModule as ::core::ffi::c_int as int32_t
                            && last_0 != EcsAstInclude as ::core::ffi::c_int as int32_t
                        {
                            ecs_parser_error_(
                                (*parser).name,
                                (*parser).code,
                                flecs_parser_errpos(
                                    parser,
                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                ),
                                b"'include' must be declared before statements other than 'module'\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        } else {
                            let mut filename: ecs_token_t = ecs_token_t {
                                value: ::core::ptr::null::<::core::ffi::c_char>(),
                                kind: EcsTokEnd,
                            };
                            pos = flecs_tokenizer_line(parser, pos, &raw mut filename, true_0 != 0);
                            if *filename.value.offset(0 as ::core::ffi::c_int as isize) == 0 {
                                ecs_parser_error_(
                                    (*parser).name,
                                    (*parser).code,
                                    flecs_parser_errpos(
                                        parser,
                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                    ),
                                    b"expected filename after 'include'\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            } else {
                                flecs_script_insert_include(parser, filename.value);
                                return pos;
                            }
                        }
                    }
                    current_block = 8939572165788924813;
                }
                158 => {
                    if !((*tokenizer).count < 32 as int32_t) {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            996 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_20: {
                        if (*tokenizer).count < 32 as int32_t {
                        } else {
                            __assert_fail(
                                b"tokenizer->count < (32)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                996 as ::core::ffi::c_uint,
                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let fresh23 = (*tokenizer).count;
                    (*tokenizer).count = (*tokenizer).count + 1;
                    let mut t_13: *mut ecs_token_t =
                        (&raw mut (*tokenizer).stack as *mut ecs_token_t).offset(fresh23 as isize)
                            as *mut ecs_token_t;
                    pos = flecs_token(parser, pos, t_13, false_0 != 0);
                    if pos.is_null() {
                        current_block = 8939572165788924813;
                    } else {
                        match (*t_13).kind as ::core::ffi::c_uint {
                            140 => {
                                if !((*tokenizer).count < 32 as int32_t) {
                                    ecs_assert_log_(
                                        7 as int32_t,
                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        996 as int32_t,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    );
                                    ecs_os_api.abort_.expect("non-null function pointer")();
                                }
                                '_c2rust_label_21: {
                                    if (*tokenizer).count < 32 as int32_t {
                                    } else {
                                        __assert_fail(
                                            b"tokenizer->count < (32)\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            996 as ::core::ffi::c_uint,
                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                };
                                let fresh24 = (*tokenizer).count;
                                (*tokenizer).count = (*tokenizer).count + 1;
                                let mut t_14: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                                    as *mut ecs_token_t)
                                    .offset(fresh24 as isize)
                                    as *mut ecs_token_t;
                                pos = flecs_token(parser, pos, t_14, 0 as ::core::ffi::c_int != 0);
                                if !pos.is_null() {
                                    match (*t_14).kind as ::core::ffi::c_uint {
                                        40 => {
                                            let mut fn_0: *mut ecs_script_function_node_t =
                                                flecs_script_insert_function(
                                                    parser,
                                                    (*(*tokenizer)
                                                        .tokens
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .value,
                                                );
                                            let mut significant_newline: bool =
                                                (*parser).significant_newline;
                                            (*parser).significant_newline =
                                                0 as ::core::ffi::c_int != 0;
                                            pos = flecs_script_fn_params(parser, fn_0, pos);
                                            (*parser).significant_newline = significant_newline;
                                            if !pos.is_null() {
                                                pos = flecs_parser_skip_newlines(parser, pos);
                                                if !((*tokenizer).count < 32 as int32_t) {
                                                    ecs_assert_log_(
                                                        7 as int32_t,
                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        995 as int32_t,
                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                    );
                                                    ecs_os_api
                                                        .abort_
                                                        .expect("non-null function pointer")(
                                                    );
                                                }
                                                '_c2rust_label_22: {
                                                    if (*tokenizer).count < 32 as int32_t {
                                                    } else {
                                                        __assert_fail(
                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            995 as ::core::ffi::c_uint,
                                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                };
                                                let fresh25 = (*tokenizer).count;
                                                (*tokenizer).count = (*tokenizer).count + 1;
                                                let mut t_15: *mut ecs_token_t =
                                                    (&raw mut (*tokenizer).stack
                                                        as *mut ecs_token_t)
                                                        .offset(fresh25 as isize)
                                                        as *mut ecs_token_t;
                                                pos = flecs_token(
                                                    parser,
                                                    pos,
                                                    t_15,
                                                    0 as ::core::ffi::c_int != 0,
                                                );
                                                if !pos.is_null() {
                                                    match (*t_15).kind as ::core::ffi::c_uint {
                                                        139 => {
                                                            pos = flecs_parser_skip_newlines(
                                                                parser, pos,
                                                            );
                                                            if !((*tokenizer).count < 32 as int32_t)
                                                            {
                                                                ecs_assert_log_(
                                                                    7 as int32_t,
                                                                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                    994 as int32_t,
                                                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                                                );
                                                                ecs_os_api.abort_.expect(
                                                                    "non-null function pointer",
                                                                )(
                                                                );
                                                            }
                                                            '_c2rust_label_23: {
                                                                if (*tokenizer).count
                                                                    < 32 as int32_t
                                                                {
                                                                } else {
                                                                    __assert_fail(
                                                                        b"tokenizer->count < (32)\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        994 as ::core::ffi::c_uint,
                                                                        b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                }
                                                            };
                                                            let fresh26 = (*tokenizer).count;
                                                            (*tokenizer).count =
                                                                (*tokenizer).count + 1;
                                                            let mut t_16: *mut ecs_token_t =
                                                                (&raw mut (*tokenizer).stack
                                                                    as *mut ecs_token_t)
                                                                    .offset(fresh26 as isize)
                                                                    as *mut ecs_token_t;
                                                            pos = flecs_token(
                                                                parser,
                                                                pos,
                                                                t_16,
                                                                0 as ::core::ffi::c_int != 0,
                                                            );
                                                            if !pos.is_null() {
                                                                match (*t_16).kind
                                                                    as ::core::ffi::c_uint
                                                                {
                                                                    140 => {
                                                                        (*fn_0).return_type = (*(*tokenizer)
                                                                            .tokens
                                                                            .offset(4 as ::core::ffi::c_int as isize))
                                                                            .value;
                                                                        (*fn_0)
                                                                            .return_type_node
                                                                            .pos = (*parser).pos;
                                                                        pos = flecs_parser_skip_newlines(parser, pos);
                                                                        if !((*tokenizer).count
                                                                            < 32 as int32_t)
                                                                        {
                                                                            ecs_assert_log_(
                                                                                7 as int32_t,
                                                                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                993 as int32_t,
                                                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                                                            );
                                                                            ecs_os_api.abort_.expect("non-null function pointer")();
                                                                        }
                                                                        '_c2rust_label_24: {
                                                                            if (*tokenizer).count
                                                                                < 32 as int32_t
                                                                            {
                                                                            } else {
                                                                                __assert_fail(
                                                                                    b"tokenizer->count < (32)\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                    993 as ::core::ffi::c_uint,
                                                                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                );
                                                                            }
                                                                        };
                                                                        let fresh27 =
                                                                            (*tokenizer).count;
                                                                        (*tokenizer).count =
                                                                            (*tokenizer).count + 1;
                                                                        let mut t_17: *mut ecs_token_t = (&raw mut (*tokenizer)
                                                                            .stack as *mut ecs_token_t)
                                                                            .offset(fresh27 as isize) as *mut ecs_token_t;
                                                                        pos = flecs_token(
                                                                            parser,
                                                                            pos,
                                                                            t_17,
                                                                            0 as ::core::ffi::c_int
                                                                                != 0,
                                                                        );
                                                                        if !pos.is_null() {
                                                                            match (*t_17).kind as ::core::ffi::c_uint {
                                                                                123 => {
                                                                                    pos = flecs_script_fn_body(parser, fn_0, pos);
                                                                                    if !pos.is_null() {
                                                                                        return pos;
                                                                                    }
                                                                                }
                                                                                _ => {
                                                                                    if !(*t_17).value.is_null() {
                                                                                        ecs_parser_error_(
                                                                                            (*parser).name,
                                                                                            (*parser).code,
                                                                                            flecs_parser_errpos(
                                                                                                parser,
                                                                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                            ),
                                                                                            b"unexpected %s'%s'\0" as *const u8
                                                                                                as *const ::core::ffi::c_char,
                                                                                            flecs_token_kind_str((*t_17).kind),
                                                                                            (*t_17).value,
                                                                                        );
                                                                                    } else {
                                                                                        ecs_parser_error_(
                                                                                            (*parser).name,
                                                                                            (*parser).code,
                                                                                            flecs_parser_errpos(
                                                                                                parser,
                                                                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                            ),
                                                                                            b"unexpected %s\0" as *const u8
                                                                                                as *const ::core::ffi::c_char,
                                                                                            flecs_token_kind_str((*t_17).kind),
                                                                                        );
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    _ => {
                                                                        if !(*t_16).value.is_null()
                                                                        {
                                                                            ecs_parser_error_(
                                                                                (*parser).name,
                                                                                (*parser).code,
                                                                                flecs_parser_errpos(
                                                                                    parser,
                                                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                ),
                                                                                b"unexpected %s'%s'\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                flecs_token_kind_str((*t_16).kind),
                                                                                (*t_16).value,
                                                                            );
                                                                        } else {
                                                                            ecs_parser_error_(
                                                                                (*parser).name,
                                                                                (*parser).code,
                                                                                flecs_parser_errpos(
                                                                                    parser,
                                                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                ),
                                                                                b"unexpected %s\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                flecs_token_kind_str((*t_16).kind),
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        _ => {
                                                            if !(*t_15).value.is_null() {
                                                                ecs_parser_error_(
                                                                    (*parser).name,
                                                                    (*parser).code,
                                                                    flecs_parser_errpos(
                                                                        parser,
                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                    ),
                                                                    b"unexpected %s'%s'\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    flecs_token_kind_str((*t_15).kind),
                                                                    (*t_15).value,
                                                                );
                                                            } else {
                                                                ecs_parser_error_(
                                                                    (*parser).name,
                                                                    (*parser).code,
                                                                    flecs_parser_errpos(
                                                                        parser,
                                                                        pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                    ),
                                                                    b"unexpected %s\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    flecs_token_kind_str((*t_15).kind),
                                                                );
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        _ => {
                                            if !(*t_14).value.is_null() {
                                                ecs_parser_error_(
                                                    (*parser).name,
                                                    (*parser).code,
                                                    flecs_parser_errpos(
                                                        parser,
                                                        pos.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ),
                                                    ),
                                                    b"unexpected %s'%s'\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    flecs_token_kind_str((*t_14).kind),
                                                    (*t_14).value,
                                                );
                                            } else {
                                                ecs_parser_error_(
                                                    (*parser).name,
                                                    (*parser).code,
                                                    flecs_parser_errpos(
                                                        parser,
                                                        pos.offset(
                                                            -(1 as ::core::ffi::c_int as isize),
                                                        ),
                                                    ),
                                                    b"unexpected %s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    flecs_token_kind_str((*t_14).kind),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            _ => {
                                if !(*t_13).value.is_null() {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s'%s'\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_13).kind),
                                        (*t_13).value,
                                    );
                                } else {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_13).kind),
                                    );
                                }
                            }
                        }
                        current_block = 8939572165788924813;
                    }
                }
                159 => {
                    let mut EXPR: *mut ecs_expr_node_t = ::core::ptr::null_mut::<ecs_expr_node_t>();
                    let mut expr_significant_newline: bool = (*parser).significant_newline;
                    (*parser).significant_newline = false_0 != 0;
                    (*parser).expr_pos = pos;
                    pos = flecs_script_parse_expr(parser, pos, EcsTokEnd, &raw mut EXPR);
                    if pos.is_null() {
                        current_block = 8939572165788924813;
                    } else {
                        (*parser).significant_newline = expr_significant_newline;
                        (*parser).expr_end = pos;
                        let mut await_0: *mut ecs_script_await_t =
                            flecs_script_insert_await(parser);
                        (*await_0).expr = EXPR;
                        return pos;
                    }
                }
                160 => {
                    if !((*tokenizer).count < 32 as int32_t) {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            1117 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_27: {
                        if (*tokenizer).count < 32 as int32_t {
                        } else {
                            __assert_fail(
                                b"tokenizer->count < (32)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                1117 as ::core::ffi::c_uint,
                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let fresh30 = (*tokenizer).count;
                    (*tokenizer).count = (*tokenizer).count + 1;
                    let mut t_20: *mut ecs_token_t =
                        (&raw mut (*tokenizer).stack as *mut ecs_token_t).offset(fresh30 as isize)
                            as *mut ecs_token_t;
                    pos = flecs_token(parser, pos, t_20, false_0 != 0);
                    if pos.is_null() {
                        current_block = 8939572165788924813;
                    } else {
                        match (*t_20).kind as ::core::ffi::c_uint {
                            123 => {
                                let mut stmt_3: *mut ecs_script_try_t =
                                    flecs_script_insert_try(parser);
                                pos = flecs_script_scope(parser, (*stmt_3).try_scope, pos);
                                if !pos.is_null() {
                                    let mut token_stack_count_1: int32_t = (*tokenizer).count;
                                    loop {
                                        (*tokenizer).count = token_stack_count_1;
                                        let mut stmt_end_1: *const ::core::ffi::c_char = pos;
                                        pos = flecs_parser_skip_newlines(parser, pos);
                                        let mut lookahead_6: *const ::core::ffi::c_char =
                                            ::core::ptr::null::<::core::ffi::c_char>();
                                        let mut lookahead_pos_6: *const ::core::ffi::c_char = pos;
                                        let mut lookahead_count_6: int32_t = (*tokenizer).count;
                                        let mut lookahead_token_6: ecs_token_t = ecs_token_t {
                                            value: ::core::ptr::null::<::core::ffi::c_char>(),
                                            kind: EcsTokEnd,
                                        };
                                        let mut old_lh_token_cur_6: *const ::core::ffi::c_char =
                                            (*parser).token_cur;
                                        lookahead_6 = flecs_token(
                                            parser,
                                            pos,
                                            &raw mut lookahead_token_6,
                                            1 as ::core::ffi::c_int != 0,
                                        );
                                        if lookahead_6.is_null() {
                                            break;
                                        }
                                        if !((*tokenizer).count < 32 as int32_t) {
                                            ecs_assert_log_(
                                                7 as int32_t,
                                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                1109 as int32_t,
                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                            );
                                            ecs_os_api.abort_.expect("non-null function pointer")();
                                        }
                                        '_c2rust_label_28: {
                                            if (*tokenizer).count < 32 as int32_t {
                                            } else {
                                                __assert_fail(
                                                    b"tokenizer->count < (32)\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    1109 as ::core::ffi::c_uint,
                                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                );
                                            }
                                        };
                                        let fresh31 = (*tokenizer).count;
                                        (*tokenizer).count = (*tokenizer).count + 1;
                                        (*tokenizer).stack[fresh31 as usize] = lookahead_token_6;
                                        match lookahead_token_6.kind as ::core::ffi::c_uint {
                                            161 => {
                                                pos = lookahead_6;
                                                (*parser).token_keep = (*parser).token_cur;
                                                let mut clause: *mut ecs_script_catch_t =
                                                    flecs_script_try_add_catch(parser, stmt_3);
                                                if !((*tokenizer).count < 32 as int32_t) {
                                                    ecs_assert_log_(
                                                        7 as int32_t,
                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        1108 as int32_t,
                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                    );
                                                    ecs_os_api
                                                        .abort_
                                                        .expect("non-null function pointer")(
                                                    );
                                                }
                                                '_c2rust_label_29: {
                                                    if (*tokenizer).count < 32 as int32_t {
                                                    } else {
                                                        __assert_fail(
                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            1108 as ::core::ffi::c_uint,
                                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                };
                                                let fresh32 = (*tokenizer).count;
                                                (*tokenizer).count = (*tokenizer).count + 1;
                                                let mut t_21: *mut ecs_token_t =
                                                    (&raw mut (*tokenizer).stack
                                                        as *mut ecs_token_t)
                                                        .offset(fresh32 as isize)
                                                        as *mut ecs_token_t;
                                                pos = flecs_token(
                                                    parser,
                                                    pos,
                                                    t_21,
                                                    0 as ::core::ffi::c_int != 0,
                                                );
                                                if pos.is_null() {
                                                    break;
                                                }
                                                match (*t_21).kind as ::core::ffi::c_uint {
                                                    123 => {
                                                        pos = flecs_script_scope(
                                                            parser,
                                                            (*clause).scope,
                                                            pos,
                                                        );
                                                        if pos.is_null() {
                                                            break;
                                                        }
                                                    }
                                                    40 => {
                                                        if !((*tokenizer).count < 32 as int32_t) {
                                                            ecs_assert_log_(
                                                                7 as int32_t,
                                                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                1106 as int32_t,
                                                                ::core::ptr::null::<::core::ffi::c_char>(),
                                                            );
                                                            ecs_os_api.abort_.expect(
                                                                "non-null function pointer",
                                                            )(
                                                            );
                                                        }
                                                        '_c2rust_label_30: {
                                                            if (*tokenizer).count < 32 as int32_t {
                                                            } else {
                                                                __assert_fail(
                                                                    b"tokenizer->count < (32)\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                    1106 as ::core::ffi::c_uint,
                                                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                );
                                                            }
                                                        };
                                                        let fresh33 = (*tokenizer).count;
                                                        (*tokenizer).count = (*tokenizer).count + 1;
                                                        let mut t_22: *mut ecs_token_t =
                                                            (&raw mut (*tokenizer).stack
                                                                as *mut ecs_token_t)
                                                                .offset(fresh33 as isize)
                                                                as *mut ecs_token_t;
                                                        pos = flecs_token(
                                                            parser,
                                                            pos,
                                                            t_22,
                                                            0 as ::core::ffi::c_int != 0,
                                                        );
                                                        if pos.is_null() {
                                                            break;
                                                        }
                                                        match (*t_22).kind as ::core::ffi::c_uint {
                                                            140 => {
                                                                if !((*tokenizer).count
                                                                    < 32 as int32_t)
                                                                {
                                                                    ecs_assert_log_(
                                                                        7 as int32_t,
                                                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        1106 as int32_t,
                                                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                                                    );
                                                                    ecs_os_api.abort_.expect(
                                                                        "non-null function pointer",
                                                                    )(
                                                                    );
                                                                }
                                                                '_c2rust_label_31: {
                                                                    if (*tokenizer).count
                                                                        < 32 as int32_t
                                                                    {
                                                                    } else {
                                                                        __assert_fail(
                                                                            b"tokenizer->count < (32)\0" as *const u8
                                                                                as *const ::core::ffi::c_char,
                                                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            1106 as ::core::ffi::c_uint,
                                                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                        );
                                                                    }
                                                                };
                                                                let fresh34 = (*tokenizer).count;
                                                                (*tokenizer).count =
                                                                    (*tokenizer).count + 1;
                                                                let mut t_23: *mut ecs_token_t =
                                                                    (&raw mut (*tokenizer).stack
                                                                        as *mut ecs_token_t)
                                                                        .offset(fresh34 as isize)
                                                                        as *mut ecs_token_t;
                                                                pos = flecs_token(
                                                                    parser,
                                                                    pos,
                                                                    t_23,
                                                                    0 as ::core::ffi::c_int != 0,
                                                                );
                                                                if pos.is_null() {
                                                                    break;
                                                                }
                                                                match (*t_23).kind
                                                                    as ::core::ffi::c_uint
                                                                {
                                                                    41 => {
                                                                        if *(*(*tokenizer)
                                                                            .tokens
                                                                            .offset(
                                                                            4 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .value
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                            as ::core::ffi::c_int
                                                                            == '$' as i32
                                                                        {
                                                                            ecs_parser_error_(
                                                                                (*parser).name,
                                                                                (*parser).code,
                                                                                flecs_parser_errpos(
                                                                                    parser,
                                                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                ),
                                                                                b"variable not allowed as catch error\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                            );
                                                                            break;
                                                                        } else {
                                                                            (*clause).error = (*(*tokenizer)
                                                                                .tokens
                                                                                .offset(4 as ::core::ffi::c_int as isize))
                                                                                .value;
                                                                            if !((*tokenizer).count
                                                                                < 32 as int32_t)
                                                                            {
                                                                                ecs_assert_log_(
                                                                                    7 as int32_t,
                                                                                    b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                    1105 as int32_t,
                                                                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                                                                );
                                                                                ecs_os_api.abort_.expect("non-null function pointer")();
                                                                            }
                                                                            '_c2rust_label_32: {
                                                                                if (*tokenizer)
                                                                                    .count
                                                                                    < 32 as int32_t
                                                                                {
                                                                                } else {
                                                                                    __assert_fail(
                                                                                        b"tokenizer->count < (32)\0" as *const u8
                                                                                            as *const ::core::ffi::c_char,
                                                                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                                        1105 as ::core::ffi::c_uint,
                                                                                        b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                                    );
                                                                                }
                                                                            };
                                                                            let fresh35 =
                                                                                (*tokenizer).count;
                                                                            (*tokenizer).count =
                                                                                (*tokenizer).count
                                                                                    + 1;
                                                                            let mut t_24: *mut ecs_token_t = (&raw mut (*tokenizer)
                                                                                .stack as *mut ecs_token_t)
                                                                                .offset(fresh35 as isize) as *mut ecs_token_t;
                                                                            pos = flecs_token(
                                                                                parser,
                                                                                pos,
                                                                                t_24,
                                                                                0 as ::core::ffi::c_int != 0,
                                                                            );
                                                                            if pos.is_null() {
                                                                                break;
                                                                            }
                                                                            match (*t_24).kind as ::core::ffi::c_uint {
                                                                                123 => {
                                                                                    pos = flecs_script_scope(parser, (*clause).scope, pos);
                                                                                    if pos.is_null() {
                                                                                        break;
                                                                                    }
                                                                                }
                                                                                _ => {
                                                                                    if !(*t_24).value.is_null() {
                                                                                        ecs_parser_error_(
                                                                                            (*parser).name,
                                                                                            (*parser).code,
                                                                                            flecs_parser_errpos(
                                                                                                parser,
                                                                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                            ),
                                                                                            b"unexpected %s'%s'\0" as *const u8
                                                                                                as *const ::core::ffi::c_char,
                                                                                            flecs_token_kind_str((*t_24).kind),
                                                                                            (*t_24).value,
                                                                                        );
                                                                                        break;
                                                                                    } else {
                                                                                        ecs_parser_error_(
                                                                                            (*parser).name,
                                                                                            (*parser).code,
                                                                                            flecs_parser_errpos(
                                                                                                parser,
                                                                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                            ),
                                                                                            b"unexpected %s\0" as *const u8
                                                                                                as *const ::core::ffi::c_char,
                                                                                            flecs_token_kind_str((*t_24).kind),
                                                                                        );
                                                                                        break;
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    _ => {
                                                                        if !(*t_23).value.is_null()
                                                                        {
                                                                            ecs_parser_error_(
                                                                                (*parser).name,
                                                                                (*parser).code,
                                                                                flecs_parser_errpos(
                                                                                    parser,
                                                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                ),
                                                                                b"unexpected %s'%s'\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                flecs_token_kind_str((*t_23).kind),
                                                                                (*t_23).value,
                                                                            );
                                                                            break;
                                                                        } else {
                                                                            ecs_parser_error_(
                                                                                (*parser).name,
                                                                                (*parser).code,
                                                                                flecs_parser_errpos(
                                                                                    parser,
                                                                                    pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                                ),
                                                                                b"unexpected %s\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                flecs_token_kind_str((*t_23).kind),
                                                                            );
                                                                            break;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            _ => {
                                                                if !(*t_22).value.is_null() {
                                                                    ecs_parser_error_(
                                                                        (*parser).name,
                                                                        (*parser).code,
                                                                        flecs_parser_errpos(
                                                                            parser,
                                                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                        ),
                                                                        b"unexpected %s'%s'\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        flecs_token_kind_str((*t_22).kind),
                                                                        (*t_22).value,
                                                                    );
                                                                    break;
                                                                } else {
                                                                    ecs_parser_error_(
                                                                        (*parser).name,
                                                                        (*parser).code,
                                                                        flecs_parser_errpos(
                                                                            parser,
                                                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                                                        ),
                                                                        b"unexpected %s\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        flecs_token_kind_str((*t_22).kind),
                                                                    );
                                                                    break;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    _ => {
                                                        if !(*t_21).value.is_null() {
                                                            ecs_parser_error_(
                                                                (*parser).name,
                                                                (*parser).code,
                                                                flecs_parser_errpos(
                                                                    parser,
                                                                    pos.offset(
                                                                        -(1 as ::core::ffi::c_int
                                                                            as isize),
                                                                    ),
                                                                ),
                                                                b"unexpected %s'%s'\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                flecs_token_kind_str((*t_21).kind),
                                                                (*t_21).value,
                                                            );
                                                            break;
                                                        } else {
                                                            ecs_parser_error_(
                                                                (*parser).name,
                                                                (*parser).code,
                                                                flecs_parser_errpos(
                                                                    parser,
                                                                    pos.offset(
                                                                        -(1 as ::core::ffi::c_int
                                                                            as isize),
                                                                    ),
                                                                ),
                                                                b"unexpected %s\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                flecs_token_kind_str((*t_21).kind),
                                                            );
                                                            break;
                                                        }
                                                    }
                                                }
                                            }
                                            _ => {
                                                if pos <= lookahead_pos_6 {
                                                    (*tokenizer).count = lookahead_count_6;
                                                }
                                                flecs_token_restore(parser, old_lh_token_cur_6);
                                                pos = stmt_end_1;
                                                if ecs_vec_count(&raw mut (*stmt_3).catches) == 0 {
                                                    ecs_parser_error_(
                                                        (*parser).name,
                                                        (*parser).code,
                                                        flecs_parser_errpos(
                                                            parser,
                                                            pos.offset(
                                                                -(1 as ::core::ffi::c_int as isize),
                                                            ),
                                                        ),
                                                        b"expected 'catch' after 'try' block\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                    break;
                                                } else {
                                                    return pos;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            _ => {
                                if !(*t_20).value.is_null() {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s'%s'\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_20).kind),
                                        (*t_20).value,
                                    );
                                } else {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_20).kind),
                                    );
                                }
                            }
                        }
                        current_block = 8939572165788924813;
                    }
                }
                162 => {
                    flecs_script_insert_continue(parser);
                    return pos;
                }
                163 => {
                    if !((*tokenizer).count < 32 as int32_t) {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            1022 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_25: {
                        if (*tokenizer).count < 32 as int32_t {
                        } else {
                            __assert_fail(
                                b"tokenizer->count < (32)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                1022 as ::core::ffi::c_uint,
                                b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let fresh28 = (*tokenizer).count;
                    (*tokenizer).count = (*tokenizer).count + 1;
                    let mut t_18: *mut ecs_token_t =
                        (&raw mut (*tokenizer).stack as *mut ecs_token_t).offset(fresh28 as isize)
                            as *mut ecs_token_t;
                    pos = flecs_token(parser, pos, t_18, false_0 != 0);
                    if pos.is_null() {
                        current_block = 8939572165788924813;
                    } else {
                        match (*t_18).kind as ::core::ffi::c_uint {
                            123 => {
                                let mut stmt_0: *mut ecs_script_async_t =
                                    flecs_script_insert_async(parser);
                                let mut async_scope: bool = (*parser).async_scope;
                                (*parser).async_scope = 1 as ::core::ffi::c_int != 0;
                                pos = flecs_script_scope(parser, (*stmt_0).scope, pos);
                                (*parser).async_scope = async_scope;
                                return pos;
                            }
                            _ => {
                                if !(*t_18).value.is_null() {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s'%s'\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_18).kind),
                                        (*t_18).value,
                                    );
                                } else {
                                    ecs_parser_error_(
                                        (*parser).name,
                                        (*parser).code,
                                        flecs_parser_errpos(
                                            parser,
                                            pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                        ),
                                        b"unexpected %s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        flecs_token_kind_str((*t_18).kind),
                                    );
                                }
                            }
                        }
                        current_block = 8939572165788924813;
                    }
                }
                164 => {
                    let mut EXPR_0: *mut ecs_expr_node_t =
                        ::core::ptr::null_mut::<ecs_expr_node_t>();
                    let mut expr_significant_newline_0: bool = (*parser).significant_newline;
                    (*parser).significant_newline = false_0 != 0;
                    (*parser).expr_pos = pos;
                    pos = flecs_script_parse_expr(parser, pos, EcsTokEnd, &raw mut EXPR_0);
                    if pos.is_null() {
                        current_block = 8939572165788924813;
                    } else {
                        (*parser).significant_newline = expr_significant_newline_0;
                        (*parser).expr_end = pos;
                        let mut stmt_1: *mut ecs_script_while_t = flecs_script_insert_while(parser);
                        (*stmt_1).expr = EXPR_0;
                        pos = flecs_parser_skip_newlines(parser, pos);
                        if !((*tokenizer).count < 32 as int32_t) {
                            ecs_assert_log_(
                                7 as int32_t,
                                b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                1036 as int32_t,
                                ::core::ptr::null::<::core::ffi::c_char>(),
                            );
                            ecs_os_api.abort_.expect("non-null function pointer")();
                        }
                        '_c2rust_label_26: {
                            if (*tokenizer).count < 32 as int32_t {
                            } else {
                                __assert_fail(
                                    b"tokenizer->count < (32)\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    1036 as ::core::ffi::c_uint,
                                    b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                            }
                        };
                        let fresh29 = (*tokenizer).count;
                        (*tokenizer).count = (*tokenizer).count + 1;
                        let mut t_19: *mut ecs_token_t = (&raw mut (*tokenizer).stack
                            as *mut ecs_token_t)
                            .offset(fresh29 as isize)
                            as *mut ecs_token_t;
                        pos = flecs_token(parser, pos, t_19, 0 as ::core::ffi::c_int != 0);
                        if pos.is_null() {
                            current_block = 8939572165788924813;
                        } else {
                            match (*t_19).kind as ::core::ffi::c_uint {
                                123 => {
                                    return flecs_script_scope(parser, (*stmt_1).scope, pos);
                                }
                                _ => {
                                    if !(*t_19).value.is_null() {
                                        ecs_parser_error_(
                                            (*parser).name,
                                            (*parser).code,
                                            flecs_parser_errpos(
                                                parser,
                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                            ),
                                            b"unexpected %s'%s'\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            flecs_token_kind_str((*t_19).kind),
                                            (*t_19).value,
                                        );
                                    } else {
                                        ecs_parser_error_(
                                            (*parser).name,
                                            (*parser).code,
                                            flecs_parser_errpos(
                                                parser,
                                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                                            ),
                                            b"unexpected %s\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            flecs_token_kind_str((*t_19).kind),
                                        );
                                    }
                                }
                            }
                            current_block = 8939572165788924813;
                        }
                    }
                }
                _ => {
                    if !(*t).value.is_null() {
                        ecs_parser_error_(
                            (*parser).name,
                            (*parser).code,
                            flecs_parser_errpos(
                                parser,
                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                            ),
                            b"unexpected %s'%s'\0" as *const u8 as *const ::core::ffi::c_char,
                            flecs_token_kind_str((*t).kind),
                            (*t).value,
                        );
                    } else {
                        ecs_parser_error_(
                            (*parser).name,
                            (*parser).code,
                            flecs_parser_errpos(
                                parser,
                                pos.offset(-(1 as ::core::ffi::c_int as isize)),
                            ),
                            b"unexpected %s\0" as *const u8 as *const ::core::ffi::c_char,
                            flecs_token_kind_str((*t).kind),
                        );
                    }
                    current_block = 8939572165788924813;
                }
            }
            match current_block {
                8939572165788924813 => {}
                _ => {
                    match current_block {
                        1300462363407293231 => {
                            let mut lookahead_20: *const ::core::ffi::c_char =
                                ::core::ptr::null::<::core::ffi::c_char>();
                            let mut lookahead_pos_20: *const ::core::ffi::c_char = pos;
                            let mut lookahead_count_20: int32_t = (*tokenizer).count;
                            let mut lookahead_token_20: ecs_token_t = ecs_token_t {
                                value: ::core::ptr::null::<::core::ffi::c_char>(),
                                kind: EcsTokEnd,
                            };
                            let mut old_lh_token_cur_20: *const ::core::ffi::c_char =
                                (*parser).token_cur;
                            lookahead_20 =
                                flecs_token(parser, pos, &raw mut lookahead_token_20, true_0 != 0);
                            if !lookahead_20.is_null() {
                                if !((*tokenizer).count < 32 as int32_t) {
                                    ecs_assert_log_(
                                        7 as int32_t,
                                        b"tokenizer->count < ECS_PARSER_MAX_TOKENS\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        1346 as int32_t,
                                        ::core::ptr::null::<::core::ffi::c_char>(),
                                    );
                                    ecs_os_api.abort_.expect("non-null function pointer")();
                                }
                                '_c2rust_label_51: {
                                    if (*tokenizer).count < 32 as int32_t {
                                    } else {
                                        __assert_fail(
                                            b"tokenizer->count < (32)\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            1346 as ::core::ffi::c_uint,
                                            b"const char *flecs_script_stmt_parse(ecs_parser_t *, const char *)\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                };
                                let fresh54 = (*tokenizer).count;
                                (*tokenizer).count = (*tokenizer).count + 1;
                                (*tokenizer).stack[fresh54 as usize] = lookahead_token_20;
                                match lookahead_token_20.kind as ::core::ffi::c_uint {
                                    91 => {
                                        component_collection = 1 as ::core::ffi::c_int != 0;
                                    }
                                    _ => {}
                                }
                                if pos <= lookahead_pos_20 {
                                    (*tokenizer).count = lookahead_count_20;
                                }
                                flecs_token_restore(parser, old_lh_token_cur_20);
                                current_block = 10576676780660459648;
                            } else {
                                current_block = 8939572165788924813;
                            }
                        }
                        _ => {}
                    }
                    match current_block {
                        8939572165788924813 => {}
                        _ => {
                            let mut EXPR_3: *mut ecs_expr_node_t =
                                ::core::ptr::null_mut::<ecs_expr_node_t>();
                            let mut expr_significant_newline_3: bool =
                                (*parser).significant_newline;
                            (*parser).significant_newline = false_0 != 0;
                            (*parser).expr_pos = pos;
                            pos = flecs_script_parse_expr(parser, pos, EcsTokEnd, &raw mut EXPR_3);
                            if !pos.is_null() {
                                (*parser).significant_newline = expr_significant_newline_3;
                                (*parser).expr_end = pos;
                                let mut comp: *mut ecs_script_component_t =
                                    flecs_script_insert_pair_component(
                                        parser,
                                        component_first,
                                        component_second,
                                    );
                                (*comp).expr = EXPR_3;
                                (*comp).is_collection = component_collection;
                                (*comp).is_partial = component_partial;
                                (*comp).id.index_expr = component_index;
                                return pos;
                            }
                        }
                    }
                }
            }
        }
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_stmt(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut scope: *mut ecs_script_scope_t = (*parser).scope;
    let mut first: int32_t = if !scope.is_null() {
        ecs_vec_count(&raw mut (*scope).stmts)
    } else {
        0 as int32_t
    };
    pos = flecs_script_stmt_parse(parser, pos);
    if !pos.is_null() && !scope.is_null() {
        let mut end: *const ::core::ffi::c_char = flecs_parser_stmt_end(parser, pos);
        let mut stmts: *mut *mut ecs_script_node_t =
            ecs_vec_first(&raw mut (*scope).stmts) as *mut *mut ecs_script_node_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(&raw mut (*scope).stmts);
        i = first;
        while i < count {
            if (**stmts.offset(i as isize)).end.is_null() {
                let ref mut fresh0 = (**stmts.offset(i as isize)).end;
                *fresh0 = end;
            }
            i += 1;
        }
    }
    return pos;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_stmt_w_separator(
    mut parser: *mut ecs_parser_t,
    mut pos: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    pos = flecs_script_stmt(parser, pos);
    if pos.is_null() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    let mut token: ecs_token_t = ecs_token_t {
        value: ::core::ptr::null::<::core::ffi::c_char>(),
        kind: EcsTokEnd,
    };
    let mut old_token_cur: *const ::core::ffi::c_char = (*parser).token_cur;
    let mut lookahead: *const ::core::ffi::c_char =
        flecs_token(parser, pos, &raw mut token, true_0 != 0);
    flecs_token_restore(parser, old_token_cur);
    if lookahead.is_null() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    match token.kind as ::core::ffi::c_uint {
        59 | 10 | 0 => return lookahead,
        125 => return pos,
        _ => {}
    }
    ecs_parser_error_(
        (*parser).name,
        (*parser).code,
        flecs_parser_errpos(
            parser,
            lookahead.offset(-(1 as ::core::ffi::c_int as isize)),
        ),
        b"missing ; or newline\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_parse_init(
    mut world: *mut ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut code: *const ::core::ffi::c_char,
    mut parser: *mut ecs_parser_t,
) -> *mut ecs_script_t {
    if code.is_null() {
        code = b"\0" as *const u8 as *const ::core::ffi::c_char;
    }
    let mut script: *mut ecs_script_t = flecs_script_new(world);
    (*script).name = ecs_os_strdup_(name);
    (*script).code = ecs_os_strdup_(code);
    let mut impl_0: *mut ecs_script_impl_t = script as *mut ecs_script_impl_t;
    *parser = ecs_parser_t {
        name: (*script).name,
        code: (*script).code,
        pos: (*script).code,
        fixed_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        stmt_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        token_ends: [::core::ptr::null::<::core::ffi::c_char>(); 8],
        token_ends_i: 0,
        expr_pos: ::core::ptr::null::<::core::ffi::c_char>(),
        expr_end: ::core::ptr::null::<::core::ffi::c_char>(),
        token_cur: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        token_end: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        token_keep: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        significant_newline: true_0 != 0,
        merge_variable_members: false,
        async_scope: false,
        scope_depth: 0,
        expr_depth: 0,
        elem_depth: 0,
        world: ::core::ptr::null_mut::<ecs_world_t>(),
        script: impl_0,
        scope: (*impl_0).root,
        term: ::core::ptr::null_mut::<ecs_term_t>(),
        extra_oper: EcsAnd,
        extra_args: ::core::ptr::null_mut::<ecs_term_ref_t>(),
    };
    (*impl_0).token_buffer_size =
        (strlen(code) as ecs_size_t * 2 as ecs_size_t + 1 as ecs_size_t) as int32_t;
    (*impl_0).token_buffer = flecs_balloc_w_dbg_info(
        flecs_allocator_get(
            &raw mut (*impl_0).allocator,
            (*impl_0).token_buffer_size as ecs_size_t as ecs_size_t,
        ),
        b"token buffer\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    (*parser).token_cur = (*impl_0).token_buffer;
    (*parser).token_end = (*impl_0)
        .token_buffer
        .offset((*impl_0).token_buffer_size as isize)
        as *mut ::core::ffi::c_char;
    return script;
}
unsafe extern "C" fn flecs_script_append_using(
    mut scope: *mut ecs_script_scope_t,
    mut buf: *mut ecs_strbuf_t,
) {
    if !(*scope).parent.is_null() {
        flecs_script_append_using((*scope).parent, buf);
    }
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*scope).stmts);
    let mut stmts: *mut *mut ecs_script_node_t =
        ecs_vec_first(&raw mut (*scope).stmts) as *mut *mut ecs_script_node_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if (**stmts.offset(i as isize)).kind as ::core::ffi::c_uint
            == EcsAstUsing as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            let mut using_node: *mut ecs_script_using_t =
                *stmts.offset(i as isize) as *mut ecs_script_using_t;
            ecs_strbuf_appendstrn(
                buf,
                b"using \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
            ecs_strbuf_appendstr(buf, (*using_node).name);
            ecs_strbuf_appendch(buf, ';' as i32 as ::core::ffi::c_char);
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_parse_nested(
    mut outer: *const ecs_parser_t,
    mut code: *const ::core::ffi::c_char,
    mut next: *mut *const ::core::ffi::c_char,
) -> *mut ecs_script_t {
    let mut current_block: u64;
    let mut scan: ecs_parser_t = *outer;
    scan.significant_newline = false_0 != 0;
    let mut token: ecs_token_t = ecs_token_t {
        value: ::core::ptr::null::<::core::ffi::c_char>(),
        kind: EcsTokUnknown,
    };
    let mut end: *const ::core::ffi::c_char = code;
    let mut depth: int32_t = 1 as int32_t;
    while depth != 0
        && token.kind as ::core::ffi::c_uint
            != EcsTokEnd as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        end = flecs_token(&raw mut scan, end, &raw mut token, true_0 != 0);
        if end.is_null() {
            return ::core::ptr::null_mut::<ecs_script_t>();
        }
        depth = (depth as ::core::ffi::c_int
            + ((token.kind as ::core::ffi::c_uint == '{' as i32 as ::core::ffi::c_uint)
                as ::core::ffi::c_int
                - (token.kind as ::core::ffi::c_uint == '}' as i32 as ::core::ffi::c_uint)
                    as ::core::ffi::c_int)) as int32_t;
        scan.token_cur = (*outer).token_cur;
    }
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    flecs_script_append_using((*outer).scope, &raw mut buf);
    let mut outer_code: *const ::core::ffi::c_char = (*outer).code;
    let mut outer_open: *const ::core::ffi::c_char =
        code.offset(-(1 as ::core::ffi::c_int as isize));
    let mut line_start: *const ::core::ffi::c_char = outer_code;
    let mut ptr: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    ptr = outer_code;
    while ptr < outer_open {
        if *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\n' as i32 {
            ecs_strbuf_appendch(&raw mut buf, '\n' as i32 as ::core::ffi::c_char);
            line_start = ptr.offset(1 as ::core::ffi::c_int as isize);
        }
        ptr = ptr.offset(1);
    }
    let mut column: int32_t = flecs_ito_(
        ::core::mem::size_of::<int32_t>() as size_t,
        flecs_signed_int32_t__ != 0,
        (outer_open.offset_from(line_start) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
        outer_open.offset_from(line_start) as ::core::ffi::c_long as uint64_t,
        b"illegal conversion from value (outer_open - line_start) to type int32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int32_t;
    if line_start == outer_code {
        column -= ecs_strbuf_written(&raw mut buf);
    }
    while column > 0 as int32_t {
        ecs_strbuf_appendch(&raw mut buf, ' ' as i32 as ::core::ffi::c_char);
        column -= 1;
    }
    let mut open_offset: int32_t = ecs_strbuf_written(&raw mut buf);
    ecs_strbuf_appendch(&raw mut buf, '{' as i32 as ::core::ffi::c_char);
    ecs_strbuf_appendstrn(
        &raw mut buf,
        code,
        flecs_ito_(
            ::core::mem::size_of::<int32_t>() as size_t,
            flecs_signed_int32_t__ != 0,
            (end.offset_from(code) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
            end.offset_from(code) as ::core::ffi::c_long as uint64_t,
            b"illegal conversion from value (end - code) to type int32_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as int32_t,
    );
    let mut nested_code: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut buf);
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
        script: ::core::ptr::null_mut::<ecs_script_impl_t>(),
        scope: ::core::ptr::null_mut::<ecs_script_scope_t>(),
        term: ::core::ptr::null_mut::<ecs_term_t>(),
        extra_oper: EcsAnd,
        extra_args: ::core::ptr::null_mut::<ecs_term_ref_t>(),
    };
    let mut script: *mut ecs_script_t = flecs_script_parse_init(
        (*(*outer).script).pub_0.world,
        (*outer).name,
        nested_code,
        &raw mut parser,
    );
    ecs_os_api.free_.expect("non-null function pointer")(nested_code as *mut ::core::ffi::c_void);
    let mut impl_0: *mut ecs_script_impl_t = script as *mut ecs_script_impl_t;
    let mut open: *const ::core::ffi::c_char =
        (*script).code.offset(open_offset as isize) as *const ::core::ffi::c_char;
    let mut pos: *const ::core::ffi::c_char =
        flecs_parser_skip_newlines(&raw mut parser, (*script).code);
    loop {
        if !(pos < open) {
            current_block = 11459959175219260272;
            break;
        }
        pos = flecs_script_stmt_w_separator(&raw mut parser, pos);
        if pos.is_null() {
            current_block = 15139756218623141415;
            break;
        }
        pos = flecs_parser_skip_newlines(&raw mut parser, pos);
    }
    match current_block {
        11459959175219260272 => {
            if !(pos == open) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"pos == open\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1548 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if pos == open {
                } else {
                    __assert_fail(
                        b"pos == open\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/parser.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1548 as ::core::ffi::c_uint,
                        b"ecs_script_t *flecs_script_parse_nested(const ecs_parser_t *, const char *, const char **)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            pos = flecs_script_scope(
                &raw mut parser,
                (*impl_0).root,
                open.offset(1 as ::core::ffi::c_int as isize),
            );
            if !pos.is_null() {
                *next = code.offset(
                    pos.offset_from(open.offset(1 as ::core::ffi::c_int as isize))
                        as ::core::ffi::c_long as isize,
                );
                *(open as uintptr_t as *mut ::core::ffi::c_char)
                    .offset(0 as ::core::ffi::c_int as isize) = ' ' as i32 as ::core::ffi::c_char;
                *(pos as uintptr_t as *mut ::core::ffi::c_char)
                    .offset(-(1 as ::core::ffi::c_int) as isize) =
                    '\0' as i32 as ::core::ffi::c_char;
                (*impl_0).token_remaining = parser.token_cur;
                return script;
            }
        }
        _ => {}
    }
    ecs_script_free(script);
    return ::core::ptr::null_mut::<ecs_script_t>();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_parse(
    mut world: *mut ecs_world_t,
    mut name: *const ::core::ffi::c_char,
    mut code: *const ::core::ffi::c_char,
    mut desc: *const ecs_script_eval_desc_t,
    mut result: *mut ecs_script_eval_result_t,
) -> *mut ecs_script_t {
    let mut current_block: u64;
    if !result.is_null() {
        flecs_log_capture_push(true_0 != 0);
    }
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
        script: ::core::ptr::null_mut::<ecs_script_impl_t>(),
        scope: ::core::ptr::null_mut::<ecs_script_scope_t>(),
        term: ::core::ptr::null_mut::<ecs_term_t>(),
        extra_oper: EcsAnd,
        extra_args: ::core::ptr::null_mut::<ecs_term_ref_t>(),
    };
    let mut script: *mut ecs_script_t = flecs_script_parse_init(world, name, code, &raw mut parser);
    let mut impl_0: *mut ecs_script_impl_t = script as *mut ecs_script_impl_t;
    if !desc.is_null() && (*desc).skip_unknown as ::core::ffi::c_int != 0 {
        (*impl_0).skip_unknown = true_0 != 0;
    }
    if !desc.is_null() && (*desc).ir as ::core::ffi::c_int != 0 {
        (*impl_0).ir_enabled = true_0 != 0;
    }
    let mut pos: *const ::core::ffi::c_char = (*script).code;
    loop {
        pos = flecs_script_stmt_w_separator(&raw mut parser, pos);
        if pos.is_null() {
            current_block = 1129123327410591863;
            break;
        }
        if *pos.offset(0 as ::core::ffi::c_int as isize) == 0 {
            current_block = 10599921512955367680;
            break;
        }
    }
    match current_block {
        1129123327410591863 => {
            if !result.is_null() {
                (*result).error = flecs_log_capture_pop();
                flecs_log_get_captured_error_pos(
                    &raw mut (*result).line,
                    &raw mut (*result).column,
                );
            }
            ecs_script_free(script);
            return ::core::ptr::null_mut::<ecs_script_t>();
        }
        _ => {
            (*impl_0).token_remaining = parser.token_cur;
            if !result.is_null() {
                ecs_os_api.free_.expect("non-null function pointer")(
                    flecs_log_capture_pop() as *mut ::core::ffi::c_void
                );
            }
            return script;
        }
    };
}

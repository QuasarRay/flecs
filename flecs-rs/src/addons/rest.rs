use ::c2rust_bitfields;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    pub type ecs_script_runtime_t;
    pub type ecs_http_server_t;
    pub type ecs_script_template_t;
    pub type ecs_script_future_t;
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
    fn atoi(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn strtoull(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_ulonglong;
    fn ecs_vec_init_if(vec: *mut ecs_vec_t, size: ecs_size_t);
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
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn ecs_vec_last(vec: *const ecs_vec_t, size: ecs_size_t) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_get_dense(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_count(sparse: *const ecs_sparse_t) -> int32_t;
    fn flecs_sparse_ids(sparse: *const ecs_sparse_t) -> *const uint64_t;
    fn ecs_map_init_if(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get_deref_(
        map: *const ecs_map_t,
        key: ecs_map_key_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_map_ensure_alloc(
        map: *mut ecs_map_t,
        elem_size: ecs_size_t,
        key: ecs_map_key_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_map_remove(map: *mut ecs_map_t, key: ecs_map_key_t) -> ecs_map_val_t;
    fn ecs_map_iter(map: *const ecs_map_t) -> ecs_map_iter_t;
    fn ecs_map_next(iter: *mut ecs_map_iter_t) -> bool;
    fn ecs_strbuf_append(
        buffer: *mut ecs_strbuf_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_strbuf_vappend(
        buffer: *mut ecs_strbuf_t,
        fmt: *const ::core::ffi::c_char,
        args: ::core::ffi::VaList,
    );
    fn ecs_strbuf_appendstr(buffer: *mut ecs_strbuf_t, str: *const ::core::ffi::c_char);
    fn ecs_strbuf_appendch(buffer: *mut ecs_strbuf_t, ch: ::core::ffi::c_char);
    fn ecs_strbuf_appendint(buffer: *mut ecs_strbuf_t, v: int64_t);
    fn ecs_strbuf_appendflt(
        buffer: *mut ecs_strbuf_t,
        v: ::core::ffi::c_double,
        nan_delim: ::core::ffi::c_char,
    );
    fn ecs_strbuf_appendbool(buffer: *mut ecs_strbuf_t, v: bool);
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
    fn ecs_strbuf_list_append(
        buffer: *mut ecs_strbuf_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_strbuf_list_appendstr(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
    );
    fn ecs_strbuf_list_appendstrn(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
        n: int32_t,
    );
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strset(
        str: *mut *mut ::core::ffi::c_char,
        value: *const ::core::ffi::c_char,
    );
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn ecs_time_measure(start: *mut ecs_time_t) -> ::core::ffi::c_double;
    fn ecs_os_has_time() -> bool;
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
    fn flecs_type_info_dtor(
        ptr: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    ) -> bool;
    fn flecs_type_info_copy_ctor(
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_asprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn flecs_astresc(
        delimiter: ::core::ffi::c_char,
        in_0: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static FLECS_IDEcsPolyID_: ecs_entity_t;
    static EcsQuery: ecs_entity_t;
    static EcsObserver: ecs_entity_t;
    static EcsSystem: ecs_entity_t;
    static EcsWorld: ecs_entity_t;
    static EcsCanToggle: ecs_entity_t;
    static EcsPairIsTag: ecs_entity_t;
    static EcsDisabled: ecs_entity_t;
    static EcsOnAdd: ecs_entity_t;
    static EcsOnRemove: ecs_entity_t;
    static FLECS_IDEcsPipelineID_: ecs_entity_t;
    static EcsPostFrame: ecs_entity_t;
    fn ecs_world_get_flags(world: *const ecs_world_t) -> ecs_flags32_t;
    fn ecs_get_build_info() -> *const ecs_build_info_t;
    fn ecs_get_world_info(world: *const ecs_world_t) -> *const ecs_world_info_t;
    fn ecs_shrink(world: *mut ecs_world_t);
    fn ecs_entity_init(
        world: *mut ecs_world_t,
        desc: *const ecs_entity_desc_t,
    ) -> ecs_entity_t;
    fn ecs_delete(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_remove_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_enable(world: *mut ecs_world_t, entity: ecs_entity_t, enabled: bool);
    fn ecs_enable_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        enable: bool,
    );
    fn ecs_get_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> *const ::core::ffi::c_void;
    fn ecs_set_id(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
        size: size_t,
        ptr: *const ::core::ffi::c_void,
    );
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_get_alive(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_lookup(
        world: *const ecs_world_t,
        path: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_lookup_child(
        world: *const ecs_world_t,
        parent: ecs_entity_t,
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
    fn ecs_set_scope(world: *mut ecs_world_t, scope: ecs_entity_t) -> ecs_entity_t;
    fn ecs_set_name_prefix(
        world: *mut ecs_world_t,
        prefix: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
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
    fn ecs_get_typeid(world: *const ecs_world_t, component: ecs_id_t) -> ecs_entity_t;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_id_str(
        world: *const ecs_world_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_query_str(query: *const ecs_query_t) -> *mut ::core::ffi::c_char;
    fn ecs_each_id(world: *const ecs_world_t, component: ecs_id_t) -> ecs_iter_t;
    fn ecs_each_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_query_init(
        world: *mut ecs_world_t,
        desc: *const ecs_query_desc_t,
    ) -> *mut ecs_query_t;
    fn ecs_query_fini(query: *mut ecs_query_t);
    fn ecs_query_iter(
        world: *const ecs_world_t,
        query: *const ecs_query_t,
    ) -> ecs_iter_t;
    fn ecs_query_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_query_plan(query: *const ecs_query_t) -> *mut ::core::ffi::c_char;
    fn ecs_query_args_parse(
        query: *mut ecs_query_t,
        it: *mut ecs_iter_t,
        expr: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    fn ecs_query_get_cache_query(query: *const ecs_query_t) -> *const ecs_query_t;
    fn ecs_observer_init(
        world: *mut ecs_world_t,
        desc: *const ecs_observer_desc_t,
    ) -> ecs_entity_t;
    fn ecs_iter_fini(it: *mut ecs_iter_t);
    fn ecs_page_iter(
        it: *const ecs_iter_t,
        offset: int32_t,
        limit: int32_t,
    ) -> ecs_iter_t;
    fn ecs_field_w_size(
        it: *const ecs_iter_t,
        size: size_t,
        index: int8_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_table_count(table: *const ecs_table_t) -> int32_t;
    fn ecs_table_size(table: *const ecs_table_t) -> int32_t;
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
    fn ecs_run_post_frame(
        world: *mut ecs_world_t,
        action: ecs_fini_action_t,
        ctx: *mut ::core::ffi::c_void,
    );
    fn ecs_measure_frame_time(world: *mut ecs_world_t, enable: bool);
    fn ecs_http_server_init(
        desc: *const ecs_http_server_desc_t,
    ) -> *mut ecs_http_server_t;
    fn ecs_http_server_fini(server: *mut ecs_http_server_t);
    fn ecs_http_server_start(server: *mut ecs_http_server_t) -> ::core::ffi::c_int;
    fn ecs_http_server_dequeue(
        server: *mut ecs_http_server_t,
        delta_time: ::core::ffi::c_float,
    );
    fn ecs_http_server_stop(server: *mut ecs_http_server_t);
    fn ecs_http_server_ctx(srv: *mut ecs_http_server_t) -> *mut ::core::ffi::c_void;
    fn ecs_http_get_param(
        req: *const ecs_http_request_t,
        name: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    static FLECS_IDEcsRestID_: ecs_entity_t;
    fn FlecsPipelineImport(world: *mut ecs_world_t);
    fn ecs_system_init(
        world: *mut ecs_world_t,
        desc: *const ecs_system_desc_t,
    ) -> ecs_entity_t;
    static mut FLECS_IDFlecsStatsID_: ecs_entity_t;
    static mut FLECS_IDEcsWorldStatsID_: ecs_entity_t;
    static mut FLECS_IDEcsSystemStatsID_: ecs_entity_t;
    static mut FLECS_IDEcsPipelineStatsID_: ecs_entity_t;
    static mut FLECS_IDecs_component_index_memory_tID_: ecs_entity_t;
    static mut FLECS_IDecs_query_memory_tID_: ecs_entity_t;
    static mut FLECS_IDecs_component_memory_tID_: ecs_entity_t;
    static mut FLECS_IDecs_table_memory_tID_: ecs_entity_t;
    static mut EcsPeriod1s: ecs_entity_t;
    fn ecs_component_record_memory_get(
        cr: *const ecs_component_record_t,
        result: *mut ecs_component_index_memory_t,
    );
    fn ecs_query_memory_get(query: *const ecs_query_t, result: *mut ecs_query_memory_t);
    fn ecs_table_component_memory_get(
        table: *const ecs_table_t,
        result: *mut ecs_component_memory_t,
    );
    fn ecs_table_memory_get(table: *const ecs_table_t, result: *mut ecs_table_memory_t);
    fn ecs_ptr_from_json(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *mut ::core::ffi::c_void,
        json: *const ::core::ffi::c_char,
        desc: *const ecs_from_json_desc_t,
    ) -> *const ::core::ffi::c_char;
    fn ecs_ptr_to_json_buf(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
        data: *const ::core::ffi::c_void,
        buf_out: *mut ecs_strbuf_t,
    ) -> ::core::ffi::c_int;
    fn ecs_type_info_to_json(
        world: *const ecs_world_t,
        type_0: ecs_entity_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_entity_to_json_buf(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        buf_out: *mut ecs_strbuf_t,
        desc: *const ecs_entity_to_json_desc_t,
    ) -> ::core::ffi::c_int;
    fn ecs_iter_to_json_buf(
        iter: *mut ecs_iter_t,
        buf_out: *mut ecs_strbuf_t,
        desc: *const ecs_iter_to_json_desc_t,
    ) -> ::core::ffi::c_int;
    fn ecs_world_to_json_buf(
        world: *mut ecs_world_t,
        buf_out: *mut ecs_strbuf_t,
        desc: *const ecs_world_to_json_desc_t,
    ) -> ::core::ffi::c_int;
    static mut FLECS_IDEcsCommandSessionID_: ecs_entity_t;
    fn ecs_shell_session_init(
        world: *mut ecs_world_t,
        desc: *const ecs_shell_session_desc_t,
    ) -> ecs_entity_t;
    fn ecs_shell_run(
        world: *mut ecs_world_t,
        session: ecs_entity_t,
        cmd: *const ::core::ffi::c_char,
    ) -> ecs_shell_result_t;
    fn ecs_shell_result_fini(world: *mut ecs_world_t, result: *mut ecs_shell_result_t);
    fn ecs_shell_resource_read(
        world: *const ecs_world_t,
        session: ecs_entity_t,
        name: *const ::core::ffi::c_char,
        size: *mut ecs_size_t,
        content_type: *mut *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn FlecsScriptShellImport(world: *mut ecs_world_t);
    static mut FLECS_IDEcsScriptID_: ecs_entity_t;
    static mut FLECS_IDEcsScriptFunctionID_: ecs_entity_t;
    fn ecs_script_init(
        world: *mut ecs_world_t,
        desc: *const ecs_script_desc_t,
    ) -> ecs_entity_t;
    fn ecs_expr_run(
        world: *mut ecs_world_t,
        ptr: *const ::core::ffi::c_char,
        value: *mut ecs_value_t,
        desc: *const ecs_expr_eval_desc_t,
    ) -> *const ::core::ffi::c_char;
    fn ecs_function_call(
        world: *mut ecs_world_t,
        function: ecs_entity_t,
        argc: int32_t,
        argv: *const ecs_value_t,
        result: *mut ecs_value_t,
    ) -> ::core::ffi::c_int;
    static FLECS_IDEcsPrimitiveID_: ecs_entity_t;
    static FLECS_IDEcsArrayID_: ecs_entity_t;
    static FLECS_IDEcsVectorID_: ecs_entity_t;
    static FLECS_IDecs_string_tID_: ecs_entity_t;
    fn ecs_value_new(world: *const ecs_world_t, type_0: ecs_entity_t) -> ecs_value_t;
    fn ecs_value_fini(world: *const ecs_world_t, v: *mut ecs_value_t);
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
    fn flecs_table_cache_iter(
        cache: *const ecs_table_cache_t,
        out: *mut ecs_table_cache_iter_t,
        empty_flags: ecs_flags32_t,
    ) -> bool;
    fn flecs_table_cache_next(
        it: *mut ecs_table_cache_iter_t,
    ) -> *const ecs_table_cache_elem_t;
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
    fn flecs_log_capture_push(try_0: bool);
    fn flecs_log_capture_pop() -> *mut ::core::ffi::c_char;
    fn flecs_id_parse(
        world: *const ecs_world_t,
        name: *const ::core::ffi::c_char,
        expr: *const ::core::ffi::c_char,
        id: *mut ecs_id_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_json_string_escape(
        buf: *mut ecs_strbuf_t,
        value: *const ::core::ffi::c_char,
    );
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
pub type ecs_module_action_t = Option<unsafe extern "C" fn(*mut ecs_world_t) -> ()>;
pub type ecs_fini_action_t = Option<
    unsafe extern "C" fn(*mut ecs_world_t, *mut ::core::ffi::c_void) -> (),
>;
pub type flecs_poly_dtor_t = Option<
    unsafe extern "C" fn(*mut ::core::ffi::c_void) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_value_t {
    pub type_0: ecs_entity_t,
    pub ptr: *mut ::core::ffi::c_void,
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
pub struct ecs_observer_desc_t {
    pub _canary: int32_t,
    pub entity: ecs_entity_t,
    pub query: ecs_query_desc_t,
    pub events: [ecs_entity_t; 8],
    pub yield_existing: bool,
    pub global_observer: bool,
    pub callback: ecs_iter_action_t,
    pub run: ecs_run_action_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub callback_ctx: *mut ::core::ffi::c_void,
    pub callback_ctx_free: ecs_ctx_free_t,
    pub run_ctx: *mut ::core::ffi::c_void,
    pub run_ctx_free: ecs_ctx_free_t,
    pub last_event_id: *mut int32_t,
    pub term_index_: int8_t,
    pub flags_: ecs_flags32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_build_info_t {
    pub compiler: *const ::core::ffi::c_char,
    pub addons: *mut *const ::core::ffi::c_char,
    pub flags: *mut *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub version_major: int16_t,
    pub version_minor: int16_t,
    pub version_patch: int16_t,
    pub debug: bool,
    pub sanitize: bool,
    pub perf_trace: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsPoly {
    pub poly: *mut ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_connection_t {
    pub id: uint64_t,
    pub server: *mut ecs_http_server_t,
    pub host: [::core::ffi::c_char; 128],
    pub port: [::core::ffi::c_char; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_key_value_t {
    pub key: *const ::core::ffi::c_char,
    pub value: *const ::core::ffi::c_char,
}
pub type ecs_http_method_t = ::core::ffi::c_uint;
pub const EcsHttpMethodUnsupported: ecs_http_method_t = 5;
pub const EcsHttpOptions: ecs_http_method_t = 4;
pub const EcsHttpDelete: ecs_http_method_t = 3;
pub const EcsHttpPut: ecs_http_method_t = 2;
pub const EcsHttpPost: ecs_http_method_t = 1;
pub const EcsHttpGet: ecs_http_method_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_request_t {
    pub id: uint64_t,
    pub method: ecs_http_method_t,
    pub path: *mut ::core::ffi::c_char,
    pub body: *mut ::core::ffi::c_char,
    pub headers: [ecs_http_key_value_t; 32],
    pub params: [ecs_http_key_value_t; 32],
    pub header_count: int32_t,
    pub param_count: int32_t,
    pub conn: *mut ecs_http_connection_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_reply_t {
    pub code: ::core::ffi::c_int,
    pub body: ecs_strbuf_t,
    pub status: *const ::core::ffi::c_char,
    pub content_type: *const ::core::ffi::c_char,
    pub headers: ecs_strbuf_t,
}
pub type ecs_http_reply_action_t = Option<
    unsafe extern "C" fn(
        *const ecs_http_request_t,
        *mut ecs_http_reply_t,
        *mut ::core::ffi::c_void,
    ) -> bool,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_server_desc_t {
    pub callback: ecs_http_reply_action_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub port: uint16_t,
    pub ipaddr: *const ::core::ffi::c_char,
    pub send_queue_wait_ms: int32_t,
    pub cache_timeout: ::core::ffi::c_double,
    pub cache_purge_timeout: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_rest_ctx_t {
    pub world: *mut ecs_world_t,
    pub srv: *mut ecs_http_server_t,
    pub rc: int32_t,
    pub cmd_captures: ecs_map_t,
    pub last_time: ::core::ffi::c_double,
    pub readonly: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsRest {
    pub port: uint16_t,
    pub ipaddr: *mut ::core::ffi::c_char,
    pub impl_0: *mut ecs_rest_ctx_t,
    pub readonly: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_shell_result_t {
    pub results: ecs_vec_t,
    pub errors: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsArray {
    pub type_0: ecs_entity_t,
    pub count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsVector {
    pub type_0: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_shell_session_desc_t {
    pub entity: ecs_entity_t,
    pub scope: ecs_entity_t,
    pub history_size: int32_t,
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
pub struct ecs_script_t {
    pub world: *mut ecs_world_t,
    pub name: *const ::core::ffi::c_char,
    pub code: *const ::core::ffi::c_char,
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
pub struct EcsCommandSession {
    pub scope: ecs_entity_t,
    pub history: ecs_vec_t,
    pub history_size: int32_t,
    pub results: ecs_vec_t,
    pub resources: ecs_vec_t,
    pub resource_path: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_rest_cmd_sync_capture_t {
    pub cmds: *mut ::core::ffi::c_char,
    pub start_time: ecs_time_t,
    pub buf: ecs_strbuf_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_rest_cmd_capture_t {
    pub syncs: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_cmd_t {
    pub kind: ecs_cmd_kind_t,
    pub next_for_entity: int32_t,
    pub id: ecs_id_t,
    pub entry: *mut ecs_cmd_entry_t,
    pub entity: ecs_entity_t,
    pub is: C2RustUnnamed_6,
    pub system: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub _1: ecs_cmd_1_t,
    pub _n: ecs_cmd_n_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_cmd_n_t {
    pub entities: *mut ecs_entity_t,
    pub count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_cmd_1_t {
    pub value: *mut ::core::ffi::c_void,
    pub size: ecs_size_t,
    pub clone_value: bool,
    pub force_delete: bool,
}
pub type ecs_cmd_kind_t = ::core::ffi::c_uint;
pub const EcsCmdSkip: ecs_cmd_kind_t = 19;
pub const EcsCmdEvent: ecs_cmd_kind_t = 18;
pub const EcsCmdDisable: ecs_cmd_kind_t = 17;
pub const EcsCmdEnable: ecs_cmd_kind_t = 16;
pub const EcsCmdOnDeleteAction: ecs_cmd_kind_t = 15;
pub const EcsCmdClear: ecs_cmd_kind_t = 14;
pub const EcsCmdDelete: ecs_cmd_kind_t = 13;
pub const EcsCmdPath: ecs_cmd_kind_t = 12;
pub const EcsCmdAddModified: ecs_cmd_kind_t = 11;
pub const EcsCmdModifiedNoHook: ecs_cmd_kind_t = 10;
pub const EcsCmdModified: ecs_cmd_kind_t = 9;
pub const EcsCmdEnsureDontFragment: ecs_cmd_kind_t = 8;
pub const EcsCmdEnsure: ecs_cmd_kind_t = 7;
pub const EcsCmdEmplace: ecs_cmd_kind_t = 6;
pub const EcsCmdSetDontFragment: ecs_cmd_kind_t = 5;
pub const EcsCmdSet: ecs_cmd_kind_t = 4;
pub const EcsCmdRemove: ecs_cmd_kind_t = 3;
pub const EcsCmdAdd: ecs_cmd_kind_t = 2;
pub const EcsCmdBulkNew: ecs_cmd_kind_t = 1;
pub const EcsCmdClone: ecs_cmd_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_component_memory_t {
    pub instances: int32_t,
    pub bytes_table_components: ecs_size_t,
    pub bytes_table_components_unused: ecs_size_t,
    pub bytes_toggle_bitsets: ecs_size_t,
    pub bytes_sparse_components: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_memory_t {
    pub count: int32_t,
    pub empty_count: int32_t,
    pub column_count: int32_t,
    pub bytes_table: ecs_size_t,
    pub bytes_type: ecs_size_t,
    pub bytes_entities: ecs_size_t,
    pub bytes_overrides: ecs_size_t,
    pub bytes_column_map: ecs_size_t,
    pub bytes_component_map: ecs_size_t,
    pub bytes_dirty_state: ecs_size_t,
    pub bytes_edges: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_memory_t {
    pub count: int32_t,
    pub cached_count: int32_t,
    pub bytes_query: ecs_size_t,
    pub bytes_cache: ecs_size_t,
    pub bytes_group_by: ecs_size_t,
    pub bytes_order_by: ecs_size_t,
    pub bytes_plan: ecs_size_t,
    pub bytes_terms: ecs_size_t,
    pub bytes_misc: ecs_size_t,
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
pub struct ecs_component_index_memory_t {
    pub count: int32_t,
    pub bytes_component_record: ecs_size_t,
    pub bytes_table_cache: ecs_size_t,
    pub bytes_name_index: ecs_size_t,
    pub bytes_ordered_children: ecs_size_t,
    pub bytes_reachable_cache: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_sync_stats_t {
    pub first_: int64_t,
    pub time_spent: ecs_metric_t,
    pub commands_enqueued: ecs_metric_t,
    pub last_: int64_t,
    pub system_count: int32_t,
    pub multi_threaded: bool,
    pub immediate: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union ecs_metric_t {
    pub gauge: ecs_gauge_t,
    pub counter: ecs_counter_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_counter_t {
    pub rate: ecs_gauge_t,
    pub value: [::core::ffi::c_double; 60],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_gauge_t {
    pub avg: [::core::ffi::c_float; 60],
    pub min: [::core::ffi::c_float; 60],
    pub max: [::core::ffi::c_float; 60],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_pipeline_stats_t {
    pub canary_: int8_t,
    pub systems: ecs_vec_t,
    pub sync_points: ecs_vec_t,
    pub t: int32_t,
    pub system_count: int32_t,
    pub active_system_count: int32_t,
    pub rebuild_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsPipelineStats {
    pub hdr: EcsStatsHeader,
    pub stats: ecs_map_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsStatsHeader {
    pub elapsed: ::core::ffi::c_float,
    pub reduce_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_system_stats_t {
    pub first_: int64_t,
    pub time_spent: ecs_metric_t,
    pub last_: int64_t,
    pub task: bool,
    pub query: ecs_query_stats_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_query_stats_t {
    pub first_: int64_t,
    pub result_count: ecs_metric_t,
    pub matched_table_count: ecs_metric_t,
    pub matched_entity_count: ecs_metric_t,
    pub last_: int64_t,
    pub t: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_system_t {
    pub hdr: ecs_header_t,
    pub run: ecs_run_action_t,
    pub action: ecs_iter_action_t,
    pub query: *mut ecs_query_t,
    pub group_id: uint64_t,
    pub group_id_set: bool,
    pub tick_source: ecs_entity_t,
    pub multi_threaded: bool,
    pub immediate: bool,
    pub name: *const ::core::ffi::c_char,
    pub ctx: *mut ::core::ffi::c_void,
    pub callback_ctx: *mut ::core::ffi::c_void,
    pub run_ctx: *mut ::core::ffi::c_void,
    pub ctx_free: ecs_ctx_free_t,
    pub callback_ctx_free: ecs_ctx_free_t,
    pub run_ctx_free: ecs_ctx_free_t,
    pub time_spent: ::core::ffi::c_float,
    pub time_passed: ::core::ffi::c_float,
    pub last_frame: int64_t,
    pub dtor: flecs_poly_dtor_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsPipeline {
    pub state: *mut ecs_pipeline_state_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsSystemStats {
    pub hdr: EcsStatsHeader,
    pub stats: ecs_map_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsWorldStats {
    pub hdr: EcsStatsHeader,
    pub stats: *mut ecs_world_stats_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_world_stats_t {
    pub first_: int64_t,
    pub entities: C2RustUnnamed_15,
    pub components: C2RustUnnamed_14,
    pub tables: C2RustUnnamed_13,
    pub queries: C2RustUnnamed_12,
    pub commands: C2RustUnnamed_11,
    pub frame: C2RustUnnamed_10,
    pub performance: C2RustUnnamed_9,
    pub memory: C2RustUnnamed_8,
    pub http: C2RustUnnamed_7,
    pub last_: int64_t,
    pub t: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
    pub request_received_count: ecs_metric_t,
    pub request_invalid_count: ecs_metric_t,
    pub request_handled_ok_count: ecs_metric_t,
    pub request_handled_error_count: ecs_metric_t,
    pub request_not_handled_count: ecs_metric_t,
    pub request_preflight_count: ecs_metric_t,
    pub send_ok_count: ecs_metric_t,
    pub send_error_count: ecs_metric_t,
    pub busy_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_8 {
    pub alloc_count: ecs_metric_t,
    pub realloc_count: ecs_metric_t,
    pub free_count: ecs_metric_t,
    pub outstanding_alloc_count: ecs_metric_t,
    pub block_alloc_count: ecs_metric_t,
    pub block_free_count: ecs_metric_t,
    pub block_outstanding_alloc_count: ecs_metric_t,
    pub stack_alloc_count: ecs_metric_t,
    pub stack_free_count: ecs_metric_t,
    pub stack_outstanding_alloc_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_9 {
    pub world_time_raw: ecs_metric_t,
    pub world_time: ecs_metric_t,
    pub frame_time: ecs_metric_t,
    pub system_time: ecs_metric_t,
    pub emit_time: ecs_metric_t,
    pub merge_time: ecs_metric_t,
    pub rematch_time: ecs_metric_t,
    pub fps: ecs_metric_t,
    pub delta_time: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub frame_count: ecs_metric_t,
    pub merge_count: ecs_metric_t,
    pub rematch_count: ecs_metric_t,
    pub pipeline_build_count: ecs_metric_t,
    pub systems_ran: ecs_metric_t,
    pub observers_ran: ecs_metric_t,
    pub event_emit_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_11 {
    pub add_count: ecs_metric_t,
    pub remove_count: ecs_metric_t,
    pub delete_count: ecs_metric_t,
    pub clear_count: ecs_metric_t,
    pub set_count: ecs_metric_t,
    pub ensure_count: ecs_metric_t,
    pub modified_count: ecs_metric_t,
    pub other_count: ecs_metric_t,
    pub discard_count: ecs_metric_t,
    pub batched_entity_count: ecs_metric_t,
    pub batched_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_12 {
    pub query_count: ecs_metric_t,
    pub observer_count: ecs_metric_t,
    pub system_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_13 {
    pub count: ecs_metric_t,
    pub empty_count: ecs_metric_t,
    pub create_count: ecs_metric_t,
    pub delete_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_14 {
    pub tag_count: ecs_metric_t,
    pub component_count: ecs_metric_t,
    pub pair_count: ecs_metric_t,
    pub type_count: ecs_metric_t,
    pub create_count: ecs_metric_t,
    pub delete_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub count: ecs_metric_t,
    pub not_alive_count: ecs_metric_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_world_to_json_desc_t {
    pub serialize_builtin: bool,
    pub serialize_modules: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_iter_to_json_desc_t {
    pub serialize_entity_ids: bool,
    pub serialize_values: bool,
    pub serialize_builtin: bool,
    pub serialize_doc: bool,
    pub serialize_full_paths: bool,
    pub serialize_fields: bool,
    pub serialize_inherited: bool,
    pub serialize_table: bool,
    pub serialize_type_info: bool,
    pub serialize_field_info: bool,
    pub serialize_query_info: bool,
    pub serialize_query_plan: bool,
    pub serialize_query_profile: bool,
    pub dont_serialize_results: bool,
    pub serialize_alerts: bool,
    pub serialize_refs: ecs_entity_t,
    pub serialize_matches: bool,
    pub serialize_parents_before_children: bool,
    pub component_filter: Option<
        unsafe extern "C" fn(*const ecs_world_t, ecs_entity_t) -> bool,
    >,
    pub query: *mut ::core::ffi::c_void,
}
pub type EcsScriptFunction = ecs_script_function_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_function_t {
    pub return_type: ecs_entity_t,
    pub params: ecs_vec_t,
    pub callback: ecs_function_callback_t,
    pub async_callback: ecs_async_function_callback_t,
    pub async_cancel: ecs_async_function_cancel_t,
    pub vector_callbacks: [ecs_vector_function_callback_t; 18],
    pub ctx: *mut ::core::ffi::c_void,
    pub binding_ctx: *mut ::core::ffi::c_void,
    pub binding_ctx_free: ecs_ctx_free_t,
}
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
pub struct ecs_function_ctx_t {
    pub world: *mut ecs_world_t,
    pub function: ecs_entity_t,
    pub entity: ecs_entity_t,
    pub ctx: *mut ::core::ffi::c_void,
}
pub type ecs_async_function_cancel_t = Option<
    unsafe extern "C" fn(*const ecs_function_ctx_t, *mut ecs_script_future_t) -> (),
>;
pub type ecs_async_function_callback_t = Option<
    unsafe extern "C" fn(
        *const ecs_function_ctx_t,
        int32_t,
        *const ecs_value_t,
        *mut ecs_script_future_t,
    ) -> (),
>;
pub type ecs_function_callback_t = Option<
    unsafe extern "C" fn(
        *const ecs_function_ctx_t,
        int32_t,
        *const ecs_value_t,
        *mut ecs_value_t,
    ) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_parameter_t {
    pub name: *const ::core::ffi::c_char,
    pub type_0: ecs_entity_t,
    pub optional: bool,
    pub brief: *const ::core::ffi::c_char,
}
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
pub const EcsChar: ecs_primitive_kind_t = 2;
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
pub const EcsBool: ecs_primitive_kind_t = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EcsPrimitive {
    pub kind: ecs_primitive_kind_t,
}
pub type ecs_string_t = *mut ::core::ffi::c_char;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_entity_to_json_desc_t {
    pub serialize_entity_id: bool,
    pub serialize_doc: bool,
    pub serialize_full_paths: bool,
    pub serialize_inherited: bool,
    pub serialize_values: bool,
    pub serialize_builtin: bool,
    pub serialize_type_info: bool,
    pub serialize_alerts: bool,
    pub serialize_refs: ecs_entity_t,
    pub serialize_matches: bool,
    pub component_filter: Option<
        unsafe extern "C" fn(*const ecs_world_t, ecs_entity_t) -> bool,
    >,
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
pub const FLECS_HI_ID_RECORD_ID: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const EcsWorldFrameInProgress: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_int;
pub const EcsIdOnDeleteRemove: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_int;
pub const EcsIdOnDeleteDelete: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsIdOnDeletePanic: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_int;
pub const EcsIdOnDeleteTargetRemove: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_int;
pub const EcsIdOnDeleteTargetDelete: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 4 as ::core::ffi::c_int;
pub const EcsIdOnDeleteTargetPanic: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 5 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateCopy: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 6 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateInherit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 7 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateDontInherit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_int;
pub const EcsIdExclusive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_int;
pub const EcsIdTraversable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 10 as ::core::ffi::c_int;
pub const EcsIdWith: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 12 as ::core::ffi::c_int;
pub const EcsIdCanToggle: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 13 as ::core::ffi::c_int;
pub const EcsIdIsTransitive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 14 as ::core::ffi::c_int;
pub const EcsIdInheritable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 15 as ::core::ffi::c_int;
pub const EcsIdSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 21 as ::core::ffi::c_int;
pub const EcsIdDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_int;
pub const EcsIdOrderedChildren: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 24 as ::core::ffi::c_int;
pub const EcsIdSingleton: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 25 as ::core::ffi::c_int;
pub const EcsIterMatchEmptyTables: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_uint;
pub const EcsIterTrivialSearch: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_uint;
pub const EcsIterTrivialCached: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 14 as ::core::ffi::c_uint;
pub const EcsIterCached: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 15 as ::core::ffi::c_uint;
pub const EcsQueryMatchThis: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 11 as ::core::ffi::c_uint;
pub const EcsQueryHasTableThisVar: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 26 as ::core::ffi::c_uint;
pub const EcsTableNotEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_uint;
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
pub const ECS_TYPE_HOOK_CTOR_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 10 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_DTOR_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 12 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_COPY_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 13 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_MOVE_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 14 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_COPY_CTOR_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 15 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_MOVE_CTOR_ILLEGAL: ecs_flags32_t = ((1 as ::core::ffi::c_int)
    << 16 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_REST_DEFAULT_PORT: ::core::ffi::c_int = 27750 as ::core::ffi::c_int;
pub const ECS_STAT_WINDOW: ::core::ffi::c_int = 60 as ::core::ffi::c_int;
pub const ECS_ENTITY_TO_JSON_INIT: ecs_entity_to_json_desc_t = ecs_entity_to_json_desc_t {
    serialize_entity_id: false_0 != 0,
    serialize_doc: false_0 != 0,
    serialize_full_paths: true_0 != 0,
    serialize_inherited: false_0 != 0,
    serialize_values: true_0 != 0,
    serialize_builtin: false_0 != 0,
    serialize_type_info: false_0 != 0,
    serialize_alerts: false_0 != 0,
    serialize_refs: 0 as ecs_entity_t,
    serialize_matches: false_0 != 0,
    component_filter: None,
};
pub const ECS_ITER_TO_JSON_INIT: ecs_iter_to_json_desc_t = ecs_iter_to_json_desc_t {
    serialize_entity_ids: false_0 != 0,
    serialize_values: true_0 != 0,
    serialize_builtin: false_0 != 0,
    serialize_doc: false_0 != 0,
    serialize_full_paths: true_0 != 0,
    serialize_fields: true_0 != 0,
    serialize_inherited: false_0 != 0,
    serialize_table: false_0 != 0,
    serialize_type_info: false_0 != 0,
    serialize_field_info: false_0 != 0,
    serialize_query_info: false_0 != 0,
    serialize_query_plan: false_0 != 0,
    serialize_query_profile: false_0 != 0,
    dont_serialize_results: false_0 != 0,
    serialize_alerts: false_0 != 0,
    serialize_refs: false_0 as ecs_entity_t,
    serialize_matches: false_0 != 0,
    serialize_parents_before_children: false_0 != 0,
    component_filter: None,
    query: NULL as *mut ::core::ffi::c_void,
};
pub const flecs_signed_size_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_int64_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_uint64_t__: ::core::ffi::c_int = false_0;
pub const FLECS_REST_COMMAND_RETAIN_COUNT: ::core::ffi::c_int = 60 as ::core::ffi::c_int
    * 60 as ::core::ffi::c_int;
unsafe extern "C" fn EcsRest_copy(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *const ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsRest = (_dst_ptr as *mut EcsRest).offset(i as isize)
            as *mut EcsRest;
        let mut src: *const EcsRest = (_src_ptr as *const EcsRest).offset(i as isize)
            as *const EcsRest;
        let mut impl_0: *mut ecs_rest_ctx_t = (*src).impl_0;
        if !impl_0.is_null() {
            (*impl_0).rc += 1;
        }
        ecs_os_strset(&raw mut (*dst).ipaddr, (*src).ipaddr);
        (*dst).port = (*src).port;
        (*dst).impl_0 = impl_0;
        (*dst).readonly = (*src).readonly;
        i += 1;
    }
}
unsafe extern "C" fn EcsRest_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsRest = (_dst_ptr as *mut EcsRest).offset(i as isize)
            as *mut EcsRest;
        let mut src: *mut EcsRest = (_src_ptr as *mut EcsRest).offset(i as isize)
            as *mut EcsRest;
        *dst = *src;
        (*src).ipaddr = ::core::ptr::null_mut::<::core::ffi::c_char>();
        (*src).impl_0 = ::core::ptr::null_mut::<ecs_rest_ctx_t>();
        i += 1;
    }
}
unsafe extern "C" fn EcsRest_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsRest = (_ptr as *mut EcsRest).offset(i as isize)
            as *mut EcsRest;
        let mut impl_0: *mut ecs_rest_ctx_t = (*ptr).impl_0;
        if !impl_0.is_null() {
            (*impl_0).rc -= 1;
            if (*impl_0).rc == 0 {
                ecs_rest_server_fini((*impl_0).srv);
            }
        }
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )((*ptr).ipaddr as *mut ::core::ffi::c_void);
        i += 1;
    }
}
unsafe extern "C" fn flecs_reply_verror(
    mut reply: *mut ecs_http_reply_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) {
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"{\"error\":\"\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_vappend(&raw mut (*reply).body, fmt, args.as_va_list());
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"\"}\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
}
unsafe extern "C" fn flecs_reply_error(
    mut reply: *mut ecs_http_reply_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaListImpl;
    args_0 = args.clone();
    flecs_reply_verror(reply, fmt, args_0.as_va_list());
}
unsafe extern "C" fn flecs_rest_bool_param(
    mut req: *const ecs_http_request_t,
    mut name: *const ::core::ffi::c_char,
    mut value_out: *mut bool,
) {
    let mut value: *const ::core::ffi::c_char = ecs_http_get_param(req, name);
    if !value.is_null() {
        if strcmp(value, b"true\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
            *value_out.offset(0 as ::core::ffi::c_int as isize) = true_0 != 0;
        } else {
            *value_out.offset(0 as ::core::ffi::c_int as isize) = false_0 != 0;
        }
    }
}
unsafe extern "C" fn flecs_rest_int_param(
    mut req: *const ecs_http_request_t,
    mut name: *const ::core::ffi::c_char,
    mut value_out: *mut int32_t,
) {
    let mut value: *const ::core::ffi::c_char = ecs_http_get_param(req, name);
    if !value.is_null() {
        *value_out = atoi(value) as int32_t;
    }
}
unsafe extern "C" fn flecs_rest_string_param(
    mut req: *const ecs_http_request_t,
    mut name: *const ::core::ffi::c_char,
    mut value_out: *mut *mut ::core::ffi::c_char,
) {
    let mut value: *const ::core::ffi::c_char = ecs_http_get_param(req, name);
    if !value.is_null() {
        *value_out = value as uintptr_t as *mut ::core::ffi::c_char;
    }
}
unsafe extern "C" fn flecs_rest_parse_json_ser_entity_params(
    mut world: *mut ecs_world_t,
    mut desc: *mut ecs_entity_to_json_desc_t,
    mut req: *const ecs_http_request_t,
) {
    flecs_rest_bool_param(
        req,
        b"entity_id\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_entity_id,
    );
    flecs_rest_bool_param(
        req,
        b"doc\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_doc,
    );
    flecs_rest_bool_param(
        req,
        b"full_paths\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_full_paths,
    );
    flecs_rest_bool_param(
        req,
        b"inherited\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_inherited,
    );
    flecs_rest_bool_param(
        req,
        b"values\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_values,
    );
    flecs_rest_bool_param(
        req,
        b"builtin\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_builtin,
    );
    flecs_rest_bool_param(
        req,
        b"type_info\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_type_info,
    );
    flecs_rest_bool_param(
        req,
        b"matches\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_matches,
    );
    flecs_rest_bool_param(
        req,
        b"alerts\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_alerts,
    );
    let mut rel: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    flecs_rest_string_param(
        req,
        b"refs\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut rel,
    );
    if !rel.is_null() {
        (*desc).serialize_refs = ecs_lookup(world, rel);
    }
}
unsafe extern "C" fn flecs_rest_parse_json_ser_iter_params(
    mut desc: *mut ecs_iter_to_json_desc_t,
    mut req: *const ecs_http_request_t,
) {
    flecs_rest_bool_param(
        req,
        b"entity_ids\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_entity_ids,
    );
    flecs_rest_bool_param(
        req,
        b"doc\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_doc,
    );
    flecs_rest_bool_param(
        req,
        b"full_paths\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_full_paths,
    );
    flecs_rest_bool_param(
        req,
        b"inherited\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_inherited,
    );
    flecs_rest_bool_param(
        req,
        b"values\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_values,
    );
    flecs_rest_bool_param(
        req,
        b"builtin\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_builtin,
    );
    flecs_rest_bool_param(
        req,
        b"type_info\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_type_info,
    );
    flecs_rest_bool_param(
        req,
        b"field_info\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_field_info,
    );
    flecs_rest_bool_param(
        req,
        b"query_info\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_query_info,
    );
    flecs_rest_bool_param(
        req,
        b"query_plan\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_query_plan,
    );
    flecs_rest_bool_param(
        req,
        b"query_profile\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_query_profile,
    );
    flecs_rest_bool_param(
        req,
        b"table\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_table,
    );
    flecs_rest_bool_param(
        req,
        b"fields\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_fields,
    );
    let mut results: bool = true_0 != 0;
    flecs_rest_bool_param(
        req,
        b"results\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut results,
    );
    (*desc).dont_serialize_results = !results;
}
unsafe extern "C" fn flecs_rest_get_entity(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
) -> bool {
    let mut path: *mut ::core::ffi::c_char = (*req)
        .path
        .offset(7 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char;
    ecs_log_(
        2 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
            as *const ::core::ffi::c_char,
        164 as int32_t,
        b"rest: request entity '%s'\0" as *const u8 as *const ::core::ffi::c_char,
        path,
    );
    let mut e: ecs_entity_t = ecs_lookup_path_w_sep(
        world,
        0 as ecs_entity_t,
        path,
        b"/\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        false_0 != 0,
    );
    if e == 0 {
        ecs_log_(
            2 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
                as *const ::core::ffi::c_char,
            169 as int32_t,
            b"rest: entity '%s' not found\0" as *const u8 as *const ::core::ffi::c_char,
            path,
        );
        if !strchr(path, '.' as i32).is_null()
            && ecs_lookup_path_w_sep(
                world,
                0 as ecs_entity_t,
                path,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
                false_0 != 0,
            ) != 0
        {
            let mut suggestion: *mut ::core::ffi::c_char = ecs_os_strdup_(path);
            let mut sep: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                ::core::ffi::c_char,
            >();
            sep = suggestion;
            loop {
                sep = strchr(sep, '.' as i32);
                if sep.is_null() {
                    break;
                }
                *sep = '/' as i32 as ::core::ffi::c_char;
                sep = sep.offset(1);
            }
            flecs_reply_error(
                reply,
                b"entity '%s' not found, did you mean '/entity/%s'?\0" as *const u8
                    as *const ::core::ffi::c_char,
                path,
                suggestion,
            );
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(suggestion as *mut ::core::ffi::c_void);
        } else {
            flecs_reply_error(
                reply,
                b"entity '%s' not found\0" as *const u8 as *const ::core::ffi::c_char,
                path,
            );
        }
        (*reply).code = 404 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut desc: ecs_entity_to_json_desc_t = ECS_ENTITY_TO_JSON_INIT;
    flecs_rest_parse_json_ser_entity_params(world, &raw mut desc, req);
    if ecs_entity_to_json_buf(world, e, &raw mut (*reply).body, &raw mut desc)
        != 0 as ::core::ffi::c_int
    {
        ecs_strbuf_reset(&raw mut (*reply).body);
        (*reply).code = 500 as ::core::ffi::c_int;
        (*reply).status = b"Internal server error\0" as *const u8
            as *const ::core::ffi::c_char;
        return true_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_put_entity(
    mut world: *mut ecs_world_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> bool {
    ecs_log_(
        2 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
            as *const ::core::ffi::c_char,
        208 as int32_t,
        b"rest: create entity '%s'\0" as *const u8 as *const ::core::ffi::c_char,
        path,
    );
    let mut fresh2: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: path,
        sep: b"/\0" as *const u8 as *const ::core::ffi::c_char,
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut result: ecs_entity_t = ecs_entity_init(world, &raw mut fresh2);
    if result == 0 {
        ecs_log_(
            2 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
                as *const ::core::ffi::c_char,
            216 as int32_t,
            b"rest: failed to create entity '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
        );
        flecs_reply_error(
            reply,
            b"failed to create entity '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            path,
        );
        (*reply).code = 500 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"{\"id\":\"\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendint(&raw mut (*reply).body, result as uint32_t as int64_t);
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"\"}\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_parse_json_ser_world_params(
    mut desc: *mut ecs_world_to_json_desc_t,
    mut req: *const ecs_http_request_t,
) {
    flecs_rest_bool_param(
        req,
        b"builtin\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_builtin,
    );
    flecs_rest_bool_param(
        req,
        b"modules\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut (*desc).serialize_modules,
    );
}
unsafe extern "C" fn flecs_rest_get_world(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
) -> bool {
    let mut desc: ecs_world_to_json_desc_t = ecs_world_to_json_desc_t {
        serialize_builtin: 0 as ::core::ffi::c_int != 0,
        serialize_modules: false,
    };
    flecs_rest_parse_json_ser_world_params(&raw mut desc, req);
    if ecs_world_to_json_buf(world, &raw mut (*reply).body, &raw mut desc)
        != 0 as ::core::ffi::c_int
    {
        ecs_strbuf_reset(&raw mut (*reply).body);
        (*reply).code = 500 as ::core::ffi::c_int;
        (*reply).status = b"Internal server error\0" as *const u8
            as *const ::core::ffi::c_char;
        return true_0 != 0;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_entity_from_path(
    mut world: *mut ecs_world_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    let mut e: ecs_entity_t = ecs_lookup_path_w_sep(
        world,
        0 as ecs_entity_t,
        path,
        b"/\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        false_0 != 0,
    );
    if e == 0 {
        flecs_reply_error(
            reply,
            b"entity '%s' not found\0" as *const u8 as *const ::core::ffi::c_char,
            path,
        );
        (*reply).code = 404 as ::core::ffi::c_int;
    }
    return e;
}
unsafe extern "C" fn flecs_rest_get_type_info(
    mut world: *mut ecs_world_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> bool {
    ecs_log_(
        2 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
            as *const ::core::ffi::c_char,
        274 as int32_t,
        b"rest: request type info '%s'\0" as *const u8 as *const ::core::ffi::c_char,
        path,
    );
    let mut e: ecs_entity_t = 0;
    e = flecs_rest_entity_from_path(world, reply, path);
    if e == 0 {
        return true_0 != 0;
    }
    let mut json: *mut ::core::ffi::c_char = ecs_type_info_to_json(world, e);
    if json.is_null() {
        flecs_reply_error(
            reply,
            b"failed to serialize type info for '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
        );
        (*reply).code = 500 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    ecs_strbuf_appendstr(&raw mut (*reply).body, json);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(json as *mut ::core::ffi::c_void);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_get_component(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> bool {
    let mut e: ecs_entity_t = 0;
    e = flecs_rest_entity_from_path(world, reply, path);
    if e == 0 {
        return true_0 != 0;
    }
    let mut component: *const ::core::ffi::c_char = ecs_http_get_param(
        req,
        b"component\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if component.is_null() {
        flecs_reply_error(
            reply,
            b"missing component for remove endpoint\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut id: ecs_entity_t = 0;
    if flecs_id_parse(world, path, component, &raw mut id).is_null() {
        flecs_reply_error(
            reply,
            b"unresolved component '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            component,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut type_0: ecs_entity_t = ecs_get_typeid(world, id as ecs_id_t);
    if type_0 == 0 {
        flecs_reply_error(
            reply,
            b"component '%s' is not a type\0" as *const u8 as *const ::core::ffi::c_char,
            component,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut ptr: *const ::core::ffi::c_void = ecs_get_id(world, e, id as ecs_id_t);
    if ptr.is_null() {
        flecs_reply_error(
            reply,
            b"failed to get component '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            component,
        );
        (*reply).code = 500 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    ecs_ptr_to_json_buf(world, type_0, ptr, &raw mut (*reply).body);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_put_component(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> bool {
    let mut e: ecs_entity_t = 0;
    e = flecs_rest_entity_from_path(world, reply, path);
    if e == 0 {
        return true_0 != 0;
    }
    let mut component: *const ::core::ffi::c_char = ecs_http_get_param(
        req,
        b"component\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if component.is_null() {
        flecs_reply_error(
            reply,
            b"missing component for remove endpoint\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut id: ecs_entity_t = 0;
    if flecs_id_parse(world, path, component, &raw mut id).is_null() {
        flecs_reply_error(
            reply,
            b"unresolved component '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            component,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut data: *const ::core::ffi::c_char = ecs_http_get_param(
        req,
        b"value\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if data.is_null() {
        ecs_add_id(world, e, id as ecs_id_t);
        return true_0 != 0;
    }
    let mut ti: *const ecs_type_info_t = ecs_get_type_info(world, id as ecs_id_t);
    if ti.is_null() {
        flecs_reply_error(
            reply,
            b"component '%s' is not a type\0" as *const u8 as *const ::core::ffi::c_char,
            component,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut ptr: *mut ::core::ffi::c_void = ecs_os_api
        .malloc_
        .expect("non-null function pointer")((*ti).size);
    if ptr.is_null() {
        flecs_reply_error(
            reply,
            b"failed to create component '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            component,
        );
        (*reply).code = 500 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut cur: *const ::core::ffi::c_void = ecs_get_id(world, e, id as ecs_id_t);
    if !cur.is_null() {
        flecs_type_info_copy_ctor(ptr, cur, 1 as int32_t, ti);
    } else {
        memset(ptr, 0 as ::core::ffi::c_int, (*ti).size as size_t);
        flecs_type_info_ctor(ptr, 1 as int32_t, ti);
    }
    let mut type_0: ecs_entity_t = (*ti).component;
    let mut valid: bool = !ecs_ptr_from_json(
            world,
            type_0,
            ptr,
            data,
            ::core::ptr::null::<ecs_from_json_desc_t>(),
        )
        .is_null();
    if valid {
        ecs_set_id(
            world,
            e,
            id as ecs_id_t,
            flecs_ito_(
                ::core::mem::size_of::<size_t>() as size_t,
                flecs_signed_size_t__ != 0,
                (*ti).size < 0 as ecs_size_t,
                (*ti).size as uint64_t,
                b"illegal conversion from value (ti->size) to type size_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as size_t,
            ptr,
        );
    }
    flecs_type_info_dtor(ptr, 1 as int32_t, ti);
    ecs_os_api.free_.expect("non-null function pointer")(ptr);
    if !valid {
        flecs_reply_error(
            reply,
            b"invalid value for component '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            component,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_delete_component(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> bool {
    let mut e: ecs_entity_t = 0;
    e = flecs_rest_entity_from_path(world, reply, path);
    if e == 0 {
        return true_0 != 0;
    }
    let mut component: *const ::core::ffi::c_char = ecs_http_get_param(
        req,
        b"component\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if component.is_null() {
        flecs_reply_error(
            reply,
            b"missing component for remove endpoint\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut id: ecs_entity_t = 0;
    if flecs_id_parse(world, path, component, &raw mut id).is_null() {
        flecs_reply_error(
            reply,
            b"unresolved component '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            component,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    ecs_remove_id(world, e, id as ecs_id_t);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_delete_entity(
    mut world: *mut ecs_world_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> bool {
    let mut e: ecs_entity_t = 0;
    e = flecs_rest_entity_from_path(world, reply, path);
    if e == 0 {
        return true_0 != 0;
    }
    ecs_delete(world, e);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_toggle(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> bool {
    let mut e: ecs_entity_t = 0;
    e = flecs_rest_entity_from_path(world, reply, path);
    if e == 0 {
        return true_0 != 0;
    }
    let mut enable: bool = true_0 != 0;
    flecs_rest_bool_param(
        req,
        b"enable\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut enable,
    );
    let mut component: *const ::core::ffi::c_char = ecs_http_get_param(
        req,
        b"component\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if component.is_null() {
        ecs_enable(world, e, enable);
        return true_0 != 0;
    }
    let mut id: ecs_entity_t = 0;
    if flecs_id_parse(world, path, component, &raw mut id).is_null() {
        flecs_reply_error(
            reply,
            b"unresolved component '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            component,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut rel: ecs_entity_t = 0 as ecs_entity_t;
    if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
    {
        rel = ecs_get_alive(
            world,
            ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t,
        );
    } else {
        rel = (id as ::core::ffi::c_ulonglong & ECS_COMPONENT_MASK) as ecs_entity_t;
    }
    if !ecs_has_id(world, rel, EcsCanToggle as ecs_id_t) {
        flecs_reply_error(
            reply,
            b"cannot toggle component '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            component,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    ecs_enable_id(world, e, id as ecs_id_t, enable);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_script(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> bool {
    let mut script: ecs_entity_t = flecs_rest_entity_from_path(world, reply, path);
    if script == 0 {
        ecs_strbuf_reset(&raw mut (*reply).body);
        (*reply).code = 200 as ::core::ffi::c_int;
        let mut fresh0: ecs_entity_desc_t = ecs_entity_desc_t {
            _canary: 0,
            id: 0,
            parent: 0,
            name: path,
            sep: b"/\0" as *const u8 as *const ::core::ffi::c_char,
            root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
            symbol: ::core::ptr::null::<::core::ffi::c_char>(),
            use_low_id: false,
        };
        script = ecs_entity_init(world, &raw mut fresh0);
        if script == 0 {
            flecs_reply_error(
                reply,
                b"invalid script name '%s'\0" as *const u8 as *const ::core::ffi::c_char,
                path,
            );
            (*reply).code = 400 as ::core::ffi::c_int;
            return true_0 != 0;
        }
    }
    let mut check_file: bool = false_0 != 0;
    flecs_rest_bool_param(
        req,
        b"check_file\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut check_file,
    );
    let mut save_file: bool = false_0 != 0;
    flecs_rest_bool_param(
        req,
        b"save_file\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut save_file,
    );
    let mut code: *const ::core::ffi::c_char = ecs_http_get_param(
        req,
        b"code\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if code.is_null() {
        code = (*req).body;
    }
    let mut try_0: bool = false_0 != 0;
    flecs_rest_bool_param(
        req,
        b"try\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut try_0,
    );
    if code.is_null() {
        code = b"\0" as *const u8 as *const ::core::ffi::c_char;
    }
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    let mut s: *const EcsScript = ecs_get_id(
        world,
        script,
        FLECS_IDEcsScriptID_ as ecs_id_t,
    ) as *const EcsScript;
    if !s.is_null() && !(*s).filename.is_null() && save_file as ::core::ffi::c_int != 0 {
        let mut f: *mut FILE = ecs_os_api
            .fopen_
            .expect(
                "non-null function pointer",
            )((*s).filename, b"w\0" as *const u8 as *const ::core::ffi::c_char);
        ecs_os_api
            .fwrite_
            .expect(
                "non-null function pointer",
            )(code as *const ::core::ffi::c_void, strlen(code), 1 as size_t, f);
        ecs_os_api.fclose_.expect("non-null function pointer")(f);
    }
    if !s.is_null() && check_file as ::core::ffi::c_int != 0 {
        ecs_strbuf_appendstrn(
            &raw mut (*reply).body,
            b"\"changed\": \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        if !(*s).filename.is_null() {
            let mut file_is_same: bool = false;
            let mut file_code: *mut ::core::ffi::c_char = flecs_load_from_file(
                (*s).filename,
            );
            if file_code.is_null() {
                file_is_same = *code.offset(0 as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int == '\0' as i32;
            } else {
                file_is_same = strcmp(code, file_code) == 0;
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(file_code as *mut ::core::ffi::c_void);
            }
            ecs_strbuf_appendstr(
                &raw mut (*reply).body,
                if file_is_same as ::core::ffi::c_int != 0 {
                    b"false\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"true\0" as *const u8 as *const ::core::ffi::c_char
                },
            );
        } else {
            ecs_strbuf_appendstr(
                &raw mut (*reply).body,
                b"false\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    let mut fresh1: ecs_script_desc_t = ecs_script_desc_t {
        entity: script,
        filename: ::core::ptr::null::<::core::ffi::c_char>(),
        code: code,
        skip_unknown: false,
        ir: false,
    };
    ecs_script_init(world, &raw mut fresh1);
    s = ecs_get_id(world, script, FLECS_IDEcsScriptID_ as ecs_id_t) as *const EcsScript;
    if s.is_null() || !(*s).error.is_null() {
        if check_file {
            ecs_strbuf_appendstrn(
                &raw mut (*reply).body,
                b", \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
        let mut escaped_err: *mut ::core::ffi::c_char = flecs_astresc(
            '"' as i32 as ::core::ffi::c_char,
            if !s.is_null() && !(*s).error.is_null() {
                (*s).error as *const ::core::ffi::c_char
            } else {
                b"failed to update script\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
        ecs_strbuf_append(
            &raw mut (*reply).body,
            b"\"error\": \"%s\"\0" as *const u8 as *const ::core::ffi::c_char,
            escaped_err,
        );
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(escaped_err as *mut ::core::ffi::c_void);
        if !try_0 {
            (*reply).code = 400 as ::core::ffi::c_int;
        }
    }
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"}\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_call(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> bool {
    let mut result: ecs_value_t = ecs_value_t {
        type_0: 0,
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut ok: bool = false;
    let mut current_block: u64;
    let mut function: ecs_entity_t = flecs_rest_entity_from_path(world, reply, path);
    if function == 0 {
        return true_0 != 0;
    }
    let mut func: *const EcsScriptFunction = ecs_get_id(
        world,
        function,
        FLECS_IDEcsScriptFunctionID_ as ecs_id_t,
    ) as *const EcsScriptFunction;
    if func.is_null() {
        flecs_reply_error(
            reply,
            b"entity '%s' is not a script function\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    if (*func).callback.is_none()
        || ecs_get_type_info(world, (*func).return_type as ecs_id_t).is_null()
    {
        flecs_reply_error(
            reply,
            b"function '%s' cannot be called synchronously\0" as *const u8
                as *const ::core::ffi::c_char,
            path,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut i: int32_t = 0;
    let mut param_count: int32_t = ecs_vec_count(&raw const (*func).params);
    let mut params: *mut ecs_script_parameter_t = ecs_vec_first(
        &raw const (*func).params,
    ) as *mut ecs_script_parameter_t;
    let mut args: *mut ecs_value_t = if param_count != 0 {
        ecs_os_api
            .calloc_
            .expect(
                "non-null function pointer",
            )(
            ::core::mem::size_of::<ecs_value_t>() as ecs_size_t
                * param_count as ecs_size_t,
        ) as *mut ecs_value_t
    } else {
        ::core::ptr::null_mut::<ecs_value_t>()
    };
    i = 0 as ::core::ffi::c_int as int32_t;
    loop {
        if !(i < param_count) {
            current_block = 18153031941552419006;
            break;
        }
        let mut value: *const ::core::ffi::c_char = ecs_http_get_param(
            req,
            (*params.offset(i as isize)).name,
        );
        if value.is_null() {
            flecs_reply_error(
                reply,
                b"missing argument '%s'\0" as *const u8 as *const ::core::ffi::c_char,
                (*params.offset(i as isize)).name,
            );
            (*reply).code = 400 as ::core::ffi::c_int;
            current_block = 6092112256185410607;
            break;
        } else if ecs_get_type_info(
                world,
                (*params.offset(i as isize)).type_0 as ecs_id_t,
            )
            .is_null()
        {
            flecs_reply_error(
                reply,
                b"invalid type for argument '%s'\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*params.offset(i as isize)).name,
            );
            (*reply).code = 500 as ::core::ffi::c_int;
            current_block = 6092112256185410607;
            break;
        } else {
            *args.offset(i as isize) = ecs_value_new(
                world,
                (*params.offset(i as isize)).type_0,
            );
            let mut primitive: *const EcsPrimitive = ecs_get_id(
                world,
                (*params.offset(i as isize)).type_0,
                FLECS_IDEcsPrimitiveID_ as ecs_id_t,
            ) as *const EcsPrimitive;
            if !primitive.is_null()
                && (*primitive).kind as ::core::ffi::c_uint
                    == EcsString as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let ref mut fresh4 = *((*args.offset(i as isize)).ptr
                    as *mut ecs_string_t);
                *fresh4 = ecs_os_strdup_(value) as ecs_string_t;
            } else if !primitive.is_null()
                && (*primitive).kind as ::core::ffi::c_uint
                    == EcsChar as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                if *value.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '\0' as i32
                    || *value.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int != '\0' as i32
                {
                    flecs_reply_error(
                        reply,
                        b"invalid value for argument '%s'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*params.offset(i as isize)).name,
                    );
                    (*reply).code = 400 as ::core::ffi::c_int;
                    current_block = 6092112256185410607;
                    break;
                } else {
                    *((*args.offset(i as isize)).ptr as *mut ::core::ffi::c_char) = *value
                        .offset(0 as ::core::ffi::c_int as isize);
                }
            } else {
                flecs_log_capture_push(true_0 != 0);
                let mut desc: ecs_expr_eval_desc_t = ecs_expr_eval_desc_t {
                    name: ::core::ptr::null::<::core::ffi::c_char>(),
                    expr: ::core::ptr::null::<::core::ffi::c_char>(),
                    vars: ::core::ptr::null::<ecs_script_vars_t>(),
                    type_0: (*params.offset(i as isize)).type_0,
                    lookup_action: None,
                    lookup_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                    disable_folding: false,
                    disable_dynamic_variable_binding: false,
                    allow_unresolved_identifiers: false,
                    partial: false,
                    runtime: ::core::ptr::null_mut::<ecs_script_runtime_t>(),
                    script_visitor: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                };
                let mut ptr: *const ::core::ffi::c_char = ecs_expr_run(
                    world,
                    value,
                    args.offset(i as isize) as *mut ecs_value_t,
                    &raw mut desc,
                );
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(flecs_log_capture_pop() as *mut ::core::ffi::c_void);
                if ptr.is_null()
                    || *ptr.offset(0 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int != '\0' as i32
                {
                    flecs_reply_error(
                        reply,
                        b"invalid value for argument '%s'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*params.offset(i as isize)).name,
                    );
                    (*reply).code = 400 as ::core::ffi::c_int;
                    current_block = 6092112256185410607;
                    break;
                }
            }
            i += 1;
        }
    }
    match current_block {
        18153031941552419006 => {
            result = ecs_value_t {
                type_0: 0 as ecs_entity_t,
                ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            };
            flecs_log_capture_push(true_0 != 0);
            ok = ecs_function_call(world, function, param_count, args, &raw mut result)
                == 0 as ::core::ffi::c_int;
            flecs_rest_reply_capture(reply, ok);
            if ok {
                if ecs_ptr_to_json_buf(
                    world,
                    result.type_0,
                    result.ptr,
                    &raw mut (*reply).body,
                ) != 0
                {
                    flecs_reply_error(
                        reply,
                        b"failed to serialize result of function '%s'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        path,
                    );
                    (*reply).code = 500 as ::core::ffi::c_int;
                }
            }
            ecs_value_fini(world, &raw mut result);
        }
        _ => {}
    }
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < param_count {
        ecs_value_fini(world, args.offset(i as isize) as *mut ecs_value_t);
        i += 1;
    }
    ecs_os_api
        .free_
        .expect("non-null function pointer")(args as *mut ::core::ffi::c_void);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_command_import(mut world: *mut ecs_world_t) {
    if ecs_lookup(
        world,
        b"flecs.script.shell\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0
    {
        ecs_import_c(
            world,
            Some(FlecsScriptShellImport as unsafe extern "C" fn(*mut ecs_world_t) -> ()),
            b"FlecsScriptShell\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn flecs_rest_command_session(
    mut world: *mut ecs_world_t,
    mut reply: *mut ecs_http_reply_t,
    mut id_str: *const ::core::ffi::c_char,
    mut remainder: *mut *const ::core::ffi::c_char,
) -> ecs_entity_t {
    let mut end: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut session: ecs_entity_t = strtoull(
        id_str,
        &raw mut end,
        10 as ::core::ffi::c_int,
    ) as ecs_entity_t;
    if end == id_str as *mut ::core::ffi::c_char || session == 0
        || !ecs_is_alive(world, session)
        || !ecs_has_id(world, session, FLECS_IDEcsCommandSessionID_ as ecs_id_t)
    {
        flecs_reply_error(
            reply,
            b"invalid command session\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*reply).code = 404 as ::core::ffi::c_int;
        return 0 as ecs_entity_t;
    }
    *remainder = end;
    return session;
}
unsafe extern "C" fn flecs_rest_command_string(
    mut world: *mut ecs_world_t,
    mut str: *const ::core::ffi::c_char,
    mut buf: *mut ecs_strbuf_t,
) {
    ecs_ptr_to_json_buf(
        world,
        FLECS_IDecs_string_tID_,
        &raw mut str as *const ::core::ffi::c_void,
        buf,
    );
}
unsafe extern "C" fn flecs_rest_command_elems_to_json(
    mut world: *mut ecs_world_t,
    mut elem_type: ecs_entity_t,
    mut elems: *const ::core::ffi::c_void,
    mut count: int32_t,
    mut offset: int32_t,
    mut limit: int32_t,
    mut buf: *mut ecs_strbuf_t,
    mut more: *mut bool,
) {
    let mut ti: *const ecs_type_info_t = ecs_get_type_info(world, elem_type as ecs_id_t);
    let mut i: int32_t = 0;
    let mut end: int32_t = count;
    if limit >= 0 as int32_t && offset + limit < count {
        end = offset + limit;
    }
    ecs_strbuf_appendch(buf, '[' as i32 as ::core::ffi::c_char);
    i = offset;
    while i < end {
        if i != offset {
            ecs_strbuf_appendstrn(
                buf,
                b", \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
        ecs_ptr_to_json_buf(
            world,
            elem_type,
            (elems as uintptr_t)
                .wrapping_add(((*ti).size * i as ecs_size_t) as uintptr_t)
                as *mut ::core::ffi::c_void,
            buf,
        );
        i += 1;
    }
    ecs_strbuf_appendch(buf, ']' as i32 as ::core::ffi::c_char);
    *more = end < count;
}
unsafe extern "C" fn flecs_rest_command_lines_to_json(
    mut world: *mut ecs_world_t,
    mut str: *const ::core::ffi::c_char,
    mut offset: int32_t,
    mut limit: int32_t,
    mut buf: *mut ecs_strbuf_t,
    mut more: *mut bool,
) {
    let mut lines: ecs_strbuf_t = ECS_STRBUF_INIT;
    let mut ptr: *const ::core::ffi::c_char = if !str.is_null() {
        str
    } else {
        b"\0" as *const u8 as *const ::core::ffi::c_char
    };
    let mut line: int32_t = 0 as int32_t;
    *more = false_0 != 0;
    while *ptr.offset(0 as ::core::ffi::c_int as isize) != 0 {
        let mut end: *const ::core::ffi::c_char = strchr(ptr, '\n' as i32);
        if end.is_null() {
            end = ptr.offset(strlen(ptr) as ecs_size_t as isize);
        }
        if limit >= 0 as int32_t && line >= offset + limit {
            *more = true_0 != 0;
            break;
        } else {
            if line >= offset {
                ecs_strbuf_appendstrn(
                    &raw mut lines,
                    ptr,
                    flecs_ito_(
                        ::core::mem::size_of::<int32_t>() as size_t,
                        flecs_signed_int32_t__ != 0,
                        (end.offset_from(ptr) as ::core::ffi::c_long
                            + (if *end.offset(0 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int != 0
                            {
                                1 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
                        (end.offset_from(ptr) as ::core::ffi::c_long
                            + (if *end.offset(0 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_int != 0
                            {
                                1 as ::core::ffi::c_int
                            } else {
                                0 as ::core::ffi::c_int
                            }) as ::core::ffi::c_long) as uint64_t,
                        b"illegal conversion from value (end - ptr + (end[0] ? 1 : 0)) to type int32_t\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ) as int32_t,
                );
            }
            line += 1;
            ptr = if *end.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                != 0
            {
                end.offset(1 as ::core::ffi::c_int as isize)
            } else {
                end
            };
        }
    }
    let mut result: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut lines);
    flecs_rest_command_string(
        world,
        if !result.is_null() {
            result as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
        buf,
    );
    ecs_os_api
        .free_
        .expect("non-null function pointer")(result as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn flecs_rest_command_value_to_json(
    mut world: *mut ecs_world_t,
    mut value: *const ecs_value_t,
    mut offset: int32_t,
    mut limit: int32_t,
    mut buf: *mut ecs_strbuf_t,
) {
    let mut more: bool = false_0 != 0;
    let mut sliced: bool = true_0 != 0;
    ecs_strbuf_appendstrn(
        buf,
        b"\"type\":\"\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    let mut type_path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
        world,
        0 as ecs_entity_t,
        (*value).type_0,
        b".\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    ecs_strbuf_appendstr(buf, type_path);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(type_path as *mut ::core::ffi::c_void);
    ecs_strbuf_appendstrn(
        buf,
        b"\", \"result\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    let mut vt: *const EcsVector = ecs_get_id(
        world,
        (*value).type_0,
        FLECS_IDEcsVectorID_ as ecs_id_t,
    ) as *const EcsVector;
    let mut at: *const EcsArray = ecs_get_id(
        world,
        (*value).type_0,
        FLECS_IDEcsArrayID_ as ecs_id_t,
    ) as *const EcsArray;
    if (*value).type_0 == FLECS_IDecs_string_tID_ {
        flecs_rest_command_lines_to_json(
            world,
            *((*value).ptr as *mut *mut ::core::ffi::c_char),
            offset,
            limit,
            buf,
            &raw mut more,
        );
    } else if !vt.is_null() {
        let mut v: *const ecs_vec_t = (*value).ptr as *const ecs_vec_t;
        flecs_rest_command_elems_to_json(
            world,
            (*vt).type_0,
            (*v).array,
            ecs_vec_count(v),
            offset,
            limit,
            buf,
            &raw mut more,
        );
    } else if !at.is_null() {
        flecs_rest_command_elems_to_json(
            world,
            (*at).type_0,
            (*value).ptr,
            (*at).count,
            offset,
            limit,
            buf,
            &raw mut more,
        );
    } else {
        sliced = false_0 != 0;
        if ecs_ptr_to_json_buf(world, (*value).type_0, (*value).ptr, buf) != 0 {
            ecs_strbuf_appendstrn(
                buf,
                b"null\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
    }
    if sliced {
        ecs_strbuf_append(
            buf,
            b", \"more\":%s\0" as *const u8 as *const ::core::ffi::c_char,
            if more as ::core::ffi::c_int != 0 {
                b"true\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"false\0" as *const u8 as *const ::core::ffi::c_char
            },
        );
    }
}
unsafe extern "C" fn flecs_rest_command_new_session(
    mut world: *mut ecs_world_t,
    mut reply: *mut ecs_http_reply_t,
) -> bool {
    flecs_rest_command_import(world);
    let mut session: ecs_entity_t = ecs_shell_session_init(
        world,
        ::core::ptr::null::<ecs_shell_session_desc_t>(),
    );
    ecs_strbuf_append(
        &raw mut (*reply).body,
        b"{\"session\":%llu}\0" as *const u8 as *const ::core::ffi::c_char,
        session as ::core::ffi::c_ulonglong,
    );
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_command_delete_session(
    mut world: *mut ecs_world_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> bool {
    flecs_rest_command_import(world);
    let mut remainder: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut session: ecs_entity_t = flecs_rest_command_session(
        world,
        reply,
        path,
        &raw mut remainder,
    );
    if session != 0 {
        ecs_delete(world, session);
        ecs_strbuf_appendstrn(
            &raw mut (*reply).body,
            b"{}\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_command_resource(
    mut world: *mut ecs_world_t,
    mut reply: *mut ecs_http_reply_t,
    mut session: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
) -> bool {
    let mut size: ecs_size_t = 0 as ecs_size_t;
    let mut content_type: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut data: *mut ::core::ffi::c_void = ecs_shell_resource_read(
        world,
        session,
        name,
        &raw mut size,
        &raw mut content_type,
    );
    if data.is_null() {
        flecs_reply_error(
            reply,
            b"invalid resource\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*reply).code = 404 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        data as *const ::core::ffi::c_char,
        size as int32_t,
    );
    (*reply).content_type = content_type;
    ecs_os_api.free_.expect("non-null function pointer")(data);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_command_get(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> bool {
    flecs_rest_command_import(world);
    let mut remainder: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut session: ecs_entity_t = flecs_rest_command_session(
        world,
        reply,
        path,
        &raw mut remainder,
    );
    if session == 0 {
        return true_0 != 0;
    }
    if strncmp(
        remainder,
        b"/resource/\0" as *const u8 as *const ::core::ffi::c_char,
        10 as ::core::ffi::c_int as size_t,
    ) == 0
    {
        return flecs_rest_command_resource(
            world,
            reply,
            session,
            remainder.offset(10 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char,
        );
    }
    if strcmp(remainder, b"/history\0" as *const u8 as *const ::core::ffi::c_char) != 0 {
        return false_0 != 0;
    }
    let mut offset: int32_t = 0 as int32_t;
    let mut limit: int32_t = -(1 as int32_t);
    flecs_rest_int_param(
        req,
        b"offset\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut offset,
    );
    flecs_rest_int_param(
        req,
        b"limit\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut limit,
    );
    if offset < 0 as int32_t {
        offset = 0 as ::core::ffi::c_int as int32_t;
    }
    let mut results: bool = false_0 != 0;
    flecs_rest_bool_param(
        req,
        b"results\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut results,
    );
    let mut s: *const EcsCommandSession = ecs_get_id(
        world,
        session,
        FLECS_IDEcsCommandSessionID_ as ecs_id_t,
    ) as *const EcsCommandSession;
    let mut more: bool = false_0 != 0;
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"{\"history\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_command_elems_to_json(
        world,
        FLECS_IDecs_string_tID_,
        (*s).history.array,
        ecs_vec_count(&raw const (*s).history),
        offset,
        limit,
        &raw mut (*reply).body,
        &raw mut more,
    );
    if results {
        let mut array: *mut *mut ::core::ffi::c_char = ecs_vec_first(
            &raw const (*s).results,
        ) as *mut *mut ::core::ffi::c_char;
        let mut i: int32_t = 0;
        let mut end: int32_t = ecs_vec_count(&raw const (*s).results);
        if limit >= 0 as int32_t && offset + limit < end {
            end = offset + limit;
        }
        ecs_strbuf_appendstrn(
            &raw mut (*reply).body,
            b", \"results\":[\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        i = offset;
        while i < end {
            if i != offset {
                ecs_strbuf_appendstrn(
                    &raw mut (*reply).body,
                    b", \0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
            if !(*array.offset(i as isize)).is_null() {
                ecs_strbuf_appendstr(&raw mut (*reply).body, *array.offset(i as isize));
            } else {
                ecs_strbuf_appendstrn(
                    &raw mut (*reply).body,
                    b"null\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
            }
            i += 1;
        }
        ecs_strbuf_appendch(&raw mut (*reply).body, ']' as i32 as ::core::ffi::c_char);
    }
    ecs_strbuf_append(
        &raw mut (*reply).body,
        b", \"more\":%s}\0" as *const u8 as *const ::core::ffi::c_char,
        if more as ::core::ffi::c_int != 0 {
            b"true\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"false\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_command_run(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> bool {
    flecs_rest_command_import(world);
    let mut remainder: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut session: ecs_entity_t = flecs_rest_command_session(
        world,
        reply,
        path,
        &raw mut remainder,
    );
    if session == 0 {
        return true_0 != 0;
    }
    if *remainder.offset(0 as ::core::ffi::c_int as isize) != 0 {
        return false_0 != 0;
    }
    let mut offset: int32_t = 0 as int32_t;
    let mut limit: int32_t = -(1 as int32_t);
    flecs_rest_int_param(
        req,
        b"offset\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut offset,
    );
    flecs_rest_int_param(
        req,
        b"limit\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut limit,
    );
    if offset < 0 as int32_t {
        offset = 0 as ::core::ffi::c_int as int32_t;
    }
    let mut result: ecs_shell_result_t = ecs_shell_run(
        world,
        session,
        if !(*req).body.is_null() {
            (*req).body as *const ::core::ffi::c_char
        } else {
            b"\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"{\"results\":[\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    let mut values: *const ecs_value_t = ecs_vec_first(&raw mut result.results)
        as *const ecs_value_t;
    let mut i: int32_t = 0;
    let mut value_count: int32_t = ecs_vec_count(&raw mut result.results);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < value_count {
        if i != 0 {
            ecs_strbuf_appendstrn(
                &raw mut (*reply).body,
                b", \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
        ecs_strbuf_appendch(&raw mut (*reply).body, '{' as i32 as ::core::ffi::c_char);
        if (*values.offset(i as isize)).type_0 != 0 {
            flecs_rest_command_value_to_json(
                world,
                values.offset(i as isize) as *const ecs_value_t,
                offset,
                limit,
                &raw mut (*reply).body,
            );
        }
        ecs_strbuf_appendch(&raw mut (*reply).body, '}' as i32 as ::core::ffi::c_char);
        i += 1;
    }
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"], \"errors\":[\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    let mut errors: *mut *mut ::core::ffi::c_char = ecs_vec_first(&raw mut result.errors)
        as *mut *mut ::core::ffi::c_char;
    let mut count: int32_t = ecs_vec_count(&raw mut result.errors);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if i != 0 {
            ecs_strbuf_appendstrn(
                &raw mut (*reply).body,
                b", \0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
        flecs_rest_command_string(
            world,
            *errors.offset(i as isize),
            &raw mut (*reply).body,
        );
        i += 1;
    }
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"]}\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    if count != 0
        && (value_count == 0
            || (*values.offset((value_count - 1 as int32_t) as isize)).type_0 == 0)
    {
        (*reply).code = 400 as ::core::ffi::c_int;
    }
    ecs_shell_result_fini(world, &raw mut result);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_shrink_memory(
    mut world: *mut ecs_world_t,
    mut ctx: *mut ::core::ffi::c_void,
) {
    ecs_shrink(world);
}
unsafe extern "C" fn flecs_rest_action(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
    mut path: *const ::core::ffi::c_char,
) -> bool {
    let mut action: *mut ::core::ffi::c_char = (*req)
        .path
        .offset(7 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char;
    ecs_log_(
        2 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
            as *const ::core::ffi::c_char,
        1052 as int32_t,
        b"rest: run action '%s'\0" as *const u8 as *const ::core::ffi::c_char,
        action,
    );
    if strcmp(action, b"shrink_memory\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        if ecs_world_get_flags(world) & EcsWorldFrameInProgress as ecs_flags32_t != 0 {
            ecs_run_post_frame(
                world,
                Some(
                    flecs_rest_shrink_memory
                        as unsafe extern "C" fn(
                            *mut ecs_world_t,
                            *mut ::core::ffi::c_void,
                        ) -> (),
                ),
                NULL,
            );
        } else {
            flecs_rest_shrink_memory(world, NULL);
        }
    } else {
        flecs_reply_error(
            reply,
            b"unknown action '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            action,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_reply_capture(
    mut reply: *mut ecs_http_reply_t,
    mut ok: bool,
) {
    let mut err: *mut ::core::ffi::c_char = flecs_log_capture_pop();
    if !ok {
        if !err.is_null() {
            let mut escaped_err: *mut ::core::ffi::c_char = flecs_astresc(
                '"' as i32 as ::core::ffi::c_char,
                err,
            );
            flecs_reply_error(
                reply,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                escaped_err,
            );
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(escaped_err as *mut ::core::ffi::c_void);
        }
        (*reply).code = 400 as ::core::ffi::c_int;
    }
    ecs_os_api
        .free_
        .expect("non-null function pointer")(err as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn flecs_rest_iter_to_reply(
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
    mut query: *mut ::core::ffi::c_void,
    mut it: *mut ecs_iter_t,
) -> bool {
    let mut desc: ecs_iter_to_json_desc_t = ECS_ITER_TO_JSON_INIT;
    flecs_rest_parse_json_ser_iter_params(&raw mut desc, req);
    desc.query = query;
    let mut offset: int32_t = 0 as int32_t;
    let mut limit: int32_t = 1000 as int32_t;
    flecs_rest_int_param(
        req,
        b"offset\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut offset,
    );
    flecs_rest_int_param(
        req,
        b"limit\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut limit,
    );
    if offset < 0 as int32_t || limit < 0 as int32_t {
        flecs_reply_error(
            reply,
            b"invalid offset/limit parameter\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        return true_0 != 0;
    }
    let mut pit: ecs_iter_t = ecs_page_iter(it, offset, limit);
    return ecs_iter_to_json_buf(&raw mut pit, &raw mut (*reply).body, &raw mut desc)
        == 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_rest_reply_existing_query(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
    mut name: *const ::core::ffi::c_char,
) -> bool {
    let mut current_block: u64;
    let mut qe: ecs_entity_t = ecs_lookup(world, name);
    if qe == 0 {
        flecs_reply_error(
            reply,
            b"unresolved identifier '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            name,
        );
        (*reply).code = 404 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut try_0: bool = false_0 != 0;
    flecs_rest_bool_param(
        req,
        b"try\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut try_0,
    );
    let mut q: *mut ecs_query_t = ::core::ptr::null_mut::<ecs_query_t>();
    let mut poly_comp: *const EcsPoly = ecs_get_id(
        world,
        qe,
        ECS_PAIR
            | (FLECS_IDEcsPolyID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsQuery as uint32_t as ecs_id_t),
    ) as *const EcsPoly;
    if poly_comp.is_null() {
        poly_comp = ecs_get_id(
            world,
            qe,
            ECS_PAIR
                | (FLECS_IDEcsPolyID_ << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsObserver as uint32_t as ecs_id_t),
        ) as *const EcsPoly;
        if !poly_comp.is_null() {
            q = (*((*poly_comp).poly as *mut ecs_observer_t)).query;
        } else {
            flecs_reply_error(
                reply,
                b"resolved identifier '%s' is not a query\0" as *const u8
                    as *const ::core::ffi::c_char,
                name,
            );
            (*reply).code = 400 as ::core::ffi::c_int;
            return true_0 != 0;
        }
    } else {
        q = (*poly_comp).poly as *mut ecs_query_t;
    }
    if q.is_null() {
        flecs_reply_error(
            reply,
            b"query '%s' is not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
            name,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut it: ecs_iter_t = ecs_query_iter(world, q);
    ecs_log_(
        2 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
            as *const ::core::ffi::c_char,
        1151 as int32_t,
        b"rest: request query '%s'\0" as *const u8 as *const ::core::ffi::c_char,
        name,
    );
    flecs_log_capture_push(try_0);
    let mut ok: bool = false_0 != 0;
    let mut vars: *const ::core::ffi::c_char = ecs_http_get_param(
        req,
        b"vars\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if !vars.is_null() {
        if ecs_query_args_parse(q, &raw mut it, vars).is_null() {
            ecs_iter_fini(&raw mut it);
            current_block = 3293270736411245155;
        } else {
            current_block = 11298138898191919651;
        }
    } else {
        current_block = 11298138898191919651;
    }
    match current_block {
        11298138898191919651 => {
            ok = flecs_rest_iter_to_reply(
                req,
                reply,
                q as *mut ::core::ffi::c_void,
                &raw mut it,
            );
        }
        _ => {}
    }
    flecs_rest_reply_capture(reply, ok);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_get_query(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
) -> bool {
    let mut q_name: *const ::core::ffi::c_char = ecs_http_get_param(
        req,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if !q_name.is_null() {
        return flecs_rest_reply_existing_query(world, req, reply, q_name);
    }
    let mut expr: *const ::core::ffi::c_char = ecs_http_get_param(
        req,
        b"expr\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if expr.is_null() {
        ecs_strbuf_appendstrn(
            &raw mut (*reply).body,
            b"Missing parameter 'expr'\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    let mut try_0: bool = false_0 != 0;
    flecs_rest_bool_param(
        req,
        b"try\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut try_0,
    );
    ecs_log_(
        2 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
            as *const ::core::ffi::c_char,
        1197 as int32_t,
        b"rest: request query '%s'\0" as *const u8 as *const ::core::ffi::c_char,
        expr,
    );
    flecs_log_capture_push(try_0);
    let mut fresh3: ecs_query_desc_t = ecs_query_desc_t {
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
        expr: expr,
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
    };
    let mut q: *mut ecs_query_t = ecs_query_init(world, &raw mut fresh3);
    let mut ok: bool = !q.is_null();
    if !q.is_null() {
        let mut it: ecs_iter_t = ecs_query_iter(world, q);
        ok = flecs_rest_iter_to_reply(
            req,
            reply,
            q as *mut ::core::ffi::c_void,
            &raw mut it,
        );
        ecs_query_fini(q);
    }
    flecs_rest_reply_capture(reply, ok);
    if q.is_null() && try_0 as ::core::ffi::c_int != 0 {
        (*reply).code = 200 as ::core::ffi::c_int;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_array_append_(
    mut reply: *mut ecs_strbuf_t,
    mut field: *const ::core::ffi::c_char,
    mut field_len: int32_t,
    mut values: *const ::core::ffi::c_float,
    mut t: int32_t,
) {
    ecs_strbuf_list_appendch(reply, '"' as i32 as ::core::ffi::c_char);
    ecs_strbuf_appendstrn(reply, field, field_len);
    ecs_strbuf_appendstrn(
        reply,
        b"\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_list_push(
        reply,
        b"[\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut i: int32_t = 0;
    i = t + 1 as int32_t;
    while i <= t + ECS_STAT_WINDOW as int32_t {
        let mut index: int32_t = i % ECS_STAT_WINDOW as int32_t;
        ecs_strbuf_list_next(reply);
        ecs_strbuf_appendflt(
            reply,
            *values.offset(index as isize) as ::core::ffi::c_double,
            '"' as i32 as ::core::ffi::c_char,
        );
        i += 1;
    }
    ecs_strbuf_list_pop(reply, b"]\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_rest_gauge_append(
    mut reply: *mut ecs_strbuf_t,
    mut m: *const ecs_metric_t,
    mut field: *const ::core::ffi::c_char,
    mut field_len: int32_t,
    mut t: int32_t,
    mut brief: *const ::core::ffi::c_char,
    mut brief_len: int32_t,
) {
    ecs_strbuf_list_appendch(reply, '"' as i32 as ::core::ffi::c_char);
    ecs_strbuf_appendstrn(reply, field, field_len);
    ecs_strbuf_appendstrn(
        reply,
        b"\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_list_push(
        reply,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_rest_array_append_(
        reply,
        b"avg\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        &raw const (*m).gauge.avg as *const ::core::ffi::c_float,
        t,
    );
    flecs_rest_array_append_(
        reply,
        b"min\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        &raw const (*m).gauge.min as *const ::core::ffi::c_float,
        t,
    );
    flecs_rest_array_append_(
        reply,
        b"max\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        &raw const (*m).gauge.max as *const ::core::ffi::c_float,
        t,
    );
    if !brief.is_null() {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"brief\":\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendstrn(reply, brief, brief_len);
        ecs_strbuf_appendch(reply, '"' as i32 as ::core::ffi::c_char);
    }
    ecs_strbuf_list_pop(reply, b"}\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_rest_counter_append(
    mut reply: *mut ecs_strbuf_t,
    mut m: *const ecs_metric_t,
    mut field: *const ::core::ffi::c_char,
    mut field_len: int32_t,
    mut t: int32_t,
    mut brief: *const ::core::ffi::c_char,
    mut brief_len: int32_t,
) {
    flecs_rest_gauge_append(reply, m, field, field_len, t, brief, brief_len);
}
unsafe extern "C" fn flecs_world_stats_to_json(
    mut reply: *mut ecs_strbuf_t,
    mut monitor_stats: *const EcsWorldStats,
) {
    let mut stats: *const ecs_world_stats_t = (*monitor_stats).stats;
    ecs_strbuf_list_push(
        reply,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).entities.count,
        b"entities.count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Alive entity ids in the world\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).entities.not_alive_count,
        b"entities.not_alive_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Not alive entity ids in the world\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).performance.fps,
        b"performance.fps\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Frames per second\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).performance.frame_time,
        b"performance.frame_time\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Time spent in frame\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).performance.system_time,
        b"performance.system_time\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Time spent on running systems in frame\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 39]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).performance.emit_time,
        b"performance.emit_time\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Time spent on notifying observers in frame\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 43]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).performance.merge_time,
        b"performance.merge_time\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Time spent on merging commands in frame\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 40]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).performance.rematch_time,
        b"performance.rematch_time\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Time spent on revalidating query caches in frame\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 49]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).commands.add_count,
        b"commands.add_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Add commands executed\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).commands.remove_count,
        b"commands.remove_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Remove commands executed\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).commands.delete_count,
        b"commands.delete_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Delete commands executed\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).commands.clear_count,
        b"commands.clear_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Clear commands executed\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).commands.set_count,
        b"commands.set_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Set commands executed\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).commands.ensure_count,
        b"commands.ensure_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Ensure commands executed\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).commands.modified_count,
        b"commands.modified_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Modified commands executed\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).commands.other_count,
        b"commands.other_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Misc commands executed\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).commands.discard_count,
        b"commands.discard_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Commands for already deleted entities\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 38]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).commands.batched_entity_count,
        b"commands.batched_entity_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Entities with batched commands\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).commands.batched_count,
        b"commands.batched_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Number of commands batched\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).frame.merge_count,
        b"frame.merge_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Number of merges (sync points)\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).frame.pipeline_build_count,
        b"frame.pipeline_build_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Pipeline rebuilds (happen when systems become active/enabled)\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 62]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).frame.systems_ran,
        b"frame.systems_ran\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Systems ran in frame\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).frame.observers_ran,
        b"frame.observers_ran\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Number of times an observer was invoked in frame\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 49]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).frame.event_emit_count,
        b"frame.event_emit_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Events emitted in frame\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).frame.rematch_count,
        b"frame.rematch_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Number of query cache revalidations\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).tables.count,
        b"tables.count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Tables in the world (including empty)\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 38]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).tables.empty_count,
        b"tables.empty_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Empty tables in the world\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).tables.create_count,
        b"tables.create_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Number of new tables created\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).tables.delete_count,
        b"tables.delete_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Number of tables deleted\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).components.tag_count,
        b"components.tag_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Tag ids in use\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).components.component_count,
        b"components.component_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Component ids in use\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).components.pair_count,
        b"components.pair_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Pair ids in use\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).components.type_count,
        b"components.type_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Registered component types\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).components.create_count,
        b"components.create_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Number of new component, tag and pair ids created\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 50]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).components.delete_count,
        b"components.delete_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Number of component, pair and tag ids deleted\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 46]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).queries.query_count,
        b"queries.query_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Queries in the world\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).queries.observer_count,
        b"queries.observer_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Observers in the world\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).queries.system_count,
        b"queries.system_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Systems in the world\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).memory.alloc_count,
        b"memory.alloc_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Allocations by OS API\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).memory.realloc_count,
        b"memory.realloc_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Reallocs by OS API\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).memory.free_count,
        b"memory.free_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Frees by OS API\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).memory.outstanding_alloc_count,
        b"memory.outstanding_alloc_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Outstanding allocations by OS API\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 34]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).memory.block_alloc_count,
        b"memory.block_alloc_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Blocks allocated by block allocators\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 37]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).memory.block_free_count,
        b"memory.block_free_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Blocks freed by block allocators\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).memory.block_outstanding_alloc_count,
        b"memory.block_outstanding_alloc_count\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 37]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Outstanding block allocations\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).memory.stack_alloc_count,
        b"memory.stack_alloc_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Pages allocated by stack allocators\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 36]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).memory.stack_free_count,
        b"memory.stack_free_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 24]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Pages freed by stack allocators\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 32]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        reply,
        &raw const (*stats).memory.stack_outstanding_alloc_count,
        b"memory.stack_outstanding_alloc_count\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 37]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Outstanding page allocations\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).http.request_received_count,
        b"http.request_received_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Received requests\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).http.request_invalid_count,
        b"http.request_invalid_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 27]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Received invalid requests\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).http.request_handled_ok_count,
        b"http.request_handled_ok_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Requests handled successfully\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).http.request_handled_error_count,
        b"http.request_handled_error_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Requests handled with error code\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).http.request_not_handled_count,
        b"http.request_not_handled_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 31]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Requests not handled (unknown endpoint)\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 40]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).http.request_preflight_count,
        b"http.request_preflight_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 29]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Preflight requests received\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 28]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).http.send_ok_count,
        b"http.send_ok_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Successful replies\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).http.send_error_count,
        b"http.send_error_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 22]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Unsuccessful replies\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).http.busy_count,
        b"http.busy_count\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).t,
        b"Dropped requests due to full send queue (503)\0" as *const u8
            as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 46]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_list_pop(reply, b"}\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_system_stats_to_json(
    mut world: *mut ecs_world_t,
    mut reply: *mut ecs_strbuf_t,
    mut system: ecs_entity_t,
    mut stats: *const ecs_system_stats_t,
) {
    ecs_strbuf_list_push(
        reply,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"name\":\"\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_get_path_w_sep_buf(
        world,
        0 as ecs_entity_t,
        system,
        b".\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        reply,
        true_0 != 0,
    );
    ecs_strbuf_appendch(reply, '"' as i32 as ::core::ffi::c_char);
    let mut disabled: bool = ecs_has_id(world, system, EcsDisabled as ecs_id_t);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"disabled\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendstr(
        reply,
        if disabled as ::core::ffi::c_int != 0 {
            b"true\0" as *const u8 as *const ::core::ffi::c_char
        } else {
            b"false\0" as *const u8 as *const ::core::ffi::c_char
        },
    );
    if !(*stats).task {
        flecs_rest_gauge_append(
            reply,
            &raw const (*stats).query.matched_table_count,
            b"matched_table_count\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
            (*stats).query.t,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        flecs_rest_gauge_append(
            reply,
            &raw const (*stats).query.matched_entity_count,
            b"matched_entity_count\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 21]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
            (*stats).query.t,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    flecs_rest_counter_append(
        reply,
        &raw const (*stats).time_spent,
        b"time_spent\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*stats).query.t,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_list_pop(reply, b"}\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_sync_stats_to_json(
    mut reply: *mut ecs_http_reply_t,
    mut pstats: *const ecs_pipeline_stats_t,
    mut stats: *const ecs_sync_stats_t,
) {
    ecs_strbuf_list_push(
        &raw mut (*reply).body,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_strbuf_list_appendstrn(
        &raw mut (*reply).body,
        b"\"multi_threaded\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendbool(&raw mut (*reply).body, (*stats).multi_threaded);
    ecs_strbuf_list_appendstrn(
        &raw mut (*reply).body,
        b"\"immediate\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendbool(&raw mut (*reply).body, (*stats).immediate);
    flecs_rest_gauge_append(
        &raw mut (*reply).body,
        &raw const (*stats).time_spent,
        b"time_spent\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*pstats).t,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_gauge_append(
        &raw mut (*reply).body,
        &raw const (*stats).commands_enqueued,
        b"commands_enqueued\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
        (*pstats).t,
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 1]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_list_pop(
        &raw mut (*reply).body,
        b"}\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn flecs_all_systems_stats_to_json(
    mut world: *mut ecs_world_t,
    mut reply: *mut ecs_http_reply_t,
    mut period: ecs_entity_t,
) {
    let mut stats: *const EcsSystemStats = ecs_get_id(
        world,
        EcsWorld,
        ECS_PAIR
            | (FLECS_IDEcsSystemStatsID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(period as uint32_t as ecs_id_t),
    ) as *const EcsSystemStats;
    ecs_strbuf_list_push(
        &raw mut (*reply).body,
        b"[\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if !stats.is_null() {
        let mut it: ecs_map_iter_t = ecs_map_iter(&raw const (*stats).stats);
        while ecs_map_next(&raw mut it) {
            let mut id: ecs_entity_t = *it.res.offset(0 as ::core::ffi::c_int as isize)
                as ecs_entity_t;
            let mut sys_stats: *mut ecs_system_stats_t = *it
                .res
                .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
                as *mut ::core::ffi::c_void as *mut ecs_system_stats_t;
            if !ecs_is_alive(world, id) {
                continue;
            }
            ecs_strbuf_list_next(&raw mut (*reply).body);
            flecs_system_stats_to_json(world, &raw mut (*reply).body, id, sys_stats);
        }
    }
    ecs_strbuf_list_pop(
        &raw mut (*reply).body,
        b"]\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn flecs_pipeline_stats_to_json(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
    mut period: ecs_entity_t,
) {
    let mut pstats: *mut ecs_pipeline_stats_t = ::core::ptr::null_mut::<
        ecs_pipeline_stats_t,
    >();
    let mut p: *const EcsPipeline = ::core::ptr::null::<EcsPipeline>();
    let mut ops: *mut ecs_pipeline_op_t = ::core::ptr::null_mut::<ecs_pipeline_op_t>();
    let mut systems: *mut *mut ecs_system_t = ::core::ptr::null_mut::<
        *mut ecs_system_t,
    >();
    let mut syncs: *mut ecs_sync_stats_t = ::core::ptr::null_mut::<ecs_sync_stats_t>();
    let mut s: int32_t = 0;
    let mut o: int32_t = 0;
    let mut op_count: int32_t = 0;
    let mut pipeline_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    flecs_rest_string_param(
        req,
        b"name\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut pipeline_name,
    );
    if pipeline_name.is_null()
        || strcmp(pipeline_name, b"all\0" as *const u8 as *const ::core::ffi::c_char)
            == 0
    {
        flecs_all_systems_stats_to_json(world, reply, period);
        return;
    }
    let mut e: ecs_entity_t = ecs_lookup(world, pipeline_name);
    if e == 0 {
        flecs_reply_error(
            reply,
            b"pipeline '%s' not found\0" as *const u8 as *const ::core::ffi::c_char,
            pipeline_name,
        );
        (*reply).code = 404 as ::core::ffi::c_int;
        return;
    }
    let mut stats: *const EcsPipelineStats = ecs_get_id(
        world,
        EcsWorld,
        ECS_PAIR
            | (FLECS_IDEcsPipelineStatsID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(period as uint32_t as ecs_id_t),
    ) as *const EcsPipelineStats;
    let mut system_stats: *const EcsSystemStats = ecs_get_id(
        world,
        EcsWorld,
        ECS_PAIR
            | (FLECS_IDEcsSystemStatsID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(period as uint32_t as ecs_id_t),
    ) as *const EcsSystemStats;
    if !(stats.is_null() || system_stats.is_null()) {
        pstats = ecs_map_get_deref_(&raw const (*stats).stats, e as ecs_map_key_t)
            as *mut ecs_pipeline_stats_t;
        if !pstats.is_null() {
            p = ecs_get_id(world, e, FLECS_IDEcsPipelineID_ as ecs_id_t)
                as *const EcsPipeline;
            ecs_strbuf_list_push(
                &raw mut (*reply).body,
                b"[\0" as *const u8 as *const ::core::ffi::c_char,
                b",\0" as *const u8 as *const ::core::ffi::c_char,
            );
            ops = ecs_vec_first(&raw mut (*(*p).state).ops) as *mut ecs_pipeline_op_t;
            systems = ecs_vec_first(&raw mut (*(*p).state).systems)
                as *mut *mut ecs_system_t;
            syncs = ecs_vec_first(&raw mut (*pstats).sync_points)
                as *mut ecs_sync_stats_t;
            s = 0;
            o = 0;
            op_count = ecs_vec_count(&raw mut (*(*p).state).ops);
            o = 0 as ::core::ffi::c_int as int32_t;
            while o < op_count {
                let mut op: *mut ecs_pipeline_op_t = ops.offset(o as isize)
                    as *mut ecs_pipeline_op_t;
                s = (*op).offset;
                while s < (*op).offset + (*op).count {
                    let mut system_data: *mut ecs_system_t = *systems.offset(s as isize);
                    let mut system: ecs_entity_t = (*(*system_data).query).entity;
                    if ecs_is_alive(world, system) {
                        let mut sys_stats: *mut ecs_system_stats_t = ecs_map_get_deref_(
                            &raw const (*system_stats).stats,
                            system as ecs_map_key_t,
                        ) as *mut ecs_system_stats_t;
                        ecs_strbuf_list_next(&raw mut (*reply).body);
                        flecs_system_stats_to_json(
                            world,
                            &raw mut (*reply).body,
                            system,
                            sys_stats,
                        );
                    }
                    s += 1;
                }
                ecs_strbuf_list_next(&raw mut (*reply).body);
                flecs_sync_stats_to_json(
                    reply,
                    pstats,
                    syncs.offset(o as isize) as *mut ecs_sync_stats_t,
                );
                o += 1;
            }
            ecs_strbuf_list_pop(
                &raw mut (*reply).body,
                b"]\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return;
        }
    }
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"[]\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
}
unsafe extern "C" fn flecs_rest_get_stats(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
) -> bool {
    if FLECS_IDFlecsStatsID_ == 0 || !ecs_is_alive(world, FLECS_IDFlecsStatsID_) {
        flecs_reply_error(
            reply,
            b"bad request (stats module not imported)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return false_0 != 0;
    }
    let mut period_str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    flecs_rest_string_param(
        req,
        b"period\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut period_str,
    );
    let mut category: *mut ::core::ffi::c_char = (*req)
        .path
        .offset(6 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char;
    let mut period: ecs_entity_t = EcsPeriod1s;
    if !period_str.is_null() {
        let mut period_name: *mut ::core::ffi::c_char = flecs_asprintf(
            b"Period%s\0" as *const u8 as *const ::core::ffi::c_char,
            period_str,
        );
        period = ecs_lookup_child(world, FLECS_IDFlecsStatsID_, period_name);
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(period_name as *mut ::core::ffi::c_void);
        if period == 0 {
            flecs_reply_error(
                reply,
                b"bad request (invalid period string)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            (*reply).code = 400 as ::core::ffi::c_int;
            return false_0 != 0;
        }
    }
    if strcmp(category, b"world\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
        let mut stats: *const EcsWorldStats = ecs_get_id(
            world,
            EcsWorld,
            ECS_PAIR
                | (FLECS_IDEcsWorldStatsID_ << 32 as ::core::ffi::c_int)
                    .wrapping_add(period as uint32_t as ecs_id_t),
        ) as *const EcsWorldStats;
        flecs_world_stats_to_json(&raw mut (*reply).body, stats);
        return true_0 != 0;
    } else if strcmp(category, b"pipeline\0" as *const u8 as *const ::core::ffi::c_char)
        == 0
    {
        flecs_pipeline_stats_to_json(world, req, reply, period);
        return true_0 != 0;
    } else {
        flecs_reply_error(
            reply,
            b"bad request (unsupported category)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return false_0 != 0;
    };
}
unsafe extern "C" fn flecs_rest_append_type_hook(
    mut reply: *mut ecs_strbuf_t,
    mut name: *const ::core::ffi::c_char,
    mut flags: uint64_t,
    mut illegal_flag: uint64_t,
    mut has_hook: bool,
) {
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendstr(reply, name);
    ecs_strbuf_appendstrn(
        reply,
        b"\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    if flags & illegal_flag != 0 {
        ecs_strbuf_appendstrn(
            reply,
            b"null\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    } else {
        ecs_strbuf_appendbool(reply, has_hook);
    };
}
unsafe extern "C" fn flecs_rest_append_component_memory(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut reply: *mut ecs_strbuf_t,
    mut storage_bytes: int32_t,
) {
    if FLECS_IDecs_component_index_memory_tID_ == 0 {
        return;
    }
    let mut component_index_memory: ecs_component_index_memory_t = ecs_component_index_memory_t {
        count: 0 as int32_t,
        bytes_component_record: 0,
        bytes_table_cache: 0,
        bytes_name_index: 0,
        bytes_ordered_children: 0,
        bytes_reachable_cache: 0,
    };
    ecs_component_record_memory_get(cr, &raw mut component_index_memory);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"memory\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_list_push(
        reply,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"component_index\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_ptr_to_json_buf(
        world,
        FLECS_IDecs_component_index_memory_tID_,
        &raw mut component_index_memory as *const ::core::ffi::c_void,
        reply,
    );
    if ecs_id_is_wildcard((*cr).id) {
        storage_bytes = 0 as ::core::ffi::c_int as int32_t;
    }
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"storage\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_append(
        reply,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
        storage_bytes,
    );
    ecs_strbuf_list_pop(reply, b"}\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_rest_append_component_traits(
    mut cr: *mut ecs_component_record_t,
    mut reply: *mut ecs_strbuf_t,
) {
    let mut flags: ecs_flags32_t = (*cr).flags;
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"traits\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_list_push(
        reply,
        b"[\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if flags & EcsIdOnDeleteRemove as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"(OnDelete,Remove)\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdOnDeleteDelete as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"(OnDelete,Delete)\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 20]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdOnDeletePanic as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"(OnDelete,Panic)\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdOnDeleteTargetRemove as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"(OnDeleteTarget,Remove)\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdOnDeleteTargetDelete as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"(OnDeleteTarget,Delete)\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdOnDeleteTargetPanic as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"(OnDeleteTarget,Panic)\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdOnInstantiateCopy as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"(OnInstantiate,Copy)\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 23]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdOnInstantiateInherit as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"(OnInstantiate,Inherit)\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 26]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdOnInstantiateDontInherit as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"(OnInstantiate,DontInherit)\"\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdExclusive as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"Exclusive\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdTraversable as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"Traversable\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags as ecs_entity_t & EcsPairIsTag != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"PairIsTag\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdWith as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"With\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdCanToggle as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"CanToggle\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdIsTransitive as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"IsTransitive\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdInheritable as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"Inheritable\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdSparse as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"Sparse\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdDontFragment as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"DontFragment\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdOrderedChildren as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"OrderedChildren\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    if flags & EcsIdSingleton as ecs_flags32_t != 0 {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"Singleton\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    ecs_strbuf_list_pop(reply, b"]\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_rest_append_component(
    mut world: *mut ecs_world_t,
    mut cr: *mut ecs_component_record_t,
    mut reply: *mut ecs_strbuf_t,
) {
    ecs_strbuf_list_next(reply);
    ecs_strbuf_appendstrn(
        reply,
        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_list_push(
        reply,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"name\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    let mut str: *mut ::core::ffi::c_char = ecs_id_str(world, (*cr).id);
    flecs_json_string_escape(reply, str);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(str as *mut ::core::ffi::c_void);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"tables\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_list_push(
        reply,
        b"[\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut it: ecs_table_cache_iter_t = ecs_table_cache_iter_t {
        elems: ::core::ptr::null::<ecs_table_cache_elem_t>(),
        remaining: 0,
        cur: ::core::ptr::null::<ecs_table_cache_elem_t>(),
        flags: 0,
    };
    let mut entity_count: int32_t = 0 as int32_t;
    let mut entity_size: int32_t = 0 as int32_t;
    let mut storage_bytes: int32_t = 0 as int32_t;
    flecs_table_cache_iter(
        &raw mut (*cr).cache,
        &raw mut it,
        EcsTableNotEmpty as ecs_flags32_t,
    );
    let mut elem: *const ecs_table_cache_elem_t = ::core::ptr::null::<
        ecs_table_cache_elem_t,
    >();
    loop {
        elem = flecs_table_cache_next(&raw mut it);
        if elem.is_null() {
            break;
        }
        ecs_strbuf_list_next(reply);
        ecs_strbuf_appendint(reply, (*(*elem).table).id as int64_t);
        entity_count += ecs_table_count((*elem).table);
        entity_size += ecs_table_size((*elem).table);
    }
    ecs_strbuf_list_pop(reply, b"]\0" as *const u8 as *const ::core::ffi::c_char);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"entity_count\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendint(reply, entity_count as int64_t);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"entity_size\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendint(reply, entity_size as int64_t);
    if !(*cr).type_info.is_null() {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"type\":\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_list_push(
            reply,
            b"{\0" as *const u8 as *const ::core::ffi::c_char,
            b",\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"size\":\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendint(reply, (*(*cr).type_info).size as int64_t);
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"alignment\":\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendint(reply, (*(*cr).type_info).alignment as int64_t);
        let mut hooks: ecs_type_hooks_t = (*(*cr).type_info).hooks;
        let mut flags: uint64_t = hooks.flags as uint64_t;
        flecs_rest_append_type_hook(
            reply,
            b"ctor\0" as *const u8 as *const ::core::ffi::c_char,
            flags,
            ECS_TYPE_HOOK_CTOR_ILLEGAL as uint64_t,
            hooks.ctor.is_some(),
        );
        flecs_rest_append_type_hook(
            reply,
            b"dtor\0" as *const u8 as *const ::core::ffi::c_char,
            flags,
            ECS_TYPE_HOOK_DTOR_ILLEGAL as uint64_t,
            hooks.dtor.is_some(),
        );
        flecs_rest_append_type_hook(
            reply,
            b"copy\0" as *const u8 as *const ::core::ffi::c_char,
            flags,
            ECS_TYPE_HOOK_COPY_ILLEGAL as uint64_t,
            hooks.copy.is_some(),
        );
        flecs_rest_append_type_hook(
            reply,
            b"move\0" as *const u8 as *const ::core::ffi::c_char,
            flags,
            ECS_TYPE_HOOK_MOVE_ILLEGAL as uint64_t,
            hooks.move_0.is_some(),
        );
        flecs_rest_append_type_hook(
            reply,
            b"move_ctor\0" as *const u8 as *const ::core::ffi::c_char,
            flags,
            ECS_TYPE_HOOK_MOVE_CTOR_ILLEGAL as uint64_t,
            hooks.move_ctor.is_some(),
        );
        flecs_rest_append_type_hook(
            reply,
            b"copy_ctor\0" as *const u8 as *const ::core::ffi::c_char,
            flags,
            ECS_TYPE_HOOK_COPY_CTOR_ILLEGAL as uint64_t,
            hooks.copy_ctor.is_some(),
        );
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"on_add\":\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendbool(reply, (*(*cr).type_info).hooks.on_add.is_some());
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"on_set\":\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendbool(reply, (*(*cr).type_info).hooks.on_set.is_some());
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"on_remove\":\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendbool(reply, (*(*cr).type_info).hooks.on_remove.is_some());
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"on_replace\":\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendbool(reply, (*(*cr).type_info).hooks.on_replace.is_some());
        ecs_strbuf_list_pop(reply, b"}\0" as *const u8 as *const ::core::ffi::c_char);
        storage_bytes += entity_size * (*(*cr).type_info).size as int32_t;
    }
    if !(*cr).sparse.is_null() {
        let mut i: int32_t = 0;
        let mut count: int32_t = flecs_sparse_count((*cr).sparse as *const ecs_sparse_t);
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"sparse\":\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_list_push(
            reply,
            b"{\0" as *const u8 as *const ::core::ffi::c_char,
            b",\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"count\":\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendint(reply, count as int64_t);
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"entities\":\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_list_push(
            reply,
            b"[\0" as *const u8 as *const ::core::ffi::c_char,
            b",\0" as *const u8 as *const ::core::ffi::c_char,
        );
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            ecs_strbuf_list_next(reply);
            ecs_strbuf_appendint(
                reply,
                *flecs_sparse_ids((*cr).sparse as *const ecs_sparse_t).offset(i as isize)
                    as int64_t,
            );
            i += 1;
        }
        ecs_strbuf_list_pop(reply, b"]\0" as *const u8 as *const ::core::ffi::c_char);
        ecs_strbuf_list_pop(reply, b"}\0" as *const u8 as *const ::core::ffi::c_char);
        if !(*cr).type_info.is_null() {
            storage_bytes += count * (*(*cr).type_info).size as int32_t;
        }
    }
    flecs_rest_append_component_memory(world, cr, reply, storage_bytes);
    flecs_rest_append_component_traits(cr, reply);
    ecs_strbuf_list_pop(reply, b"}\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_rest_get_components(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
) -> bool {
    ecs_strbuf_list_push(
        &raw mut (*reply).body,
        b"[\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut _i: int32_t = 0 as int32_t;
    while _i < FLECS_HI_ID_RECORD_ID as int32_t {
        let mut cr: *mut ecs_component_record_t = *(*world)
            .id_index_lo
            .offset(_i as isize);
        if !cr.is_null() {
            flecs_rest_append_component(world, cr, &raw mut (*reply).body);
        }
        _i += 1;
    }
    let mut _it: ecs_map_iter_t = ecs_map_iter(&raw mut (*world).id_index_hi);
    while ecs_map_next(&raw mut _it) {
        let mut cr_0: *mut ecs_component_record_t = *_it
            .res
            .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
            as *mut ::core::ffi::c_void as *mut ecs_component_record_t;
        flecs_rest_append_component(world, cr_0, &raw mut (*reply).body);
    }
    ecs_strbuf_list_pop(
        &raw mut (*reply).body,
        b"]\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_append_query_memory(
    mut world: *mut ecs_world_t,
    mut query: *mut ecs_query_t,
    mut reply: *mut ecs_strbuf_t,
) {
    if FLECS_IDecs_query_memory_tID_ == 0 {
        return;
    }
    let mut query_memory: ecs_query_memory_t = ecs_query_memory_t {
        count: 0 as int32_t,
        cached_count: 0,
        bytes_query: 0,
        bytes_cache: 0,
        bytes_group_by: 0,
        bytes_order_by: 0,
        bytes_plan: 0,
        bytes_terms: 0,
        bytes_misc: 0,
    };
    ecs_query_memory_get(query, &raw mut query_memory);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"memory\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_ptr_to_json_buf(
        world,
        FLECS_IDecs_query_memory_tID_,
        &raw mut query_memory as *const ::core::ffi::c_void,
        reply,
    );
}
unsafe extern "C" fn flecs_rest_append_query(
    mut world: *mut ecs_world_t,
    mut query: *mut ecs_query_t,
    mut entity: ecs_entity_t,
    mut reply: *mut ecs_strbuf_t,
) {
    ecs_strbuf_list_next(reply);
    ecs_strbuf_appendstrn(
        reply,
        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_list_push(
        reply,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"name\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    let mut str: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
        world,
        0 as ecs_entity_t,
        entity,
        b".\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    flecs_json_string_escape(reply, str);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(str as *mut ::core::ffi::c_void);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"kind\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    if ecs_has_id(world, entity, EcsSystem as ecs_id_t) {
        ecs_strbuf_appendstrn(
            reply,
            b"\"System\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    } else if ecs_has_id(world, entity, EcsObserver as ecs_id_t) {
        ecs_strbuf_appendstrn(
            reply,
            b"\"Observer\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    } else {
        ecs_strbuf_appendstrn(
            reply,
            b"\"Query\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"batched\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    let mut batched: bool = false_0 != 0;
    if (*query).flags & EcsQueryHasTableThisVar as ecs_flags32_t != 0
        && (*query).flags & EcsQueryMatchThis as ecs_flags32_t != 0
    {
        batched = true_0 != 0;
        ecs_strbuf_appendstrn(
            reply,
            b"true\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    } else {
        ecs_strbuf_appendstrn(
            reply,
            b"false\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    let mut it: ecs_iter_t = ecs_query_iter(world, query);
    it.flags = (it.flags as ::core::ffi::c_uint | EcsIterMatchEmptyTables)
        as ecs_flags32_t;
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"eval_mode\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    if it.flags & EcsIterTrivialCached as ecs_flags32_t != 0 {
        ecs_strbuf_appendstrn(
            reply,
            b"\"TrivialCached\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    } else if it.flags & EcsIterCached as ecs_flags32_t != 0 {
        ecs_strbuf_appendstrn(
            reply,
            b"\"Cached\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    } else if it.flags & EcsIterTrivialSearch as ecs_flags32_t != 0 {
        ecs_strbuf_appendstrn(
            reply,
            b"\"TrivialUncached\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 18]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    } else if (*query).term_count == 0 {
        ecs_strbuf_appendstrn(
            reply,
            b"\"Noop\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    } else {
        ecs_strbuf_appendstrn(
            reply,
            b"\"Plan\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
    }
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"cache_kind\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    match (*query).cache_kind as ::core::ffi::c_uint {
        0 => {
            ecs_strbuf_appendstrn(
                reply,
                b"\"Default\"\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
        1 => {
            ecs_strbuf_appendstrn(
                reply,
                b"\"Auto\"\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
        2 => {
            ecs_strbuf_appendstrn(
                reply,
                b"\"All\"\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
        3 => {
            ecs_strbuf_appendstrn(
                reply,
                b"\"None\"\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
        _ => {
            ecs_strbuf_appendstrn(
                reply,
                b"\"!! Invalid !!\"\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
    }
    let mut results: int32_t = 0 as int32_t;
    let mut count: int32_t = 0 as int32_t;
    let mut empty_tables: int32_t = 0 as int32_t;
    let mut t: ecs_time_t = ecs_time_t {
        sec: 0 as uint32_t,
        nanosec: 0,
    };
    ecs_time_measure(&raw mut t);
    while ecs_query_next(&raw mut it) {
        results += 1;
        count += it.count;
        if count == 0 && batched as ::core::ffi::c_int != 0 {
            empty_tables += 1;
        }
    }
    (*query).eval_count -= 1;
    let mut eval_time: ::core::ffi::c_double = ecs_time_measure(&raw mut t);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"eval_time\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendflt(reply, eval_time, '"' as i32 as ::core::ffi::c_char);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"eval_count\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendint(reply, (*query).eval_count as int64_t);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"results\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendint(reply, results as int64_t);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"count\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendint(reply, count as int64_t);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"empty_tables\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 16]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendint(reply, empty_tables as int64_t);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"count\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendint(reply, count as int64_t);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"expr\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    let mut expr: *mut ::core::ffi::c_char = ecs_query_str(query);
    flecs_json_string_escape(reply, expr);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(expr as *mut ::core::ffi::c_void);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"plan_size\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendint(
        reply,
        (*(query as uintptr_t as *mut ecs_query_impl_t)).op_count as int64_t,
    );
    let mut plan: *mut ::core::ffi::c_char = ecs_query_plan(query);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"plan\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_json_string_escape(reply, plan);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(plan as *mut ::core::ffi::c_void);
    let mut cache_query: *const ecs_query_t = ecs_query_get_cache_query(query);
    if !cache_query.is_null() {
        ecs_strbuf_list_appendstrn(
            reply,
            b"\"cache_plan\":\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        let mut cache_plan: *mut ::core::ffi::c_char = ecs_query_plan(cache_query);
        flecs_json_string_escape(reply, cache_plan);
        ecs_os_api
            .free_
            .expect("non-null function pointer")(cache_plan as *mut ::core::ffi::c_void);
    }
    flecs_rest_append_query_memory(world, query, reply);
    ecs_strbuf_list_pop(reply, b"}\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_rest_get_queries(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
) -> bool {
    ecs_strbuf_list_push(
        &raw mut (*reply).body,
        b"[\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut it: ecs_iter_t = ecs_each_id(
        world,
        ECS_PAIR
            | (FLECS_IDEcsPolyID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsQuery as uint32_t as ecs_id_t),
    );
    while ecs_each_next(&raw mut it) {
        let mut queries: *mut EcsPoly = ecs_field_w_size(
            &raw mut it,
            ::core::mem::size_of::<EcsPoly>() as size_t,
            0 as int8_t,
        ) as *mut EcsPoly;
        let mut i: int32_t = 0 as int32_t;
        while i < it.count {
            let mut query: *mut ecs_query_t = (*queries.offset(i as isize)).poly
                as *mut ecs_query_t;
            if !query.is_null() {
                if query.is_null() {
                    ecs_assert_log_(
                        2 as int32_t,
                        b"query != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1990 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label: {
                    if !query.is_null() {} else {
                        __assert_fail(
                            b"query != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/rest.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            1990 as ::core::ffi::c_uint,
                            b"_Bool flecs_rest_get_queries(ecs_world_t *, const ecs_http_request_t *, ecs_http_reply_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let mut hdr: *const ecs_header_t = query as *const ecs_header_t;
                let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins)
                    .type_name;
                if !((*hdr).type_0 == 0x65637375 as int32_t) {
                    ecs_assert_log_(
                        2 as int32_t,
                        b"hdr->type == ecs_query_t_magic\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1990 as int32_t,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        type_name,
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_0: {
                    if (*hdr).type_0 == 0x65637375 as int32_t {} else {
                        __assert_fail(
                            b"hdr->type == (0x65637375)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/rest.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            1990 as ::core::ffi::c_uint,
                            b"_Bool flecs_rest_get_queries(ecs_world_t *, const ecs_http_request_t *, ecs_http_reply_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                flecs_rest_append_query(
                    world,
                    query,
                    *it.entities.offset(i as isize),
                    &raw mut (*reply).body,
                );
            }
            i += 1;
        }
    }
    let mut it_0: ecs_iter_t = ecs_each_id(
        world,
        ECS_PAIR
            | (FLECS_IDEcsPolyID_ << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsObserver as uint32_t as ecs_id_t),
    );
    while ecs_each_next(&raw mut it_0) {
        let mut observers: *mut EcsPoly = ecs_field_w_size(
            &raw mut it_0,
            ::core::mem::size_of::<EcsPoly>() as size_t,
            0 as int8_t,
        ) as *mut EcsPoly;
        let mut i_0: int32_t = 0 as int32_t;
        while i_0 < it_0.count {
            let mut observer: *mut ecs_observer_t = (*observers.offset(i_0 as isize))
                .poly as *mut ecs_observer_t;
            if !(observer.is_null() || (*observer).query.is_null()) {
                if observer.is_null() {
                    ecs_assert_log_(
                        2 as int32_t,
                        b"observer != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        2008 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_1: {
                    if !observer.is_null() {} else {
                        __assert_fail(
                            b"observer != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/rest.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            2008 as ::core::ffi::c_uint,
                            b"_Bool flecs_rest_get_queries(ecs_world_t *, const ecs_http_request_t *, ecs_http_reply_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let mut hdr_0: *const ecs_header_t = observer as *const ecs_header_t;
                let mut type_name_0: *const ::core::ffi::c_char = (*(*hdr_0).mixins)
                    .type_name;
                if !((*hdr_0).type_0 == 0x65637362 as int32_t) {
                    ecs_assert_log_(
                        2 as int32_t,
                        b"hdr->type == ecs_observer_t_magic\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        2008 as int32_t,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        type_name_0,
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_2: {
                    if (*hdr_0).type_0 == 0x65637362 as int32_t {} else {
                        __assert_fail(
                            b"hdr->type == (0x65637362)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/rest.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            2008 as ::core::ffi::c_uint,
                            b"_Bool flecs_rest_get_queries(ecs_world_t *, const ecs_http_request_t *, ecs_http_reply_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                flecs_rest_append_query(
                    world,
                    (*observer).query,
                    *it_0.entities.offset(i_0 as isize),
                    &raw mut (*reply).body,
                );
            }
            i_0 += 1;
        }
    }
    ecs_strbuf_list_pop(
        &raw mut (*reply).body,
        b"]\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_reply_table_append_type(
    mut world: *mut ecs_world_t,
    mut reply: *mut ecs_strbuf_t,
    mut table: *const ecs_table_t,
) {
    ecs_strbuf_list_push(
        reply,
        b"[\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut i: int32_t = 0;
    let mut count: int32_t = (*table).type_0.count;
    let mut ids: *mut ecs_id_t = (*table).type_0.array;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        ecs_strbuf_list_next(reply);
        let mut idstr: *mut ::core::ffi::c_char = ecs_id_str(
            world,
            *ids.offset(i as isize),
        );
        flecs_json_string_escape(reply, idstr);
        ecs_os_api
            .free_
            .expect("non-null function pointer")(idstr as *mut ::core::ffi::c_void);
        i += 1;
    }
    ecs_strbuf_list_pop(reply, b"]\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_rest_reply_table_append_memory(
    mut world: *const ecs_world_t,
    mut reply: *mut ecs_strbuf_t,
    mut table: *const ecs_table_t,
) {
    if FLECS_IDecs_table_memory_tID_ == 0 || FLECS_IDecs_component_memory_tID_ == 0 {
        return;
    }
    let mut table_memory: ecs_table_memory_t = ecs_table_memory_t {
        count: 0 as int32_t,
        empty_count: 0,
        column_count: 0,
        bytes_table: 0,
        bytes_type: 0,
        bytes_entities: 0,
        bytes_overrides: 0,
        bytes_column_map: 0,
        bytes_component_map: 0,
        bytes_dirty_state: 0,
        bytes_edges: 0,
    };
    ecs_table_memory_get(table, &raw mut table_memory);
    let mut component_memory: ecs_component_memory_t = ecs_component_memory_t {
        instances: 0 as int32_t,
        bytes_table_components: 0,
        bytes_table_components_unused: 0,
        bytes_toggle_bitsets: 0,
        bytes_sparse_components: 0,
    };
    ecs_table_component_memory_get(table, &raw mut component_memory);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"memory\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_list_push(
        reply,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"table\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_ptr_to_json_buf(
        world,
        FLECS_IDecs_table_memory_tID_,
        &raw mut table_memory as *const ::core::ffi::c_void,
        reply,
    );
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"components\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 14]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_ptr_to_json_buf(
        world,
        FLECS_IDecs_component_memory_tID_,
        &raw mut component_memory as *const ::core::ffi::c_void,
        reply,
    );
    ecs_strbuf_list_pop(reply, b"}\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_rest_reply_table_append(
    mut world: *mut ecs_world_t,
    mut reply: *mut ecs_strbuf_t,
    mut table: *const ecs_table_t,
) {
    ecs_strbuf_list_next(reply);
    ecs_strbuf_appendstrn(
        reply,
        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_list_push(
        reply,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"id\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendint(reply, (*table).id as uint32_t as int64_t);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"type\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    flecs_rest_reply_table_append_type(world, reply, table);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"count\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendint(reply, ecs_table_count(table) as int64_t);
    ecs_strbuf_list_appendstrn(
        reply,
        b"\"size\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendint(reply, ecs_table_size(table) as int64_t);
    flecs_rest_reply_table_append_memory(world, reply, table);
    ecs_strbuf_list_pop(reply, b"}\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_rest_get_tables(
    mut world: *mut ecs_world_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
) -> bool {
    ecs_strbuf_list_push(
        &raw mut (*reply).body,
        b"[\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut tables: *mut ecs_sparse_t = &raw mut (*world).store.tables;
    let mut i: int32_t = 0;
    let mut count: int32_t = flecs_sparse_count(tables);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut table: *mut ecs_table_t = flecs_sparse_get_dense(
            tables,
            ::core::mem::size_of::<ecs_table_t>() as ecs_size_t,
            i,
        ) as *mut ecs_table_t;
        flecs_rest_reply_table_append(world, &raw mut (*reply).body, table);
        i += 1;
    }
    ecs_strbuf_list_pop(
        &raw mut (*reply).body,
        b"]\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_cmd_kind_to_str(
    mut kind: ecs_cmd_kind_t,
) -> *const ::core::ffi::c_char {
    match kind as ::core::ffi::c_uint {
        0 => return b"Clone\0" as *const u8 as *const ::core::ffi::c_char,
        1 => return b"BulkNew\0" as *const u8 as *const ::core::ffi::c_char,
        2 => return b"Add\0" as *const u8 as *const ::core::ffi::c_char,
        3 => return b"Remove\0" as *const u8 as *const ::core::ffi::c_char,
        5 | 4 => return b"Set\0" as *const u8 as *const ::core::ffi::c_char,
        6 => return b"Emplace\0" as *const u8 as *const ::core::ffi::c_char,
        8 | 7 => return b"Ensure\0" as *const u8 as *const ::core::ffi::c_char,
        9 => return b"Modified\0" as *const u8 as *const ::core::ffi::c_char,
        10 => return b"ModifiedNoHook\0" as *const u8 as *const ::core::ffi::c_char,
        11 => return b"AddModified\0" as *const u8 as *const ::core::ffi::c_char,
        12 => return b"Path\0" as *const u8 as *const ::core::ffi::c_char,
        13 => return b"Delete\0" as *const u8 as *const ::core::ffi::c_char,
        14 => return b"Clear\0" as *const u8 as *const ::core::ffi::c_char,
        15 => return b"OnDeleteAction\0" as *const u8 as *const ::core::ffi::c_char,
        16 => return b"Enable\0" as *const u8 as *const ::core::ffi::c_char,
        17 => return b"Disable\0" as *const u8 as *const ::core::ffi::c_char,
        18 => return b"Event\0" as *const u8 as *const ::core::ffi::c_char,
        19 => return b"Skip\0" as *const u8 as *const ::core::ffi::c_char,
        _ => return b"Unknown\0" as *const u8 as *const ::core::ffi::c_char,
    };
}
unsafe extern "C" fn flecs_rest_cmd_has_id(mut cmd: *const ecs_cmd_t) -> bool {
    match (*cmd).kind as ::core::ffi::c_uint {
        14 | 13 | 0 | 17 | 12 => return false_0 != 0,
        _ => return true_0 != 0,
    };
}
unsafe extern "C" fn flecs_rest_server_garbage_collect_all(
    mut impl_0: *mut ecs_rest_ctx_t,
) {
    let mut it: ecs_map_iter_t = ecs_map_iter(&raw mut (*impl_0).cmd_captures);
    while ecs_map_next(&raw mut it) {
        let mut capture: *mut ecs_rest_cmd_capture_t = *it
            .res
            .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
            as *mut ::core::ffi::c_void as *mut ecs_rest_cmd_capture_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(&raw mut (*capture).syncs);
        let mut syncs: *mut ecs_rest_cmd_sync_capture_t = ecs_vec_first(
            &raw mut (*capture).syncs,
        ) as *mut ecs_rest_cmd_sync_capture_t;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut sync: *mut ecs_rest_cmd_sync_capture_t = syncs.offset(i as isize)
                as *mut ecs_rest_cmd_sync_capture_t;
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )((*sync).cmds as *mut ::core::ffi::c_void);
            i += 1;
        }
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*capture).syncs,
            ::core::mem::size_of::<ecs_rest_cmd_sync_capture_t>() as ecs_size_t,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(capture as *mut ::core::ffi::c_void);
    }
    ecs_map_fini(&raw mut (*impl_0).cmd_captures);
}
unsafe extern "C" fn flecs_rest_server_garbage_collect(
    mut world: *mut ecs_world_t,
    mut impl_0: *mut ecs_rest_ctx_t,
) {
    let mut wi: *const ecs_world_info_t = ecs_get_world_info(world);
    let mut it: ecs_map_iter_t = ecs_map_iter(&raw mut (*impl_0).cmd_captures);
    let mut removed_frames: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    while ecs_map_next(&raw mut it) {
        let mut frame: int64_t = flecs_ito_(
            ::core::mem::size_of::<int64_t>() as size_t,
            flecs_signed_int64_t__ != 0,
            false_0 != 0,
            *it.res.offset(0 as ::core::ffi::c_int as isize),
            b"illegal conversion from value (((&it)->res[0])) to type int64_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as int64_t;
        if (*wi).frame_count_total - frame > FLECS_REST_COMMAND_RETAIN_COUNT as int64_t {
            let mut capture: *mut ecs_rest_cmd_capture_t = *it
                .res
                .offset(1 as ::core::ffi::c_int as isize) as uintptr_t
                as *mut ::core::ffi::c_void as *mut ecs_rest_cmd_capture_t;
            let mut i: int32_t = 0;
            let mut count: int32_t = ecs_vec_count(&raw mut (*capture).syncs);
            let mut syncs: *mut ecs_rest_cmd_sync_capture_t = ecs_vec_first(
                &raw mut (*capture).syncs,
            ) as *mut ecs_rest_cmd_sync_capture_t;
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                let mut sync: *mut ecs_rest_cmd_sync_capture_t = syncs.offset(i as isize)
                    as *mut ecs_rest_cmd_sync_capture_t;
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )((*sync).cmds as *mut ::core::ffi::c_void);
                i += 1;
            }
            ecs_vec_fini(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                &raw mut (*capture).syncs,
                ::core::mem::size_of::<ecs_rest_cmd_sync_capture_t>() as ecs_size_t,
            );
            ecs_os_api
                .free_
                .expect(
                    "non-null function pointer",
                )(capture as *mut ::core::ffi::c_void);
            ecs_vec_init_if(
                &raw mut removed_frames,
                ::core::mem::size_of::<int64_t>() as ecs_size_t,
            );
            *(ecs_vec_append(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                &raw mut removed_frames,
                ::core::mem::size_of::<int64_t>() as ecs_size_t,
            ) as *mut int64_t)
                .offset(0 as ::core::ffi::c_int as isize) = frame;
        }
    }
    let mut i_0: int32_t = 0;
    let mut count_0: int32_t = ecs_vec_count(&raw mut removed_frames);
    if count_0 != 0 {
        let mut frames: *mut int64_t = ecs_vec_first(&raw mut removed_frames)
            as *mut int64_t;
        if count_0 != 0 {
            i_0 = 0 as ::core::ffi::c_int as int32_t;
            while i_0 < count_0 {
                ecs_map_remove(
                    &raw mut (*impl_0).cmd_captures,
                    flecs_ito_(
                        ::core::mem::size_of::<uint64_t>() as size_t,
                        flecs_signed_uint64_t__ != 0,
                        *frames.offset(i_0 as isize) < 0 as int64_t,
                        *frames.offset(i_0 as isize) as uint64_t,
                        b"illegal conversion from value (frames[i]) to type uint64_t\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ),
                );
                i_0 += 1;
            }
        }
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut removed_frames,
            ::core::mem::size_of::<int64_t>() as ecs_size_t,
        );
    }
}
unsafe extern "C" fn flecs_rest_cmd_to_json(
    mut world: *mut ecs_world_t,
    mut buf: *mut ecs_strbuf_t,
    mut cmd: *mut ecs_cmd_t,
) {
    ecs_strbuf_list_push(
        buf,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_strbuf_list_appendstrn(
        buf,
        b"\"kind\":\"\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendstr(buf, flecs_rest_cmd_kind_to_str((*cmd).kind));
    ecs_strbuf_appendstrn(
        buf,
        b"\"\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    if flecs_rest_cmd_has_id(cmd) {
        ecs_strbuf_list_appendstrn(
            buf,
            b"\"id\":\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 7]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        let mut idstr: *mut ::core::ffi::c_char = ecs_id_str(world, (*cmd).id);
        ecs_strbuf_appendstr(buf, idstr);
        ecs_strbuf_appendstrn(
            buf,
            b"\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(idstr as *mut ::core::ffi::c_void);
    }
    if (*cmd).system != 0 {
        ecs_strbuf_list_appendstrn(
            buf,
            b"\"system\":\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        let mut sysstr: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            world,
            0 as ecs_entity_t,
            (*cmd).system,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_strbuf_appendstr(buf, sysstr);
        ecs_strbuf_appendstrn(
            buf,
            b"\"\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(sysstr as *mut ::core::ffi::c_void);
    }
    if !((*cmd).kind as ::core::ffi::c_uint
        == EcsCmdBulkNew as ::core::ffi::c_int as ::core::ffi::c_uint)
    {
        if !((*cmd).kind as ::core::ffi::c_uint
            == EcsCmdEvent as ::core::ffi::c_int as ::core::ffi::c_uint)
        {
            if (*cmd).entity != 0 {
                ecs_strbuf_list_appendstrn(
                    buf,
                    b"\"entity\":\"\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 11]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
                let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    (*cmd).entity,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    b"\0" as *const u8 as *const ::core::ffi::c_char,
                );
                ecs_strbuf_appendstr(buf, path);
                ecs_strbuf_appendstrn(
                    buf,
                    b"\"\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
                ecs_os_api
                    .free_
                    .expect(
                        "non-null function pointer",
                    )(path as *mut ::core::ffi::c_void);
                ecs_strbuf_list_appendstrn(
                    buf,
                    b"\"is_alive\":\"\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 13]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
                if ecs_is_alive(world, (*cmd).entity) {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"true\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                } else {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"false\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
                ecs_strbuf_appendstrn(
                    buf,
                    b"\"\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 2]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
                ecs_strbuf_list_appendstrn(
                    buf,
                    b"\"next_for_entity\":\0" as *const u8 as *const ::core::ffi::c_char,
                    (::core::mem::size_of::<[::core::ffi::c_char; 19]>() as usize)
                        .wrapping_sub(1 as usize) as int32_t,
                );
                ecs_strbuf_appendint(buf, (*cmd).next_for_entity as int64_t);
            }
        }
    }
    ecs_strbuf_list_pop(buf, b"}\0" as *const u8 as *const ::core::ffi::c_char);
}
unsafe extern "C" fn flecs_rest_on_commands(
    mut stage: *const ecs_stage_t,
    mut commands: *const ecs_vec_t,
    mut ctx: *mut ::core::ffi::c_void,
) {
    let mut world: *mut ecs_world_t = (*stage).world;
    let mut capture: *mut ecs_rest_cmd_capture_t = ctx as *mut ecs_rest_cmd_capture_t;
    if capture.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"capture != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2279 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !capture.is_null() {} else {
            __assert_fail(
                b"capture != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2279 as ::core::ffi::c_uint,
                b"void flecs_rest_on_commands(const ecs_stage_t *, const ecs_vec_t *, void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !commands.is_null() {
        ecs_vec_init_if(
            &raw mut (*capture).syncs,
            ::core::mem::size_of::<ecs_rest_cmd_sync_capture_t>() as ecs_size_t,
        );
        let mut sync: *mut ecs_rest_cmd_sync_capture_t = ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*capture).syncs,
            ::core::mem::size_of::<ecs_rest_cmd_sync_capture_t>() as ecs_size_t,
        ) as *mut ecs_rest_cmd_sync_capture_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(commands);
        let mut cmds: *mut ecs_cmd_t = ecs_vec_first(commands) as *mut ecs_cmd_t;
        (*sync).buf = ECS_STRBUF_INIT;
        ecs_strbuf_list_push(
            &raw mut (*sync).buf,
            b"{\0" as *const u8 as *const ::core::ffi::c_char,
            b",\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_strbuf_list_appendstrn(
            &raw mut (*sync).buf,
            b"\"commands\":\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_list_push(
            &raw mut (*sync).buf,
            b"[\0" as *const u8 as *const ::core::ffi::c_char,
            b",\0" as *const u8 as *const ::core::ffi::c_char,
        );
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            ecs_strbuf_list_next(&raw mut (*sync).buf);
            flecs_rest_cmd_to_json(
                world,
                &raw mut (*sync).buf,
                cmds.offset(i as isize) as *mut ecs_cmd_t,
            );
            i += 1;
        }
        ecs_strbuf_list_pop(
            &raw mut (*sync).buf,
            b"]\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*sync).start_time = ecs_time_t {
            sec: 0 as uint32_t,
            nanosec: 0,
        };
        ecs_time_measure(&raw mut (*sync).start_time);
    } else {
        let mut sync_0: *mut ecs_rest_cmd_sync_capture_t = ecs_vec_last(
            &raw mut (*capture).syncs,
            ::core::mem::size_of::<ecs_rest_cmd_sync_capture_t>() as ecs_size_t,
        ) as *mut ecs_rest_cmd_sync_capture_t;
        let mut duration: ::core::ffi::c_double = ecs_time_measure(
            &raw mut (*sync_0).start_time,
        );
        ecs_strbuf_list_appendstrn(
            &raw mut (*sync_0).buf,
            b"\"duration\":\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 12]>() as usize)
                .wrapping_sub(1 as usize) as int32_t,
        );
        ecs_strbuf_appendflt(
            &raw mut (*sync_0).buf,
            duration,
            '"' as i32 as ::core::ffi::c_char,
        );
        ecs_strbuf_list_pop(
            &raw mut (*sync_0).buf,
            b"}\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*sync_0).cmds = ecs_strbuf_get(&raw mut (*sync_0).buf);
    };
}
unsafe extern "C" fn flecs_rest_get_commands_capture(
    mut world: *mut ecs_world_t,
    mut impl_0: *mut ecs_rest_ctx_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
) -> bool {
    let mut wi: *const ecs_world_info_t = ecs_get_world_info(world);
    ecs_strbuf_appendstr(
        &raw mut (*reply).body,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"\"frame\":\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 9]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendint(&raw mut (*reply).body, (*wi).frame_count_total);
    ecs_strbuf_appendstr(
        &raw mut (*reply).body,
        b"}\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_map_init_if(&raw mut (*impl_0).cmd_captures, &raw mut (*world).allocator);
    let mut capture: *mut ecs_rest_cmd_capture_t = ecs_map_ensure_alloc(
        &raw mut (*impl_0).cmd_captures,
        ::core::mem::size_of::<ecs_rest_cmd_capture_t>() as ecs_size_t,
        flecs_ito_(
            ::core::mem::size_of::<uint64_t>() as size_t,
            0 as ::core::ffi::c_int != 0,
            (*wi).frame_count_total < 0 as int64_t,
            (*wi).frame_count_total as uint64_t,
            b"illegal conversion from value (wi->frame_count_total) to type uint64_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ),
    ) as uintptr_t as *mut ecs_rest_cmd_capture_t;
    (*world).on_commands = Some(
        flecs_rest_on_commands
            as unsafe extern "C" fn(
                *const ecs_stage_t,
                *const ecs_vec_t,
                *mut ::core::ffi::c_void,
            ) -> (),
    ) as ecs_on_commands_action_t;
    (*world).on_commands_ctx = capture as *mut ::core::ffi::c_void;
    flecs_rest_server_garbage_collect(world, impl_0);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_get_commands_request(
    mut world: *mut ecs_world_t,
    mut impl_0: *mut ecs_rest_ctx_t,
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
) -> bool {
    let mut frame_str: *mut ::core::ffi::c_char = (*req)
        .path
        .offset(15 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char;
    let mut frame: int32_t = atoi(frame_str) as int32_t;
    ecs_map_init_if(&raw mut (*impl_0).cmd_captures, &raw mut (*world).allocator);
    let mut capture: *const ecs_rest_cmd_capture_t = ecs_map_get_deref_(
        &raw mut (*impl_0).cmd_captures,
        flecs_ito_(
            ::core::mem::size_of::<uint64_t>() as size_t,
            0 as ::core::ffi::c_int != 0,
            frame < 0 as int32_t,
            frame as uint64_t,
            b"illegal conversion from value (frame) to type uint64_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ),
    ) as *mut ecs_rest_cmd_capture_t;
    if capture.is_null() {
        ecs_strbuf_appendstr(
            &raw mut (*reply).body,
            b"{\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_strbuf_append(
            &raw mut (*reply).body,
            b"\"error\": \"no capture for frame %u\"\0" as *const u8
                as *const ::core::ffi::c_char,
            frame,
        );
        ecs_strbuf_appendstr(
            &raw mut (*reply).body,
            b"}\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*reply).code = 404 as ::core::ffi::c_int;
        return true_0 != 0;
    }
    ecs_strbuf_appendstr(
        &raw mut (*reply).body,
        b"{\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_strbuf_list_append(
        &raw mut (*reply).body,
        b"\"syncs\":\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_strbuf_list_push(
        &raw mut (*reply).body,
        b"[\0" as *const u8 as *const ::core::ffi::c_char,
        b",\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*capture).syncs);
    let mut syncs: *mut ecs_rest_cmd_sync_capture_t = ecs_vec_first(
        &raw const (*capture).syncs,
    ) as *mut ecs_rest_cmd_sync_capture_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut sync: *mut ecs_rest_cmd_sync_capture_t = syncs.offset(i as isize)
            as *mut ecs_rest_cmd_sync_capture_t;
        ecs_strbuf_list_appendstr(&raw mut (*reply).body, (*sync).cmds);
        i += 1;
    }
    ecs_strbuf_list_pop(
        &raw mut (*reply).body,
        b"]\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_strbuf_appendstr(
        &raw mut (*reply).body,
        b"}\0" as *const u8 as *const ::core::ffi::c_char,
    );
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_get_root(mut reply: *mut ecs_http_reply_t) -> bool {
    (*reply).content_type = b"text/plain\0" as *const u8 as *const ::core::ffi::c_char;
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"You've reached the REST API for Flecs 4.2.0!\n\n# API examples:\nExamples are shown without encoding special characters for readability.\n\n## Get entity flecs.core.World with component values:\nGET /entity/flecs/core/World&values=true\n\n## Get entity with id 1234 with component values:\nGET /entity/#1234&values=true\n\n## Get entities in root\nGET /query?expr=!(flecs.core.ChildOf,*)\n\n## Get entities for parent flecs.core\nGET /query?expr=(flecs.core.ChildOf,flecs.core)\n\n## Get all components added to an entity\nGET /query?expr=*(_)\n\n## Get all relationships added to an entity\nGET /query?expr=*(_, _)\n\n## Find all instantiated prefabs in the world\nGET /query?expr=IsA(_, *)\n\n## Get entities for example components transform.Position, movement.Velocity\nGET /query?expr=transform.Position,movement.Velocity\n\n## Create entity Sun.Earth\nPUT /entity/Sun/Earth\n\n## Delete entity Sun.Earth\nDELETE /entity/Sun/Earth\n\n## Get component planets.Mass from entity Sun.Earth\nGET /component/Sun/Earth?component=planets.Mass\n\n## Set component Position to value {\"x\":10} for entity Sun.Earth\nPUT /component/Sun/Earth?component=Position&value={\"x\":10}\n\n## Change code of script my_script.flecs (code in request body)\nPUT /script/my_script.flecs\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 1222]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        b"\n## Start a terminal session, returns {\"session\":<id>}\nPUT /shell/session\n## Send commands in request body, separated by ; (try: help; cd flecs; cat core.Component)\nPUT /shell/session/<id>\n\0"
            as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 190]>() as usize)
            .wrapping_sub(1 as usize) as int32_t,
    );
    return true_0 != 0;
}
unsafe extern "C" fn flecs_rest_reply(
    mut req: *const ecs_http_request_t,
    mut reply: *mut ecs_http_reply_t,
    mut ctx: *mut ::core::ffi::c_void,
) -> bool {
    let mut impl_0: *mut ecs_rest_ctx_t = ctx as *mut ecs_rest_ctx_t;
    let mut world: *mut ecs_world_t = (*impl_0).world;
    if (*req).path.is_null() {
        ecs_log_(
            1 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2438 as int32_t,
            b"rest: bad request (missing path)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        flecs_reply_error(
            reply,
            b"bad request (missing path)\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*reply).code = 400 as ::core::ffi::c_int;
        return false_0 != 0;
    }
    if (*impl_0).readonly as ::core::ffi::c_int != 0
        && ((*req).method as ::core::ffi::c_uint
            != EcsHttpGet as ::core::ffi::c_int as ::core::ffi::c_uint
            || strncmp(
                (*req).path,
                b"call/\0" as *const u8 as *const ::core::ffi::c_char,
                5 as ::core::ffi::c_int as size_t,
            ) == 0)
    {
        ecs_log_(
            1 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2449 as int32_t,
            b"rest: refused %s request on readonly server\0" as *const u8
                as *const ::core::ffi::c_char,
            (*req).path,
        );
        flecs_reply_error(
            reply,
            b"server is readonly\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*reply).code = 403 as ::core::ffi::c_int;
        (*reply).status = b"Forbidden\0" as *const u8 as *const ::core::ffi::c_char;
        return true_0 != 0;
    }
    if (*req).method as ::core::ffi::c_uint
        == EcsHttpGet as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if *(*req).path.offset(0 as ::core::ffi::c_int as isize) == 0 {
            return flecs_rest_get_root(reply)
        } else if strncmp(
            (*req).path,
            b"entity/\0" as *const u8 as *const ::core::ffi::c_char,
            7 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_get_entity(world, req, reply)
        } else if strncmp(
            (*req).path,
            b"component/\0" as *const u8 as *const ::core::ffi::c_char,
            10 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_get_component(
                world,
                req,
                reply,
                (*req).path.offset(10 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            )
        } else if strncmp(
            (*req).path,
            b"type_info/\0" as *const u8 as *const ::core::ffi::c_char,
            10 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_get_type_info(
                world,
                reply,
                (*req).path.offset(10 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            )
        } else if strncmp(
            (*req).path,
            b"call/\0" as *const u8 as *const ::core::ffi::c_char,
            5 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_call(
                world,
                req,
                reply,
                (*req).path.offset(5 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            )
        } else if strcmp(
            (*req).path,
            b"query\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            return flecs_rest_get_query(world, req, reply)
        } else if strcmp(
            (*req).path,
            b"world\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            return flecs_rest_get_world(world, req, reply)
        } else if strncmp(
            (*req).path,
            b"stats/\0" as *const u8 as *const ::core::ffi::c_char,
            6 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_get_stats(world, req, reply)
        } else if strncmp(
            (*req).path,
            b"components\0" as *const u8 as *const ::core::ffi::c_char,
            10 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_get_components(world, req, reply)
        } else if strncmp(
            (*req).path,
            b"queries\0" as *const u8 as *const ::core::ffi::c_char,
            7 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_get_queries(world, req, reply)
        } else if strncmp(
            (*req).path,
            b"tables\0" as *const u8 as *const ::core::ffi::c_char,
            6 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_get_tables(world, req, reply)
        } else if strncmp(
            (*req).path,
            b"commands/capture\0" as *const u8 as *const ::core::ffi::c_char,
            16 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_get_commands_capture(world, impl_0, req, reply)
        } else if strncmp(
            (*req).path,
            b"commands/frame/\0" as *const u8 as *const ::core::ffi::c_char,
            15 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_get_commands_request(world, impl_0, req, reply)
        } else if strncmp(
            (*req).path,
            b"shell/session/\0" as *const u8 as *const ::core::ffi::c_char,
            14 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_command_get(
                world,
                req,
                reply,
                (*req).path.offset(14 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            )
        }
    } else if (*req).method as ::core::ffi::c_uint
        == EcsHttpPut as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if strncmp(
            (*req).path,
            b"entity/\0" as *const u8 as *const ::core::ffi::c_char,
            7 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_put_entity(
                world,
                reply,
                (*req).path.offset(7 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            )
        } else if strncmp(
            (*req).path,
            b"component/\0" as *const u8 as *const ::core::ffi::c_char,
            10 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_put_component(
                world,
                req,
                reply,
                (*req).path.offset(10 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            )
        } else if strncmp(
            (*req).path,
            b"toggle/\0" as *const u8 as *const ::core::ffi::c_char,
            7 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_toggle(
                world,
                req,
                reply,
                (*req).path.offset(7 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            )
        } else if strncmp(
            (*req).path,
            b"script/\0" as *const u8 as *const ::core::ffi::c_char,
            7 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_script(
                world,
                req,
                reply,
                (*req).path.offset(7 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            )
        } else if strncmp(
            (*req).path,
            b"action/\0" as *const u8 as *const ::core::ffi::c_char,
            7 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_action(
                world,
                req,
                reply,
                (*req).path.offset(7 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            )
        } else if strcmp(
            (*req).path,
            b"shell/session\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0
        {
            return flecs_rest_command_new_session(world, reply)
        } else if strncmp(
            (*req).path,
            b"shell/session/\0" as *const u8 as *const ::core::ffi::c_char,
            14 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_command_run(
                world,
                req,
                reply,
                (*req).path.offset(14 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            )
        }
    } else if (*req).method as ::core::ffi::c_uint
        == EcsHttpDelete as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if strncmp(
            (*req).path,
            b"entity/\0" as *const u8 as *const ::core::ffi::c_char,
            7 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_delete_entity(
                world,
                reply,
                (*req).path.offset(7 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            )
        } else if strncmp(
            (*req).path,
            b"component/\0" as *const u8 as *const ::core::ffi::c_char,
            10 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_delete_component(
                world,
                req,
                reply,
                (*req).path.offset(10 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            )
        } else if strncmp(
            (*req).path,
            b"shell/session/\0" as *const u8 as *const ::core::ffi::c_char,
            14 as ::core::ffi::c_int as size_t,
        ) == 0
        {
            return flecs_rest_command_delete_session(
                world,
                reply,
                (*req).path.offset(14 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            )
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_rest_set_build_info(mut world: *mut ecs_world_t) {
    let mut build_info: ecs_id_t = ecs_lookup(
        world,
        b"flecs.core.BuildInfo\0" as *const u8 as *const ::core::ffi::c_char,
    ) as ecs_id_t;
    if build_info != 0 {
        let mut bi: *const ecs_build_info_t = ecs_get_build_info();
        ecs_set_id(
            world,
            EcsWorld,
            build_info,
            ::core::mem::size_of::<ecs_build_info_t>() as size_t,
            bi as *const ::core::ffi::c_void,
        );
    }
}
unsafe extern "C" fn flecs_rest_server_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_http_server_desc_t,
) -> *mut ecs_http_server_t {
    let mut srv_ctx: *mut ecs_rest_ctx_t = ecs_os_api
        .calloc_
        .expect(
            "non-null function pointer",
        )(::core::mem::size_of::<ecs_rest_ctx_t>() as ecs_size_t) as *mut ecs_rest_ctx_t;
    let mut private_desc: ecs_http_server_desc_t = ecs_http_server_desc_t {
        callback: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        port: 0,
        ipaddr: ::core::ptr::null::<::core::ffi::c_char>(),
        send_queue_wait_ms: 0,
        cache_timeout: 0.,
        cache_purge_timeout: 0.,
    };
    if !desc.is_null() {
        private_desc = *desc;
    }
    private_desc.callback = Some(
        flecs_rest_reply
            as unsafe extern "C" fn(
                *const ecs_http_request_t,
                *mut ecs_http_reply_t,
                *mut ::core::ffi::c_void,
            ) -> bool,
    ) as ecs_http_reply_action_t;
    private_desc.ctx = srv_ctx as *mut ::core::ffi::c_void;
    let mut srv: *mut ecs_http_server_t = ecs_http_server_init(&raw mut private_desc);
    if srv.is_null() {
        ecs_os_api
            .free_
            .expect("non-null function pointer")(srv_ctx as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<ecs_http_server_t>();
    }
    (*srv_ctx).world = world;
    (*srv_ctx).srv = srv;
    (*srv_ctx).rc = 1 as ::core::ffi::c_int as int32_t;
    return srv;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_rest_server_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_http_server_desc_t,
) -> *mut ecs_http_server_t {
    let mut srv: *mut ecs_http_server_t = flecs_rest_server_init(world, desc);
    if !srv.is_null() {
        flecs_rest_set_build_info(world);
    }
    return srv;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_rest_server_fini(mut srv: *mut ecs_http_server_t) {
    let mut impl_0: *mut ecs_rest_ctx_t = ecs_http_server_ctx(srv)
        as *mut ecs_rest_ctx_t;
    flecs_rest_server_garbage_collect_all(impl_0);
    ecs_os_api
        .free_
        .expect("non-null function pointer")(impl_0 as *mut ::core::ffi::c_void);
    ecs_http_server_fini(srv);
}
unsafe extern "C" fn flecs_on_set_rest(mut it: *mut ecs_iter_t) {
    let mut rest: *mut EcsRest = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsRest>() as size_t,
        0 as int8_t,
    ) as *mut EcsRest;
    let mut i: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    while (i as int32_t) < (*it).count {
        if (*rest.offset(i as isize)).port == 0 {
            (*rest.offset(i as isize)).port = ECS_REST_DEFAULT_PORT as uint16_t;
        }
        let mut fresh11: ecs_http_server_desc_t = ecs_http_server_desc_t {
            callback: None,
            ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            port: (*rest.offset(i as isize)).port,
            ipaddr: (*rest.offset(i as isize)).ipaddr,
            send_queue_wait_ms: 0,
            cache_timeout: 0.2f64,
            cache_purge_timeout: 0.,
        };
        let mut srv: *mut ecs_http_server_t = flecs_rest_server_init(
            (*it).world,
            &raw mut fresh11,
        );
        if srv.is_null() {
            let mut ipaddr: *const ::core::ffi::c_char = if !(*rest.offset(i as isize))
                .ipaddr
                .is_null()
            {
                (*rest.offset(i as isize)).ipaddr as *const ::core::ffi::c_char
            } else {
                b"0.0.0.0\0" as *const u8 as *const ::core::ffi::c_char
            };
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2641 as int32_t,
                b"failed to create REST server on %s:%u\0" as *const u8
                    as *const ::core::ffi::c_char,
                ipaddr,
                (*rest.offset(i as isize)).port as ::core::ffi::c_int,
            );
        } else {
            flecs_rest_set_build_info((*it).stage);
            let ref mut fresh12 = (*rest.offset(i as isize)).impl_0;
            *fresh12 = ecs_http_server_ctx(srv) as *mut ecs_rest_ctx_t;
            (*(*rest.offset(i as isize)).impl_0).readonly = (*rest.offset(i as isize))
                .readonly;
            ecs_http_server_start(srv);
        }
        i += 1;
    }
}
unsafe extern "C" fn DequeueRest(mut it: *mut ecs_iter_t) {
    let mut rest: *mut EcsRest = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsRest>() as size_t,
        0 as int8_t,
    ) as *mut EcsRest;
    if (*it).delta_system_time > 1.0f64 as ::core::ffi::c_float {
        ecs_log_(
            -(2 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/rest.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2660 as int32_t,
            b"detected large progress interval (%.2fs), REST request may timeout\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*it).delta_system_time as ::core::ffi::c_double,
        );
    }
    let mut wi: *const ecs_world_info_t = ecs_get_world_info((*it).stage);
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*it).count {
        let mut ctx: *mut ecs_rest_ctx_t = (*rest.offset(i as isize)).impl_0;
        if !ctx.is_null() {
            let mut elapsed: ::core::ffi::c_float = ((*wi).world_time_total_raw
                - (*ctx).last_time) as ::core::ffi::c_float;
            ecs_http_server_dequeue((*ctx).srv, elapsed);
            flecs_rest_server_garbage_collect((*it).world, ctx);
            (*ctx).last_time = (*wi).world_time_total_raw;
        }
        i += 1;
    }
}
unsafe extern "C" fn DisableRest(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).world;
    let mut rit: ecs_iter_t = ecs_each_id(world, FLECS_IDEcsRestID_ as ecs_id_t);
    if (*it).event == EcsOnAdd {
        while ecs_each_next(&raw mut rit) {
            let mut rest: *mut EcsRest = ecs_field_w_size(
                &raw mut rit,
                ::core::mem::size_of::<EcsRest>() as size_t,
                0 as int8_t,
            ) as *mut EcsRest;
            let mut i: ::core::ffi::c_int = 0;
            i = 0 as ::core::ffi::c_int;
            while (i as int32_t) < rit.count {
                let mut ctx: *mut ecs_rest_ctx_t = (*rest.offset(i as isize)).impl_0;
                ecs_http_server_stop((*ctx).srv);
                i += 1;
            }
        }
    } else if (*it).event == EcsOnRemove {
        while ecs_each_next(&raw mut rit) {
            let mut rest_0: *mut EcsRest = ecs_field_w_size(
                &raw mut rit,
                ::core::mem::size_of::<EcsRest>() as size_t,
                0 as int8_t,
            ) as *mut EcsRest;
            let mut i_0: ::core::ffi::c_int = 0;
            i_0 = 0 as ::core::ffi::c_int;
            while (i_0 as int32_t) < rit.count {
                let mut ctx_0: *mut ecs_rest_ctx_t = (*rest_0.offset(i_0 as isize))
                    .impl_0;
                ecs_http_server_start((*ctx_0).srv);
                i_0 += 1;
            }
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn FlecsRestImport(mut world: *mut ecs_world_t) {
    let mut FLECS_IDFlecsRestID_: ecs_entity_t = 0 as ecs_entity_t;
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
    desc.entity = FLECS_IDFlecsRestID_;
    FLECS_IDFlecsRestID_ = ecs_module_init(
        world,
        b"FlecsRest\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut desc,
    );
    ecs_set_scope(world, FLECS_IDFlecsRestID_);
    ecs_import_c(
        world,
        Some(FlecsPipelineImport as unsafe extern "C" fn(*mut ecs_world_t) -> ()),
        b"FlecsPipeline\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_import_c(
        world,
        Some(FlecsMetaImport as unsafe extern "C" fn(*mut ecs_world_t) -> ()),
        b"FlecsMeta\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_set_name_prefix(world, b"Ecs\0" as *const u8 as *const ::core::ffi::c_char);
    let mut fresh5: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: FLECS_IDEcsRestID_,
        parent: 0,
        name: b"EcsRest\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: b"EcsRest\0" as *const u8 as *const ::core::ffi::c_char,
        use_low_id: false,
    };
    let mut fresh6: ecs_component_desc_t = ecs_component_desc_t {
        _canary: 0,
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh5),
        type_0: ecs_type_info_t {
            size: ::core::mem::size_of::<EcsRest>() as ecs_size_t,
            alignment: ::core::mem::align_of::<EcsRest>() as int64_t as ecs_size_t,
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
    ecs_component_init(world, &raw mut fresh6);
    let mut fresh7: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            flecs_default_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsRest_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: Some(
            EcsRest_copy
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        move_0: Some(
            EcsRest_move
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
        flags: 0,
        on_add: None,
        on_set: Some(flecs_on_set_rest as unsafe extern "C" fn(*mut ecs_iter_t) -> ()),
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
    ecs_set_hooks_id(world, FLECS_IDEcsRestID_, &raw mut fresh7);
    let mut fresh8: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"DequeueRest\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh9: ecs_system_desc_t = ecs_system_desc_t {
        _canary: 0,
        entity: (ecs_entity_init
            as unsafe extern "C" fn(
                *mut ecs_world_t,
                *const ecs_entity_desc_t,
            ) -> ecs_entity_t)(world, &raw mut fresh8),
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [
                ecs_term_t {
                    id: FLECS_IDEcsRestID_ as ecs_id_t,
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
            ],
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
        phase: EcsPostFrame,
        callback: Some(DequeueRest as unsafe extern "C" fn(*mut ecs_iter_t) -> ()),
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
    ecs_system_init(world, &raw mut fresh9);
    let mut fresh10: ecs_observer_desc_t = ecs_observer_desc_t {
        _canary: 0,
        entity: 0,
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [
                ecs_term_t {
                    id: EcsDisabled as ecs_id_t,
                    src: ecs_term_ref_t {
                        id: FLECS_IDFlecsRestID_,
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
            ],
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
        events: [EcsOnAdd, EcsOnRemove, 0, 0, 0, 0, 0, 0],
        yield_existing: false,
        global_observer: 1 as ::core::ffi::c_int != 0,
        callback: Some(DisableRest as unsafe extern "C" fn(*mut ecs_iter_t) -> ()),
        run: None,
        ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx_free: None,
        callback_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        callback_ctx_free: None,
        run_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        run_ctx_free: None,
        last_event_id: ::core::ptr::null_mut::<int32_t>(),
        term_index_: 0,
        flags_: 0,
    };
    ecs_observer_init(world, &raw mut fresh10);
    ecs_set_name_prefix(world, b"EcsRest\0" as *const u8 as *const ::core::ffi::c_char);
    if ecs_os_has_time() {
        ecs_measure_frame_time(world, true_0 != 0);
    }
}

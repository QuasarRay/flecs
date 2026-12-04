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
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn ecs_vec_init_w_dbg_info(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
        type_name: *const ::core::ffi::c_char,
    );
    fn ecs_vec_init_if(vec: *mut ecs_vec_t, size: ecs_size_t);
    fn ecs_vec_fini(allocator: *mut ecs_allocator_t, vec: *mut ecs_vec_t, size: ecs_size_t);
    fn ecs_vec_clear(vec: *mut ecs_vec_t);
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_grow(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_get(
        vec: *const ecs_vec_t,
        size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn flecs_bcalloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bfree(allocator: *mut ecs_block_allocator_t, memory: *mut ::core::ffi::c_void);
    fn flecs_bfree_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
        type_name: *const ::core::ffi::c_char,
    );
    fn flecs_stack_alloc(
        stack: *mut ecs_stack_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_stack_calloc(
        stack: *mut ecs_stack_t,
        size: ecs_size_t,
        align: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_stack_free(ptr: *mut ::core::ffi::c_void, size: ecs_size_t);
    fn ecs_map_init(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get(map: *const ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_get_deref_(map: *const ecs_map_t, key: ecs_map_key_t) -> *mut ::core::ffi::c_void;
    fn ecs_map_ensure(map: *mut ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_ensure_alloc(
        map: *mut ecs_map_t,
        elem_size: ecs_size_t,
        key: ecs_map_key_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_map_remove_free(map: *mut ecs_map_t, key: ecs_map_key_t);
    fn ecs_map_iter(map: *const ecs_map_t) -> ecs_map_iter_t;
    fn ecs_map_next(iter: *mut ecs_map_iter_t) -> bool;
    fn flecs_allocator_get(a: *mut ecs_allocator_t, size: ecs_size_t)
        -> *mut ecs_block_allocator_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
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
    fn flecs_type_info_cmp(
        a: *const ::core::ffi::c_void,
        b: *const ::core::ffi::c_void,
        type_info: *const ecs_type_info_t,
    ) -> ::core::ffi::c_int;
    fn flecs_type_info_equals(
        a: *const ::core::ffi::c_void,
        b: *const ::core::ffi::c_void,
        type_info: *const ecs_type_info_t,
    ) -> bool;
    fn flecs_asprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    static ECS_PAIR: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static EcsWildcard: ecs_entity_t;
    static EcsOnInstantiate: ecs_entity_t;
    static EcsDontInherit: ecs_entity_t;
    static EcsWith: ecs_entity_t;
    static EcsPairIsTag: ecs_entity_t;
    static EcsIsA: ecs_entity_t;
    static EcsOnRemove: ecs_entity_t;
    static EcsSparse: ecs_entity_t;
    fn ecs_is_stage(world: *const ecs_world_t) -> bool;
    fn ecs_stage_is_readonly(world: *const ecs_world_t) -> bool;
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn ecs_entity_init(world: *mut ecs_world_t, desc: *const ecs_entity_desc_t) -> ecs_entity_t;
    fn ecs_add_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_remove_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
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
    fn ecs_modified_id(world: *mut ecs_world_t, entity: ecs_entity_t, component: ecs_id_t);
    fn ecs_is_alive(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_get_alive(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn ecs_get_table(world: *const ecs_world_t, entity: ecs_entity_t) -> *mut ecs_table_t;
    fn ecs_has_id(world: *const ecs_world_t, entity: ecs_entity_t, component: ecs_id_t) -> bool;
    fn ecs_get_parent(world: *const ecs_world_t, entity: ecs_entity_t) -> ecs_entity_t;
    fn ecs_get_name(world: *const ecs_world_t, entity: ecs_entity_t) -> *const ::core::ffi::c_char;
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
    fn ecs_get_type_info(world: *const ecs_world_t, component: ecs_id_t) -> *const ecs_type_info_t;
    fn ecs_set_hooks_id(
        world: *mut ecs_world_t,
        component: ecs_entity_t,
        hooks: *const ecs_type_hooks_t,
    );
    fn ecs_each_id(world: *const ecs_world_t, component: ecs_id_t) -> ecs_iter_t;
    fn ecs_each_next(it: *mut ecs_iter_t) -> bool;
    fn ecs_observer_init(world: *mut ecs_world_t, desc: *const ecs_observer_desc_t)
        -> ecs_entity_t;
    fn ecs_field_w_size(
        it: *const ecs_iter_t,
        size: size_t,
        index: int8_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_field_id(it: *const ecs_iter_t, index: int8_t) -> ecs_id_t;
    fn ecs_search(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        component: ecs_id_t,
        component_out: *mut ecs_id_t,
    ) -> int32_t;
    fn ecs_search_offset(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        offset: int32_t,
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
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    static EcsRelationship: ecs_entity_t;
    static mut FLECS_IDEcsScriptID_: ecs_entity_t;
    fn ecs_script_free(script: *mut ecs_script_t);
    fn ecs_script_vars_init(world: *mut ecs_world_t) -> *mut ecs_script_vars_t;
    fn ecs_script_vars_fini(vars: *mut ecs_script_vars_t);
    fn ecs_script_vars_push(parent: *mut ecs_script_vars_t) -> *mut ecs_script_vars_t;
    fn ecs_script_vars_pop(vars: *mut ecs_script_vars_t) -> *mut ecs_script_vars_t;
    fn ecs_script_vars_declare(
        vars: *mut ecs_script_vars_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_var_t;
    fn ecs_script_vars_define_id(
        vars: *mut ecs_script_vars_t,
        name: *const ::core::ffi::c_char,
        type_0: ecs_entity_t,
    ) -> *mut ecs_script_var_t;
    fn ecs_script_vars_lookup(
        vars: *const ecs_script_vars_t,
        name: *const ::core::ffi::c_char,
    ) -> *mut ecs_script_var_t;
    fn ecs_script_vars_from_sp(
        vars: *const ecs_script_vars_t,
        sp: int32_t,
    ) -> *mut ecs_script_var_t;
    fn ecs_script_vars_set_size(vars: *mut ecs_script_vars_t, count: int32_t);
    static FLECS_IDEcsStructID_: ecs_entity_t;
    static FLECS_IDecs_entity_tID_: ecs_entity_t;
    fn ecs_ptr_new(world: *mut ecs_world_t, type_0: ecs_entity_t) -> *mut ::core::ffi::c_void;
    fn ecs_ptr_free(
        world: *mut ecs_world_t,
        type_0: ecs_entity_t,
        ptr: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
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
    fn ecs_set_rtt_equals(world: *mut ecs_world_t, type_0: ecs_entity_t) -> ::core::ffi::c_int;
    fn ecs_struct_init(world: *mut ecs_world_t, desc: *const ecs_struct_desc_t) -> ecs_entity_t;
    fn ecs_struct_add_member(
        world: *mut ecs_world_t,
        type_0: ecs_entity_t,
        member: *const ecs_member_t,
    ) -> ::core::ffi::c_int;
    fn ecs_opaque_init(world: *mut ecs_world_t, desc: *const ecs_opaque_desc_t) -> ecs_entity_t;
    fn flecs_stage_is_ensure_add(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_log_capture_push(try_0: bool);
    fn flecs_log_capture_pop() -> *mut ::core::ffi::c_char;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_errstr_1(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_errstr_5(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_script_slots_reset(slots: *mut ecs_vec_t, size: ecs_size_t, count: int32_t);
    fn flecs_script_state_init(state: *mut ecs_script_state_t);
    fn flecs_script_state_fini(state: *mut ecs_script_state_t);
    fn flecs_script_state_clear_computed(state: *mut ecs_script_state_t);
    fn flecs_script_state_resize(
        state: *mut ecs_script_state_t,
        scope_count: int32_t,
        component_count: int32_t,
        for_count: int32_t,
        computed_count: int32_t,
    );
    fn flecs_script_state_component_src(
        world: *const ecs_world_t,
        state: *const ecs_script_state_t,
        slot: *const ecs_script_component_slot_t,
    ) -> ecs_entity_t;
    fn flecs_script_state_next(state: *mut ecs_script_state_t) -> int32_t;
    fn flecs_script_for_slot_clear(
        world: *mut ecs_world_t,
        slot: *mut ecs_script_for_slot_t,
        delete_named: bool,
    );
    fn flecs_script_runtime_get(world: *mut ecs_world_t) -> *mut ecs_script_runtime_t;
    fn flecs_script_runtime_acquire_call(r: *mut ecs_script_runtime_t)
        -> *mut ecs_script_runtime_t;
    fn flecs_script_runtime_release_call(
        r: *mut ecs_script_runtime_t,
        call: *mut ecs_script_runtime_t,
    );
    fn flecs_script_runner_init(r: *mut ecs_script_runner_t, v: *const ecs_script_eval_visitor_t);
    fn flecs_script_runner_fini(r: *mut ecs_script_runner_t, desc: *const ecs_script_eval_desc_t);
    fn flecs_script_eval_run(
        r: *mut ecs_script_runner_t,
        node: *mut ecs_script_node_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_eval_error_(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ecs_script_node_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_script_create_entity(
        v: *mut ecs_script_eval_visitor_t,
        name: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn flecs_script_get_type_info(
        v: *mut ecs_script_eval_visitor_t,
        node: *const ::core::ffi::c_void,
        id: ecs_id_t,
    ) -> *const ecs_type_info_t;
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
    fn flecs_script_eval_begin(v: *mut ecs_script_eval_visitor_t, input: uint64_t, visit: int32_t);
    fn flecs_script_eval_cleanup(v: *mut ecs_script_eval_visitor_t, dirty: bool);
    fn flecs_script_symbol_entity(
        v: *const ecs_script_eval_visitor_t,
        slot: int32_t,
    ) -> ecs_entity_t;
    fn flecs_script_symbol_set(
        v: *mut ecs_script_eval_visitor_t,
        slot: int32_t,
        entity: ecs_entity_t,
    );
    fn flecs_script_type_scope(
        t: *mut ecs_script_type_visitor_t,
        scope: *mut ecs_script_scope_t,
        table: int32_t,
        push_vars: bool,
        allow_type: bool,
    ) -> ::core::ffi::c_int;
    fn flecs_script_type_table_new(
        t: *mut ecs_script_type_visitor_t,
        parent: int32_t,
        owner: *mut ecs_script_entity_t,
    ) -> int32_t;
    fn flecs_script_type_slot_new(t: *mut ecs_script_type_visitor_t, expected: int32_t) -> int32_t;
    fn flecs_script_async_tasks_free(tasks: *mut ecs_vec_t);
    fn flecs_script_apply_annot(
        v: *mut ecs_script_eval_visitor_t,
        node: *mut ecs_script_entity_t,
        entity: ecs_entity_t,
        annot: *mut ecs_script_annot_t,
    ) -> ::core::ffi::c_int;
    fn flecs_script_apply_tree_annot(
        annot: *mut ecs_script_annot_t,
        node: *mut ecs_script_entity_t,
    );
    fn flecs_script_apply_tree(
        node: *mut ecs_script_entity_t,
        non_fragmenting_parent: bool,
        annotated: bool,
    );
    fn flecs_script_struct_member_is_inherited(
        world: *mut ecs_world_t,
        struct_type: ecs_entity_t,
        name: *const ::core::ffi::c_char,
    ) -> bool;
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
    fn flecs_script_ref_observers_clear(world: *mut ecs_world_t, observers: *mut ecs_vec_t);
    fn flecs_script_ref_enqueue(
        world: *mut ecs_world_t,
        stage: *mut ecs_world_t,
        script: ecs_entity_t,
        instance: ecs_entity_t,
        input: uint64_t,
    );
    fn flecs_script_report_error(
        world: *mut ecs_world_t,
        e: ecs_entity_t,
        name: *const ::core::ffi::c_char,
        failed: bool,
        error: *mut ::core::ffi::c_char,
    );
    fn flecs_script_vars_push(
        parent: *mut ecs_script_vars_t,
        stack: *mut ecs_stack_t,
        allocator: *mut ecs_allocator_t,
    ) -> *mut ecs_script_vars_t;
    fn flecs_script_array_type(
        world: *mut ecs_world_t,
        elem_type: ecs_entity_t,
        count: int32_t,
    ) -> ecs_entity_t;
    fn flecs_struct_inherited_count(
        world: *mut ecs_world_t,
        struct_type: ecs_entity_t,
        s: *const EcsStruct,
    ) -> int32_t;
    fn flecs_struct_is_derived_from(
        world: *const ecs_world_t,
        derived: ecs_entity_t,
        base: ecs_entity_t,
    ) -> bool;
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
pub struct ecs_script_eval_desc_t {
    pub runtime: *mut ecs_script_runtime_t,
    pub skip_unknown: bool,
    pub ir: bool,
}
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
pub struct flecs_script_async_state_t {
    pub future: *mut ecs_script_future_t,
    pub entity: ecs_entity_t,
    pub thrown: *mut ecs_script_future_t,
    pub throw_node: *const ecs_script_node_t,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_function_ctx_t {
    pub world: *mut ecs_world_t,
    pub function: ecs_entity_t,
    pub entity: ecs_entity_t,
    pub ctx: *mut ::core::ffi::c_void,
}
pub type ecs_async_function_cancel_t =
    Option<unsafe extern "C" fn(*const ecs_function_ctx_t, *mut ecs_script_future_t) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_script_frame_t {
    pub node: *mut ecs_script_node_t,
    pub pc: int32_t,
    pub state: C2RustUnnamed_6,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_6 {
    pub scope: flecs_script_scope_state_t,
    pub entity: flecs_script_entity_state_t,
    pub for_: flecs_script_for_state_t,
    pub with: flecs_script_with_state_t,
    pub pair_scope: flecs_script_pair_scope_state_t,
    pub if_: C2RustUnnamed_7,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_7 {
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
pub struct flecs_script_scope_state_t {
    pub parent: ecs_entity_t,
    pub scope_slot: int32_t,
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
pub struct ecs_script_template_ref_t {
    pub type_0: ecs_entity_t,
    pub value: *mut ::core::ffi::c_void,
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
pub struct EcsStruct {
    pub members: ecs_vec_t,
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
pub struct ecs_script_annot_t {
    pub node: ecs_script_node_t,
    pub name: *const ::core::ffi::c_char,
    pub expr: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_symbol_slot_t {
    pub entity: ecs_entity_t,
    pub scope_slot: int32_t,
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
    unsafe extern "C" fn(*const ecs_serializer_t, *const ::core::ffi::c_void) -> ::core::ffi::c_int,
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
    pub assign_char:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, ::core::ffi::c_char) -> ()>,
    pub assign_int: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, int64_t) -> ()>,
    pub assign_uint: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, uint64_t) -> ()>,
    pub assign_float:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, ::core::ffi::c_double) -> ()>,
    pub assign_string:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *const ::core::ffi::c_char) -> ()>,
    pub assign_entity: Option<
        unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ecs_world_t, ecs_entity_t) -> (),
    >,
    pub assign_id:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, *mut ecs_world_t, ecs_id_t) -> ()>,
    pub assign_null: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub clear: Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>,
    pub ensure_element:
        Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t) -> *mut ::core::ffi::c_void>,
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
pub struct ecs_script_for_component_t {
    pub component: ecs_id_t,
    pub visit: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_for_entry_t {
    pub visit: int32_t,
    pub components: ecs_vec_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_for_slot_t {
    pub entities: ecs_vec_t,
    pub named: ecs_map_t,
    pub cache_entity: ecs_entity_t,
    pub cache_entry: *mut ecs_script_for_entry_t,
    pub scope_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_component_slot_t {
    pub entity_slot: int32_t,
    pub component: ecs_id_t,
    pub scope_slot: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_type_visitor_t {
    pub v: *mut ecs_script_eval_visitor_t,
    pub tables: ecs_vec_t,
    pub entities: ecs_vec_t,
    pub skipped_vars: ecs_vec_t,
    pub interface_vars: ecs_vec_t,
    pub names: ecs_hashmap_t,
    pub table: int32_t,
    pub control_depth: int32_t,
    pub for_depth: int32_t,
    pub skip_count: int32_t,
    pub annot_start: int32_t,
    pub template_scope: bool,
    pub function_scope: bool,
    pub async_scope: bool,
    pub reopened: *mut ecs_script_entity_t,
    pub for_static: bool,
    pub for_entity: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_script_template_capture_t {
    pub outer_input: uint64_t,
    pub outer_internal: uint64_t,
    pub input: uint64_t,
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
pub struct ecs_script_template_claims_t {
    pub entities: ecs_map_t,
    pub components: ecs_map_t,
    pub states: ecs_vec_t,
}
pub const EcsTableIsPrefab: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_uint;
pub const UINT64_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong =
    (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const ECS_TYPE_HOOK_CMP_ILLEGAL: ecs_flags32_t =
    ((1 as ::core::ffi::c_int) << 19 as ::core::ffi::c_int) as ecs_flags32_t;
pub const ECS_TYPE_HOOK_EQUALS_ILLEGAL: ecs_flags32_t =
    ((1 as ::core::ffi::c_int) << 20 as ::core::ffi::c_int) as ecs_flags32_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const flecs_signed_size_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_ecs_size_t__: ::core::ffi::c_int = true_0;
pub const FLECS_SCRIPT_TEMPLATE_DEPTH_MAX: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
#[no_mangle]
pub static mut FLECS_IDEcsScriptTemplateRootID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut EcsScriptTemplate: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptTemplateID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut EcsScriptTemplateManual: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptTemplateManualID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut EcsScriptTemplatePending: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDEcsScriptTemplatePendingID_: ecs_entity_t = 0;
#[no_mangle]
pub static mut FLECS_IDecs_script_template_ref_tID_: ecs_entity_t = 0;
unsafe extern "C" fn flecs_script_template_ref_clear(
    mut world: *mut ecs_world_t,
    mut ref_0: *mut ecs_script_template_ref_t,
) {
    if !(*ref_0).value.is_null() {
        ecs_ptr_free(world, (*ref_0).type_0, (*ref_0).value);
        (*ref_0).value = NULL;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_ref_set(
    mut world: *mut ecs_world_t,
    mut ref_0: *mut ecs_script_template_ref_t,
    mut type_0: ecs_entity_t,
    mut value: *mut ::core::ffi::c_void,
) {
    flecs_script_template_ref_clear(world, ref_0);
    (*ref_0).type_0 = type_0;
    (*ref_0).value = value;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_ref_apply(
    mut world: *mut ecs_world_t,
    mut ref_0: *const ecs_script_template_ref_t,
    mut ti: *const ecs_type_info_t,
    mut dst: *mut ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if ref_0.is_null() || (*ref_0).value.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    if (*ref_0).type_0 != (*ti).component {
        return -(1 as ::core::ffi::c_int);
    }
    ecs_ptr_copy_w_type_info(world, ti, dst, (*ref_0).value);
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_template_ref_copy(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *const ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    let mut world: *mut ecs_world_t = (*ti).hooks.ctx as *mut ecs_world_t;
    let mut dst: *mut ecs_script_template_ref_t = dst_ptr as *mut ecs_script_template_ref_t;
    let mut src: *const ecs_script_template_ref_t = src_ptr as *const ecs_script_template_ref_t;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut value: *mut ::core::ffi::c_void = NULL;
        if !(*src.offset(i as isize)).value.is_null() {
            value = ecs_ptr_new(world, (*src.offset(i as isize)).type_0);
            ecs_ptr_copy(
                world,
                (*src.offset(i as isize)).type_0,
                value,
                (*src.offset(i as isize)).value,
            );
        }
        flecs_script_template_ref_set(
            world,
            dst.offset(i as isize) as *mut ecs_script_template_ref_t,
            (*src.offset(i as isize)).type_0,
            value,
        );
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_template_ref_move(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    let mut world: *mut ecs_world_t = (*ti).hooks.ctx as *mut ecs_world_t;
    let mut dst: *mut ecs_script_template_ref_t = dst_ptr as *mut ecs_script_template_ref_t;
    let mut src: *mut ecs_script_template_ref_t = src_ptr as *mut ecs_script_template_ref_t;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        flecs_script_template_ref_set(
            world,
            dst.offset(i as isize) as *mut ecs_script_template_ref_t,
            (*src.offset(i as isize)).type_0,
            (*src.offset(i as isize)).value,
        );
        let ref mut fresh14 = (*src.offset(i as isize)).value;
        *fresh14 = NULL;
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_template_ref_dtor(
    mut ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    let mut world: *mut ecs_world_t = (*ti).hooks.ctx as *mut ecs_world_t;
    let mut refs: *mut ecs_script_template_ref_t = ptr as *mut ecs_script_template_ref_t;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        flecs_script_template_ref_clear(
            world,
            refs.offset(i as isize) as *mut ecs_script_template_ref_t,
        );
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_template_ref_value_cmp(
    mut world: *const ecs_world_t,
    mut type_0: ecs_entity_t,
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    if a == b {
        return 0 as ::core::ffi::c_int;
    }
    if a.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    if b.is_null() {
        return 1 as ::core::ffi::c_int;
    }
    let mut ti: *const ecs_type_info_t = ecs_get_type_info(world, type_0 as ecs_id_t as ecs_id_t);
    if ti.is_null() {
        return 0 as ::core::ffi::c_int;
    }
    if (*ti).hooks.cmp.is_some() && (*ti).hooks.flags & ECS_TYPE_HOOK_CMP_ILLEGAL == 0 {
        return flecs_type_info_cmp(a, b, ti);
    }
    if (*ti).hooks.equals.is_some() && (*ti).hooks.flags & ECS_TYPE_HOOK_EQUALS_ILLEGAL == 0 {
        return if flecs_type_info_equals(a, b, ti) as ::core::ffi::c_int != 0 {
            0 as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        };
    }
    return memcmp(a, b, (*ti).size as size_t);
}
unsafe extern "C" fn flecs_script_template_ref_cmp(
    mut a_ptr: *const ::core::ffi::c_void,
    mut b_ptr: *const ::core::ffi::c_void,
    mut ti: *const ecs_type_info_t,
) -> ::core::ffi::c_int {
    let mut a: *const ecs_script_template_ref_t = a_ptr as *const ecs_script_template_ref_t;
    let mut b: *const ecs_script_template_ref_t = b_ptr as *const ecs_script_template_ref_t;
    if (*a).type_0 != (*b).type_0 {
        return if (*a).type_0 < (*b).type_0 {
            -(1 as ::core::ffi::c_int)
        } else {
            1 as ::core::ffi::c_int
        };
    }
    return flecs_script_template_ref_value_cmp(
        (*ti).hooks.ctx as *const ecs_world_t,
        (*a).type_0,
        (*a).value,
        (*b).value,
    );
}
unsafe extern "C" fn flecs_script_template_ref_equals(
    mut a_ptr: *const ::core::ffi::c_void,
    mut b_ptr: *const ::core::ffi::c_void,
    mut ti: *const ecs_type_info_t,
) -> bool {
    return flecs_script_template_ref_cmp(a_ptr, b_ptr, ti) == 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_template_ref_serialize(
    mut ser: *const ecs_serializer_t,
    mut ptr: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut ref_0: *const ecs_script_template_ref_t = ptr as *const ecs_script_template_ref_t;
    return (*ser).value.expect("non-null function pointer")(
        ser as *const ecs_serializer_t,
        FLECS_IDecs_entity_tID_,
        &raw const (*ref_0).type_0 as *const ::core::ffi::c_void,
    );
}
unsafe extern "C" fn flecs_script_template_ref_assign_entity(
    mut ptr: *mut ::core::ffi::c_void,
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
) {
    flecs_script_template_ref_set(world, ptr as *mut ecs_script_template_ref_t, entity, NULL);
}
unsafe extern "C" fn flecs_script_template_get(
    mut world: *const ecs_world_t,
    mut template_entity: ecs_entity_t,
) -> *mut ecs_script_template_t {
    if template_entity == 0 || !ecs_is_alive(world, template_entity) {
        return ::core::ptr::null_mut::<ecs_script_template_t>();
    }
    let mut script: *const EcsScript = ecs_get_id(
        world,
        template_entity,
        FLECS_IDEcsScriptID_ as ecs_id_t as ecs_id_t,
    ) as *const EcsScript;
    return if !script.is_null() {
        (*script).template_
    } else {
        ::core::ptr::null_mut::<ecs_script_template_t>()
    };
}
unsafe extern "C" fn flecs_script_template_member(
    mut template: *const ecs_script_template_t,
    mut index: int32_t,
    mut mut_0: bool,
) -> *const ecs_script_template_member_t {
    if template.is_null() {
        return ::core::ptr::null::<ecs_script_template_member_t>();
    }
    let mut members: *const ecs_script_template_member_t =
        ecs_vec_first(&raw const (*template).members) as *const ecs_script_template_member_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*template).members);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if (*members.offset(i as isize)).is_mut as ::core::ffi::c_int == mut_0 as ::core::ffi::c_int
            && (*members.offset(i as isize)).index == index
        {
            return members.offset(i as isize) as *const ecs_script_template_member_t;
        }
        i += 1;
    }
    return ::core::ptr::null::<ecs_script_template_member_t>();
}
unsafe extern "C" fn flecs_script_template_member_by_sp(
    mut template: *const ecs_script_template_t,
    mut sp: int32_t,
) -> *const ecs_script_template_member_t {
    if template.is_null() {
        return ::core::ptr::null::<ecs_script_template_member_t>();
    }
    let mut members: *const ecs_script_template_member_t =
        ecs_vec_first(&raw const (*template).members) as *const ecs_script_template_member_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*template).members);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if (*members.offset(i as isize)).sp == sp {
            return members.offset(i as isize) as *const ecs_script_template_member_t;
        }
        i += 1;
    }
    return ::core::ptr::null::<ecs_script_template_member_t>();
}
unsafe extern "C" fn flecs_script_template_root_tasks_free(mut root: *mut EcsScriptTemplateRoot) {
    flecs_script_async_tasks_free(&raw mut (*root).tasks);
    ecs_vec_clear(&raw mut (*root).async_blocks);
}
unsafe extern "C" fn flecs_script_template_root_fini(mut root: *mut EcsScriptTemplateRoot) {
    flecs_script_template_root_tasks_free(root);
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*root).tasks,
        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*root).async_blocks,
        ::core::mem::size_of::<ecs_script_async_block_t>() as ecs_size_t,
    );
    flecs_script_state_fini(&raw mut (*root).state);
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*root).observers,
        ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
    );
}
unsafe extern "C" fn flecs_script_template_root_reset(mut root: *mut EcsScriptTemplateRoot) {
    memset(
        root as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<EcsScriptTemplateRoot>() as ecs_size_t as size_t,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*root).observers,
        ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_ref_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*root).tasks,
        ::core::mem::size_of::<*mut ::core::ffi::c_void>() as ecs_size_t,
        0 as int32_t,
        b"vec<void*>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*root).async_blocks,
        ::core::mem::size_of::<ecs_script_async_block_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_async_block_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_script_state_init(&raw mut (*root).state);
}
unsafe extern "C" fn EcsScriptTemplateRoot_ctor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsScriptTemplateRoot =
            (_ptr as *mut EcsScriptTemplateRoot).offset(i as isize) as *mut EcsScriptTemplateRoot;
        flecs_script_template_root_reset(ptr);
        i += 1;
    }
}
unsafe extern "C" fn EcsScriptTemplateRoot_move(
    mut _dst_ptr: *mut ::core::ffi::c_void,
    mut _src_ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut dst: *mut EcsScriptTemplateRoot = (_dst_ptr as *mut EcsScriptTemplateRoot)
            .offset(i as isize)
            as *mut EcsScriptTemplateRoot;
        let mut src: *mut EcsScriptTemplateRoot = (_src_ptr as *mut EcsScriptTemplateRoot)
            .offset(i as isize)
            as *mut EcsScriptTemplateRoot;
        flecs_script_template_root_fini(dst);
        *dst = *src;
        flecs_script_template_root_reset(src);
        i += 1;
    }
}
unsafe extern "C" fn EcsScriptTemplateRoot_dtor(
    mut _ptr: *mut ::core::ffi::c_void,
    mut _count: int32_t,
    mut type_info: *const ecs_type_info_t,
) {
    let mut i: int32_t = 0 as int32_t;
    while i < _count {
        let mut ptr: *mut EcsScriptTemplateRoot =
            (_ptr as *mut EcsScriptTemplateRoot).offset(i as isize) as *mut EcsScriptTemplateRoot;
        flecs_script_template_root_fini(ptr);
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_template_root_init(
    mut root: *mut EcsScriptTemplateRoot,
    mut template: *mut ecs_script_template_t,
) {
    if (*root).generation == (*template).generation {
        return;
    }
    (*root).generation = (*template).generation;
    flecs_script_slots_reset(
        &raw mut (*root).state.symbol_slots,
        ::core::mem::size_of::<ecs_script_symbol_slot_t>() as ecs_size_t,
        (*template).symbol_count,
    );
    let mut dst: *mut ecs_script_symbol_slot_t =
        ecs_vec_first(&raw mut (*root).state.symbol_slots) as *mut ecs_script_symbol_slot_t;
    let mut src: *mut ecs_script_symbol_slot_t =
        ecs_vec_first(&raw mut (*(*template).script).state.symbol_slots)
            as *mut ecs_script_symbol_slot_t;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*template).symbol_count {
        (*dst.offset(i as isize)).scope_slot =
            (*src.offset(((*template).symbol_offset + i) as isize)).scope_slot;
        i += 1;
    }
    flecs_script_state_resize(
        &raw mut (*root).state,
        (*template).scope_count,
        (*template).component_count,
        (*template).for_count,
        (*template).computed_count,
    );
}
unsafe extern "C" fn flecs_script_template_chain_has(
    mut world: *const ecs_world_t,
    mut template_entity: ecs_entity_t,
    mut needle: ecs_entity_t,
) -> bool {
    while template_entity != 0 {
        if template_entity == needle {
            return true_0 != 0;
        }
        let mut t: *mut ecs_script_template_t = flecs_script_template_get(world, template_entity);
        if t.is_null() {
            break;
        }
        template_entity = (*t).base;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_script_template_root_next(
    mut world: *const ecs_world_t,
    mut table: *const ecs_table_t,
    mut col: *mut int32_t,
    mut template_entity: *mut ecs_entity_t,
) -> bool {
    let mut found: ecs_id_t = 0 as ecs_id_t;
    if table.is_null() {
        return false_0 != 0;
    }
    *col = ecs_search_offset(
        world,
        table,
        *col + 1 as int32_t,
        ECS_PAIR
            | ((FLECS_IDEcsScriptTemplateRootID_ as ecs_id_t) << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
        &raw mut found,
    );
    if *col == -(1 as int32_t) {
        return false_0 != 0;
    }
    *template_entity = ecs_get_alive(world, found as uint32_t as ecs_entity_t);
    return true_0 != 0;
}
unsafe extern "C" fn flecs_script_template_base_in_use(
    mut world: *const ecs_world_t,
    mut instance: ecs_entity_t,
    mut removed: ecs_entity_t,
    mut base: ecs_entity_t,
) -> bool {
    let mut table: *mut ecs_table_t = ecs_get_table(world, instance);
    let mut other: ecs_entity_t = 0;
    let mut col: int32_t = -(1 as int32_t);
    while flecs_script_template_root_next(world, table, &raw mut col, &raw mut other) {
        if !flecs_script_template_chain_has(world, removed, other)
            && flecs_script_template_chain_has(world, other, base) as ::core::ffi::c_int != 0
        {
            return true_0 != 0;
        }
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_script_template_claims_add(
    mut world: *const ecs_world_t,
    mut claims: *mut ecs_script_template_claims_t,
    mut state: *const ecs_script_state_t,
) {
    let mut syms: *const ecs_script_symbol_slot_t =
        ecs_vec_first(&raw const (*state).symbol_slots) as *const ecs_script_symbol_slot_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*state).symbol_slots);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if (*syms.offset(i as isize)).entity != 0 {
            ecs_map_ensure(
                &raw mut (*claims).entities,
                (*syms.offset(i as isize)).entity as ecs_map_key_t as ecs_map_key_t,
            );
        }
        i += 1;
    }
    let mut comps: *const ecs_script_component_slot_t =
        ecs_vec_first(&raw const (*state).component_slots) as *const ecs_script_component_slot_t;
    count = ecs_vec_count(&raw const (*state).component_slots);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if !((*comps.offset(i as isize)).component == 0) {
            let mut src: ecs_entity_t = flecs_script_state_component_src(
                world,
                state,
                comps.offset(i as isize) as *const ecs_script_component_slot_t,
            );
            if !(src == 0) {
                let mut ids: *mut ecs_vec_t = ecs_map_ensure_alloc(
                    &raw mut (*claims).components,
                    ::core::mem::size_of::<ecs_vec_t>() as ecs_size_t,
                    src as ecs_map_key_t as ecs_map_key_t,
                ) as uintptr_t as *mut ecs_vec_t;
                ecs_vec_init_if(ids, ::core::mem::size_of::<ecs_id_t>() as ecs_size_t);
                *(ecs_vec_append(
                    ::core::ptr::null_mut::<ecs_allocator_t>(),
                    ids,
                    ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
                ) as *mut ecs_id_t)
                    .offset(0 as ::core::ffi::c_int as isize) =
                    (*comps.offset(i as isize)).component;
            }
        }
        i += 1;
    }
    let ref mut fresh13 = *(ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*claims).states,
        ::core::mem::size_of::<*const ecs_script_state_t>() as ecs_size_t,
    ) as *mut *const ecs_script_state_t)
        .offset(0 as ::core::ffi::c_int as isize);
    *fresh13 = state;
}
unsafe extern "C" fn flecs_script_template_claims_fini(
    mut claims: *mut ecs_script_template_claims_t,
) {
    let mut it: ecs_map_iter_t = ecs_map_iter(&raw mut (*claims).components);
    while ecs_map_next(&raw mut it) {
        let mut ids: *mut ecs_vec_t = *it.res.offset(1 as ::core::ffi::c_int as isize) as uintptr_t
            as *mut ::core::ffi::c_void as *mut ecs_vec_t;
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            ids,
            ::core::mem::size_of::<ecs_id_t>() as ecs_size_t,
        );
        ecs_os_api.free_.expect("non-null function pointer")(ids as *mut ::core::ffi::c_void);
    }
    ecs_map_fini(&raw mut (*claims).components);
    ecs_map_fini(&raw mut (*claims).entities);
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*claims).states,
        ::core::mem::size_of::<*const ecs_script_state_t>() as ecs_size_t,
    );
}
unsafe extern "C" fn flecs_script_template_claims_for(
    mut claims: *const ecs_script_template_claims_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) -> bool {
    let mut states: *mut *const ecs_script_state_t =
        ecs_vec_first(&raw const (*claims).states) as *mut *const ecs_script_state_t;
    let mut s: int32_t = 0;
    let mut state_count: int32_t = ecs_vec_count(&raw const (*claims).states);
    s = 0 as ::core::ffi::c_int as int32_t;
    while s < state_count {
        let mut slots: *const ecs_script_for_slot_t =
            ecs_vec_first(&raw const (**states.offset(s as isize)).for_slots)
                as *const ecs_script_for_slot_t;
        let mut f: int32_t = 0;
        let mut for_count: int32_t =
            ecs_vec_count(&raw const (**states.offset(s as isize)).for_slots);
        f = 0 as ::core::ffi::c_int as int32_t;
        while f < for_count {
            let mut entry: *mut ecs_script_for_entry_t = ecs_map_get_deref_(
                &raw const (*slots.offset(f as isize)).named,
                entity as ecs_map_key_t as ecs_map_key_t,
            )
                as *mut ecs_script_for_entry_t;
            if !entry.is_null() {
                if component == 0 {
                    return true_0 != 0;
                }
                let mut comps: *const ecs_script_for_component_t =
                    ecs_vec_first(&raw mut (*entry).components)
                        as *const ecs_script_for_component_t;
                let mut c: int32_t = 0;
                let mut count: int32_t = ecs_vec_count(&raw mut (*entry).components);
                c = 0 as ::core::ffi::c_int as int32_t;
                while c < count {
                    if (*comps.offset(c as isize)).component == component {
                        return true_0 != 0;
                    }
                    c += 1;
                }
            }
            f += 1;
        }
        s += 1;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_script_template_claims_entity(
    mut claims: *const ecs_script_template_claims_t,
    mut entity: ecs_entity_t,
) -> bool {
    if !ecs_map_get(
        &raw const (*claims).entities,
        entity as ecs_map_key_t as ecs_map_key_t,
    )
    .is_null()
    {
        return true_0 != 0;
    }
    return flecs_script_template_claims_for(claims, entity, 0 as ecs_id_t);
}
unsafe extern "C" fn flecs_script_template_claims_component(
    mut claims: *const ecs_script_template_claims_t,
    mut src: ecs_entity_t,
    mut component: ecs_id_t,
) -> bool {
    let mut ids: *mut ecs_vec_t = ecs_map_get_deref_(
        &raw const (*claims).components,
        src as ecs_map_key_t as ecs_map_key_t,
    ) as *mut ecs_vec_t;
    if !ids.is_null() {
        let mut array: *const ecs_id_t = ecs_vec_first(ids) as *const ecs_id_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(ids);
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            if *array.offset(i as isize) == component {
                return true_0 != 0;
            }
            i += 1;
        }
    }
    return flecs_script_template_claims_for(claims, src, component);
}
unsafe extern "C" fn flecs_script_template_for_slot_release(
    mut stage: *mut ecs_world_t,
    mut slot: *mut ecs_script_for_slot_t,
    mut claims: *const ecs_script_template_claims_t,
) {
    let mut it: ecs_map_iter_t = ecs_map_iter(&raw mut (*slot).named);
    while ecs_map_next(&raw mut it) {
        let mut entity: ecs_entity_t =
            *it.res.offset(0 as ::core::ffi::c_int as isize) as ecs_entity_t as ecs_entity_t;
        if !flecs_script_template_claims_entity(claims, entity) {
            continue;
        }
        let mut entry: *mut ecs_script_for_entry_t =
            *it.res.offset(1 as ::core::ffi::c_int as isize) as uintptr_t
                as *mut ::core::ffi::c_void as *mut ecs_script_for_entry_t;
        let mut comps: *const ecs_script_for_component_t =
            ecs_vec_first(&raw mut (*entry).components) as *const ecs_script_for_component_t;
        let mut c: int32_t = 0;
        let mut count: int32_t = ecs_vec_count(&raw mut (*entry).components);
        c = 0 as ::core::ffi::c_int as int32_t;
        while c < count {
            if !flecs_script_template_claims_component(
                claims,
                entity,
                (*comps.offset(c as isize)).component,
            ) {
                ecs_remove_id(stage, entity, (*comps.offset(c as isize)).component);
            }
            c += 1;
        }
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*entry).components,
            ::core::mem::size_of::<ecs_script_for_component_t>() as ecs_size_t,
        );
        ecs_map_remove_free(
            &raw mut (*slot).named,
            entity as ecs_map_key_t as ecs_map_key_t,
        );
        (*slot).cache_entity = 0 as ecs_entity_t;
        (*slot).cache_entry = ::core::ptr::null_mut::<ecs_script_for_entry_t>();
    }
}
unsafe extern "C" fn flecs_script_template_root_release_shared(
    mut stage: *mut ecs_world_t,
    mut instance: ecs_entity_t,
    mut template_entity: ecs_entity_t,
    mut root: *mut EcsScriptTemplateRoot,
) {
    let mut world: *const ecs_world_t = ecs_get_world(stage as *const ::core::ffi::c_void);
    if instance == 0 || !ecs_is_alive(world, instance) {
        return;
    }
    let mut table: *mut ecs_table_t = ecs_get_table(world, instance);
    let mut other: ecs_entity_t = 0;
    let mut col: int32_t = -(1 as int32_t);
    let mut has_claims: bool = false_0 != 0;
    let mut claims: ecs_script_template_claims_t = ecs_script_template_claims_t {
        entities: ecs_map_t {
            buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
            bucket_count: 0,
            count_bucket_shift: [0; 4],
            allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
            change_count: 0,
            last_iterated: 0,
        },
        components: ecs_map_t {
            buckets: ::core::ptr::null_mut::<ecs_bucket_t>(),
            bucket_count: 0,
            count_bucket_shift: [0; 4],
            allocator: ::core::ptr::null_mut::<ecs_allocator_t>(),
            change_count: 0,
            last_iterated: 0,
        },
        states: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
    };
    while flecs_script_template_root_next(world, table, &raw mut col, &raw mut other) {
        if other == 0 {
            continue;
        }
        if flecs_script_template_chain_has(world, other, template_entity) as ::core::ffi::c_int != 0
            || flecs_script_template_chain_has(world, template_entity, other) as ::core::ffi::c_int
                != 0
        {
            continue;
        }
        let mut sib: *const EcsScriptTemplateRoot = ecs_get_id(
            world,
            instance,
            ECS_PAIR
                | ((FLECS_IDEcsScriptTemplateRootID_ as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(other as uint32_t as ecs_id_t),
        ) as *const EcsScriptTemplateRoot;
        if sib.is_null() {
            continue;
        }
        if !has_claims {
            ecs_map_init(
                &raw mut claims.entities,
                ::core::ptr::null_mut::<ecs_allocator_t>(),
            );
            ecs_map_init(
                &raw mut claims.components,
                ::core::ptr::null_mut::<ecs_allocator_t>(),
            );
            ecs_vec_init_w_dbg_info(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                &raw mut claims.states,
                ::core::mem::size_of::<*const ecs_script_state_t>() as ecs_size_t,
                0 as int32_t,
                b"vec<const ecs_script_state_t*>\0" as *const u8 as *const ::core::ffi::c_char,
            );
            has_claims = true_0 != 0;
        }
        flecs_script_template_claims_add(world, &raw mut claims, &raw const (*sib).state);
    }
    if !has_claims {
        return;
    }
    let mut syms: *mut ecs_script_symbol_slot_t =
        ecs_vec_first(&raw mut (*root).state.symbol_slots) as *mut ecs_script_symbol_slot_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*root).state.symbol_slots);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if (*syms.offset(i as isize)).entity != 0
            && flecs_script_template_claims_entity(
                &raw mut claims,
                (*syms.offset(i as isize)).entity,
            ) as ::core::ffi::c_int
                != 0
        {
            (*syms.offset(i as isize)).scope_slot = -(1 as ::core::ffi::c_int) as int32_t;
        }
        i += 1;
    }
    let mut comps: *mut ecs_script_component_slot_t =
        ecs_vec_first(&raw mut (*root).state.component_slots) as *mut ecs_script_component_slot_t;
    count = ecs_vec_count(&raw mut (*root).state.component_slots);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if !((*comps.offset(i as isize)).component == 0) {
            let mut src: ecs_entity_t = flecs_script_state_component_src(
                world,
                &raw mut (*root).state,
                comps.offset(i as isize) as *mut ecs_script_component_slot_t,
            );
            if src != 0
                && flecs_script_template_claims_component(
                    &raw mut claims,
                    src,
                    (*comps.offset(i as isize)).component,
                ) as ::core::ffi::c_int
                    != 0
            {
                (*comps.offset(i as isize)).scope_slot = -(1 as ::core::ffi::c_int) as int32_t;
            }
        }
        i += 1;
    }
    let mut for_slots: *mut ecs_script_for_slot_t =
        ecs_vec_first(&raw mut (*root).state.for_slots) as *mut ecs_script_for_slot_t;
    count = ecs_vec_count(&raw mut (*root).state.for_slots);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        flecs_script_template_for_slot_release(
            stage,
            for_slots.offset(i as isize) as *mut ecs_script_for_slot_t,
            &raw mut claims,
        );
        i += 1;
    }
    flecs_script_template_claims_fini(&raw mut claims);
}
unsafe extern "C" fn flecs_script_template_root_clear(
    mut world: *mut ecs_world_t,
    mut template: *mut ecs_script_template_t,
    mut root: *mut EcsScriptTemplateRoot,
    mut instance: ecs_entity_t,
    mut template_entity: ecs_entity_t,
) {
    flecs_script_template_root_release_shared(world, instance, template_entity, root);
    let mut state: ecs_script_state_t = (*root).state;
    flecs_script_template_root_tasks_free(root);
    flecs_script_state_clear_computed(&raw mut (*root).state);
    let mut for_slot_array: *mut ecs_script_for_slot_t =
        ecs_vec_first(&raw mut state.for_slots) as *mut ecs_script_for_slot_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut state.for_slots);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        flecs_script_for_slot_clear(
            world,
            for_slot_array.offset(i as isize) as *mut ecs_script_for_slot_t,
            true_0 != 0,
        );
        i += 1;
    }
    let mut root_symbol: int32_t = (*template).root_symbol - (*template).symbol_offset;
    if root_symbol >= 0 as int32_t && root_symbol < ecs_vec_count(&raw mut state.symbol_slots) {
        (*(ecs_vec_get(
            &raw mut state.symbol_slots,
            ::core::mem::size_of::<ecs_script_symbol_slot_t>() as ecs_size_t,
            root_symbol,
        ) as *mut ecs_script_symbol_slot_t))
            .scope_slot = -(1 as ::core::ffi::c_int) as int32_t;
    }
    flecs_script_slots_reset(
        &raw mut state.scope_slots,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
        ecs_vec_count(&raw mut state.scope_slots),
    );
    let mut v: ecs_script_eval_visitor_t = ecs_script_eval_visitor_t {
        base: ecs_script_visit_t {
            script: (*template).script,
            nodes: [::core::ptr::null_mut::<ecs_script_node_t>(); 132],
            prev: ::core::ptr::null_mut::<ecs_script_node_t>(),
            next: ::core::ptr::null_mut::<ecs_script_node_t>(),
            depth: 0,
        },
        world: world,
        r: ::core::ptr::null_mut::<ecs_script_runtime_t>(),
        template: ::core::ptr::null_mut::<ecs_script_template_t>(),
        instance_template: template,
        template_entity: 0,
        template_instance: 0,
        body_template: 0,
        script_entity: 0,
        script_tag: 0,
        module: 0,
        parent: 0,
        entity: ::core::ptr::null_mut::<flecs_script_entity_state_t>(),
        with_relationship: 0,
        with_relationship_sp: 0,
        is_with_scope: false,
        vars: ::core::ptr::null_mut::<ecs_script_vars_t>(),
        type_visitor: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        input: 0,
        internal: 0,
        state: &raw mut state,
        run_refs: ::core::ptr::null_mut::<ecs_vec_t>(),
        symbol_offset: 0,
        visit: 1 as int32_t,
        scope_slot: 0,
        for_slot: 0,
        force: false,
        id_ref: ::core::ptr::null::<ecs_script_template_ref_t>(),
    };
    flecs_script_eval_cleanup(&raw mut v, true_0 != 0);
}
unsafe extern "C" fn flecs_script_template_root_on_remove(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut roots: *mut EcsScriptTemplateRoot = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsScriptTemplateRoot>() as size_t,
        0 as int8_t,
    ) as *mut EcsScriptTemplateRoot;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*it).count {
        flecs_script_ref_observers_clear(world, &raw mut (*roots.offset(i as isize)).observers);
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_template_root_remove(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut template_entity: ecs_entity_t = ecs_get_alive(
        (*it).world,
        ecs_field_id(it, 0 as int8_t) as uint32_t as ecs_entity_t,
    );
    let mut template: *mut ecs_script_template_t =
        flecs_script_template_get(world, template_entity);
    if template.is_null() {
        return;
    }
    let mut roots: *mut EcsScriptTemplateRoot = ecs_field_w_size(
        it,
        ::core::mem::size_of::<EcsScriptTemplateRoot>() as size_t,
        0 as int8_t,
    ) as *mut EcsScriptTemplateRoot;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*it).count {
        flecs_script_template_root_clear(
            world,
            template,
            roots.offset(i as isize) as *mut EcsScriptTemplateRoot,
            *(*it).entities.offset(i as isize),
            template_entity,
        );
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_template_ctor(
    mut ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
    mut mut_0: bool,
) {
    let mut world: *mut ecs_world_t = (*ti).hooks.ctx as *mut ecs_world_t;
    let mut component: ecs_entity_t = (*ti).component;
    let mut template_entity: ecs_entity_t = if mut_0 as ::core::ffi::c_int != 0 {
        ecs_get_parent(world, component)
    } else {
        component
    };
    flecs_default_ctor(ptr, count, ti);
    let mut template: *mut ecs_script_template_t =
        flecs_script_template_get(world, template_entity);
    if template.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            701 as int32_t,
            b"template component '%s' has no template, cannot construct\0" as *const u8
                as *const ::core::ffi::c_char,
            (*ti).name,
        );
        return;
    }
    let mut vars: *mut ecs_script_template_vars_t = if mut_0 as ::core::ffi::c_int != 0 {
        &raw mut (*template).muts
    } else {
        &raw mut (*template).props
    };
    if (*vars).type_0 != component {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            708 as int32_t,
            b"component '%s' does not belong to template '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            (*ti).name,
            ecs_get_name(world, template_entity),
        );
        return;
    }
    let mut st: *const EcsStruct = ecs_get_id(
        world,
        component,
        FLECS_IDEcsStructID_ as ecs_id_t as ecs_id_t,
    ) as *const EcsStruct;
    if st.is_null() {
        return;
    }
    if (*st).members.count != ecs_vec_count(&raw mut (*vars).defaults) {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            720 as int32_t,
            b"number of defaults (%d) for template component '%s' does not match members (%d), cannot construct\0"
                as *const u8 as *const ::core::ffi::c_char,
            ecs_vec_count(&raw mut (*vars).defaults),
            (*ti).name,
            (*st).members.count,
        );
        return;
    }
    let mut members: *const ecs_member_t = (*st).members.array as *const ecs_member_t;
    let mut i: int32_t = 0;
    let mut m: int32_t = 0;
    let mut member_count: int32_t = (*st).members.count;
    let mut values: *mut ecs_script_var_t =
        ecs_vec_first(&raw mut (*vars).defaults) as *mut ecs_script_var_t;
    m = 0 as ::core::ffi::c_int as int32_t;
    while m < member_count {
        let mut member: *const ecs_member_t = members.offset(m as isize) as *const ecs_member_t;
        let mut value: *mut ecs_script_var_t = values.offset(m as isize) as *mut ecs_script_var_t;
        let mut mti: *const ecs_type_info_t = (*value).type_info;
        if mti.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"mti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                731 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !mti.is_null() {
            } else {
                __assert_fail(
                    b"mti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    731 as ::core::ffi::c_uint,
                    b"void flecs_script_template_ctor(void *, int32_t, const ecs_type_info_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut el: *mut ::core::ffi::c_void = (ptr as uintptr_t)
                .wrapping_add(((*ti).size * i as ecs_size_t as ecs_size_t) as uintptr_t)
                as *mut ::core::ffi::c_void;
            ecs_ptr_copy_w_type_info(
                world,
                mti,
                (el as uintptr_t).wrapping_add((*member).offset as uintptr_t)
                    as *mut ::core::ffi::c_void,
                (*value).value.ptr,
            );
            i += 1;
        }
        m += 1;
    }
}
unsafe extern "C" fn flecs_script_template_props_ctor(
    mut ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    flecs_script_template_ctor(ptr, count, ti, false_0 != 0);
}
unsafe extern "C" fn flecs_script_template_muts_ctor(
    mut ptr: *mut ::core::ffi::c_void,
    mut count: int32_t,
    mut ti: *const ecs_type_info_t,
) {
    flecs_script_template_ctor(ptr, count, ti, true_0 != 0);
}
unsafe extern "C" fn flecs_script_template_member_type(
    mut world: *mut ecs_world_t,
    mut member: *const ecs_member_t,
) -> ecs_entity_t {
    if (*member).count >= 1 as int32_t {
        return flecs_script_array_type(world, (*member).type_0, (*member).count);
    }
    return (*member).type_0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_parent_member(
    mut world: *mut ecs_world_t,
    mut template: *const ecs_script_template_t,
    mut name: *const ::core::ffi::c_char,
    mut component: *mut ecs_entity_t,
) -> *const ecs_member_t {
    let mut parent: *const ecs_script_template_t = if !template.is_null() {
        flecs_script_template_get(world, (*template).parent_type)
    } else {
        ::core::ptr::null_mut::<ecs_script_template_t>()
    };
    if parent.is_null() {
        return ::core::ptr::null::<ecs_member_t>();
    }
    let mut types: [ecs_entity_t; 2] = [(*parent).props.type_0, (*parent).muts.type_0];
    let mut dot: *const ::core::ffi::c_char = strchr(name, '.' as i32);
    let mut len: ecs_size_t = if !dot.is_null() {
        flecs_ito_(
            ::core::mem::size_of::<ecs_size_t>() as size_t,
            flecs_signed_ecs_size_t__ != 0,
            (dot.offset_from(name) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
            dot.offset_from(name) as ::core::ffi::c_long as uint64_t,
            b"illegal conversion from value (dot - name) to type ecs_size_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as ecs_size_t
    } else {
        strlen(name) as ecs_size_t
    };
    let mut i: int32_t = 0 as int32_t;
    while i < 2 as int32_t {
        let mut st: *const EcsStruct = if types[i as usize] != 0 {
            ecs_get_id(
                world,
                types[i as usize],
                FLECS_IDEcsStructID_ as ecs_id_t as ecs_id_t,
            ) as *const EcsStruct
        } else {
            ::core::ptr::null::<EcsStruct>()
        };
        if !st.is_null() {
            let mut members: *const ecs_member_t =
                ecs_vec_first(&raw const (*st).members) as *const ecs_member_t;
            let mut m: int32_t = 0 as int32_t;
            while m < ecs_vec_count(&raw const (*st).members) {
                if strlen((*members.offset(m as isize)).name) as ecs_size_t == len
                    && strncmp((*members.offset(m as isize)).name, name, len as size_t) == 0
                {
                    *component = types[i as usize];
                    return members.offset(m as isize) as *const ecs_member_t;
                }
                m += 1;
            }
        }
        i += 1;
    }
    return ::core::ptr::null::<ecs_member_t>();
}
unsafe extern "C" fn flecs_script_template_instantiate_vars(
    mut world: *mut ecs_world_t,
    mut vars: *mut ecs_script_vars_t,
    mut template: *const ecs_script_template_t,
    mut props_st: *const EcsStruct,
    mut props_data: *mut ::core::ffi::c_void,
    mut muts_st: *const EcsStruct,
    mut muts_data: *mut ::core::ffi::c_void,
) {
    let mut template_members: *mut ecs_script_template_member_t =
        ecs_vec_first(&raw const (*template).members) as *mut ecs_script_template_member_t;
    let mut m: int32_t = 0;
    let mut member_count: int32_t = ecs_vec_count(&raw const (*template).members);
    m = 0 as ::core::ffi::c_int as int32_t;
    while m < member_count {
        let mut template_member: *mut ecs_script_template_member_t =
            template_members.offset(m as isize) as *mut ecs_script_template_member_t;
        let mut st: *const EcsStruct = if (*template_member).is_mut as ::core::ffi::c_int != 0 {
            muts_st
        } else {
            props_st
        };
        let mut data: *mut ::core::ffi::c_void =
            if (*template_member).is_mut as ::core::ffi::c_int != 0 {
                muts_data
            } else {
                props_data
            };
        if st.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"st != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                823 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !st.is_null() {
            } else {
                __assert_fail(
                    b"st != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    823 as ::core::ffi::c_uint,
                    b"void flecs_script_template_instantiate_vars(ecs_world_t *, ecs_script_vars_t *, const ecs_script_template_t *, const EcsStruct *, void *, const EcsStruct *, void *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if data.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"data != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                824 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !data.is_null() {
            } else {
                __assert_fail(
                    b"data != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    824 as ::core::ffi::c_uint,
                    b"void flecs_script_template_instantiate_vars(ecs_world_t *, ecs_script_vars_t *, const ecs_script_template_t *, const EcsStruct *, void *, const EcsStruct *, void *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut member: *const ecs_member_t = ecs_vec_get(
            &raw const (*st).members,
            ::core::mem::size_of::<ecs_member_t>() as ecs_size_t,
            (*template_member).index,
        ) as *mut ecs_member_t;
        let mut var: *mut ecs_script_var_t =
            ecs_script_vars_declare(vars, ::core::ptr::null::<::core::ffi::c_char>());
        if var.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"var != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                829 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if !var.is_null() {
            } else {
                __assert_fail(
                    b"var != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    829 as ::core::ffi::c_uint,
                    b"void flecs_script_template_instantiate_vars(ecs_world_t *, ecs_script_vars_t *, const ecs_script_template_t *, const EcsStruct *, void *, const EcsStruct *, void *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*var).value.type_0 = flecs_script_template_member_type(world, member);
        (*var).value.ptr = (data as uintptr_t).wrapping_add((*member).offset as uintptr_t)
            as *mut ::core::ffi::c_void;
        (*var).owned = false_0 != 0;
        m += 1;
    }
}
unsafe extern "C" fn flecs_script_template_init_muts(
    mut v: *mut ecs_script_eval_visitor_t,
    mut template: *const ecs_script_template_t,
) -> ::core::ffi::c_int {
    let mut scope: *mut ecs_script_scope_t = (*(*template).node).scope;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*scope).stmts);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut stmt: *mut ecs_script_node_t = *(ecs_vec_get(
            &raw mut (*scope).stmts,
            ::core::mem::size_of::<*mut ecs_script_node_t>() as ecs_size_t,
            i,
        ) as *mut *mut ecs_script_node_t)
            .offset(0 as ::core::ffi::c_int as isize);
        if !((*stmt).kind as ::core::ffi::c_uint
            != EcsAstMut as ::core::ffi::c_int as ::core::ffi::c_uint
            || (*stmt).skip as ::core::ffi::c_int != 0)
        {
            let mut node: *mut ecs_script_var_node_t = stmt as *mut ecs_script_var_node_t;
            let mut var: *mut ecs_script_var_t = ecs_script_vars_from_sp((*v).vars, (*node).sp);
            if var.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"var != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    851 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !var.is_null() {
                } else {
                    __assert_fail(
                        b"var != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        851 as ::core::ffi::c_uint,
                        b"int flecs_script_template_init_muts(ecs_script_eval_visitor_t *, const ecs_script_template_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if flecs_script_eval_expr(v, &raw mut (*node).expr, &raw mut (*var).value) != 0 {
                return -(1 as ::core::ffi::c_int);
            }
        }
        i += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_template_validate_interfaces(
    mut world: *mut ecs_world_t,
    mut template_entity: ecs_entity_t,
    mut template: *const ecs_script_template_t,
    mut props_st: *const EcsStruct,
    mut props_data: *const ::core::ffi::c_void,
    mut muts_st: *const EcsStruct,
    mut muts_data: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut members: *const ecs_script_template_member_t =
        ecs_vec_first(&raw const (*template).members) as *const ecs_script_template_member_t;
    let mut m: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*template).members);
    m = 0 as ::core::ffi::c_int as int32_t;
    while m < count {
        let mut tm: *const ecs_script_template_member_t =
            members.offset(m as isize) as *const ecs_script_template_member_t;
        if !((*tm).interface == 0) {
            let mut st: *const EcsStruct = if (*tm).is_mut as ::core::ffi::c_int != 0 {
                muts_st
            } else {
                props_st
            };
            let mut data: *const ::core::ffi::c_void = if (*tm).is_mut as ::core::ffi::c_int != 0 {
                muts_data
            } else {
                props_data
            };
            if !(st.is_null() || data.is_null()) {
                let mut member: *const ecs_member_t = ecs_vec_get(
                    &raw const (*st).members,
                    ::core::mem::size_of::<ecs_member_t>() as ecs_size_t,
                    (*tm).index,
                ) as *mut ecs_member_t;
                let mut ptr: *const ::core::ffi::c_void = (data as uintptr_t)
                    .wrapping_add((*member).offset as uintptr_t)
                    as *mut ::core::ffi::c_void;
                let mut elems: *const ecs_script_template_ref_t =
                    ptr as *const ecs_script_template_ref_t;
                let mut e: int32_t = 0;
                let mut elem_count: int32_t = 1 as int32_t;
                if (*tm).is_vector {
                    elems =
                        ecs_vec_first(ptr as *const ecs_vec_t) as *const ecs_script_template_ref_t;
                    elem_count = ecs_vec_count(ptr as *const ecs_vec_t);
                }
                e = 0 as ::core::ffi::c_int as int32_t;
                while e < elem_count {
                    let mut value: ecs_entity_t = (*elems.offset(e as isize)).type_0;
                    let mut expected: *const ::core::ffi::c_char =
                        flecs_script_template_interface_error(world, value, (*tm).interface);
                    if expected.is_null() {
                        e += 1;
                    } else {
                        let mut name: *const ::core::ffi::c_char =
                            ecs_get_name(world, template_entity);
                        if !(*tm).is_vector && (value == 0 || !ecs_is_alive(world, value)) {
                            ecs_log_(
                                -(3 as int32_t),
                                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                905 as int32_t,
                                b"missing value for prop '%s' of template '%s': expected %s\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                (*member).name,
                                name,
                                expected,
                            );
                        } else {
                            let mut value_str: *const ::core::ffi::c_char = if value != 0 {
                                flecs_errstr(ecs_get_path_w_sep(
                                    world,
                                    0 as ecs_entity_t,
                                    value,
                                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                ))
                            } else {
                                b"0\0" as *const u8 as *const ::core::ffi::c_char
                            };
                            if (*tm).is_vector {
                                ecs_log_(
                                    -(3 as int32_t),
                                    b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    912 as int32_t,
                                    b"invalid value '%s' at index %d of prop '%s' of template '%s': expected %s\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    value_str,
                                    e,
                                    (*member).name,
                                    name,
                                    expected,
                                );
                            } else {
                                ecs_log_(
                                    -(3 as int32_t),
                                    b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    916 as int32_t,
                                    b"invalid value '%s' for prop '%s' of template '%s': expected %s\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    value_str,
                                    (*member).name,
                                    name,
                                    expected,
                                );
                            }
                        }
                        return -(1 as ::core::ffi::c_int);
                    }
                }
            }
        }
        m += 1;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_template_run(
    mut world: *mut ecs_world_t,
    mut template_entity: ecs_entity_t,
    mut template: *mut ecs_script_template_t,
    mut instance: ecs_entity_t,
    mut parent: ecs_entity_t,
    mut root: *mut EcsScriptTemplateRoot,
    mut input: uint64_t,
) -> ::core::ffi::c_int {
    let mut vars: *mut ecs_script_vars_t = ::core::ptr::null_mut::<ecs_script_vars_t>();
    let mut this_var: *mut ecs_script_var_t = ::core::ptr::null_mut::<ecs_script_var_t>();
    let mut ti: *const ecs_type_info_t = ::core::ptr::null::<ecs_type_info_t>();
    let mut props_st: *const EcsStruct = ::core::ptr::null::<EcsStruct>();
    let mut muts_st: *const EcsStruct = ::core::ptr::null::<EcsStruct>();
    let mut props_data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut muts_data: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut props_copy: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut current_block: u64;
    let mut pool: *mut ecs_script_runtime_t = flecs_script_runtime_get(world);
    let mut desc: ecs_script_eval_desc_t = ecs_script_eval_desc_t {
        runtime: flecs_script_runtime_acquire_call(pool),
        skip_unknown: false,
        ir: false,
    };
    let mut runner: ecs_script_runner_t = ecs_script_runner_t {
        v: ecs_script_eval_visitor_t {
            base: ecs_script_visit_t {
                script: ::core::ptr::null_mut::<ecs_script_impl_t>(),
                nodes: [::core::ptr::null_mut::<ecs_script_node_t>(); 132],
                prev: ::core::ptr::null_mut::<ecs_script_node_t>(),
                next: ::core::ptr::null_mut::<ecs_script_node_t>(),
                depth: 0,
            },
            world: ::core::ptr::null_mut::<ecs_world_t>(),
            r: ::core::ptr::null_mut::<ecs_script_runtime_t>(),
            template: ::core::ptr::null_mut::<ecs_script_template_t>(),
            instance_template: ::core::ptr::null_mut::<ecs_script_template_t>(),
            template_entity: 0,
            template_instance: 0,
            body_template: 0,
            script_entity: 0,
            script_tag: 0,
            module: 0,
            parent: 0,
            entity: ::core::ptr::null_mut::<flecs_script_entity_state_t>(),
            with_relationship: 0,
            with_relationship_sp: 0,
            is_with_scope: false,
            vars: ::core::ptr::null_mut::<ecs_script_vars_t>(),
            type_visitor: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            input: 0,
            internal: 0,
            state: ::core::ptr::null_mut::<ecs_script_state_t>(),
            run_refs: ::core::ptr::null_mut::<ecs_vec_t>(),
            symbol_offset: 0,
            visit: 0,
            scope_slot: 0,
            for_slot: 0,
            force: false,
            id_ref: ::core::ptr::null::<ecs_script_template_ref_t>(),
        },
        frames: [::core::ptr::null_mut::<flecs_script_frame_t>(); 9],
        frame_storage: [flecs_script_frame_t {
            node: ::core::ptr::null_mut::<ecs_script_node_t>(),
            pc: 0,
            state: C2RustUnnamed_6 {
                scope: flecs_script_scope_state_t {
                    parent: 0,
                    scope_slot: 0,
                },
            },
        }; 16],
        frame_count: 0,
        last_entity: 0,
        can_suspend: false,
        async_0: flecs_script_async_state_t {
            future: ::core::ptr::null_mut::<ecs_script_future_t>(),
            entity: 0,
            thrown: ::core::ptr::null_mut::<ecs_script_future_t>(),
            throw_node: ::core::ptr::null::<ecs_script_node_t>(),
        },
    };
    let mut v: *mut ecs_script_eval_visitor_t = &raw mut runner.v;
    flecs_script_eval_visit_init((*template).script, v, &raw mut desc);
    flecs_script_runner_init(&raw mut runner, v);
    let mut prev_using: ecs_vec_t = (*(*v).r).using;
    (*(*v).r).using = (*template).using_;
    let mut run_refs: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut run_refs,
        ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_ref_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut scope: *mut ecs_script_scope_t = (*(*template).node).scope;
    let mut root_symbol: int32_t = (*template).root_symbol - (*template).symbol_offset;
    let mut instance_node: ecs_script_entity_t = ecs_script_entity_t {
        node: ecs_script_node_t {
            kind: EcsAstEntity,
            alloc_size: 0,
            pos: (*(*template).node).node.pos,
            end: ::core::ptr::null::<::core::ffi::c_char>(),
            input: 0,
            direct_input: 0,
            internal: 0,
            direct_internal: 0,
            skip: false,
            region: 0,
        },
        parent: ::core::ptr::null_mut::<ecs_script_entity_t>(),
        kind: ::core::ptr::null::<::core::ffi::c_char>(),
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        kind_w_expr: false,
        non_fragmenting_parent: (*template).non_fragmenting_parent,
        tree_annot: false,
        type_index: 0,
        base_count: 0,
        scope: scope,
        name_expr: ::core::ptr::null_mut::<ecs_expr_node_t>(),
        eval: 0,
        eval_kind: 0,
        kind_symbol: 0,
        kind_sp: 0,
        symbol: (*template).root_symbol,
        is_type: false,
    };
    let mut instance_state: flecs_script_entity_state_t = flecs_script_entity_state_t {
        node: &raw mut instance_node,
        eval: instance,
        eval_kind: 0,
        prev_entity: ::core::ptr::null_mut::<flecs_script_entity_state_t>(),
        prev_template_entity: 0,
        prev_force: false,
        prev_is_with_scope: false,
        symbol: root_symbol,
        for_slot: 0,
        created: false,
    };
    let mut visit: int32_t = flecs_script_state_next(&raw mut (*root).state);
    let mut state: ecs_script_state_t = (*root).state;
    let mut root_slot: *mut ecs_script_symbol_slot_t = ecs_vec_get(
        &raw mut state.symbol_slots,
        ::core::mem::size_of::<ecs_script_symbol_slot_t>() as ecs_size_t,
        root_symbol,
    ) as *mut ecs_script_symbol_slot_t;
    (*root_slot).entity = instance;
    (*root_slot).scope_slot = (*scope).scope_slot;
    (*v).template_entity = template_entity;
    (*v).body_template = template_entity;
    (*v).template_instance = instance;
    (*v).instance_template = template;
    (*v).symbol_offset = (*template).symbol_offset;
    (*v).entity = &raw mut instance_state;
    (*v).parent = instance;
    (*v).state = &raw mut state;
    (*v).run_refs = &raw mut run_refs;
    flecs_script_eval_begin(v, input, visit);
    let mut result: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    let mut a: int32_t = 0 as int32_t;
    loop {
        if !(a < ecs_vec_count(&raw mut (*template).annot)) {
            current_block = 13242334135786603907;
            break;
        }
        let mut annot: *mut ecs_script_annot_t = *(ecs_vec_get(
            &raw mut (*template).annot,
            ::core::mem::size_of::<*mut ecs_script_annot_t>() as ecs_size_t,
            a,
        ) as *mut *mut ecs_script_annot_t)
            .offset(0 as ::core::ffi::c_int as isize);
        if flecs_script_apply_annot(v, &raw mut instance_node, instance, annot) != 0 {
            current_block = 14805932366422285621;
            break;
        }
        a += 1;
    }
    match current_block {
        13242334135786603907 => {
            vars = flecs_script_vars_push(
                ::core::ptr::null_mut::<ecs_script_vars_t>(),
                &raw mut (*(*v).r).stack,
                (*(*v).r).allocator,
            );
            (*vars).parent = (*template).vars as *mut ecs_script_vars_t;
            (*vars).sp = ecs_vec_count(&raw mut (*(*template).vars).vars);
            ecs_script_vars_set_size(
                vars,
                ecs_vec_count(&raw mut (*template).members)
                    + 1 as int32_t
                    + ((*template).parent_type != 0 as ecs_entity_t) as ::core::ffi::c_int,
            );
            this_var = ecs_script_vars_declare(vars, ::core::ptr::null::<::core::ffi::c_char>());
            (*this_var).value.type_0 = FLECS_IDecs_entity_tID_;
            (*this_var).value.ptr = &raw mut instance as *mut ::core::ffi::c_void;
            (*this_var).owned = false_0 != 0;
            if (*template).parent_type != 0 {
                let mut parent_var: *mut ecs_script_var_t = ecs_script_vars_declare(
                    vars,
                    b"#parent\0" as *const u8 as *const ::core::ffi::c_char,
                );
                (*parent_var).value.type_0 = FLECS_IDecs_entity_tID_;
                (*parent_var).value.ptr = &raw mut parent as *mut ::core::ffi::c_void;
                (*parent_var).owned = false_0 != 0;
            }
            ti = (*template).type_info;
            props_st = ecs_get_id(
                world,
                template_entity,
                FLECS_IDEcsStructID_ as ecs_id_t as ecs_id_t,
            ) as *const EcsStruct;
            muts_st = if (*template).muts.type_0 != 0 {
                ecs_get_id(
                    world,
                    (*template).muts.type_0,
                    FLECS_IDEcsStructID_ as ecs_id_t as ecs_id_t,
                ) as *const EcsStruct
            } else {
                ::core::ptr::null::<EcsStruct>()
            };
            props_data = ecs_get_id(
                world,
                instance,
                (*template).props.type_0 as ecs_id_t as ecs_id_t,
            ) as uintptr_t as *mut ::core::ffi::c_void;
            muts_data = if (*template).muts.type_0 != 0 {
                ecs_get_id(
                    world,
                    instance,
                    (*template).muts.type_0 as ecs_id_t as ecs_id_t,
                ) as uintptr_t as *mut ::core::ffi::c_void
            } else {
                NULL
            };
            props_copy = NULL;
            if !props_data.is_null() && !ti.is_null() && (*ti).size != 0 {
                props_copy =
                    flecs_stack_alloc(&raw mut (*(*v).r).stack, (*ti).size, (*ti).alignment);
                memcpy(props_copy, props_data, (*ti).size as size_t);
                props_data = props_copy;
            }
            flecs_script_template_instantiate_vars(
                world, vars, template, props_st, props_data, muts_st, muts_data,
            );
            (*v).vars = vars;
            if !state.initialized && (*template).muts.type_0 != 0 {
                if flecs_script_template_init_muts(v, template) != 0 {
                    current_block = 2688536069871218320;
                } else {
                    current_block = 15597372965620363352;
                }
            } else {
                current_block = 15597372965620363352;
            }
            match current_block {
                15597372965620363352 => {
                    if (*template).has_interface_members {
                        if flecs_script_template_validate_interfaces(
                            world,
                            template_entity,
                            template,
                            props_st,
                            props_data,
                            muts_st,
                            muts_data,
                        ) != 0
                        {
                            current_block = 2688536069871218320;
                        } else {
                            current_block = 7226443171521532240;
                        }
                    } else {
                        current_block = 7226443171521532240;
                    }
                    match current_block {
                        2688536069871218320 => {}
                        _ => {
                            if !(flecs_script_eval_run(
                                &raw mut runner,
                                &raw mut (*(*template).node).node,
                            ) != 0)
                            {
                                root = ecs_ensure_id(
                                    world,
                                    instance,
                                    ECS_PAIR
                                        | ((FLECS_IDEcsScriptTemplateRootID_ as ecs_id_t)
                                            << 32 as ::core::ffi::c_int)
                                            .wrapping_add(template_entity as uint32_t as ecs_id_t),
                                    ::core::mem::size_of::<EcsScriptTemplateRoot>() as size_t,
                                )
                                    as *mut EcsScriptTemplateRoot;
                                (*root).state.initialized = true_0 != 0;
                                (*root).changed = 0 as uint64_t;
                                flecs_script_update_dyn_observers(
                                    world,
                                    template_entity,
                                    instance,
                                    &raw mut run_refs,
                                    &raw mut (*root).observers,
                                    input,
                                );
                                result = 0 as ::core::ffi::c_int;
                            }
                        }
                    }
                }
                _ => {}
            }
            if !props_copy.is_null() {
                flecs_stack_free(props_copy, (*ti).size);
            }
            ecs_script_vars_pop(vars);
        }
        _ => {}
    }
    (*(*v).r).using = prev_using;
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut run_refs,
        ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
    );
    flecs_script_runner_fini(&raw mut runner, &raw mut desc);
    flecs_script_runtime_release_call(pool, desc.runtime);
    return result;
}
unsafe extern "C" fn flecs_script_template_instantiate_body(
    mut world: *mut ecs_world_t,
    mut template_entity: ecs_entity_t,
    mut template: *mut ecs_script_template_t,
    mut instance: ecs_entity_t,
    mut input: uint64_t,
    mut force: bool,
    mut ran: *mut bool,
) -> ::core::ffi::c_int {
    let mut parent: ecs_entity_t = 0;
    let mut run_input: uint64_t = 0;
    let mut rt: *mut ecs_script_runtime_t = ::core::ptr::null_mut::<ecs_script_runtime_t>();
    let mut root: *mut EcsScriptTemplateRoot = ::core::ptr::null_mut::<EcsScriptTemplateRoot>();
    let mut propagate: bool = false;
    let mut prev_error: bool = false;
    let mut body_ran: bool = false;
    if ecs_is_stage(world) {
        ecs_assert_log_(
            7 as int32_t,
            b"!ecs_is_stage(world)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1095 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ecs_is_stage(world) {
        } else {
            __assert_fail(
                b"!ecs_is_stage(world)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1095 as ::core::ffi::c_uint,
                b"int flecs_script_template_instantiate_body(ecs_world_t *, ecs_entity_t, ecs_script_template_t *, ecs_entity_t, uint64_t, _Bool, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    if !(!ecs_is_alive(world, instance)
        || !ecs_has_id(world, instance, template_entity as ecs_id_t as ecs_id_t))
    {
        rt = flecs_script_runtime_get(world);
        root = ecs_get_mut_id(
            world,
            instance,
            ECS_PAIR
                | ((FLECS_IDEcsScriptTemplateRootID_ as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(template_entity as uint32_t as ecs_id_t),
        ) as *mut EcsScriptTemplateRoot;
        propagate = ((*rt).eval_depth != 0 || (*rt).template_depth != 0)
            && (root.is_null() || !(*root).state.initialized);
        prev_error = (*rt).error;
        body_ran = false_0 != 0;
        if !propagate {
            (*rt).error = false_0 != 0;
            flecs_log_capture_push(true_0 != 0);
        }
        if (*rt).template_depth >= FLECS_SCRIPT_TEMPLATE_DEPTH_MAX as int32_t {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1118 as int32_t,
                b"too many nested instantiations of template '%s', is the template instantiating itself?\0"
                    as *const u8 as *const ::core::ffi::c_char,
                ecs_get_name(world, template_entity),
            );
            result = -(1 as ::core::ffi::c_int);
        } else if instance == template_entity {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1125 as int32_t,
                b"cannot instantiate template '%s' on itself\0" as *const u8
                    as *const ::core::ffi::c_char,
                ecs_get_name(world, template_entity),
            );
            result = -(1 as ::core::ffi::c_int);
        } else {
            parent = if (*template).parent_type != 0 {
                ecs_get_parent(world, instance)
            } else {
                0 as ecs_entity_t
            };
            if (*template).parent_type != 0
                && (parent == 0
                    || !ecs_has_id(
                        world,
                        parent,
                        (*template).parent_type as ecs_id_t as ecs_id_t,
                    ))
            {
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1137 as int32_t,
                    b"template '%s' requires a parent with template '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ecs_get_name(world, template_entity),
                    ecs_get_name(world, (*template).parent_type),
                );
                result = -(1 as ::core::ffi::c_int);
            } else {
                root = ecs_ensure_id(
                    world,
                    instance,
                    ECS_PAIR
                        | ((FLECS_IDEcsScriptTemplateRootID_ as ecs_id_t)
                            << 32 as ::core::ffi::c_int)
                            .wrapping_add(template_entity as uint32_t as ecs_id_t),
                    ::core::mem::size_of::<EcsScriptTemplateRoot>() as size_t,
                ) as *mut EcsScriptTemplateRoot;
                flecs_script_template_root_init(root, template);
                run_input = if (*root).state.initialized as ::core::ffi::c_int != 0 {
                    input
                } else {
                    UINT64_MAX as uint64_t
                };
                if !((*root).evaluating as ::core::ffi::c_int != 0 || run_input == 0 && !force) {
                    if (run_input == UINT64_MAX as uint64_t
                        || run_input & (*template).async_input != 0)
                        && ecs_vec_count(&raw mut (*root).async_blocks) != 0
                    {
                        flecs_script_template_root_tasks_free(root);
                    }
                    body_ran = true_0 != 0;
                    (*root).evaluating = true_0 != 0;
                    (*rt).template_depth += 1;
                    result = flecs_script_template_run(
                        world,
                        template_entity,
                        template,
                        instance,
                        parent,
                        root,
                        if force as ::core::ffi::c_int != 0 {
                            UINT64_MAX as uint64_t
                        } else {
                            run_input
                        },
                    );
                    (*rt).template_depth -= 1;
                    root = if ecs_is_alive(world, instance) as ::core::ffi::c_int != 0 {
                        ecs_get_mut_id(
                            world,
                            instance,
                            ECS_PAIR
                                | ((FLECS_IDEcsScriptTemplateRootID_ as ecs_id_t)
                                    << 32 as ::core::ffi::c_int)
                                    .wrapping_add(template_entity as uint32_t as ecs_id_t),
                        ) as *mut EcsScriptTemplateRoot
                    } else {
                        ::core::ptr::null_mut::<EcsScriptTemplateRoot>()
                    };
                    if !root.is_null() {
                        (*root).evaluating = false_0 != 0;
                    }
                }
            }
        }
        *ran = *ran as ::core::ffi::c_int | body_ran as ::core::ffi::c_int != 0;
        if propagate {
            if result != 0 {
                if (*rt).error_name.is_null() && !(*(*template).script).pub_0.name.is_null() {
                    (*rt).error_name = ecs_os_strdup_((*(*template).script).pub_0.name);
                }
                (*rt).error = true_0 != 0;
            }
        } else {
            result = if (*rt).error as ::core::ffi::c_int != 0 {
                -(1 as ::core::ffi::c_int)
            } else {
                result
            };
            (*rt).error = prev_error;
            let mut error: *mut ::core::ffi::c_char = flecs_log_capture_pop();
            if body_ran as ::core::ffi::c_int != 0 || result != 0 {
                flecs_script_report_error(
                    world,
                    template_entity,
                    (*(*template).script).pub_0.name,
                    result != 0 as ::core::ffi::c_int,
                    error,
                );
            } else {
                ecs_os_api.free_.expect("non-null function pointer")(
                    error as *mut ::core::ffi::c_void,
                );
            }
        }
    }
    if ecs_vec_count(&raw mut (*template).refs) != 0 {
        let mut s: *mut EcsScript = ecs_get_mut_id(
            world,
            template_entity,
            FLECS_IDEcsScriptID_ as ecs_id_t as ecs_id_t,
        ) as *mut EcsScript;
        if ecs_vec_count(&raw mut (*s).observers) == 0 {
            flecs_script_observe_refs(
                world,
                template_entity,
                &raw mut (*template).refs,
                &raw mut (*s).observers,
            );
        }
    }
    return result;
}
unsafe extern "C" fn flecs_script_template_base_input(
    mut template: *const ecs_script_template_t,
    mut base_template: *const ecs_script_template_t,
    mut input: uint64_t,
) -> uint64_t {
    if input == UINT64_MAX as uint64_t {
        return input;
    }
    let mut result: uint64_t = 0 as uint64_t;
    let mut members: *const ecs_script_template_member_t =
        ecs_vec_first(&raw const (*template).members) as *const ecs_script_template_member_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*template).inherited_count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if !((*members.offset(i as isize)).input & input == 0) {
            let mut base_member: *const ecs_script_template_member_t = flecs_script_template_member(
                base_template,
                (*members.offset(i as isize)).index,
                (*members.offset(i as isize)).is_mut,
            );
            if !base_member.is_null() {
                result |= (*base_member).input;
            }
        }
        i += 1;
    }
    return result;
}
unsafe extern "C" fn flecs_script_template_instantiate_chain(
    mut world: *mut ecs_world_t,
    mut template_entity: ecs_entity_t,
    mut input_template: ecs_entity_t,
    mut instance: ecs_entity_t,
    mut input: uint64_t,
    mut ran: *mut bool,
) -> ::core::ffi::c_int {
    let mut template: *mut ecs_script_template_t =
        flecs_script_template_get(world, template_entity);
    if template.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1242 as int32_t,
            b"template is missing script component\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut has_input: bool = template_entity == input_template;
    let mut base_ran: bool = false_0 != 0;
    let mut base_template: *mut ecs_script_template_t =
        flecs_script_template_get(world, (*template).base);
    if !base_template.is_null() {
        let mut result: ::core::ffi::c_int = flecs_script_template_instantiate_chain(
            world,
            (*template).base,
            if has_input as ::core::ffi::c_int != 0 {
                (*template).base
            } else {
                input_template
            },
            instance,
            if has_input as ::core::ffi::c_int != 0 {
                flecs_script_template_base_input(template, base_template, input)
            } else {
                input
            },
            &raw mut base_ran,
        );
        if result != 0 {
            return result;
        }
    }
    if base_ran {
        *ran = true_0 != 0;
    }
    return flecs_script_template_instantiate_body(
        world,
        template_entity,
        template,
        instance,
        if has_input as ::core::ffi::c_int != 0 {
            input
        } else {
            0 as uint64_t
        },
        base_ran,
        ran,
    );
}
unsafe extern "C" fn flecs_script_template_instance_template(
    mut world: *mut ecs_world_t,
    mut template_entity: ecs_entity_t,
    mut instance: ecs_entity_t,
) -> ecs_entity_t {
    let mut stored: ecs_id_t = 0 as ecs_id_t;
    if ecs_search(
        world,
        ecs_get_table(world, instance),
        template_entity as ecs_id_t as ecs_id_t,
        &raw mut stored,
    ) != -(1 as int32_t)
        && stored != template_entity
        && !flecs_script_template_get(world, stored as ecs_entity_t as ecs_entity_t).is_null()
    {
        return stored as ecs_entity_t as ecs_entity_t;
    }
    return template_entity;
}
unsafe extern "C" fn flecs_script_template_instantiate(
    mut world: *mut ecs_world_t,
    mut template_entity: ecs_entity_t,
    mut instance: ecs_entity_t,
    mut input: uint64_t,
) -> ::core::ffi::c_int {
    if flecs_script_template_get(world, template_entity).is_null()
        || !ecs_is_alive(world, instance)
        || !ecs_has_id(world, instance, template_entity as ecs_id_t as ecs_id_t)
    {
        return 0 as ::core::ffi::c_int;
    }
    let mut instance_template: ecs_entity_t =
        flecs_script_template_instance_template(world, template_entity, instance);
    if ecs_has_id(
        world,
        instance_template,
        EcsScriptTemplateManual as ecs_id_t as ecs_id_t,
    ) {
        ecs_add_id(
            world,
            instance,
            ECS_PAIR
                | ((EcsScriptTemplatePending as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(instance_template as uint32_t as ecs_id_t),
        );
        return 0 as ::core::ffi::c_int;
    }
    let mut ran: bool = false_0 != 0;
    return flecs_script_template_instantiate_chain(
        world,
        instance_template,
        template_entity,
        instance,
        input,
        &raw mut ran,
    );
}
unsafe extern "C" fn flecs_script_template_instantiate_all(
    mut world: *mut ecs_world_t,
    mut template_entity: ecs_entity_t,
    mut input: uint64_t,
) -> ::core::ffi::c_int {
    let mut instances: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut instances,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_entity_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut it: ecs_iter_t = ecs_each_id(world, template_entity as ecs_id_t as ecs_id_t);
    while ecs_each_next(&raw mut it) {
        memcpy(
            ecs_vec_grow(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                &raw mut instances,
                ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
                it.count,
            ),
            it.entities as *const ::core::ffi::c_void,
            (::core::mem::size_of::<ecs_entity_t>() as ecs_size_t as size_t)
                .wrapping_mul(it.count as size_t),
        );
    }
    let mut result: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut entities: *mut ecs_entity_t = ecs_vec_first(&raw mut instances) as *mut ecs_entity_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut instances);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if flecs_script_template_instantiate(
            world,
            template_entity,
            *entities.offset(i as isize),
            input,
        ) != 0
        {
            result = -(1 as ::core::ffi::c_int);
        }
        i += 1;
    }
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut instances,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
    );
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_script_template_update(
    mut world: *mut ecs_world_t,
    mut instance: ecs_entity_t,
    mut template_entity: ecs_entity_t,
) -> ::core::ffi::c_int {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1349 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1349 as ::core::ffi::c_uint,
                b"int ecs_script_template_update(ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(!ecs_is_stage(world) && !ecs_stage_is_readonly(world)) {
        ecs_assert_log_(
            1 as int32_t,
            b"!ecs_is_stage(world) && !ecs_stage_is_readonly(world)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1351 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !ecs_is_stage(world) && !ecs_stage_is_readonly(world) {
        } else {
            __assert_fail(
                b"!ecs_is_stage(world) && !ecs_stage_is_readonly(world)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1351 as ::core::ffi::c_uint,
                b"int ecs_script_template_update(ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_script_template_get(world, template_entity).is_null()
        || !ecs_is_alive(world, instance)
        || !ecs_has_id(world, instance, template_entity as ecs_id_t as ecs_id_t)
    {
        return -(1 as ::core::ffi::c_int);
    }
    ecs_remove_id(
        world,
        instance,
        ECS_PAIR
            | ((EcsScriptTemplatePending as ecs_id_t) << 32 as ::core::ffi::c_int)
                .wrapping_add(template_entity as uint32_t as ecs_id_t),
    );
    let mut ran: bool = false_0 != 0;
    return flecs_script_template_instantiate_chain(
        world,
        flecs_script_template_instance_template(world, template_entity, instance),
        template_entity,
        instance,
        UINT64_MAX as uint64_t,
        &raw mut ran,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_reeval(
    mut world: *mut ecs_world_t,
    mut template_entity: ecs_entity_t,
    mut instance: ecs_entity_t,
    mut input: uint64_t,
) {
    if instance != 0 {
        flecs_script_template_instantiate(world, template_entity, instance, input);
    } else {
        flecs_script_template_instantiate_all(world, template_entity, input);
    };
}
unsafe extern "C" fn flecs_script_template_on_set(
    mut it: *mut ecs_iter_t,
    mut template_entity: ecs_entity_t,
) {
    if (*(*it).table).flags & EcsTableIsPrefab as ecs_flags32_t != 0 {
        return;
    }
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*it).count {
        let mut root: *const EcsScriptTemplateRoot = ecs_get_id(
            (*it).world,
            *(*it).entities.offset(i as isize),
            ECS_PAIR
                | ((FLECS_IDEcsScriptTemplateRootID_ as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(template_entity as uint32_t as ecs_id_t),
        ) as *const EcsScriptTemplateRoot;
        let mut input: uint64_t =
            if !root.is_null() && (*root).state.initialized as ::core::ffi::c_int != 0 {
                (*root).changed
            } else {
                UINT64_MAX as uint64_t
            };
        if input != 0 {
            flecs_script_ref_enqueue(
                (*it).world,
                (*it).stage,
                template_entity,
                *(*it).entities.offset(i as isize),
                input,
            );
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_template_on_add(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).world;
    let mut template_entity: ecs_entity_t = ecs_field_id(it, 0 as int8_t) as ecs_entity_t;
    let mut template: *mut ecs_script_template_t =
        flecs_script_template_get(world, template_entity);
    if template.is_null() {
        return;
    }
    while !template.is_null() {
        (*template).refcount += (*it).count;
        template = flecs_script_template_get(world, (*template).base);
    }
    if (*it).count == 1 as int32_t
        && flecs_stage_is_ensure_add(
            (*it).world,
            *(*it).entities.offset(0 as ::core::ffi::c_int as isize),
            template_entity as ecs_id_t as ecs_id_t,
        ) as ::core::ffi::c_int
            != 0
    {
        return;
    }
    flecs_script_template_on_set(it, template_entity);
}
unsafe extern "C" fn flecs_script_template_on_replace(
    mut it: *mut ecs_iter_t,
    mut template_entity: ecs_entity_t,
    mut mut_0: bool,
) {
    let mut world: *mut ecs_world_t = (*it).world;
    let mut template: *mut ecs_script_template_t =
        flecs_script_template_get(world, template_entity);
    if template.is_null() {
        return;
    }
    let mut component: ecs_entity_t = ecs_field_id(it, 0 as int8_t) as ecs_entity_t;
    let mut ti: *const ecs_type_info_t =
        ecs_get_type_info(world, component as ecs_id_t as ecs_id_t);
    let mut st: *const EcsStruct = ecs_get_id(
        world,
        component,
        FLECS_IDEcsStructID_ as ecs_id_t as ecs_id_t,
    ) as *const EcsStruct;
    if ti.is_null() || st.is_null() {
        return;
    }
    let mut old_data: *mut ::core::ffi::c_void = ecs_field_w_size(
        it,
        flecs_ito_(
            ::core::mem::size_of::<size_t>() as size_t,
            flecs_signed_size_t__ != 0,
            (*ti).size < 0 as ecs_size_t,
            (*ti).size as uint64_t,
            b"illegal conversion from value ((ti->size)) to type size_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as size_t,
        0 as int8_t,
    );
    let mut new_data: *mut ::core::ffi::c_void = ecs_field_w_size(
        it,
        flecs_ito_(
            ::core::mem::size_of::<size_t>() as size_t,
            flecs_signed_size_t__ != 0,
            (*ti).size < 0 as ecs_size_t,
            (*ti).size as uint64_t,
            b"illegal conversion from value ((ti->size)) to type size_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as size_t,
        1 as int8_t,
    );
    let mut members: *mut ecs_script_template_member_t =
        ecs_vec_first(&raw mut (*template).members) as *mut ecs_script_template_member_t;
    let mut i: int32_t = 0;
    let mut m: int32_t = 0;
    let mut member_count: int32_t = ecs_vec_count(&raw mut (*template).members);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*it).count {
        let mut old_ptr: *mut ::core::ffi::c_void = (old_data as uintptr_t)
            .wrapping_add(((*ti).size * i as ecs_size_t as ecs_size_t) as uintptr_t)
            as *mut ::core::ffi::c_void;
        let mut new_ptr: *mut ::core::ffi::c_void = (new_data as uintptr_t)
            .wrapping_add(((*ti).size * i as ecs_size_t as ecs_size_t) as uintptr_t)
            as *mut ::core::ffi::c_void;
        if !(memcmp(old_ptr, new_ptr, (*ti).size as size_t) == 0) {
            let mut root: *mut EcsScriptTemplateRoot = ecs_get_id(
                world,
                *(*it).entities.offset(i as isize),
                ECS_PAIR
                    | ((FLECS_IDEcsScriptTemplateRootID_ as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add(template_entity as uint32_t as ecs_id_t),
            ) as *const EcsScriptTemplateRoot
                as uintptr_t
                as *mut EcsScriptTemplateRoot;
            if !(root.is_null() || !(*root).state.initialized) {
                m = 0 as ::core::ffi::c_int as int32_t;
                while m < member_count {
                    let mut template_member: *mut ecs_script_template_member_t =
                        members.offset(m as isize) as *mut ecs_script_template_member_t;
                    if !((*template_member).is_mut as ::core::ffi::c_int
                        != mut_0 as ::core::ffi::c_int)
                    {
                        let mut member: *const ecs_member_t = ecs_vec_get(
                            &raw const (*st).members,
                            ::core::mem::size_of::<ecs_member_t>() as ecs_size_t,
                            (*template_member).index,
                        )
                            as *mut ecs_member_t;
                        let mut old_member: *mut ::core::ffi::c_void = (old_ptr as uintptr_t)
                            .wrapping_add((*member).offset as uintptr_t)
                            as *mut ::core::ffi::c_void;
                        let mut new_member: *mut ::core::ffi::c_void = (new_ptr as uintptr_t)
                            .wrapping_add((*member).offset as uintptr_t)
                            as *mut ::core::ffi::c_void;
                        if !(memcmp(old_member, new_member, (*member).size as size_t) == 0) {
                            let mut member_ti: *const ecs_type_info_t =
                                ecs_get_type_info(world, (*member).type_0 as ecs_id_t as ecs_id_t);
                            if member_ti.is_null() {
                                ecs_assert_log_(
                                    7 as int32_t,
                                    b"member_ti != NULL\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    1486 as int32_t,
                                    ::core::ptr::null::<::core::ffi::c_char>(),
                                );
                                ecs_os_api.abort_.expect("non-null function pointer")();
                            }
                            '_c2rust_label: {
                                if !member_ti.is_null() {
                                } else {
                                    __assert_fail(
                                        b"member_ti != ((void*)0)\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        1486 as ::core::ffi::c_uint,
                                        b"void flecs_script_template_on_replace(ecs_iter_t *, ecs_entity_t, _Bool)\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            };
                            let mut h: *const ecs_type_hooks_t = &raw const (*member_ti).hooks;
                            if (*h).ctor.is_none()
                                && (*h).copy.is_none()
                                && (*h).move_0.is_none()
                                && (*h).dtor.is_none()
                                || (*h).equals.is_none()
                                || (*h).flags & ECS_TYPE_HOOK_EQUALS_ILLEGAL != 0
                            {
                                (*root).changed |= (*template_member).input;
                            } else {
                                let mut e: int32_t = 0;
                                let mut elem_count: int32_t = if (*member).count != 0 {
                                    (*member).count
                                } else {
                                    1 as int32_t
                                };
                                e = 0 as ::core::ffi::c_int as int32_t;
                                while e < elem_count {
                                    let mut elem_offset: ecs_size_t =
                                        (*member_ti).size * e as ecs_size_t as ecs_size_t;
                                    if !flecs_type_info_equals(
                                        (old_member as uintptr_t)
                                            .wrapping_add(elem_offset as uintptr_t)
                                            as *mut ::core::ffi::c_void,
                                        (new_member as uintptr_t)
                                            .wrapping_add(elem_offset as uintptr_t)
                                            as *mut ::core::ffi::c_void,
                                        member_ti,
                                    ) {
                                        (*root).changed |= (*template_member).input;
                                        break;
                                    } else {
                                        e += 1;
                                    }
                                }
                            }
                        }
                    }
                    m += 1;
                }
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_template_on_props_replace(mut it: *mut ecs_iter_t) {
    flecs_script_template_on_replace(
        it,
        ecs_field_id(it, 0 as int8_t) as ecs_entity_t,
        false_0 != 0,
    );
}
unsafe extern "C" fn flecs_script_template_on_muts_replace(mut it: *mut ecs_iter_t) {
    let mut muts_entity: ecs_entity_t = ecs_field_id(it, 0 as int8_t) as ecs_entity_t;
    let mut template_entity: ecs_entity_t = ecs_get_parent((*it).stage, muts_entity);
    flecs_script_template_on_replace(it, template_entity, true_0 != 0);
}
unsafe extern "C" fn flecs_script_template_on_props_set(mut it: *mut ecs_iter_t) {
    flecs_script_template_on_set(it, ecs_field_id(it, 0 as int8_t) as ecs_entity_t);
}
unsafe extern "C" fn flecs_script_template_on_muts_set(mut it: *mut ecs_iter_t) {
    let mut muts_entity: ecs_entity_t = ecs_field_id(it, 0 as int8_t) as ecs_entity_t;
    let mut template_entity: ecs_entity_t = ecs_get_parent((*it).stage, muts_entity);
    flecs_script_template_on_set(it, template_entity);
}
unsafe extern "C" fn flecs_script_template_on_remove(mut it: *mut ecs_iter_t) {
    let mut world: *mut ecs_world_t = (*it).stage;
    let mut removed: ecs_entity_t = ecs_field_id(it, 0 as int8_t) as ecs_entity_t;
    let mut template: *mut ecs_script_template_t = flecs_script_template_get(world, removed);
    if template.is_null() {
        return;
    }
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < (*it).count {
        ecs_remove_id(
            world,
            *(*it).entities.offset(i as isize),
            ECS_PAIR
                | ((EcsScriptTemplatePending as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(removed as uint32_t as ecs_id_t),
        );
        i += 1;
    }
    let mut template_entity: ecs_entity_t = removed;
    loop {
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < (*it).count {
            if template_entity == removed
                || !flecs_script_template_base_in_use(
                    ecs_get_world(world as *const ::core::ffi::c_void),
                    *(*it).entities.offset(i as isize),
                    removed,
                    template_entity,
                )
            {
                ecs_remove_id(
                    world,
                    *(*it).entities.offset(i as isize),
                    ECS_PAIR
                        | ((FLECS_IDEcsScriptTemplateRootID_ as ecs_id_t)
                            << 32 as ::core::ffi::c_int)
                            .wrapping_add(template_entity as uint32_t as ecs_id_t),
                );
            }
            i += 1;
        }
        (*template).refcount -= (*it).count;
        if (*template).refcount <= 0 as int32_t {
            (*template).refcount = 0 as ::core::ffi::c_int as int32_t;
            flecs_script_ref_observers_clear(
                world,
                &raw mut (*((ecs_get_mut_id
                    as unsafe extern "C" fn(
                        *const ecs_world_t,
                        ecs_entity_t,
                        ecs_id_t,
                    ) -> *mut ::core::ffi::c_void)(
                    world,
                    template_entity,
                    FLECS_IDEcsScriptID_ as ecs_id_t as ecs_id_t,
                ) as *mut EcsScript))
                    .observers,
            );
        }
        template_entity = (*template).base;
        template = flecs_script_template_get(world, template_entity);
        if template.is_null() {
            break;
        }
    }
}
unsafe extern "C" fn flecs_script_template_override_var(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_var_node_t,
) -> ::core::ffi::c_int {
    let mut template: *mut ecs_script_template_t = (*v).template;
    let mut st: *const EcsStruct = ecs_get_id(
        (*v).world,
        (*template).props.type_0,
        FLECS_IDEcsStructID_ as ecs_id_t as ecs_id_t,
    ) as *const EcsStruct;
    if st.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"st != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1585 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !st.is_null() {
        } else {
            __assert_fail(
                b"st != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1585 as ::core::ffi::c_uint,
                b"int flecs_script_template_override_var(ecs_script_eval_visitor_t *, ecs_script_var_node_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut members: *const ecs_member_t =
        ecs_vec_first(&raw const (*st).members) as *mut ecs_member_t;
    let mut index: int32_t = 0;
    let mut count: int32_t = (*template).inherited_count - (*template).inherited_mut_count;
    index = 0 as ::core::ffi::c_int as int32_t;
    while index < count {
        if strcmp((*members.offset(index as isize)).name, (*node).name) == 0 {
            break;
        }
        index += 1;
    }
    if !(index < count) {
        ecs_assert_log_(
            7 as int32_t,
            b"index < count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1596 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if index < count {
        } else {
            __assert_fail(
                b"index < count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1596 as ::core::ffi::c_uint,
                b"int flecs_script_template_override_var(ecs_script_eval_visitor_t *, ecs_script_var_node_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*node).expr.is_null() {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"prop '%s' of template '%s' overrides a base prop and must specify a default value\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*node).name,
            ecs_get_name((*v).world, (*template).props.type_0),
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut member_type: ecs_entity_t = flecs_script_template_member_type(
        (*v).world,
        members.offset(index as isize) as *const ecs_member_t,
    );
    let mut member: *const ecs_script_template_member_t =
        flecs_script_template_member(template, index, false_0 != 0);
    if member.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"member != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1610 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !member.is_null() {
        } else {
            __assert_fail(
                b"member != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1610 as ::core::ffi::c_uint,
                b"int flecs_script_template_override_var(ecs_script_eval_visitor_t *, ecs_script_var_node_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*node).eval_type != member_type || (*node).eval_interface != (*member).interface {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"type of prop '%s' of template '%s' does not match the type of the base prop it overrides\0"
                as *const u8 as *const ::core::ffi::c_char,
            (*node).name,
            ecs_get_name((*v).world, (*template).props.type_0),
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut var: *mut ecs_script_var_t = ecs_script_vars_lookup((*v).vars, (*node).name);
    if var.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"var != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1623 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !var.is_null() {
        } else {
            __assert_fail(
                b"var != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1623 as ::core::ffi::c_uint,
                b"int flecs_script_template_override_var(ecs_script_eval_visitor_t *, ecs_script_var_node_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*var).value.ptr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"var->value.ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1624 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !(*var).value.ptr.is_null() {
        } else {
            __assert_fail(
                b"var->value.ptr != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1624 as ::core::ffi::c_uint,
                b"int flecs_script_template_override_var(ecs_script_eval_visitor_t *, ecs_script_var_node_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_script_eval_expr(v, &raw mut (*node).expr, &raw mut (*var).value) != 0 {
        return -(1 as ::core::ffi::c_int);
    }
    (*node).sp = (*var).sp;
    (*node).base_member = index + 1 as int32_t;
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_eval_var(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_var_node_t,
    mut mut_0: bool,
) -> ::core::ffi::c_int {
    let mut template: *mut ecs_script_template_t = (*v).template;
    let mut vars: *mut ecs_script_template_vars_t = if mut_0 as ::core::ffi::c_int != 0 {
        &raw mut (*template).muts
    } else {
        &raw mut (*template).props
    };
    if ecs_vec_count(&raw mut (*(*v).vars).vars)
        > ecs_vec_count(&raw mut (*template).members) - (*template).inherited_count
    {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"const variables declared before %s '%s' (props and muts must come first)\0"
                as *const u8 as *const ::core::ffi::c_char,
            if mut_0 as ::core::ffi::c_int != 0 {
                b"mut\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"prop\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if flecs_script_struct_member_is_inherited((*v).world, (*template).props.type_0, (*node).name) {
        if mut_0 {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"mut '%s' of template '%s' is already defined by base type\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).name,
                ecs_get_name((*v).world, (*template).props.type_0),
            );
            return -(1 as ::core::ffi::c_int);
        }
        return flecs_script_template_override_var(v, node);
    }
    if (*template).inherited_mut_count != 0
        && flecs_script_struct_member_is_inherited(
            (*v).world,
            (*template).muts.type_0,
            (*node).name,
        ) as ::core::ffi::c_int
            != 0
    {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"%s '%s' of template '%s' is already defined as mut by base type\0" as *const u8
                as *const ::core::ffi::c_char,
            if mut_0 as ::core::ffi::c_int != 0 {
                b"mut\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"prop\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*node).name,
            ecs_get_name((*v).world, (*template).props.type_0),
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut var: *mut ecs_script_var_t = ecs_script_vars_declare((*v).vars, (*node).name);
    if var.is_null() {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"variable '%s' redeclared\0" as *const u8 as *const ::core::ffi::c_char,
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut type_0: ecs_entity_t = (*node).eval_type;
    if !(type_0 != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1686 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if type_0 != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"type != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1686 as ::core::ffi::c_uint,
                b"int flecs_script_template_eval_var(ecs_script_eval_visitor_t *, ecs_script_var_node_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ti: *const ecs_type_info_t = flecs_script_get_type_info(
        v,
        node as *const ::core::ffi::c_void,
        type_0 as ecs_id_t as ecs_id_t,
    );
    if ti.is_null() {
        return -(1 as ::core::ffi::c_int);
    }
    if ecs_set_rtt_equals((*v).world, type_0) != 0 {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"type '%s' cannot be compared\0" as *const u8 as *const ::core::ffi::c_char,
            (*ti).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    ti = ecs_get_type_info((*v).world, type_0 as ecs_id_t as ecs_id_t);
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1699 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !ti.is_null() {
        } else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1699 as ::core::ffi::c_uint,
                b"int flecs_script_template_eval_var(ecs_script_eval_visitor_t *, ecs_script_var_node_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*var).value.type_0 = type_0;
    (*var).value.ptr = flecs_stack_calloc(&raw mut (*(*v).r).stack, (*ti).size, (*ti).alignment);
    (*var).type_info = ti;
    (*var).owned = true_0 != 0;
    (*node).sp = (*var).sp;
    flecs_type_info_ctor((*var).value.ptr, 1 as int32_t, ti);
    if !(*node).expr.is_null() {
        if flecs_script_eval_expr(v, &raw mut (*node).expr, &raw mut (*var).value) != 0 {
            return -(1 as ::core::ffi::c_int);
        }
    } else if (*node).eval_interface != 0
        && !(*node).type_is_vector
        && (*node).eval_interface != FLECS_IDEcsStructID_
    {
        (*((*var).value.ptr as *mut ecs_script_template_ref_t)).type_0 = (*node).eval_interface;
    }
    if (*node).type_is_vector as ::core::ffi::c_int != 0 && (*node).eval_interface != 0 {
        let mut vec: *const ecs_vec_t = (*var).value.ptr as *const ecs_vec_t;
        let mut elems: *const ecs_script_template_ref_t =
            ecs_vec_first(vec) as *const ecs_script_template_ref_t;
        let mut e: int32_t = 0;
        let mut elem_count: int32_t = ecs_vec_count(vec);
        e = 0 as ::core::ffi::c_int as int32_t;
        while e < elem_count {
            let mut expected: *const ::core::ffi::c_char = flecs_script_template_interface_error(
                (*v).world,
                (*elems.offset(e as isize)).type_0,
                (*node).eval_interface,
            );
            if !expected.is_null() {
                flecs_script_eval_error_(
                    v,
                    node as *const ecs_script_node_t,
                    b"'%s' at index %d of prop '%s' is not %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    if (*elems.offset(e as isize)).type_0 != 0 {
                        flecs_errstr(ecs_get_path_w_sep(
                            (*v).world,
                            0 as ecs_entity_t,
                            (*elems.offset(e as isize)).type_0,
                            b".\0" as *const u8 as *const ::core::ffi::c_char,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        ))
                    } else {
                        b"0\0" as *const u8 as *const ::core::ffi::c_char
                    },
                    e,
                    (*node).name,
                    expected,
                );
                return -(1 as ::core::ffi::c_int);
            }
            e += 1;
        }
    }
    let mut value: *mut ecs_script_var_t = ecs_vec_append(
        &raw mut (*(*v).base.script).allocator,
        &raw mut (*vars).defaults,
        ::core::mem::size_of::<ecs_script_var_t>() as ecs_size_t,
    ) as *mut ecs_script_var_t;
    (*value).value.ptr = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(&raw mut (*(*v).base.script).allocator, (*ti).size),
        (*ti).name,
    );
    (*value).value.type_0 = type_0;
    (*value).type_info = ti;
    (*value).owned = false_0 != 0;
    ecs_ptr_copy_w_type_info((*v).world, ti, (*value).value.ptr, (*var).value.ptr);
    if mut_0 as ::core::ffi::c_int != 0 && (*vars).type_0 == 0 {
        let mut fresh6: ecs_entity_desc_t = ecs_entity_desc_t {
            _canary: 0,
            id: 0,
            parent: (*template).props.type_0,
            name: b"mut\0" as *const u8 as *const ::core::ffi::c_char,
            sep: ::core::ptr::null::<::core::ffi::c_char>(),
            root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
            symbol: ::core::ptr::null::<::core::ffi::c_char>(),
            use_low_id: false,
        };
        (*vars).type_0 = ecs_entity_init((*v).world, &raw mut fresh6);
    }
    let mut fresh7: ecs_member_t = ecs_member_t {
        name: (*node).name,
        type_0: (*var).value.type_0,
        count: 0,
        offset: 0,
        unit: 0,
        use_offset: false,
        range: ecs_member_value_range_t { min: 0., max: 0. },
        error_range: ecs_member_value_range_t { min: 0., max: 0. },
        warning_range: ecs_member_value_range_t { min: 0., max: 0. },
        size: 0,
        member: 0,
    };
    if ecs_struct_add_member((*v).world, (*vars).type_0, &raw mut fresh7) != 0 {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"failed to add %s '%s' to template type\0" as *const u8 as *const ::core::ffi::c_char,
            if mut_0 as ::core::ffi::c_int != 0 {
                b"mut\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"prop\0" as *const u8 as *const ::core::ffi::c_char
            },
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut member: *mut ecs_script_template_member_t = ecs_vec_append(
        &raw mut (*(*v).base.script).allocator,
        &raw mut (*template).members,
        ::core::mem::size_of::<ecs_script_template_member_t>() as ecs_size_t,
    ) as *mut ecs_script_template_member_t;
    (*member).index = ecs_vec_count(&raw mut (*vars).defaults) - 1 as int32_t;
    (*member).sp = (*var).sp;
    (*member).input = 0 as uint64_t;
    (*member).is_mut = mut_0;
    (*member).is_vector = (*node).type_is_vector;
    (*member).interface = (*node).eval_interface;
    if (*member).interface != 0 {
        (*template).has_interface_members = true_0 != 0;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_template_declare_inherited_vars(
    mut v: *mut ecs_script_eval_visitor_t,
    mut vars: *mut ecs_script_template_vars_t,
    mut count: int32_t,
) {
    if count == 0 {
        return;
    }
    let mut st: *const EcsStruct = ecs_get_id(
        (*v).world,
        (*vars).type_0,
        FLECS_IDEcsStructID_ as ecs_id_t as ecs_id_t,
    ) as *const EcsStruct;
    if st.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"st != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1792 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !st.is_null() {
        } else {
            __assert_fail(
                b"st != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1792 as ::core::ffi::c_uint,
                b"void flecs_script_template_declare_inherited_vars(ecs_script_eval_visitor_t *, ecs_script_template_vars_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(ecs_vec_count(&raw const (*st).members) >= count) {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_vec_count(&st->members) >= count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1793 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if ecs_vec_count(&raw const (*st).members) >= count {
        } else {
            __assert_fail(
                b"ecs_vec_count(&st->members) >= count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1793 as ::core::ffi::c_uint,
                b"void flecs_script_template_declare_inherited_vars(ecs_script_eval_visitor_t *, ecs_script_template_vars_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(ecs_vec_count(&raw mut (*vars).defaults) >= count) {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_vec_count(&vars->defaults) >= count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1795 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_vec_count(&raw mut (*vars).defaults) >= count {
        } else {
            __assert_fail(
                b"ecs_vec_count(&vars->defaults) >= count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1795 as ::core::ffi::c_uint,
                b"void flecs_script_template_declare_inherited_vars(ecs_script_eval_visitor_t *, ecs_script_template_vars_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut members: *const ecs_member_t =
        ecs_vec_first(&raw const (*st).members) as *mut ecs_member_t;
    let mut defaults: *mut ecs_script_var_t =
        ecs_vec_first(&raw mut (*vars).defaults) as *mut ecs_script_var_t;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut var: *mut ecs_script_var_t =
            ecs_script_vars_declare((*v).vars, (*members.offset(i as isize)).name);
        if var.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"var != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1803 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !var.is_null() {
            } else {
                __assert_fail(
                    b"var != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1803 as ::core::ffi::c_uint,
                    b"void flecs_script_template_declare_inherited_vars(ecs_script_eval_visitor_t *, ecs_script_template_vars_t *, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*var).value.type_0 = flecs_script_template_member_type(
            (*v).world,
            members.offset(i as isize) as *const ecs_member_t,
        );
        (*var).value.ptr = (*defaults.offset(i as isize)).value.ptr;
        (*var).type_info = (*defaults.offset(i as isize)).type_info;
        (*var).owned = false_0 != 0;
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_template_inherit_members(
    mut v: *mut ecs_script_eval_visitor_t,
    mut template: *mut ecs_script_template_t,
    mut node: *mut ecs_script_template_node_t,
    mut base_template: *const ecs_script_template_t,
    mut mut_0: bool,
) -> ::core::ffi::c_int {
    let mut world: *mut ecs_world_t = (*v).world;
    let mut a: *mut ecs_allocator_t = &raw mut (*(*v).base.script).allocator;
    let mut vars: *mut ecs_script_template_vars_t = if mut_0 as ::core::ffi::c_int != 0 {
        &raw mut (*template).muts
    } else {
        &raw mut (*template).props
    };
    if !ecs_has_id(
        world,
        (*vars).type_0,
        FLECS_IDEcsStructID_ as ecs_id_t as ecs_id_t,
    ) && {
        let mut fresh5: ecs_struct_desc_t = ecs_struct_desc_t {
            entity: (*vars).type_0,
            members: [ecs_member_t {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                type_0: 0,
                count: 0,
                offset: 0,
                unit: 0,
                use_offset: false,
                range: ecs_member_value_range_t { min: 0., max: 0. },
                error_range: ecs_member_value_range_t { min: 0., max: 0. },
                warning_range: ecs_member_value_range_t { min: 0., max: 0. },
                size: 0,
                member: 0,
            }; 32],
            create_member_entities: false,
        };
        ecs_struct_init(world, &raw mut fresh5) == 0
    } {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"failed to inherit members of base '%s' for template '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).base,
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    let mut st: *const EcsStruct = ecs_get_id(
        world,
        (*vars).type_0,
        FLECS_IDEcsStructID_ as ecs_id_t as ecs_id_t,
    ) as *const EcsStruct;
    if st.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"st != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1835 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !st.is_null() {
        } else {
            __assert_fail(
                b"st != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1835 as ::core::ffi::c_uint,
                b"int flecs_script_template_inherit_members(ecs_script_eval_visitor_t *, ecs_script_template_t *, ecs_script_template_node_t *, const ecs_script_template_t *, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut i: int32_t = 0;
    let mut count: int32_t = flecs_struct_inherited_count(world, (*vars).type_0, st);
    if count == 0 {
        return 0 as ::core::ffi::c_int;
    }
    let mut base_defaults: *const ecs_script_var_t = ::core::ptr::null::<ecs_script_var_t>();
    if !base_template.is_null() {
        let mut base_vars: *const ecs_script_template_vars_t = if mut_0 as ::core::ffi::c_int != 0 {
            &raw const (*base_template).muts
        } else {
            &raw const (*base_template).props
        };
        if ecs_vec_count(&raw const (*base_vars).defaults) != count {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"base template '%s' has %d %s defaults, expected %d\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*node).base,
                ecs_vec_count(&raw const (*base_vars).defaults),
                if mut_0 as ::core::ffi::c_int != 0 {
                    b"mut\0" as *const u8 as *const ::core::ffi::c_char
                } else {
                    b"prop\0" as *const u8 as *const ::core::ffi::c_char
                },
                count,
            );
            return -(1 as ::core::ffi::c_int);
        }
        base_defaults = ecs_vec_first(&raw const (*base_vars).defaults) as *const ecs_script_var_t;
    }
    let mut sp: int32_t = ecs_vec_count(&raw mut (*(*template).vars).vars)
        + 1 as int32_t
        + ((*template).parent_type != 0 as ecs_entity_t) as ::core::ffi::c_int
        + (*template).inherited_count;
    let mut members: *const ecs_member_t =
        ecs_vec_first(&raw const (*st).members) as *mut ecs_member_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut member_type: ecs_entity_t = flecs_script_template_member_type(
            world,
            members.offset(i as isize) as *const ecs_member_t,
        );
        let mut ti: *const ecs_type_info_t =
            ecs_get_type_info(world, member_type as ecs_id_t as ecs_id_t);
        if ti.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                1864 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !ti.is_null() {
            } else {
                __assert_fail(
                    b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    1864 as ::core::ffi::c_uint,
                    b"int flecs_script_template_inherit_members(ecs_script_eval_visitor_t *, ecs_script_template_t *, ecs_script_template_node_t *, const ecs_script_template_t *, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        ecs_set_rtt_equals(world, member_type);
        let mut value: *mut ecs_script_var_t = ecs_vec_append(
            a as *mut ecs_allocator_t,
            &raw mut (*vars).defaults,
            ::core::mem::size_of::<ecs_script_var_t>() as ecs_size_t,
        ) as *mut ecs_script_var_t;
        memset(
            value as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            ::core::mem::size_of::<ecs_script_var_t>() as ecs_size_t as size_t,
        );
        (*value).name = (*members.offset(i as isize)).name;
        (*value).value.ptr =
            flecs_bcalloc_w_dbg_info(flecs_allocator_get(a, (*ti).size), (*ti).name);
        (*value).value.type_0 = member_type;
        (*value).type_info = ti;
        (*value).owned = false_0 != 0;
        if !base_defaults.is_null() {
            ecs_ptr_copy_w_type_info(
                world,
                ti,
                (*value).value.ptr,
                (*base_defaults.offset(i as isize)).value.ptr,
            );
        } else {
            flecs_type_info_ctor((*value).value.ptr, 1 as int32_t, ti);
        }
        let mut member: *mut ecs_script_template_member_t = ecs_vec_append(
            a as *mut ecs_allocator_t,
            &raw mut (*template).members,
            ::core::mem::size_of::<ecs_script_template_member_t>() as ecs_size_t,
        )
            as *mut ecs_script_template_member_t;
        (*member).index = i;
        (*member).sp = sp + i;
        (*member).input = 0 as uint64_t;
        (*member).is_mut = mut_0;
        let mut base_member: *const ecs_script_template_member_t =
            flecs_script_template_member(base_template, i, mut_0);
        (*member).is_vector =
            !base_member.is_null() && (*base_member).is_vector as ::core::ffi::c_int != 0;
        (*member).interface = if !base_member.is_null() {
            (*base_member).interface
        } else {
            0 as ecs_entity_t
        };
        if (*member).interface != 0 {
            (*template).has_interface_members = true_0 != 0;
        }
        i += 1;
    }
    (*template).inherited_count += count;
    if mut_0 {
        (*template).inherited_mut_count = count;
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_script_template_inherit(
    mut v: *mut ecs_script_eval_visitor_t,
    mut template: *mut ecs_script_template_t,
    mut node: *mut ecs_script_template_node_t,
) -> ::core::ffi::c_int {
    let mut world: *mut ecs_world_t = (*v).world;
    let mut base: ecs_entity_t = (*node).eval_base;
    let mut template_entity: ecs_entity_t = (*template).props.type_0;
    let mut base_template: *mut ecs_script_template_t = flecs_script_template_get(world, base);
    let mut has_members: bool =
        ecs_has_id(world, base, FLECS_IDEcsStructID_ as ecs_id_t as ecs_id_t);
    if !has_members && base_template.is_null() {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"base '%s' of template '%s' is not a struct type\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).base,
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    if base == template_entity {
        flecs_script_eval_error_(
            v,
            node as *const ecs_script_node_t,
            b"template '%s' cannot inherit from itself\0" as *const u8
                as *const ::core::ffi::c_char,
            (*node).name,
        );
        return -(1 as ::core::ffi::c_int);
    }
    ecs_add_id(
        world,
        template_entity,
        ECS_PAIR
            | ((EcsIsA as ecs_id_t) << 32 as ::core::ffi::c_int)
                .wrapping_add(base as uint32_t as ecs_id_t),
    );
    if !base_template.is_null() {
        (*template).base = base;
    }
    if has_members as ::core::ffi::c_int != 0
        && flecs_script_template_inherit_members(v, template, node, base_template, false_0 != 0)
            != 0
    {
        return -(1 as ::core::ffi::c_int);
    }
    if base_template.is_null() || (*base_template).muts.type_0 == 0 {
        return 0 as ::core::ffi::c_int;
    }
    let mut cur: *const ecs_script_template_t = base_template;
    while !cur.is_null() {
        if (*cur).muts.type_0 != 0 {
            ecs_remove_id(
                world,
                template_entity,
                ECS_PAIR
                    | ((EcsWith as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add((*cur).muts.type_0 as uint32_t as ecs_id_t),
            );
        }
        cur = flecs_script_template_get(world, (*cur).base);
    }
    let mut fresh4: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: template_entity,
        name: b"mut\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    (*template).muts.type_0 = ecs_entity_init(world, &raw mut fresh4);
    ecs_add_id(
        world,
        (*template).muts.type_0,
        ECS_PAIR
            | ((EcsIsA as ecs_id_t) << 32 as ::core::ffi::c_int)
                .wrapping_add((*base_template).muts.type_0 as uint32_t as ecs_id_t),
    );
    return flecs_script_template_inherit_members(v, template, node, base_template, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_is_mut_type(
    mut world: *const ecs_world_t,
    mut component: ecs_id_t,
) -> bool {
    if component == 0
        || (component as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || component as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        || !ecs_is_alive(world, component as ecs_entity_t as ecs_entity_t)
    {
        return false_0 != 0;
    }
    let mut template: *const ecs_script_template_t = flecs_script_template_get(
        world,
        ecs_get_parent(world, component as ecs_entity_t as ecs_entity_t),
    );
    return !template.is_null() && (*template).muts.type_0 == component;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_interface_accepts(
    mut world: *const ecs_world_t,
    mut value: ecs_entity_t,
    mut interface: ecs_entity_t,
) -> bool {
    if interface == FLECS_IDEcsStructID_ {
        return ecs_has_id(world, value, FLECS_IDEcsStructID_ as ecs_id_t as ecs_id_t);
    }
    if value == interface {
        return true_0 != 0;
    }
    return !flecs_script_template_get(world, value).is_null()
        && flecs_struct_is_derived_from(world, value, interface) as ::core::ffi::c_int != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_expected_str(
    mut world: *const ecs_world_t,
    mut interface: ecs_entity_t,
) -> *mut ::core::ffi::c_char {
    if interface == FLECS_IDEcsStructID_ {
        return ecs_os_strdup_(b"a struct type\0" as *const u8 as *const ::core::ffi::c_char);
    }
    let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
        world,
        0 as ecs_entity_t,
        interface,
        b".\0" as *const u8 as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    let mut result: *mut ::core::ffi::c_char = flecs_asprintf(
        b"a template derived from '%s'\0" as *const u8 as *const ::core::ffi::c_char,
        path,
    );
    ecs_os_api.free_.expect("non-null function pointer")(path as *mut ::core::ffi::c_void);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_interface_error(
    mut world: *const ecs_world_t,
    mut value: ecs_entity_t,
    mut interface: ecs_entity_t,
) -> *const ::core::ffi::c_char {
    if value != 0
        && ecs_is_alive(world, value) as ::core::ffi::c_int != 0
        && flecs_script_template_interface_accepts(world, value, interface) as ::core::ffi::c_int
            != 0
    {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    return flecs_errstr_5(flecs_script_template_expected_str(world, interface));
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_prop_interface(
    mut world: *const ecs_world_t,
    mut type_0: ecs_entity_t,
    mut member: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    let mut template: *const ecs_script_template_t = flecs_script_template_get(world, type_0);
    let mut st: *const EcsStruct = if !template.is_null() {
        ecs_get_id(world, type_0, FLECS_IDEcsStructID_ as ecs_id_t as ecs_id_t) as *const EcsStruct
    } else {
        ::core::ptr::null::<EcsStruct>()
    };
    if st.is_null() || member.is_null() {
        return 0 as ecs_entity_t;
    }
    let mut members: *const ecs_member_t =
        ecs_vec_first(&raw const (*st).members) as *const ecs_member_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw const (*st).members);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if strcmp((*members.offset(i as isize)).name, member) == 0 {
            let mut m: *const ecs_script_template_member_t =
                flecs_script_template_member(template, i, false_0 != 0);
            return if !m.is_null() {
                (*m).interface
            } else {
                0 as ecs_entity_t
            };
        }
        i += 1;
    }
    return 0 as ecs_entity_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_member_interface(
    mut template: *const ecs_script_template_t,
    mut sp: int32_t,
) -> ecs_entity_t {
    let mut m: *const ecs_script_template_member_t =
        flecs_script_template_member_by_sp(template, sp);
    return if !m.is_null() {
        (*m).interface
    } else {
        0 as ecs_entity_t
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_member_is_vector(
    mut template: *const ecs_script_template_t,
    mut sp: int32_t,
) -> bool {
    let mut m: *const ecs_script_template_member_t =
        flecs_script_template_member_by_sp(template, sp);
    return !m.is_null() && (*m).is_vector as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn flecs_script_template_preprocess(
    mut v: *mut ecs_script_eval_visitor_t,
    mut template: *mut ecs_script_template_t,
) -> ::core::ffi::c_int {
    let mut t: *mut ecs_script_type_visitor_t = (*v).type_visitor as *mut ecs_script_type_visitor_t;
    if t.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"t != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2074 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !t.is_null() {
        } else {
            __assert_fail(
                b"t != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2074 as ::core::ffi::c_uint,
                b"int flecs_script_template_preprocess(ecs_script_eval_visitor_t *, ecs_script_template_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut tnode: *mut ecs_script_template_node_t = (*template).node;
    if (*tnode).symbol_offset == -(1 as int32_t) {
        (*tnode).symbol_offset = ecs_vec_count(&raw mut (*(*v).base.script).state.symbol_slots);
    }
    (*template).symbol_offset = (*tnode).symbol_offset;
    if (*tnode).root_symbol == -(1 as int32_t) {
        (*tnode).root_symbol = flecs_script_type_slot_new(t, -(1 as int32_t));
    }
    (*template).root_symbol = (*tnode).root_symbol;
    let mut old_table: int32_t = (*t).table;
    let mut old_template_scope: bool = (*t).template_scope;
    let mut old_for_depth: int32_t = (*t).for_depth;
    (*t).for_depth = 0 as ::core::ffi::c_int as int32_t;
    let mut old_entity: *mut flecs_script_entity_state_t = (*v).entity;
    let mut old_template: *mut ecs_script_template_t = (*v).template;
    let mut old_instance_template: *mut ecs_script_template_t = (*v).instance_template;
    let mut old_script_entity: ecs_entity_t = (*v).script_entity;
    (*v).template = template;
    (*v).instance_template = template;
    (*v).script_entity = 0 as ecs_entity_t;
    let mut instance_node: ecs_script_entity_t = ecs_script_entity_t {
        node: ecs_script_node_t {
            kind: EcsAstEntity,
            alloc_size: 0,
            pos: (*(*template).node).node.pos,
            end: ::core::ptr::null::<::core::ffi::c_char>(),
            input: 0,
            direct_input: 0,
            internal: 0,
            direct_internal: 0,
            skip: false,
            region: 0,
        },
        parent: ::core::ptr::null_mut::<ecs_script_entity_t>(),
        kind: ::core::ptr::null::<::core::ffi::c_char>(),
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        kind_w_expr: false,
        non_fragmenting_parent: false,
        tree_annot: false,
        type_index: 0,
        base_count: 0,
        scope: ::core::ptr::null_mut::<ecs_script_scope_t>(),
        name_expr: ::core::ptr::null_mut::<ecs_expr_node_t>(),
        eval: 0,
        eval_kind: 0,
        kind_symbol: -(1 as int32_t),
        kind_sp: -(1 as int32_t),
        symbol: -(1 as int32_t),
        is_type: false,
    };
    let mut instance_state: flecs_script_entity_state_t = flecs_script_entity_state_t {
        node: &raw mut instance_node,
        eval: 0,
        eval_kind: 0,
        prev_entity: ::core::ptr::null_mut::<flecs_script_entity_state_t>(),
        prev_template_entity: 0,
        prev_force: false,
        prev_is_with_scope: false,
        symbol: 0,
        for_slot: 0,
        created: false,
    };
    (*v).entity = &raw mut instance_state;
    (*t).template_scope = true_0 != 0;
    let mut outer_vars: *mut ecs_script_vars_t = (*v).vars;
    let mut type_vars: *mut ecs_script_vars_t = flecs_script_vars_push(
        ::core::ptr::null_mut::<ecs_script_vars_t>(),
        &raw mut (*(*v).r).stack,
        (*(*v).r).allocator,
    );
    (*type_vars).world = (*v).world;
    let mut i: int32_t = 0;
    let mut var_count: int32_t = ecs_vec_count(&raw mut (*(*template).vars).vars);
    let mut src_vars: *mut ecs_script_var_t =
        ecs_vec_first(&raw mut (*(*template).vars).vars) as *mut ecs_script_var_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < var_count {
        let mut src: *mut ecs_script_var_t = src_vars.offset(i as isize) as *mut ecs_script_var_t;
        let mut dst: *mut ecs_script_var_t =
            ecs_script_vars_define_id(type_vars, (*src).name, (*src).value.type_0);
        if dst.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"dst != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2124 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !dst.is_null() {
            } else {
                __assert_fail(
                    b"dst != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    2124 as ::core::ffi::c_uint,
                    b"int flecs_script_template_preprocess(ecs_script_eval_visitor_t *, ecs_script_template_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        ecs_ptr_copy(
            (*v).world,
            (*src).value.type_0,
            (*dst).value.ptr,
            (*src).value.ptr,
        );
        (*dst).is_const = false_0 != 0;
        i += 1;
    }
    (*v).vars = ecs_script_vars_push(type_vars);
    let mut this_var: *mut ecs_script_var_t = ecs_script_vars_declare(
        (*v).vars,
        b"this\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*this_var).value.type_0 = FLECS_IDecs_entity_tID_;
    if (*template).parent_type != 0 {
        let mut parent_var: *mut ecs_script_var_t = ecs_script_vars_declare(
            (*v).vars,
            b"#parent\0" as *const u8 as *const ::core::ffi::c_char,
        );
        (*parent_var).value.type_0 = FLECS_IDecs_entity_tID_;
        (*template).parent_sp = (*parent_var).sp;
    }
    flecs_script_template_declare_inherited_vars(
        v,
        &raw mut (*template).props,
        (*template).inherited_count - (*template).inherited_mut_count,
    );
    flecs_script_template_declare_inherited_vars(
        v,
        &raw mut (*template).muts,
        (*template).inherited_mut_count,
    );
    let mut table: int32_t =
        flecs_script_type_table_new(t, old_table, ::core::ptr::null_mut::<ecs_script_entity_t>());
    let mut result: ::core::ffi::c_int = flecs_script_type_scope(
        t,
        (*(*template).node).scope,
        table,
        true_0 != 0,
        false_0 != 0,
    );
    (*v).vars = ecs_script_vars_pop((*v).vars);
    ecs_script_vars_pop((*v).vars);
    (*v).vars = outer_vars;
    (*t).template_scope = old_template_scope;
    (*t).for_depth = old_for_depth;
    (*t).table = old_table;
    (*v).entity = old_entity;
    (*v).script_entity = old_script_entity;
    (*v).instance_template = old_instance_template;
    (*v).template = old_template;
    if (*tnode).symbol_count == -(1 as int32_t) {
        (*tnode).symbol_count = ecs_vec_count(&raw mut (*(*v).base.script).state.symbol_slots)
            - (*template).symbol_offset;
    }
    (*template).symbol_count = (*tnode).symbol_count;
    return result;
}
unsafe extern "C" fn flecs_script_template_hoist_using(
    mut v: *mut ecs_script_eval_visitor_t,
    mut template: *mut ecs_script_template_t,
) {
    let mut a: *mut ecs_allocator_t = &raw mut (*(*v).base.script).allocator;
    if (*v).module != 0 {
        *(ecs_vec_append(
            a as *mut ecs_allocator_t,
            &raw mut (*template).using_,
            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        ) as *mut ecs_entity_t)
            .offset(0 as ::core::ffi::c_int as isize) = (*v).module;
    }
    let mut i: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int =
        ecs_vec_count(&raw mut (*(*v).r).using) as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < count {
        *(ecs_vec_append(
            a as *mut ecs_allocator_t,
            &raw mut (*template).using_,
            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        ) as *mut ecs_entity_t)
            .offset(0 as ::core::ffi::c_int as isize) = *(ecs_vec_get(
            &raw mut (*(*v).r).using,
            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
            i as int32_t,
        ) as *mut ecs_entity_t)
            .offset(0 as ::core::ffi::c_int as isize);
        i += 1;
    }
}
unsafe extern "C" fn flecs_script_template_hoist_vars(
    mut v: *mut ecs_script_eval_visitor_t,
    mut template: *mut ecs_script_template_t,
    mut vars: *mut ecs_script_vars_t,
) {
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*vars).vars);
    let mut src_vars: *mut ecs_script_var_t =
        ecs_vec_first(&raw mut (*vars).vars) as *mut ecs_script_var_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut src: *mut ecs_script_var_t = src_vars.offset(i as isize) as *mut ecs_script_var_t;
        if (*src).is_const {
            if ecs_script_vars_lookup((*template).vars, (*src).name).is_null() {
                let mut dst: *mut ecs_script_var_t =
                    ecs_script_vars_define_id((*template).vars, (*src).name, (*src).value.type_0);
                if dst.is_null() {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"dst != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        2205 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label: {
                    if !dst.is_null() {
                    } else {
                        __assert_fail(
                            b"dst != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            2205 as ::core::ffi::c_uint,
                            b"void flecs_script_template_hoist_vars(ecs_script_eval_visitor_t *, ecs_script_template_t *, ecs_script_vars_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                if !(*src).value.ptr.is_null() {
                    ecs_ptr_copy(
                        (*v).world,
                        (*src).value.type_0,
                        (*dst).value.ptr,
                        (*src).value.ptr,
                    );
                }
                (*dst).is_const = true_0 != 0;
                *(ecs_vec_append(
                    ::core::ptr::null_mut::<ecs_allocator_t>(),
                    &raw mut (*template).capture_sp,
                    ::core::mem::size_of::<int32_t>() as ecs_size_t,
                ) as *mut int32_t)
                    .offset(0 as ::core::ffi::c_int as isize) = (*src).sp;
            }
        }
        i += 1;
    }
    if !(*vars).parent.is_null() {
        flecs_script_template_hoist_vars(v, template, (*vars).parent as *mut ecs_script_vars_t);
    }
}
unsafe extern "C" fn flecs_script_template_init(
    mut script: *mut ecs_script_impl_t,
) -> *mut ecs_script_template_t {
    let mut a: *mut ecs_allocator_t = &raw mut (*script).allocator;
    let mut result: *mut ecs_script_template_t = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(
            a,
            ::core::mem::size_of::<ecs_script_template_t>() as ecs_size_t,
        ),
        b"ecs_script_template_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_script_template_t;
    (*result).script = script;
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).props.defaults,
        ::core::mem::size_of::<ecs_script_var_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_var_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).muts.defaults,
        ::core::mem::size_of::<ecs_script_var_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_var_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).members,
        ::core::mem::size_of::<ecs_script_template_member_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_template_member_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).using_,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_entity_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).annot,
        ::core::mem::size_of::<*mut ecs_script_annot_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_annot_t*>\0" as *const u8 as *const ::core::ffi::c_char,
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
        &raw mut (*result).capture_sp,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<int32_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*result).capture_input,
        ::core::mem::size_of::<ecs_script_template_capture_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_script_template_capture_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*result).async_input = UINT64_MAX as uint64_t;
    (*result).root_symbol = -(1 as ::core::ffi::c_int) as int32_t;
    (*result).parent_sp = -(1 as ::core::ffi::c_int) as int32_t;
    (*result).generation = 1 as ::core::ffi::c_int as int32_t;
    (*result).vars = ecs_script_vars_init((*script).pub_0.world);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_fini(
    mut script: *mut ecs_script_impl_t,
    mut template: *mut ecs_script_template_t,
) {
    if script.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"script != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2247 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !script.is_null() {
        } else {
            __assert_fail(
                b"script != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2247 as ::core::ffi::c_uint,
                b"void flecs_script_template_fini(ecs_script_impl_t *, ecs_script_template_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut a: *mut ecs_allocator_t = &raw mut (*script).allocator;
    let mut defaults: [*mut ecs_vec_t; 2] = [
        &raw mut (*template).props.defaults,
        &raw mut (*template).muts.defaults,
    ];
    let mut d: int32_t = 0;
    let mut i: int32_t = 0;
    d = 0 as ::core::ffi::c_int as int32_t;
    while d < 2 as int32_t {
        let mut count: int32_t = ecs_vec_count(defaults[d as usize]);
        let mut values: *mut ecs_script_var_t =
            ecs_vec_first(defaults[d as usize]) as *mut ecs_script_var_t;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut value: *mut ecs_script_var_t =
                values.offset(i as isize) as *mut ecs_script_var_t;
            let mut ti: *const ecs_type_info_t = (*value).type_info;
            if (*ti).hooks.dtor.is_some() {
                flecs_type_info_dtor((*value).value.ptr, 1 as int32_t, ti);
            }
            flecs_bfree(
                if !(*value).value.ptr.is_null() {
                    flecs_allocator_get(a, (*ti).size)
                } else {
                    ::core::ptr::null_mut::<ecs_block_allocator_t>()
                },
                (*value).value.ptr,
            );
            i += 1;
        }
        ecs_vec_fini(
            a as *mut ecs_allocator_t,
            defaults[d as usize],
            ::core::mem::size_of::<ecs_script_var_t>() as ecs_size_t,
        );
        d += 1;
    }
    ecs_vec_fini(
        a as *mut ecs_allocator_t,
        &raw mut (*template).members,
        ::core::mem::size_of::<ecs_script_template_member_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        a as *mut ecs_allocator_t,
        &raw mut (*template).using_,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        a as *mut ecs_allocator_t,
        &raw mut (*template).annot,
        ::core::mem::size_of::<*mut ecs_script_annot_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*template).refs,
        ::core::mem::size_of::<ecs_script_ref_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*template).capture_sp,
        ::core::mem::size_of::<int32_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*template).capture_input,
        ::core::mem::size_of::<ecs_script_template_capture_t>() as ecs_size_t,
    );
    ecs_script_vars_fini((*template).vars);
    flecs_bfree_w_dbg_info(
        if !template.is_null() {
            flecs_allocator_get(
                a,
                ::core::mem::size_of::<ecs_script_template_t>() as ecs_size_t,
            )
        } else {
            ::core::ptr::null_mut::<ecs_block_allocator_t>()
        },
        template as *mut ::core::ffi::c_void,
        b"ecs_script_template_t\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_eval_template(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_template_node_t,
) -> ::core::ffi::c_int {
    let mut tree_node: ecs_script_entity_t = ecs_script_entity_t {
        node: ecs_script_node_t {
            kind: EcsAstScope,
            alloc_size: 0,
            pos: ::core::ptr::null::<::core::ffi::c_char>(),
            end: ::core::ptr::null::<::core::ffi::c_char>(),
            input: 0,
            direct_input: 0,
            internal: 0,
            direct_internal: 0,
            skip: false,
            region: 0,
        },
        parent: ::core::ptr::null_mut::<ecs_script_entity_t>(),
        kind: ::core::ptr::null::<::core::ffi::c_char>(),
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        kind_w_expr: false,
        non_fragmenting_parent: false,
        tree_annot: false,
        type_index: 0,
        base_count: 0,
        scope: ::core::ptr::null_mut::<ecs_script_scope_t>(),
        name_expr: ::core::ptr::null_mut::<ecs_expr_node_t>(),
        eval: 0,
        eval_kind: 0,
        kind_symbol: 0,
        kind_sp: 0,
        symbol: 0,
        is_type: false,
    };
    let mut tree_annotated: bool = false;
    let mut i: int32_t = 0;
    let mut count: int32_t = 0;
    let mut annots: *mut *mut ecs_script_annot_t =
        ::core::ptr::null_mut::<*mut ecs_script_annot_t>();
    let mut outer_annot: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    let mut preprocess_result: ::core::ffi::c_int = 0;
    let mut script: *mut EcsScript = ::core::ptr::null_mut::<EcsScript>();
    let mut current_block: u64;
    let mut template_entity: ecs_entity_t = if (*node).symbol != -(1 as int32_t) {
        flecs_script_symbol_entity(v, (*node).symbol)
    } else {
        0 as ecs_entity_t
    };
    if template_entity == 0 {
        template_entity = flecs_script_create_entity(v, (*node).name);
        if (*node).symbol != -(1 as int32_t) && template_entity != 0 {
            flecs_script_symbol_set(v, (*node).symbol, template_entity);
        }
    }
    if template_entity == 0 {
        return -(1 as ::core::ffi::c_int);
    }
    let mut template: *mut ecs_script_template_t = flecs_script_template_init((*v).base.script);
    (*template).props.type_0 = template_entity;
    (*template).node = node;
    flecs_script_template_hoist_using(v, template);
    flecs_script_template_hoist_vars(v, template, (*v).vars);
    (*template).parent_type = (*node).eval_parent;
    if !(*node).base.is_null() {
        let mut base_template: *const ecs_script_template_t =
            flecs_script_template_get((*v).world, (*node).eval_base);
        if !base_template.is_null() {
            let mut inherited_parent: ecs_entity_t = (*base_template).parent_type;
            if inherited_parent != 0
                && (*template).parent_type != 0
                && inherited_parent != (*template).parent_type
            {
                flecs_script_eval_error_(
                    v,
                    node as *const ecs_script_node_t,
                    b"parent constraint conflicts with base template '%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    (*node).base,
                );
                current_block = 14017225030934173960;
            } else {
                if (*template).parent_type == 0 {
                    (*template).parent_type = inherited_parent;
                }
                current_block = 5948590327928692120;
            }
        } else {
            current_block = 5948590327928692120;
        }
    } else {
        current_block = 5948590327928692120;
    }
    match current_block {
        5948590327928692120 => {
            if (*template).parent_type != 0 {
                if flecs_script_template_get((*v).world, (*template).parent_type).is_null() {
                    flecs_script_eval_error_(
                        v,
                        node as *const ecs_script_node_t,
                        b"parent constraint must name a template\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    current_block = 14017225030934173960;
                } else {
                    current_block = 5783071609795492627;
                }
            } else {
                current_block = 5783071609795492627;
            }
            match current_block {
                14017225030934173960 => {}
                _ => {
                    if !(!(*node).base.is_null()
                        && flecs_script_template_inherit(v, template, node) != 0)
                    {
                        tree_node = ecs_script_entity_t {
                            node: ecs_script_node_t {
                                kind: EcsAstEntity,
                                alloc_size: 0,
                                pos: (*node).node.pos,
                                end: ::core::ptr::null::<::core::ffi::c_char>(),
                                input: 0,
                                direct_input: 0,
                                internal: 0,
                                direct_internal: 0,
                                skip: false,
                                region: 0,
                            },
                            parent: ::core::ptr::null_mut::<ecs_script_entity_t>(),
                            kind: ::core::ptr::null::<::core::ffi::c_char>(),
                            name: ::core::ptr::null::<::core::ffi::c_char>(),
                            kind_w_expr: false,
                            non_fragmenting_parent: false,
                            tree_annot: false,
                            type_index: 0,
                            base_count: 0,
                            scope: (*node).scope,
                            name_expr: ::core::ptr::null_mut::<ecs_expr_node_t>(),
                            eval: 0,
                            eval_kind: 0,
                            kind_symbol: 0,
                            kind_sp: 0,
                            symbol: 0,
                            is_type: false,
                        };
                        tree_annotated = false_0 != 0;
                        i = 0;
                        count = ecs_vec_count(&raw mut (*(*v).r).annot);
                        annots =
                            ecs_vec_first(&raw mut (*(*v).r).annot) as *mut *mut ecs_script_annot_t;
                        i = 0 as ::core::ffi::c_int as int32_t;
                        loop {
                            if !(i < count) {
                                current_block = 3275366147856559585;
                                break;
                            }
                            let mut annot: *mut ecs_script_annot_t = *annots.offset(i as isize);
                            if !(strcmp(
                                (*annot).name,
                                b"tree\0" as *const u8 as *const ::core::ffi::c_char,
                            ) != 0)
                            {
                                if strcmp(
                                    (*annot).expr,
                                    b"Parent\0" as *const u8 as *const ::core::ffi::c_char,
                                ) != 0
                                    && strcmp(
                                        (*annot).expr,
                                        b"ChildOf\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) != 0
                                {
                                    flecs_script_eval_error_(
                                        v,
                                        annot as *const ecs_script_node_t,
                                        b"invalid value for tree annotation: '%s' (expected 'Parent' or 'ChildOf')\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        (*annot).expr,
                                    );
                                    current_block = 14017225030934173960;
                                    break;
                                } else {
                                    flecs_script_apply_tree_annot(annot, &raw mut tree_node);
                                    tree_annotated = true_0 != 0;
                                }
                            }
                            i += 1;
                        }
                        match current_block {
                            14017225030934173960 => {}
                            _ => {
                                if !tree_annotated {
                                    flecs_script_apply_tree(
                                        &raw mut tree_node,
                                        true_0 != 0,
                                        false_0 != 0,
                                    );
                                }
                                (*template).non_fragmenting_parent =
                                    tree_node.non_fragmenting_parent;
                                outer_annot = (*(*v).r).annot;
                                ecs_vec_init_w_dbg_info(
                                    (*(*v).r).allocator as *mut ecs_allocator_t,
                                    &raw mut (*(*v).r).annot,
                                    ::core::mem::size_of::<*mut ecs_script_annot_t>() as ecs_size_t,
                                    0 as int32_t,
                                    b"vec<ecs_script_annot_t*>\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                preprocess_result = flecs_script_template_preprocess(v, template);
                                ecs_vec_fini(
                                    (*(*v).r).allocator as *mut ecs_allocator_t,
                                    &raw mut (*(*v).r).annot,
                                    ::core::mem::size_of::<*mut ecs_script_annot_t>() as ecs_size_t,
                                );
                                (*(*v).r).annot = outer_annot;
                                if !(preprocess_result != 0) {
                                    if !ecs_has_id(
                                        (*v).world,
                                        template_entity,
                                        FLECS_IDEcsStructID_ as ecs_id_t as ecs_id_t,
                                    ) {
                                        let mut fresh0: ecs_struct_desc_t = ecs_struct_desc_t {
                                            entity: template_entity,
                                            members: [ecs_member_t {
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
                                            };
                                                32],
                                            create_member_entities: false,
                                        };
                                        if ecs_struct_init((*v).world, &raw mut fresh0) == 0 {
                                            current_block = 14017225030934173960;
                                        } else {
                                            current_block = 5330834795799507926;
                                        }
                                    } else {
                                        current_block = 5330834795799507926;
                                    }
                                    match current_block {
                                        14017225030934173960 => {}
                                        _ => {
                                            if (*template).muts.type_0 != 0 {
                                                ecs_add_id(
                                                    (*v).world,
                                                    (*template).muts.type_0,
                                                    EcsSparse as ecs_id_t as ecs_id_t,
                                                );
                                                ecs_add_id(
                                                    (*v).world,
                                                    template_entity,
                                                    ECS_PAIR
                                                        | ((EcsWith as ecs_id_t)
                                                            << 32 as ::core::ffi::c_int)
                                                            .wrapping_add(
                                                                (*template).muts.type_0 as uint32_t
                                                                    as ecs_id_t,
                                                            ),
                                                );
                                            }
                                            count = ecs_vec_count(&raw mut (*(*v).r).annot);
                                            if count != 0 {
                                                annots = ecs_vec_first(&raw mut (*(*v).r).annot)
                                                    as *mut *mut ecs_script_annot_t;
                                                i = 0 as ::core::ffi::c_int as int32_t;
                                                while i < count {
                                                    let mut annot_0: *mut ecs_script_annot_t =
                                                        *annots.offset(i as isize);
                                                    if !(strcmp(
                                                        (*annot_0).name,
                                                        b"tree\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    ) == 0)
                                                    {
                                                        let ref mut fresh1 = *(ecs_vec_append(
                                                            &raw mut (*(*v).base.script).allocator,
                                                            &raw mut (*template).annot,
                                                            ::core::mem::size_of::<
                                                                *mut ecs_script_annot_t,
                                                            >(
                                                            )
                                                                as ecs_size_t,
                                                        )
                                                            as *mut *mut ecs_script_annot_t)
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            );
                                                        *fresh1 = annot_0;
                                                    }
                                                    i += 1;
                                                }
                                                ecs_vec_clear(&raw mut (*(*v).r).annot);
                                            }
                                            (*template).type_info = ecs_get_type_info(
                                                (*v).world,
                                                template_entity as ecs_id_t as ecs_id_t,
                                            );
                                            script = ecs_ensure_id(
                                                (*v).world,
                                                template_entity,
                                                FLECS_IDEcsScriptID_ as ecs_id_t as ecs_id_t,
                                                ::core::mem::size_of::<EcsScript>() as size_t,
                                            )
                                                as *mut EcsScript;
                                            if !(*script).script.is_null() {
                                                if !(*script).template_.is_null() {
                                                    (*template).refcount =
                                                        (*(*script).template_).refcount;
                                                    (*template).generation = (*(*script).template_)
                                                        .generation
                                                        + 1 as int32_t;
                                                    flecs_script_ref_observers_clear(
                                                        (*v).world,
                                                        &raw mut (*script).observers,
                                                    );
                                                    flecs_script_template_fini(
                                                        (*script).script as *mut ecs_script_impl_t,
                                                        (*script).template_,
                                                    );
                                                }
                                                ecs_script_free((*script).script);
                                            }
                                            (*script).script = &raw mut (*(*v).base.script).pub_0;
                                            (*script).template_ = template;
                                            ecs_modified_id(
                                                (*v).world,
                                                template_entity,
                                                FLECS_IDEcsScriptID_ as ecs_id_t as ecs_id_t,
                                            );
                                            let mut fresh2: ecs_type_hooks_t = ecs_type_hooks_t {
                                                ctor: Some(
                                                    flecs_script_template_props_ctor
                                                        as unsafe extern "C" fn(
                                                            *mut ::core::ffi::c_void,
                                                            int32_t,
                                                            *const ecs_type_info_t,
                                                        )
                                                            -> (),
                                                ),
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
                                                on_add: Some(
                                                    flecs_script_template_on_add
                                                        as unsafe extern "C" fn(
                                                            *mut ecs_iter_t,
                                                        )
                                                            -> (),
                                                ),
                                                on_set: Some(
                                                    flecs_script_template_on_props_set
                                                        as unsafe extern "C" fn(
                                                            *mut ecs_iter_t,
                                                        )
                                                            -> (),
                                                ),
                                                on_remove: Some(
                                                    flecs_script_template_on_remove
                                                        as unsafe extern "C" fn(
                                                            *mut ecs_iter_t,
                                                        )
                                                            -> (),
                                                ),
                                                on_replace: Some(
                                                    flecs_script_template_on_props_replace
                                                        as unsafe extern "C" fn(
                                                            *mut ecs_iter_t,
                                                        )
                                                            -> (),
                                                ),
                                                on_validate: None,
                                                ctx: (*v).world as *mut ::core::ffi::c_void,
                                                binding_ctx: ::core::ptr::null_mut::<
                                                    ::core::ffi::c_void,
                                                >(
                                                ),
                                                lifecycle_ctx: ::core::ptr::null_mut::<
                                                    ::core::ffi::c_void,
                                                >(
                                                ),
                                                ctx_free: None,
                                                binding_ctx_free: None,
                                                lifecycle_ctx_free: None,
                                            };
                                            ecs_set_hooks_id(
                                                (*v).world,
                                                template_entity,
                                                &raw mut fresh2,
                                            );
                                            if (*template).muts.type_0 != 0 {
                                                let mut fresh3: ecs_type_hooks_t =
                                                    ecs_type_hooks_t {
                                                        ctor: Some(
                                                            flecs_script_template_muts_ctor
                                                                as unsafe extern "C" fn(
                                                                    *mut ::core::ffi::c_void,
                                                                    int32_t,
                                                                    *const ecs_type_info_t,
                                                                )
                                                                    -> (),
                                                        ),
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
                                                        on_set: Some(
                                                            flecs_script_template_on_muts_set
                                                                as unsafe extern "C" fn(
                                                                    *mut ecs_iter_t,
                                                                )
                                                                    -> (),
                                                        ),
                                                        on_remove: None,
                                                        on_replace: Some(
                                                            flecs_script_template_on_muts_replace
                                                                as unsafe extern "C" fn(
                                                                    *mut ecs_iter_t,
                                                                )
                                                                    -> (),
                                                        ),
                                                        on_validate: None,
                                                        ctx: (*v).world as *mut ::core::ffi::c_void,
                                                        binding_ctx: ::core::ptr::null_mut::<
                                                            ::core::ffi::c_void,
                                                        >(
                                                        ),
                                                        lifecycle_ctx: ::core::ptr::null_mut::<
                                                            ::core::ffi::c_void,
                                                        >(
                                                        ),
                                                        ctx_free: None,
                                                        binding_ctx_free: None,
                                                        lifecycle_ctx_free: None,
                                                    };
                                                ecs_set_hooks_id(
                                                    (*v).world,
                                                    (*template).muts.type_0,
                                                    &raw mut fresh3,
                                                );
                                            }
                                            (*(*v).base.script).refcount += 1;
                                            return 0 as ::core::ffi::c_int;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    flecs_script_template_fini((*v).base.script, template);
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_update_vars(
    mut v: *mut ecs_script_eval_visitor_t,
    mut node: *mut ecs_script_template_node_t,
) -> ::core::ffi::c_int {
    let mut entity: ecs_entity_t = flecs_script_symbol_entity(v, (*node).symbol);
    let mut template: *mut ecs_script_template_t = flecs_script_template_get((*v).world, entity);
    if template.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"template != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2468 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !template.is_null() {
        } else {
            __assert_fail(
                b"template != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2468 as ::core::ffi::c_uint,
                b"int flecs_script_template_update_vars(ecs_script_eval_visitor_t *, ecs_script_template_node_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut count: int32_t = ecs_vec_count(&raw mut (*template).capture_sp);
    if !(count == ecs_vec_count(&raw mut (*(*template).vars).vars)) {
        ecs_assert_log_(
            7 as int32_t,
            b"count == ecs_vec_count(&template->vars->vars)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2471 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if count == ecs_vec_count(&raw mut (*(*template).vars).vars) {
        } else {
            __assert_fail(
                b"count == ecs_vec_count(&template->vars->vars)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2471 as ::core::ffi::c_uint,
                b"int flecs_script_template_update_vars(ecs_script_eval_visitor_t *, ecs_script_template_node_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut capture_sp: *mut int32_t =
        ecs_vec_first(&raw mut (*template).capture_sp) as *mut int32_t;
    let mut dst: *mut ecs_script_var_t =
        ecs_vec_first(&raw mut (*(*template).vars).vars) as *mut ecs_script_var_t;
    let mut i: int32_t = 0 as int32_t;
    while i < count {
        let mut src: *mut ecs_script_var_t =
            ecs_script_vars_from_sp((*v).vars, *capture_sp.offset(i as isize));
        if src.is_null() || (*src).value.ptr.is_null() {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"variable '%s' captured by template has no value\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*dst.offset(i as isize)).name,
            );
            return -(1 as ::core::ffi::c_int);
        }
        if (*src).value.type_0 != (*dst.offset(i as isize)).value.type_0 {
            flecs_script_eval_error_(
                v,
                node as *const ecs_script_node_t,
                b"variable '%s' captured by template has type %s, expected %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*dst.offset(i as isize)).name,
                flecs_errstr(ecs_get_path_w_sep(
                    (*v).world,
                    0 as ecs_entity_t,
                    (*src).value.type_0,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                )),
                flecs_errstr_1(ecs_get_path_w_sep(
                    (*v).world,
                    0 as ecs_entity_t,
                    (*dst.offset(i as isize)).value.type_0,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                )),
            );
            return -(1 as ::core::ffi::c_int);
        }
        ecs_ptr_copy(
            (*v).world,
            (*src).value.type_0,
            (*dst.offset(i as isize)).value.ptr,
            (*src).value.ptr,
        );
        i += 1;
    }
    let mut input: uint64_t = UINT64_MAX as uint64_t;
    if !(*v).force {
        input = 0 as uint64_t;
        let mut captures: *mut ecs_script_template_capture_t =
            ecs_vec_first(&raw mut (*template).capture_input) as *mut ecs_script_template_capture_t;
        let mut capture_count: int32_t = ecs_vec_count(&raw mut (*template).capture_input);
        let mut i_0: int32_t = 0 as int32_t;
        while i_0 < capture_count {
            if (*captures.offset(i_0 as isize)).outer_input & (*v).input != 0
                || (*captures.offset(i_0 as isize)).outer_internal & (*v).internal != 0
            {
                input |= (*captures.offset(i_0 as isize)).input;
            }
            i_0 += 1;
        }
    }
    return flecs_script_template_instantiate_all((*v).world, entity, input);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_script_template_import(mut world: *mut ecs_world_t) {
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
    edesc.id = FLECS_IDEcsScriptTemplateRootID_;
    edesc.use_low_id = true_0 != 0;
    edesc.name = b"EcsScriptTemplateRoot\0" as *const u8 as *const ::core::ffi::c_char;
    edesc.symbol = b"EcsScriptTemplateRoot\0" as *const u8 as *const ::core::ffi::c_char;
    desc.entity = ecs_entity_init(world, &raw mut edesc);
    desc.type_0.size = ::core::mem::size_of::<EcsScriptTemplateRoot>() as ecs_size_t;
    desc.type_0.alignment =
        ::core::mem::align_of::<EcsScriptTemplateRoot>() as int64_t as ecs_size_t;
    FLECS_IDEcsScriptTemplateRootID_ = ecs_component_init(world, &raw mut desc);
    if !(FLECS_IDEcsScriptTemplateRootID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(EcsScriptTemplateRoot) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2521 as int32_t,
            b"failed to create component %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsScriptTemplateRoot\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if FLECS_IDEcsScriptTemplateRootID_ != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"FLECS_IDEcsScriptTemplateRootID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2521 as ::core::ffi::c_uint,
                b"void flecs_script_template_import(ecs_world_t *)\0" as *const u8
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
    edesc_0.id = FLECS_IDecs_script_template_ref_tID_;
    edesc_0.use_low_id = true_0 != 0;
    edesc_0.name = b"ecs_script_template_ref_t\0" as *const u8 as *const ::core::ffi::c_char;
    edesc_0.symbol = b"ecs_script_template_ref_t\0" as *const u8 as *const ::core::ffi::c_char;
    desc_0.entity = ecs_entity_init(world, &raw mut edesc_0);
    desc_0.type_0.size = ::core::mem::size_of::<ecs_script_template_ref_t>() as ecs_size_t;
    desc_0.type_0.alignment =
        ::core::mem::align_of::<ecs_script_template_ref_t>() as int64_t as ecs_size_t;
    FLECS_IDecs_script_template_ref_tID_ = ecs_component_init(world, &raw mut desc_0);
    if !(FLECS_IDecs_script_template_ref_tID_ != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id(ecs_script_template_ref_t) != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2522 as int32_t,
            b"failed to create component %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"ecs_script_template_ref_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if FLECS_IDecs_script_template_ref_tID_ != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"FLECS_IDecs_script_template_ref_tID_ != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2522 as ::core::ffi::c_uint,
                b"void flecs_script_template_import(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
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
            flecs_script_template_ref_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: Some(
            flecs_script_template_ref_copy
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        move_0: Some(
            flecs_script_template_ref_move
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
        cmp: Some(
            flecs_script_template_ref_cmp
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    *const ecs_type_info_t,
                ) -> ::core::ffi::c_int,
        ),
        equals: Some(
            flecs_script_template_ref_equals
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                    *const ecs_type_info_t,
                ) -> bool,
        ),
        flags: 0,
        on_add: None,
        on_set: None,
        on_remove: None,
        on_replace: None,
        on_validate: None,
        ctx: world as *mut ::core::ffi::c_void,
        binding_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        lifecycle_ctx: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        ctx_free: None,
        binding_ctx_free: None,
        lifecycle_ctx_free: None,
    };
    ecs_set_hooks_id(world, FLECS_IDecs_script_template_ref_tID_, &raw mut fresh8);
    let mut fresh9: ecs_opaque_desc_t = ecs_opaque_desc_t {
        entity: FLECS_IDecs_script_template_ref_tID_,
        type_0: EcsOpaque {
            as_type: FLECS_IDecs_entity_tID_,
            serialize: Some(
                flecs_script_template_ref_serialize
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
            assign_entity: Some(
                flecs_script_template_ref_assign_entity
                    as unsafe extern "C" fn(
                        *mut ::core::ffi::c_void,
                        *mut ecs_world_t,
                        ecs_entity_t,
                    ) -> (),
            ),
            assign_id: None,
            assign_null: None,
            clear: None,
            ensure_element: None,
            ensure_member: None,
            count: None,
            resize: None,
        },
    };
    ecs_opaque_init(world, &raw mut fresh9);
    let mut desc_1: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    desc_1.id = EcsScriptTemplate;
    desc_1.name = b"EcsScriptTemplate\0" as *const u8 as *const ::core::ffi::c_char;
    EcsScriptTemplate = ecs_entity_init(world, &raw mut desc_1);
    FLECS_IDEcsScriptTemplateID_ = EcsScriptTemplate;
    if !(EcsScriptTemplate != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsScriptTemplate != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2540 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsScriptTemplate\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if EcsScriptTemplate != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"EcsScriptTemplate != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2540 as ::core::ffi::c_uint,
                b"void flecs_script_template_import(ecs_world_t *)\0" as *const u8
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
    desc_2.id = EcsScriptTemplateManual;
    desc_2.name = b"EcsScriptTemplateManual\0" as *const u8 as *const ::core::ffi::c_char;
    EcsScriptTemplateManual = ecs_entity_init(world, &raw mut desc_2);
    FLECS_IDEcsScriptTemplateManualID_ = EcsScriptTemplateManual;
    if !(EcsScriptTemplateManual != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsScriptTemplateManual != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2541 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsScriptTemplateManual\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if EcsScriptTemplateManual != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"EcsScriptTemplateManual != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2541 as ::core::ffi::c_uint,
                b"void flecs_script_template_import(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut desc_3: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0 as int32_t,
        id: 0,
        parent: 0,
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    desc_3.id = EcsScriptTemplatePending;
    desc_3.name = b"EcsScriptTemplatePending\0" as *const u8 as *const ::core::ffi::c_char;
    EcsScriptTemplatePending = ecs_entity_init(world, &raw mut desc_3);
    FLECS_IDEcsScriptTemplatePendingID_ = EcsScriptTemplatePending;
    if !(EcsScriptTemplatePending != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"EcsScriptTemplatePending != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2542 as int32_t,
            b"failed to create tag %s\0" as *const u8 as *const ::core::ffi::c_char,
            b"EcsScriptTemplatePending\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if EcsScriptTemplatePending != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"EcsScriptTemplatePending != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/script/reactivity/template.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                2542 as ::core::ffi::c_uint,
                b"void flecs_script_template_import(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_add_id(
        world,
        EcsScriptTemplatePending,
        EcsPairIsTag as ecs_id_t as ecs_id_t,
    );
    ecs_add_id(
        world,
        EcsScriptTemplatePending,
        ECS_PAIR
            | ((EcsOnInstantiate as ecs_id_t) << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsDontInherit as uint32_t as ecs_id_t),
    );
    ecs_add_id(
        world,
        EcsScriptTemplate,
        EcsPairIsTag as ecs_id_t as ecs_id_t,
    );
    ecs_add_id(
        world,
        EcsScriptTemplate,
        EcsRelationship as ecs_id_t as ecs_id_t,
    );
    let mut fresh10: ecs_type_hooks_t = ecs_type_hooks_t {
        ctor: Some(
            EcsScriptTemplateRoot_ctor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        dtor: Some(
            EcsScriptTemplateRoot_dtor
                as unsafe extern "C" fn(
                    *mut ::core::ffi::c_void,
                    int32_t,
                    *const ecs_type_info_t,
                ) -> (),
        ),
        copy: None,
        move_0: Some(
            EcsScriptTemplateRoot_move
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
            flecs_script_template_root_on_remove as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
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
    ecs_set_hooks_id(world, FLECS_IDEcsScriptTemplateRootID_, &raw mut fresh10);
    ecs_add_id(
        world,
        FLECS_IDEcsScriptTemplateRootID_,
        ECS_PAIR
            | ((EcsOnInstantiate as ecs_id_t) << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsDontInherit as uint32_t as ecs_id_t),
    );
    let mut fresh11: ecs_entity_desc_t = ecs_entity_desc_t {
        _canary: 0,
        id: 0,
        parent: 0,
        name: b"TemplateRootRemoveObserver\0" as *const u8 as *const ::core::ffi::c_char,
        sep: ::core::ptr::null::<::core::ffi::c_char>(),
        root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
        symbol: ::core::ptr::null::<::core::ffi::c_char>(),
        use_low_id: false,
    };
    let mut fresh12: ecs_observer_desc_t = ecs_observer_desc_t {
        _canary: 0,
        entity: (ecs_entity_init
            as unsafe extern "C" fn(*mut ecs_world_t, *const ecs_entity_desc_t) -> ecs_entity_t)(
            world,
            &raw mut fresh11,
        ),
        query: ecs_query_desc_t {
            _canary: 0,
            terms: [
                ecs_term_t {
                    id: ECS_PAIR
                        | ((FLECS_IDEcsScriptTemplateRootID_ as ecs_id_t)
                            << 32 as ::core::ffi::c_int)
                            .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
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
        events: [EcsOnRemove, 0, 0, 0, 0, 0, 0, 0],
        yield_existing: false,
        global_observer: false,
        callback: Some(
            flecs_script_template_root_remove as unsafe extern "C" fn(*mut ecs_iter_t) -> (),
        ),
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
    ecs_observer_init(world, &raw mut fresh12);
}

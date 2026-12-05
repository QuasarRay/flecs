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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn abort() -> !;
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_has(sparse: *const ecs_sparse_t, id: uint64_t) -> bool;
    fn flecs_sparse_get(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        id: uint64_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_strbuf_appendch(buffer: *mut ecs_strbuf_t, ch: ::core::ffi::c_char);
    fn ecs_strbuf_appendstrn(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
        n: int32_t,
    );
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn flecs_type_info_copy(
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_type_info_move(
        dst: *mut ::core::ffi::c_void,
        src: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_type_info_ctor_move_dtor(
        dst: *mut ::core::ffi::c_void,
        src: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_type_info_move_dtor(
        dst: *mut ::core::ffi::c_void,
        src: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_suspend_readonly(
        world: *const ecs_world_t,
        state: *mut ecs_suspend_readonly_state_t,
    ) -> *mut ecs_world_t;
    fn flecs_resume_readonly(world: *mut ecs_world_t, state: *mut ecs_suspend_readonly_state_t);
    fn flecs_check_exclusive_world_access_write(world: *const ecs_world_t);
    fn flecs_check_exclusive_world_access_read(world: *const ecs_world_t);
    fn flecs_commands_end(world: *mut ecs_world_t, stage: *mut ecs_stage_t) -> bool;
    fn flecs_entities_get(world: *const ecs_world_t, entity: ecs_entity_t) -> *mut ecs_record_t;
    fn flecs_components_get(world: *const ecs_world_t, id: ecs_id_t)
        -> *mut ecs_component_record_t;
    fn flecs_components_ensure(
        world: *mut ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_get_table(
        cr: *const ecs_component_record_t,
        table: *const ecs_table_t,
    ) -> *const ecs_table_record_t;
    fn flecs_table_traverse_add(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        id_ptr: *mut ecs_id_t,
        diff: *mut ecs_table_diff_t,
    ) -> *mut ecs_table_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_AUTO_OVERRIDE: ecs_id_t;
    static ECS_TOGGLE: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static FLECS_IDEcsComponentID_: ecs_entity_t;
    static FLECS_IDEcsIdentifierID_: ecs_entity_t;
    static FLECS_IDEcsParentID_: ecs_entity_t;
    static EcsParentDepth: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsCanToggle: ecs_entity_t;
    static EcsName: ecs_entity_t;
    static EcsSymbol: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsIsA: ecs_entity_t;
    static EcsDisabled: ecs_entity_t;
    static EcsOnDelete: ecs_entity_t;
    static EcsPanic: ecs_entity_t;
    fn ecs_is_stage(world: *const ecs_world_t) -> bool;
    fn ecs_get_stage_count(world: *const ecs_world_t) -> int32_t;
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn ecs_get_name(world: *const ecs_world_t, entity: ecs_entity_t) -> *const ::core::ffi::c_char;
    fn ecs_get_symbol(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *const ::core::ffi::c_char;
    fn ecs_set_symbol(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        symbol: *const ::core::ffi::c_char,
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
    fn ecs_add_path_w_sep(
        world: *mut ecs_world_t,
        entity: ecs_entity_t,
        parent: ecs_entity_t,
        path: *const ::core::ffi::c_char,
        sep: *const ::core::ffi::c_char,
        prefix: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn ecs_get_type_info(world: *const ecs_world_t, component: ecs_id_t) -> *const ecs_type_info_t;
    fn ecs_set_hooks_id(
        world: *mut ecs_world_t,
        component: ecs_entity_t,
        hooks: *const ecs_type_hooks_t,
    );
    fn ecs_id_in_use(world: *const ecs_world_t, component: ecs_id_t) -> bool;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_id_is_valid(world: *const ecs_world_t, component: ecs_id_t) -> bool;
    fn ecs_id_str(world: *const ecs_world_t, component: ecs_id_t) -> *mut ::core::ffi::c_char;
    fn ecs_id_str_buf(world: *const ecs_world_t, component: ecs_id_t, buf: *mut ecs_strbuf_t);
    fn ecs_table_column_to_type_index(table: *const ecs_table_t, index: int32_t) -> int32_t;
    fn ecs_table_get_column(
        table: *const ecs_table_t,
        index: int32_t,
        offset: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_table_count(table: *const ecs_table_t) -> int32_t;
    fn ecs_table_entities(table: *const ecs_table_t) -> *const ecs_entity_t;
    fn ecs_table_get_depth(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        rel: ecs_entity_t,
    ) -> int32_t;
    fn ecs_table_remove_id(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        component: ecs_id_t,
    ) -> *mut ecs_table_t;
    fn ecs_table_lock(world: *mut ecs_world_t, table: *mut ecs_table_t);
    fn ecs_table_unlock(world: *mut ecs_world_t, table: *mut ecs_table_t);
    fn ecs_search_relation(
        world: *const ecs_world_t,
        table: *const ecs_table_t,
        offset: int32_t,
        component: ecs_id_t,
        rel: ecs_entity_t,
        flags: ecs_flags64_t,
        tgt_out: *mut ecs_entity_t,
        component_out: *mut ecs_id_t,
        tr_out: *mut *mut ecs_table_record_t,
    ) -> int32_t;
    fn ecs_search_relation_for_entity(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        id: ecs_id_t,
        rel: ecs_entity_t,
        self_0: bool,
        cr: *mut ecs_component_record_t,
        tgt_out: *mut ecs_entity_t,
        id_out: *mut ecs_id_t,
        tr_out: *mut *mut ecs_table_record_t,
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
    static EcsAcyclic: ecs_entity_t;
    fn flecs_bitset_set(bs: *mut ecs_bitset_t, elem: int32_t, value: bool);
    fn flecs_bitset_get(bs: *const ecs_bitset_t, elem: int32_t) -> bool;
    fn flecs_name_index_find(
        map: *const ecs_hashmap_t,
        name: *const ::core::ffi::c_char,
        length: ecs_size_t,
        hash: uint64_t,
    ) -> uint64_t;
    fn flecs_entity_index_get_any(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> *mut ecs_record_t;
    fn flecs_entity_index_try_get(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> *mut ecs_record_t;
    fn flecs_entity_index_ensure(
        index: *mut ecs_entity_index_t,
        entity: uint64_t,
    ) -> *mut ecs_record_t;
    fn flecs_entity_index_remove(index: *mut ecs_entity_index_t, entity: uint64_t);
    fn flecs_entity_index_make_alive(index: *mut ecs_entity_index_t, entity: uint64_t);
    fn flecs_entity_index_get_alive(index: *const ecs_entity_index_t, entity: uint64_t)
        -> uint64_t;
    fn flecs_entity_index_is_alive(index: *const ecs_entity_index_t, entity: uint64_t) -> bool;
    fn flecs_entity_index_exists(index: *const ecs_entity_index_t, entity: uint64_t) -> bool;
    fn flecs_entity_index_new_id(index: *mut ecs_entity_index_t) -> uint64_t;
    fn flecs_entity_index_new_ids(index: *mut ecs_entity_index_t, count: int32_t) -> *mut uint64_t;
    fn flecs_entity_index_count(index: *const ecs_entity_index_t) -> int32_t;
    fn flecs_entity_index_ids(index: *const ecs_entity_index_t) -> *const uint64_t;
    fn flecs_table_traverse_remove(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        id_ptr: *mut ecs_id_t,
        diff: *mut ecs_table_diff_t,
    ) -> *mut ecs_table_t;
    fn flecs_table_diff_builder_init(
        world: *mut ecs_world_t,
        builder: *mut ecs_table_diff_builder_t,
    );
    fn flecs_table_diff_builder_fini(
        world: *mut ecs_world_t,
        builder: *mut ecs_table_diff_builder_t,
    );
    fn flecs_table_diff_build_noalloc(
        builder: *mut ecs_table_diff_builder_t,
        diff: *mut ecs_table_diff_t,
    );
    fn flecs_find_table_add(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        id: ecs_id_t,
        diff: *mut ecs_table_diff_builder_t,
    ) -> *mut ecs_table_t;
    fn flecs_table_clear_edges_for_base(world: *mut ecs_world_t, base: ecs_entity_t);
    fn flecs_table_find_or_create(
        world: *mut ecs_world_t,
        type_0: *mut ecs_type_t,
    ) -> *mut ecs_table_t;
    fn flecs_table_append(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        entity: ecs_entity_t,
        construct: bool,
        on_add: bool,
    );
    fn flecs_table_delete(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        index: int32_t,
        destruct: bool,
    );
    fn flecs_table_move(
        world: *mut ecs_world_t,
        dst_entity: ecs_entity_t,
        src_entity: ecs_entity_t,
        new_table: *mut ecs_table_t,
        new_index: int32_t,
        old_table: *mut ecs_table_t,
        old_index: int32_t,
        emplace_id: ecs_id_t,
    );
    fn flecs_table_appendn(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        count: int32_t,
        ids: *const ecs_entity_t,
    ) -> int32_t;
    fn flecs_table_mark_dirty(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        component: ecs_entity_t,
    );
    fn flecs_table_traversable_add(table: *mut ecs_table_t, value: int32_t);
    fn flecs_table_get_toggle(table: *mut ecs_table_t, id: ecs_id_t) -> *mut ecs_bitset_t;
    fn flecs_column_id(table: *mut ecs_table_t, column_index: int32_t) -> ecs_id_t;
    fn flecs_component_sparse_has(cr: *mut ecs_component_record_t, entity: ecs_entity_t) -> bool;
    fn flecs_component_sparse_get(
        world: *const ecs_world_t,
        cr: *mut ecs_component_record_t,
        table: *mut ecs_table_t,
        entity: ecs_entity_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_ordered_children_reorder(
        world: *mut ecs_world_t,
        parent: ecs_entity_t,
        children: *const ecs_entity_t,
        child_count: int32_t,
    );
    fn flecs_add_non_fragmenting_child_w_records(
        world: *mut ecs_world_t,
        parent: ecs_entity_t,
        entity: ecs_entity_t,
        cr: *mut ecs_component_record_t,
        r: *const ecs_record_t,
    );
    fn flecs_invoke_replace_hook(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        entity: ecs_entity_t,
        id: ecs_id_t,
        old_ptr: *const ::core::ffi::c_void,
        new_ptr: *const ::core::ffi::c_void,
        ti: *const ecs_type_info_t,
    );
    fn flecs_actions_new(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        row: int32_t,
        count: int32_t,
        diff: *const ecs_table_diff_t,
        flags: ecs_flags32_t,
        sparse: bool,
        emplace_id: ecs_id_t,
    );
    fn flecs_actions_move_add(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        other_table: *mut ecs_table_t,
        row: int32_t,
        count: int32_t,
        diff: *const ecs_table_diff_t,
        flags: ecs_flags32_t,
        sparse: bool,
        emplace_id: ecs_id_t,
    );
    fn flecs_actions_move_remove(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        other_table: *mut ecs_table_t,
        row: int32_t,
        count: int32_t,
        diff: *const ecs_table_diff_t,
    );
    fn flecs_notify_on_set(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        row: int32_t,
        id: ecs_id_t,
        invoke_hook: bool,
        ptr: *mut ::core::ffi::c_void,
    );
    fn flecs_notify_on_set_ids(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        row: int32_t,
        count: int32_t,
        ids: *mut ecs_type_t,
    );
    fn flecs_defer_cmd(stage: *mut ecs_stage_t, deferred: bool) -> bool;
    fn flecs_commands_grow(stage: *mut ecs_stage_t);
    fn flecs_defer_modified(
        stage: *mut ecs_stage_t,
        deferred: bool,
        entity: ecs_entity_t,
        component: ecs_entity_t,
    ) -> bool;
    fn flecs_defer_clone(
        stage: *mut ecs_stage_t,
        deferred: bool,
        entity: ecs_entity_t,
        src: ecs_entity_t,
        clone_value: bool,
    ) -> bool;
    fn flecs_defer_bulk_new(
        world: *mut ecs_world_t,
        stage: *mut ecs_stage_t,
        deferred: bool,
        count: int32_t,
        id: ecs_id_t,
        ids_out: *mut *const ecs_entity_t,
    ) -> bool;
    fn flecs_defer_path(
        stage: *mut ecs_stage_t,
        parent: ecs_entity_t,
        entity: ecs_entity_t,
        name: *const ::core::ffi::c_char,
    ) -> bool;
    fn flecs_defer_delete(stage: *mut ecs_stage_t, deferred: bool, entity: ecs_entity_t) -> bool;
    fn flecs_defer_clear(stage: *mut ecs_stage_t, deferred: bool, entity: ecs_entity_t) -> bool;
    fn flecs_defer_enable(
        stage: *mut ecs_stage_t,
        deferred: bool,
        entity: ecs_entity_t,
        component: ecs_entity_t,
        enable: bool,
    ) -> bool;
    fn flecs_defer_add(
        stage: *mut ecs_stage_t,
        deferred: bool,
        entity: ecs_entity_t,
        id: ecs_id_t,
    ) -> bool;
    fn flecs_defer_remove(
        stage: *mut ecs_stage_t,
        deferred: bool,
        entity: ecs_entity_t,
        id: ecs_id_t,
    ) -> bool;
    fn flecs_defer_emplace(
        world: *mut ecs_world_t,
        stage: *mut ecs_stage_t,
        entity: ecs_entity_t,
        id: ecs_id_t,
        size: ecs_size_t,
        is_new: *mut bool,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_defer_ensure(
        world: *mut ecs_world_t,
        stage: *mut ecs_stage_t,
        entity: ecs_entity_t,
        id: ecs_id_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_defer_set(
        world: *mut ecs_world_t,
        stage: *mut ecs_stage_t,
        entity: ecs_entity_t,
        id: ecs_id_t,
        size: ecs_size_t,
        value: *mut ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_get_base_component(
        world: *const ecs_world_t,
        table: *mut ecs_table_t,
        id: ecs_id_t,
        table_index: *mut ecs_component_record_t,
        recur_depth: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_on_delete(
        world: *mut ecs_world_t,
        id: ecs_id_t,
        action: ecs_entity_t,
        delete_id: bool,
        force_delete: bool,
    );
    fn flecs_entity_remove_non_fragmenting(
        world: *mut ecs_world_t,
        e: ecs_entity_t,
        r: *mut ecs_record_t,
    );
    fn flecs_set_identifier(
        world: *mut ecs_world_t,
        stage: *mut ecs_stage_t,
        entity: ecs_entity_t,
        tag: ecs_entity_t,
        name: *const ::core::ffi::c_char,
    ) -> ecs_entity_t;
    fn flecs_get_prefab_instance_child(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        prefab_child: ecs_entity_t,
    ) -> ecs_entity_t;
    fn flecs_emit_propagate_invalidate(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        offset: int32_t,
        count: int32_t,
    );
    fn flecs_stage_from_world(world_ptr: *mut *mut ecs_world_t) -> *mut ecs_stage_t;
    fn flecs_stage_from_readonly_world(world: *const ecs_world_t) -> *mut ecs_stage_t;
    fn flecs_component_is_delete_locked(world: *mut ecs_world_t, component: ecs_id_t) -> bool;
    static EcsFlag: ecs_entity_t;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_id_invalid_reason(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *const ::core::ffi::c_char;
    fn flecs_name_is_id(name: *const ::core::ffi::c_char) -> bool;
    fn flecs_name_to_id(name: *const ::core::ffi::c_char) -> ecs_entity_t;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_errstr_1(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    fn flecs_errstr_2(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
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
pub type ecs_hash_value_action_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_void) -> uint64_t>;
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
pub type ecs_xtor_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, int32_t, *const ecs_type_info_t) -> ()>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_suspend_readonly_state_t {
    pub is_readonly: bool,
    pub scope: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_table_diff_builder_t {
    pub added: ecs_vec_t,
    pub removed: ecs_vec_t,
    pub added_flags: ecs_flags32_t,
    pub removed_flags: ecs_flags32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_component_ptr_t {
    pub ti: *const ecs_type_info_t,
    pub ptr: *mut ::core::ffi::c_void,
}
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
pub struct ecs_bulk_desc_t {
    pub _canary: int32_t,
    pub entities: *mut ecs_entity_t,
    pub count: int32_t,
    pub ids: [ecs_id_t; 32],
    pub data: *mut *mut ::core::ffi::c_void,
    pub table: *mut ecs_table_t,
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
pub struct EcsComponent {
    pub size: ecs_size_t,
    pub alignment: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_entities_t {
    pub ids: *const ecs_entity_t,
    pub count: int32_t,
    pub alive_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_cmd_t {
    pub kind: ecs_cmd_kind_t,
    pub next_for_entity: int32_t,
    pub id: ecs_id_t,
    pub entry: *mut ecs_cmd_entry_t,
    pub entity: ecs_entity_t,
    pub is: C2RustUnnamed_7,
    pub system: ecs_entity_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_7 {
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
pub const FLECS_HI_COMPONENT_ID: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const EcsEntityIsId: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const EcsEntityIsTarget: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 30 as ::core::ffi::c_int;
pub const EcsEntityIsTraversable: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 29 as ::core::ffi::c_int;
pub const EcsEntityHasDontFragment: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 28 as ::core::ffi::c_int;
pub const EcsEntityIsBase: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 27 as ::core::ffi::c_int;
pub const EcsIdOnInstantiateInherit: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 7 as ::core::ffi::c_int;
pub const EcsIdExclusive: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 9 as ::core::ffi::c_int;
pub const EcsIdCanToggle: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 13 as ::core::ffi::c_int;
pub const EcsIdSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint) << 21 as ::core::ffi::c_int;
pub const EcsIdDontFragment: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 22 as ::core::ffi::c_int;
pub const EcsIdMatchDontFragment: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 23 as ::core::ffi::c_int;
pub const EcsEventNoOnSet: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 16 as ::core::ffi::c_uint;
pub const EcsTableHasIsA: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 2 as ::core::ffi::c_uint;
pub const EcsTableHasDerived: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 3 as ::core::ffi::c_uint;
pub const EcsTableHasParent: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 5 as ::core::ffi::c_uint;
pub const EcsTableHasName: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_uint;
pub const EcsTableHasOnAdd: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 16 as ::core::ffi::c_uint;
pub const EcsTableHasOnRemove: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 17 as ::core::ffi::c_uint;
pub const EcsTableHasOnSet: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 18 as ::core::ffi::c_uint;
pub const EcsTableHasSparse: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 21 as ::core::ffi::c_uint;
pub const EcsTableEdgeDontFragment: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 22 as ::core::ffi::c_uint;
pub const EcsTableHasOrderedChildren: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 24 as ::core::ffi::c_uint;
pub const EcsTableHasUpNotify: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_uint;
pub const EcsTableAddEdgeFlags: ::core::ffi::c_uint =
    EcsTableHasOnAdd | EcsTableHasSparse | EcsTableHasUpNotify;
pub const EcsTableRemoveEdgeFlags: ::core::ffi::c_uint =
    EcsTableHasOnRemove | EcsTableHasSparse | EcsTableHasOrderedChildren | EcsTableHasUpNotify;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_ROW_MASK: ::core::ffi::c_uint = 0x7ffffff as ::core::ffi::c_uint;
pub const ECS_ROW_FLAGS_MASK: ::core::ffi::c_uint = !ECS_ROW_MASK;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong =
    (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const ECS_GENERATION_MASK: ::core::ffi::c_ulonglong =
    (0xffff as ::core::ffi::c_ulonglong) << 32 as ::core::ffi::c_int;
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
pub const flecs_signed_int16_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_uint32_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_ecs_size_t__: ::core::ffi::c_int = true_0;
#[no_mangle]
pub unsafe extern "C" fn flecs_table_get_component(
    mut table: *mut ecs_table_t,
    mut column_index: int32_t,
    mut row: int32_t,
) -> flecs_component_ptr_t {
    if !(column_index < (*table).column_count as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"column_index < table->column_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            21 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if column_index < (*table).column_count as int32_t {
        } else {
            __assert_fail(
                b"column_index < table->column_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                21 as ::core::ffi::c_uint,
                b"flecs_component_ptr_t flecs_table_get_component(ecs_table_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut column: *mut ecs_column_t =
        (*table).data.columns.offset(column_index as isize) as *mut ecs_column_t;
    return flecs_component_ptr_t {
        ti: (*column).ti,
        ptr: ((*column).data as uintptr_t)
            .wrapping_add(((*(*column).ti).size * row as ecs_size_t as ecs_size_t) as uintptr_t)
            as *mut ::core::ffi::c_void,
    };
}
unsafe extern "C" fn flecs_get_derived_record(
    mut world: *const ecs_world_t,
    mut table: *mut ecs_table_t,
    mut tr: *const ecs_table_record_t,
    mut cr_out: *mut *mut ecs_component_record_t,
) -> *const ecs_table_record_t {
    if (*table).flags & EcsTableHasDerived as ecs_flags32_t == 0
        || !(tr.offset_from((*(*table).__0).records) as ::core::ffi::c_long
            >= (*(*table).__0).inherited_start as ::core::ffi::c_long)
    {
        return ::core::ptr::null::<ecs_table_record_t>();
    }
    let mut cr: *mut ecs_component_record_t =
        flecs_components_get(world, *(*table).type_0.array.offset((*tr).index as isize));
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            43 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !cr.is_null() {
        } else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                43 as ::core::ffi::c_uint,
                b"const ecs_table_record_t *flecs_get_derived_record(const ecs_world_t *, ecs_table_t *, const ecs_table_record_t *, ecs_component_record_t **)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    *cr_out = cr;
    return flecs_component_get_table(cr, table);
}
unsafe extern "C" fn flecs_get_component_ptr(
    mut world: *const ecs_world_t,
    mut table: *mut ecs_table_t,
    mut row: int32_t,
    mut cr: *mut ecs_component_record_t,
) -> flecs_component_ptr_t {
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            54 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                54 as ::core::ffi::c_uint,
                b"flecs_component_ptr_t flecs_get_component_ptr(const ecs_world_t *, ecs_table_t *, int32_t, ecs_component_record_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if cr.is_null() {
        return flecs_component_ptr_t {
            ti: ::core::ptr::null::<ecs_type_info_t>(),
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        };
    }
    if (*cr).flags & (EcsIdSparse as ecs_flags32_t | EcsIdDontFragment as ecs_flags32_t) != 0 {
        let mut entity: ecs_entity_t = *ecs_table_entities(table).offset(row as isize);
        let mut ptr: *mut ::core::ffi::c_void =
            flecs_component_sparse_get(world, cr, table, entity);
        if !ptr.is_null() || (*table).flags & EcsTableHasDerived as ecs_flags32_t == 0 {
            return flecs_component_ptr_t {
                ti: (*cr).type_info,
                ptr: ptr,
            };
        }
    }
    let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, table);
    if tr.is_null() {
        return flecs_component_ptr_t {
            ti: ::core::ptr::null::<ecs_type_info_t>(),
            ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        };
    }
    if (*tr).column as ::core::ffi::c_int == -(1 as ::core::ffi::c_int)
        || (*cr).flags & EcsIdSparse as ecs_flags32_t != 0
    {
        tr = flecs_get_derived_record(world, table, tr, &raw mut cr);
        if tr.is_null() {
            return flecs_component_ptr_t {
                ti: ::core::ptr::null::<ecs_type_info_t>(),
                ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            };
        }
        if (*cr).flags & EcsIdSparse as ecs_flags32_t != 0 {
            let mut entity_0: ecs_entity_t = *ecs_table_entities(table).offset(row as isize);
            return flecs_component_ptr_t {
                ti: (*cr).type_info,
                ptr: flecs_component_sparse_get(world, cr, table, entity_0),
            };
        }
        if (*tr).column as ::core::ffi::c_int == -(1 as ::core::ffi::c_int) {
            return flecs_component_ptr_t {
                ti: ::core::ptr::null::<ecs_type_info_t>(),
                ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            };
        }
    }
    return flecs_table_get_component(table, (*tr).column as int32_t, row);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_get_component(
    mut world: *const ecs_world_t,
    mut table: *mut ecs_table_t,
    mut row: int32_t,
    mut cr: *mut ecs_component_record_t,
) -> *mut ::core::ffi::c_void {
    return flecs_get_component_ptr(world, table, row, cr).ptr;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_new_id(mut world: *const ecs_world_t) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            110 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                110 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_new_id(const ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637377 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_world_t_magic\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            110 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637377 as int32_t {
        } else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                110 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_new_id(const ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_check_exclusive_world_access_write(world);
    let mut unsafe_world: *mut ecs_world_t = world as uintptr_t as *mut ecs_world_t;
    if (*unsafe_world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"!(unsafe_world->flags & EcsWorldMultiThreaded)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            121 as int32_t,
            b"cannot create entities in multithreaded mode\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*unsafe_world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int == 0 {
        } else {
            __assert_fail(
                b"!(unsafe_world->flags & (1u << 7))\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                121 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_new_id(const ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_entity_index_new_id(&raw mut (*unsafe_world).store.entity_index) as ecs_entity_t;
}
unsafe extern "C" fn flecs_new_entity(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut r: *mut ecs_record_t,
    mut table: *mut ecs_table_t,
    mut diff: *mut ecs_table_diff_t,
    mut ctor: bool,
    mut evt_flags: ecs_flags32_t,
) -> *mut ecs_record_t {
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            135 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                135 as ::core::ffi::c_uint,
                b"ecs_record_t *flecs_new_entity(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, _Bool, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*r).table = &raw mut (*world).store.root;
    flecs_table_append(world, table, entity, ctor, true_0 != 0);
    let mut row: int32_t = ecs_table_count(table) - 1 as int32_t;
    (*r).table = table;
    (*r).row = row as uint32_t | (*r).row & !(0x7ffffff as uint32_t);
    if !(ecs_table_count(table) > row) {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_table_count(table) > row\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            142 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if ecs_table_count(table) > row {
        } else {
            __assert_fail(
                b"ecs_table_count(table) > row\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                142 as ::core::ffi::c_uint,
                b"ecs_record_t *flecs_new_entity(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, _Bool, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_actions_new(
        world,
        table,
        row,
        1 as int32_t,
        diff,
        evt_flags,
        true_0 != 0,
        if ctor as ::core::ffi::c_int != 0 {
            0 as ecs_id_t
        } else {
            EcsWildcard as ecs_id_t as ecs_id_t
        },
    );
    if !(table == (*r).table) {
        ecs_assert_log_(
            7 as int32_t,
            b"table == r->table\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            145 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if table == (*r).table {
        } else {
            __assert_fail(
                b"table == r->table\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                145 as ::core::ffi::c_uint,
                b"ecs_record_t *flecs_new_entity(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, _Bool, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return r;
}
unsafe extern "C" fn flecs_move_entity(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut record: *mut ecs_record_t,
    mut dst_table: *mut ecs_table_t,
    mut diff: *mut ecs_table_diff_t,
    mut emplace_id: ecs_id_t,
    mut evt_flags: ecs_flags32_t,
) {
    let mut src_table: *mut ecs_table_t = (*record).table;
    let mut src_row: int32_t = ((*record).row & 0x7ffffff as uint32_t) as int32_t;
    if src_table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"src_table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            162 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !src_table.is_null() {
        } else {
            __assert_fail(
                b"src_table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                162 as ::core::ffi::c_uint,
                b"void flecs_move_entity(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, ecs_id_t, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(src_table != dst_table) {
        ecs_assert_log_(
            7 as int32_t,
            b"src_table != dst_table\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            163 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if src_table != dst_table {
        } else {
            __assert_fail(
                b"src_table != dst_table\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                163 as ::core::ffi::c_uint,
                b"void flecs_move_entity(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, ecs_id_t, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*src_table).type_0.count >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"src_table->type.count >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            164 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*src_table).type_0.count >= 0 as int32_t {
        } else {
            __assert_fail(
                b"src_table->type.count >= 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                164 as ::core::ffi::c_uint,
                b"void flecs_move_entity(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, ecs_id_t, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(src_row >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"src_row >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            165 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if src_row >= 0 as int32_t {
        } else {
            __assert_fail(
                b"src_row >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                165 as ::core::ffi::c_uint,
                b"void flecs_move_entity(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, ecs_id_t, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(ecs_table_count(src_table) > src_row) {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_table_count(src_table) > src_row\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            166 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if ecs_table_count(src_table) > src_row {
        } else {
            __assert_fail(
                b"ecs_table_count(src_table) > src_row\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                166 as ::core::ffi::c_uint,
                b"void flecs_move_entity(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, ecs_id_t, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if record.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"record != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            167 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if !record.is_null() {
        } else {
            __assert_fail(
                b"record != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                167 as ::core::ffi::c_uint,
                b"void flecs_move_entity(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, ecs_id_t, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(record == flecs_entities_get(world, entity)) {
        ecs_assert_log_(
            7 as int32_t,
            b"record == flecs_entities_get(world, entity)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            169 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_5: {
        if record == flecs_entities_get(world, entity) {
        } else {
            __assert_fail(
                b"record == flecs_entities_get(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                169 as ::core::ffi::c_uint,
                b"void flecs_move_entity(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, ecs_id_t, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*record).table == src_table) {
        ecs_assert_log_(
            7 as int32_t,
            b"record->table == src_table\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            170 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_6: {
        if (*record).table == src_table {
        } else {
            __assert_fail(
                b"record->table == src_table\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                170 as ::core::ffi::c_uint,
                b"void flecs_move_entity(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, ecs_id_t, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_actions_move_remove(world, src_table, dst_table, src_row, 1 as int32_t, diff);
    src_row = ((*record).row & 0x7ffffff as uint32_t) as int32_t;
    let mut dst_row: int32_t = ecs_table_count(dst_table);
    flecs_table_append(world, dst_table, entity, false_0 != 0, false_0 != 0);
    flecs_table_move(
        world, entity, entity, dst_table, dst_row, src_table, src_row, emplace_id,
    );
    (*record).table = dst_table;
    (*record).row = dst_row as uint32_t | (*record).row & !(0x7ffffff as uint32_t);
    flecs_table_delete(world, src_table, src_row, false_0 != 0);
    flecs_actions_move_add(
        world,
        dst_table,
        src_table,
        dst_row,
        1 as int32_t,
        diff,
        evt_flags,
        true_0 != 0,
        emplace_id,
    );
    if (*diff).added.count == 0 && (*record).row & EcsEntityIsTraversable as uint32_t != 0 {
        flecs_emit_propagate_invalidate(world, dst_table, dst_row, 1 as int32_t);
    }
    if (*record).row & EcsEntityIsBase as uint32_t != 0 {
        flecs_table_clear_edges_for_base(world, entity);
    }
    if !((*record).table == dst_table) {
        ecs_assert_log_(
            7 as int32_t,
            b"record->table == dst_table\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            206 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_7: {
        if (*record).table == dst_table {
        } else {
            __assert_fail(
                b"record->table == dst_table\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                206 as ::core::ffi::c_uint,
                b"void flecs_move_entity(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, ecs_id_t, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_commit(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut record: *mut ecs_record_t,
    mut dst_table: *mut ecs_table_t,
    mut diff: *mut ecs_table_diff_t,
    mut emplace_id: ecs_id_t,
    mut evt_flags: ecs_flags32_t,
) {
    if (*world).flags & (1 as ecs_flags32_t) << 1 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"!(world->flags & EcsWorldReadonly)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            218 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*world).flags & (1 as ecs_flags32_t) << 1 as ::core::ffi::c_int == 0 {
        } else {
            __assert_fail(
                b"!(world->flags & (1u << 1))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                218 as ::core::ffi::c_uint,
                b"void flecs_commit(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, ecs_id_t, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if record.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"record != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            222 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !record.is_null() {
        } else {
            __assert_fail(
                b"record != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                222 as ::core::ffi::c_uint,
                b"void flecs_commit(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, ecs_id_t, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut src_table: *mut ecs_table_t = (*record).table;
    let mut is_trav: ::core::ffi::c_int =
        ((*record).row & EcsEntityIsTraversable as uint32_t != 0 as uint32_t) as ::core::ffi::c_int;
    if src_table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"src_table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            226 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !src_table.is_null() {
        } else {
            __assert_fail(
                b"src_table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                226 as ::core::ffi::c_uint,
                b"void flecs_commit(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, ecs_id_t, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if src_table == dst_table {
        if (*diff).added_flags & EcsTableEdgeDontFragment as ecs_flags32_t != 0 {
            flecs_actions_move_add(
                world,
                src_table,
                src_table,
                ((*record).row & 0x7ffffff as uint32_t) as int32_t,
                1 as int32_t,
                diff,
                evt_flags,
                true_0 != 0,
                emplace_id,
            );
        }
        if (*diff).removed_flags & EcsTableEdgeDontFragment as ecs_flags32_t != 0 {
            flecs_actions_move_remove(
                world,
                src_table,
                src_table,
                ((*record).row & 0x7ffffff as uint32_t) as int32_t,
                1 as int32_t,
                diff,
            );
        }
        return;
    }
    if dst_table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"dst_table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            246 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !dst_table.is_null() {
        } else {
            __assert_fail(
                b"dst_table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                246 as ::core::ffi::c_uint,
                b"void flecs_commit(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_table_t *, ecs_table_diff_t *, ecs_id_t, ecs_flags32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_table_traversable_add(dst_table, is_trav as int32_t);
    flecs_move_entity(
        world, entity, record, dst_table, diff, emplace_id, evt_flags,
    );
    flecs_table_traversable_add(src_table, -(is_trav as int32_t));
}
#[no_mangle]
pub unsafe extern "C" fn flecs_bulk_new(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut entities: *const ecs_entity_t,
    mut component_ids: *mut ecs_type_t,
    mut count: int32_t,
    mut component_data: *mut *mut ::core::ffi::c_void,
    mut is_move: bool,
    mut row_out: *mut int32_t,
    mut diff: *mut ecs_table_diff_t,
) -> *const ecs_entity_t {
    let mut sparse_count: int32_t = 0 as int32_t;
    if entities.is_null() {
        sparse_count = flecs_entity_index_count(&raw mut (*world).store.entity_index);
        entities = flecs_entity_index_new_ids(&raw mut (*world).store.entity_index, count);
    }
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            277 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                277 as ::core::ffi::c_uint,
                b"const ecs_entity_t *flecs_bulk_new(ecs_world_t *, ecs_table_t *, const ecs_entity_t *, ecs_type_t *, int32_t, void **, _Bool, int32_t *, ecs_table_diff_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_commands_begin(
        world,
        *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
    );
    let mut row: int32_t = flecs_table_appendn(world, table, count, entities);
    let mut type_0: ecs_type_t = (*table).type_0;
    if type_0.count == 0 && component_data.is_null() {
        flecs_commands_end(
            world,
            *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
        );
        return entities;
    }
    let mut component_array: ecs_type_t = ecs_type_t {
        array: ::core::ptr::null_mut::<ecs_id_t>(),
        count: 0,
    };
    if component_ids.is_null() {
        component_ids = &raw mut component_array;
        component_array.array = type_0.array;
        component_array.count = type_0.count;
    }
    flecs_actions_move_add(
        world,
        table,
        ::core::ptr::null_mut::<ecs_table_t>(),
        row,
        count,
        diff,
        if component_data.is_null() {
            0 as ecs_flags32_t
        } else {
            EcsEventNoOnSet as ecs_flags32_t
        },
        true_0 != 0,
        0 as ecs_id_t,
    );
    if !component_data.is_null() {
        let mut c_i: int32_t = 0;
        c_i = 0 as ::core::ffi::c_int as int32_t;
        while c_i < (*component_ids).count {
            let mut src_ptr: *mut ::core::ffi::c_void = *component_data.offset(c_i as isize);
            if !src_ptr.is_null() {
                let mut id: ecs_entity_t =
                    *(*component_ids).array.offset(c_i as isize) as ecs_entity_t as ecs_entity_t;
                let mut cr: *mut ecs_component_record_t =
                    flecs_components_get(world, id as ecs_id_t as ecs_id_t);
                if cr.is_null() {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        310 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_0: {
                    if !cr.is_null() {
                    } else {
                        __assert_fail(
                            b"cr != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            310 as ::core::ffi::c_uint,
                            b"const ecs_entity_t *flecs_bulk_new(ecs_world_t *, ecs_table_t *, const ecs_entity_t *, ecs_type_t *, int32_t, void **, _Bool, int32_t *, ecs_table_diff_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                let mut ti: *const ecs_type_info_t = (*cr).type_info;
                if ti.is_null() {
                    if ti.is_null() {
                        ecs_assert_log_(
                            2 as int32_t,
                            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            316 as int32_t,
                            b"component '%s' passed to bulk_new() at index %d is a tag/zero sized\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            flecs_errstr(ecs_id_str(world, id as ecs_id_t as ecs_id_t)),
                            c_i,
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_1: {
                        if !ti.is_null() {
                        } else {
                            __assert_fail(
                                b"ti != ((void*)0)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                316 as ::core::ffi::c_uint,
                                b"const ecs_entity_t *flecs_bulk_new(ecs_world_t *, ecs_table_t *, const ecs_entity_t *, ecs_type_t *, int32_t, void **, _Bool, int32_t *, ecs_table_diff_t *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                }
                let mut size: int32_t = (*ti).size as int32_t as int32_t;
                let mut ptr: *mut ::core::ffi::c_void =
                    ::core::ptr::null_mut::<::core::ffi::c_void>();
                if (*cr).flags & EcsIdSparse as ecs_flags32_t != 0 {
                    let mut e: int32_t = 0;
                    e = 0 as ::core::ffi::c_int as int32_t;
                    while e < count {
                        ptr = flecs_component_sparse_get(
                            world,
                            cr,
                            table,
                            *entities.offset(e as isize),
                        );
                        ecs_table_lock(world, table);
                        if is_move {
                            flecs_type_info_move(ptr, src_ptr, 1 as int32_t, ti);
                        } else {
                            flecs_type_info_copy(ptr, src_ptr, 1 as int32_t, ti);
                        }
                        ecs_table_unlock(world, table);
                        flecs_notify_on_set(
                            world,
                            table,
                            row + e,
                            id as ecs_id_t as ecs_id_t,
                            true_0 != 0,
                            ptr,
                        );
                        src_ptr = (src_ptr as uintptr_t).wrapping_add(size as uintptr_t)
                            as *mut ::core::ffi::c_void;
                        e += 1;
                    }
                } else {
                    let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, table);
                    if tr.is_null() {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"tr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            344 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_2: {
                        if !tr.is_null() {
                        } else {
                            __assert_fail(
                                b"tr != ((void*)0)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                344 as ::core::ffi::c_uint,
                                b"const ecs_entity_t *flecs_bulk_new(ecs_world_t *, ecs_table_t *, const ecs_entity_t *, ecs_type_t *, int32_t, void **, _Bool, int32_t *, ecs_table_diff_t *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    if !((*tr).column as ::core::ffi::c_int != -(1 as ::core::ffi::c_int)) {
                        ecs_assert_log_(
                            2 as int32_t,
                            b"tr->column != -1\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            348 as int32_t,
                            b"component '%s' passed to bulk_new() at index %d is a tag/zero sized\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            flecs_errstr(ecs_id_str(world, id as ecs_id_t as ecs_id_t)),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_3: {
                        if (*tr).column as ::core::ffi::c_int != -(1 as ::core::ffi::c_int) {
                        } else {
                            __assert_fail(
                                b"tr->column != -1\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                348 as ::core::ffi::c_uint,
                                b"const ecs_entity_t *flecs_bulk_new(ecs_world_t *, ecs_table_t *, const ecs_entity_t *, ecs_type_t *, int32_t, void **, _Bool, int32_t *, ecs_table_diff_t *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    if !((*tr).count as ::core::ffi::c_int == 1 as ::core::ffi::c_int) {
                        ecs_assert_log_(
                            2 as int32_t,
                            b"tr->count == 1\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            352 as int32_t,
                            b"component passed to bulk_new() at index %d is invalid/a wildcard\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            flecs_errstr(ecs_id_str(world, id as ecs_id_t as ecs_id_t)),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_4: {
                        if (*tr).count as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
                        } else {
                            __assert_fail(
                                b"tr->count == 1\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                352 as ::core::ffi::c_uint,
                                b"const ecs_entity_t *flecs_bulk_new(ecs_world_t *, ecs_table_t *, const ecs_entity_t *, ecs_type_t *, int32_t, void **, _Bool, int32_t *, ecs_table_diff_t *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    let mut index: int32_t = (*tr).column as int32_t;
                    let mut column: *mut ecs_column_t =
                        (*table).data.columns.offset(index as isize) as *mut ecs_column_t;
                    if !(size != 0 as int32_t) {
                        ecs_assert_log_(
                            7 as int32_t,
                            b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            356 as int32_t,
                            ::core::ptr::null::<::core::ffi::c_char>(),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label_5: {
                        if size != 0 as int32_t {
                        } else {
                            __assert_fail(
                                b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                356 as ::core::ffi::c_uint,
                                b"const ecs_entity_t *flecs_bulk_new(ecs_world_t *, ecs_table_t *, const ecs_entity_t *, ecs_type_t *, int32_t, void **, _Bool, int32_t *, ecs_table_diff_t *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    ptr = ((*column).data as uintptr_t).wrapping_add((size * row) as uintptr_t)
                        as *mut ::core::ffi::c_void;
                    ecs_table_lock(world, table);
                    if is_move {
                        flecs_type_info_move(ptr, src_ptr, count, ti);
                    } else {
                        flecs_type_info_copy(ptr, src_ptr, count, ti);
                    }
                    ecs_table_unlock(world, table);
                }
            }
            c_i += 1;
        }
        let mut j: int32_t = 0;
        let mut storage_count: int32_t = (*table).column_count as int32_t;
        j = 0 as ::core::ffi::c_int as int32_t;
        while j < storage_count {
            let mut component: ecs_id_t = flecs_column_id(table, j);
            let mut set_type: ecs_type_t = ecs_type_t {
                array: &raw mut component,
                count: 1 as int32_t,
            };
            flecs_notify_on_set_ids(world, table, row, count, &raw mut set_type);
            j += 1;
        }
    }
    flecs_commands_end(
        world,
        *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
    );
    if !row_out.is_null() {
        *row_out = row;
    }
    if sparse_count != 0 {
        entities =
            flecs_entity_index_ids(&raw mut (*world).store.entity_index) as *const ecs_entity_t;
        return entities.offset(sparse_count as isize) as *const ecs_entity_t;
    } else {
        return entities;
    };
}
unsafe extern "C" fn flecs_add_id_w_record(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut record: *mut ecs_record_t,
    mut component: ecs_id_t,
    mut emplace_id: ecs_id_t,
) {
    if record.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"record != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            402 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !record.is_null() {
        } else {
            __assert_fail(
                b"record != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                402 as ::core::ffi::c_uint,
                b"void flecs_add_id_w_record(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_id_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut src_table: *mut ecs_table_t = (*record).table;
    let mut diff: ecs_table_diff_t = ecs_table_diff_t {
        added: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    let mut dst_table: *mut ecs_table_t =
        flecs_table_traverse_add(world, src_table, &raw mut component, &raw mut diff);
    let mut stage: *mut ecs_stage_t = *(*world).stages.offset(0 as ::core::ffi::c_int as isize);
    let mut ensure_add: *const ecs_stage_ensure_t = (*stage).ensure_add;
    let mut ensure_add_type: ecs_stage_ensure_t = ecs_stage_ensure_t {
        entity: entity,
        ids: ecs_type_t {
            array: &raw mut component,
            count: 1 as int32_t,
        },
    };
    (*stage).ensure_add = &raw mut ensure_add_type;
    flecs_commit(
        world,
        entity,
        record,
        dst_table,
        &raw mut diff,
        emplace_id,
        EcsEventNoOnSet as ecs_flags32_t,
    );
    (*stage).ensure_add = ensure_add;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_add_id_now(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) {
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            427 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                427 as ::core::ffi::c_uint,
                b"void flecs_add_id_now(ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut diff: ecs_table_diff_t = ecs_table_diff_t {
        added: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    let mut src_table: *mut ecs_table_t = (*r).table;
    let mut dst_table: *mut ecs_table_t =
        flecs_table_traverse_add(world, src_table, &raw mut component, &raw mut diff);
    flecs_commit(
        world,
        entity,
        r,
        dst_table,
        &raw mut diff,
        0 as ecs_id_t,
        0 as ecs_flags32_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_add_id(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) {
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if flecs_defer_add(stage, deferred, entity, component) {
        return;
    }
    flecs_add_id_now(world, entity, component);
    flecs_commands_end(world, stage);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_remove_id_now(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) {
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            458 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                458 as ::core::ffi::c_uint,
                b"void flecs_remove_id_now(ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut src_table: *mut ecs_table_t = (*r).table;
    let mut diff: ecs_table_diff_t = ecs_table_diff_t {
        added: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    let mut dst_table: *mut ecs_table_t =
        flecs_table_traverse_remove(world, src_table, &raw mut component, &raw mut diff);
    flecs_commit(
        world,
        entity,
        r,
        dst_table,
        &raw mut diff,
        0 as ecs_id_t,
        0 as ecs_flags32_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_remove_id(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) {
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if flecs_defer_remove(stage, deferred, entity, component) {
        return;
    }
    flecs_remove_id_now(world, entity, component);
    flecs_commands_end(world, stage);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_add_ids(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut ids: *const ecs_id_t,
    mut count: int32_t,
) {
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    let mut diff: ecs_table_diff_builder_t = ecs_table_diff_builder_t {
        added: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        removed: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    flecs_table_diff_builder_init(world, &raw mut diff);
    let mut table: *mut ecs_table_t = ecs_get_table(world, entity);
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut component: ecs_id_t = *ids.offset(i as isize);
        table = flecs_find_table_add(world, table, component, &raw mut diff);
        i += 1;
    }
    let mut table_diff: ecs_table_diff_t = ecs_table_diff_t {
        added: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    flecs_table_diff_build_noalloc(&raw mut diff, &raw mut table_diff);
    flecs_commands_begin(world, flecs_stage_from_readonly_world(world));
    flecs_commit(
        world,
        entity,
        r,
        table,
        &raw mut table_diff,
        0 as ecs_id_t,
        0 as ecs_flags32_t,
    );
    flecs_commands_end(world, flecs_stage_from_readonly_world(world));
    flecs_table_diff_builder_fini(world, &raw mut diff);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_ensure(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
    mut r: *mut ecs_record_t,
    mut size: ecs_size_t,
) -> flecs_component_ptr_t {
    let mut dst: flecs_component_ptr_t = flecs_component_ptr_t {
        ti: ::core::ptr::null::<ecs_type_info_t>(),
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            516 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                516 as ::core::ffi::c_uint,
                b"flecs_component_ptr_t flecs_ensure(ecs_world_t *, ecs_entity_t, ecs_id_t, ecs_record_t *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637377 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_world_t_magic\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            516 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637377 as int32_t {
        } else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                516 as ::core::ffi::c_uint,
                b"flecs_component_ptr_t flecs_ensure(ecs_world_t *, ecs_entity_t, ecs_id_t, ecs_record_t *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            517 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                517 as ::core::ffi::c_uint,
                b"flecs_component_ptr_t flecs_ensure(ecs_world_t *, ecs_entity_t, ecs_id_t, ecs_record_t *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut cr: *mut ecs_component_record_t = ::core::ptr::null_mut::<ecs_component_record_t>();
    let mut table: *mut ecs_table_t = (*r).table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            521 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                521 as ::core::ffi::c_uint,
                b"flecs_component_ptr_t flecs_ensure(ecs_world_t *, ecs_entity_t, ecs_id_t, ecs_record_t *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if component < FLECS_HI_COMPONENT_ID as ecs_id_t {
        let mut column_index: int16_t = *(*table).component_map.offset(component as isize);
        if column_index as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
            let mut column: *mut ecs_column_t = (*table)
                .data
                .columns
                .offset((column_index as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as isize)
                as *mut ecs_column_t;
            if !((*(*column).ti).size == size) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"column->ti->size == size\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    527 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_3: {
                if (*(*column).ti).size == size {
                } else {
                    __assert_fail(
                        b"column->ti->size == size\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        527 as ::core::ffi::c_uint,
                        b"flecs_component_ptr_t flecs_ensure(ecs_world_t *, ecs_entity_t, ecs_id_t, ecs_record_t *, ecs_size_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            dst.ptr = ((*column).data as uintptr_t).wrapping_add(
                (size * ((*r).row & 0x7ffffff as uint32_t) as ecs_size_t) as uintptr_t,
            ) as *mut ::core::ffi::c_void;
            dst.ti = (*column).ti;
            return dst;
        } else if (column_index as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
            column_index = flecs_ito_(
                ::core::mem::size_of::<int16_t>() as size_t,
                flecs_signed_int16_t__ != 0,
                (-(column_index as ::core::ffi::c_int) - 1 as ::core::ffi::c_int)
                    < 0 as ::core::ffi::c_int,
                (-(column_index as ::core::ffi::c_int) - 1 as ::core::ffi::c_int) as uint64_t,
                b"illegal conversion from value (-column_index - 1) to type int16_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as int16_t;
            let mut tr: *const ecs_table_record_t =
                (*(*table).__0).records.offset(column_index as isize) as *mut ecs_table_record_t;
            cr = (*tr).hdr.cr as *mut ecs_component_record_t;
            if (*cr).flags & EcsIdSparse as ecs_flags32_t != 0 {
                dst.ptr = flecs_component_sparse_get(world, cr, (*r).table, entity);
                dst.ti = (*cr).type_info;
                if !((*dst.ti).size == size) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"dst.ti->size == size\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        539 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_4: {
                    if (*dst.ti).size == size {
                    } else {
                        __assert_fail(
                            b"dst.ti->size == size\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            539 as ::core::ffi::c_uint,
                            b"flecs_component_ptr_t flecs_ensure(ecs_world_t *, ecs_entity_t, ecs_id_t, ecs_record_t *, ecs_size_t)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                return dst;
            }
        }
    } else {
        cr = flecs_components_get(world, component);
        dst = flecs_get_component_ptr(
            world,
            table,
            ((*r).row & 0x7ffffff as uint32_t) as int32_t,
            cr,
        );
        if !dst.ptr.is_null() && (*table).flags & EcsTableHasDerived as ecs_flags32_t != 0 {
            let mut tr_0: *const ecs_table_record_t = flecs_component_get_table(cr, table);
            if !tr_0.is_null()
                && tr_0.offset_from((*(*table).__0).records) as ::core::ffi::c_long
                    >= (*(*table).__0).inherited_start as ::core::ffi::c_long
            {
                dst.ptr = NULL;
            }
        }
        if !dst.ptr.is_null() {
            if !((*dst.ti).size == size) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"dst.ti->size == size\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    558 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_5: {
                if (*dst.ti).size == size {
                } else {
                    __assert_fail(
                        b"dst.ti->size == size\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        558 as ::core::ffi::c_uint,
                        b"flecs_component_ptr_t flecs_ensure(ecs_world_t *, ecs_entity_t, ecs_id_t, ecs_record_t *, ecs_size_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            return dst;
        }
    }
    flecs_add_id_w_record(world, entity, r, component, 0 as ecs_id_t);
    flecs_commands_end(
        world,
        *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
    );
    flecs_commands_begin(
        world,
        *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
    );
    if cr.is_null() {
        cr = flecs_components_get(world, component);
        if cr.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                572 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_6: {
            if !cr.is_null() {
            } else {
                __assert_fail(
                    b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    572 as ::core::ffi::c_uint,
                    b"flecs_component_ptr_t flecs_ensure(ecs_world_t *, ecs_entity_t, ecs_id_t, ecs_record_t *, ecs_size_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    if (*r).table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r->table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            575 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_7: {
        if !(*r).table.is_null() {
        } else {
            __assert_fail(
                b"r->table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                575 as ::core::ffi::c_uint,
                b"flecs_component_ptr_t flecs_ensure(ecs_world_t *, ecs_entity_t, ecs_id_t, ecs_record_t *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_get_component_ptr(
        world,
        (*r).table,
        ((*r).row & 0x7ffffff as uint32_t) as int32_t,
        cr,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_get_mut(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut id: ecs_entity_t,
    mut r: *mut ecs_record_t,
    mut size: ecs_size_t,
) -> flecs_component_ptr_t {
    if world.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            587 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                587 as ::core::ffi::c_uint,
                b"flecs_component_ptr_t flecs_get_mut(const ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_record_t *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            588 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                588 as ::core::ffi::c_uint,
                b"flecs_component_ptr_t flecs_get_mut(const ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_record_t *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size != 0 as ecs_size_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            589 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if size != 0 as ecs_size_t {
        } else {
            __assert_fail(
                b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                589 as ::core::ffi::c_uint,
                b"flecs_component_ptr_t flecs_get_mut(const ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_record_t *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    flecs_check_exclusive_world_access_write(world);
    let mut result: flecs_component_ptr_t = flecs_component_ptr_t {
        ti: ::core::ptr::null::<ecs_type_info_t>(),
        ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    if id < FLECS_HI_COMPONENT_ID as ecs_entity_t {
        if (*world).non_trivial_lookup[id as usize] == 0 {
            let mut table: *mut ecs_table_t = (*r).table;
            if table.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    601 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_2: {
                if !table.is_null() {
                } else {
                    __assert_fail(
                        b"table != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        601 as ::core::ffi::c_uint,
                        b"flecs_component_ptr_t flecs_get_mut(const ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_record_t *, ecs_size_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if (*table).component_map.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"table->component_map != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    602 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_3: {
                if !(*table).component_map.is_null() {
                } else {
                    __assert_fail(
                        b"table->component_map != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        602 as ::core::ffi::c_uint,
                        b"flecs_component_ptr_t flecs_get_mut(const ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_record_t *, ecs_size_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut column_index: int16_t = *(*table).component_map.offset(id as isize);
            if column_index as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
                let mut column: *mut ecs_column_t =
                    (*table).data.columns.offset(
                        (column_index as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as isize,
                    ) as *mut ecs_column_t;
                if !((*(*column).ti).size == size) {
                    ecs_assert_log_(
                        2 as int32_t,
                        b"column->ti->size == size\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        607 as int32_t,
                        b"invalid component size\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_4: {
                    if (*(*column).ti).size == size {
                    } else {
                        __assert_fail(
                            b"column->ti->size == size\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            607 as ::core::ffi::c_uint,
                            b"flecs_component_ptr_t flecs_get_mut(const ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_record_t *, ecs_size_t)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                result.ptr = ((*column).data as uintptr_t).wrapping_add(
                    (size * ((*r).row & 0x7ffffff as uint32_t) as ecs_size_t) as uintptr_t,
                ) as *mut ::core::ffi::c_void;
                result.ti = (*column).ti;
                return result;
            } else {
                return flecs_component_ptr_t {
                    ti: ::core::ptr::null::<ecs_type_info_t>(),
                    ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                };
            }
        }
    }
    let mut cr: *mut ecs_component_record_t =
        flecs_components_get(world, id as ecs_id_t as ecs_id_t);
    let mut row: int32_t = ((*r).row & 0x7ffffff as uint32_t) as int32_t;
    return flecs_get_component_ptr(world, (*r).table, row, cr);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_record_add_flag(mut record: *mut ecs_record_t, mut flag: uint32_t) {
    if flag == EcsEntityIsTraversable as uint32_t {
        if (*record).row & flag == 0 {
            let mut table: *mut ecs_table_t = (*record).table;
            if table.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    632 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if !table.is_null() {
                } else {
                    __assert_fail(
                        b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        632 as ::core::ffi::c_uint,
                        b"void flecs_record_add_flag(ecs_record_t *, uint32_t)\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            };
            flecs_table_traversable_add(table, 1 as int32_t);
        }
    }
    (*record).row |= flag;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_add_flag(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut flag: uint32_t,
) {
    let mut record: *mut ecs_record_t = flecs_entity_index_get_any(
        &raw mut (*world).store.entity_index,
        entity as uint64_t as uint64_t,
    );
    if record.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"record != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            646 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !record.is_null() {
        } else {
            __assert_fail(
                b"record != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                646 as ::core::ffi::c_uint,
                b"void flecs_add_flag(ecs_world_t *, ecs_entity_t, uint32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_record_add_flag(record, flag);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_add_to_root_table(mut world: *mut ecs_world_t, mut e: ecs_entity_t) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            654 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                654 as ::core::ffi::c_uint,
                b"void flecs_add_to_root_table(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637377 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_world_t_magic\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            654 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637377 as int32_t {
        } else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                654 as ::core::ffi::c_uint,
                b"void flecs_add_to_root_table(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"!(world->flags & EcsWorldMultiThreaded)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            657 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int == 0 {
        } else {
            __assert_fail(
                b"!(world->flags & (1u << 7))\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                657 as ::core::ffi::c_uint,
                b"void flecs_add_to_root_table(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut r: *mut ecs_record_t = flecs_entities_get(world, e);
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            660 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                660 as ::core::ffi::c_uint,
                b"void flecs_add_to_root_table(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*r).table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r->table == NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            661 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*r).table.is_null() {
        } else {
            __assert_fail(
                b"r->table == ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                661 as ::core::ffi::c_uint,
                b"void flecs_add_to_root_table(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut row: int32_t = ecs_table_count(&raw mut (*world).store.root);
    flecs_table_append(
        world,
        &raw mut (*world).store.root,
        e,
        false_0 != 0,
        false_0 != 0,
    );
    (*r).table = &raw mut (*world).store.root;
    (*r).row = row as uint32_t | (*r).row & !(0x7ffffff as uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_entity_invalid_reason(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> *const ::core::ffi::c_char {
    if entity == 0 {
        return b"entity id cannot be 0\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if entity & ECS_PAIR as ecs_entity_t as ecs_entity_t != 0 {
        return b"cannot use a pair as an entity\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if entity as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK != 0 {
        return b"entity id contains flag bits (TOGGLE or AUTO_OVERRIDE)\0" as *const u8
            as *const ::core::ffi::c_char;
    }
    if entity & !(0xff00ffffffffffff as ecs_entity_t) != 0 {
        return b"entity id is not a valid bit pattern for an entity\0" as *const u8
            as *const ::core::ffi::c_char;
    }
    if !ecs_is_alive(world, entity) {
        return b"entity is not alive\0" as *const u8 as *const ::core::ffi::c_char;
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_new(mut world: *mut ecs_world_t) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            704 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                704 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new(ecs_world_t *)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_stage_from_world(&raw mut world);
    let mut e: ecs_entity_t = flecs_new_id(world);
    flecs_add_to_root_table(world, e);
    return e;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_new_low_id(mut world: *mut ecs_world_t) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            717 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                717 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_low_id(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"!(world->flags & EcsWorldMultiThreaded)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            719 as int32_t,
            b"cannot create entities in multithreaded mode\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int == 0 {
        } else {
            __assert_fail(
                b"!(world->flags & (1u << 7))\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                719 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_low_id(ecs_world_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_stage_from_world(&raw mut world);
    flecs_check_exclusive_world_access_write(world);
    let mut e: ecs_entity_t = 0 as ecs_entity_t;
    if (*world).info.last_component_id < FLECS_HI_COMPONENT_ID as ecs_entity_t {
        loop {
            let fresh0 = (*world).info.last_component_id;
            (*world).info.last_component_id = (*world).info.last_component_id.wrapping_add(1);
            e = fresh0;
            if !(ecs_exists(world, e) as ::core::ffi::c_int != 0
                && e <= FLECS_HI_COMPONENT_ID as ecs_entity_t)
            {
                break;
            }
        }
    }
    if e == 0 || e >= FLECS_HI_COMPONENT_ID as ecs_entity_t {
        e = ecs_new(world);
    } else {
        flecs_entity_index_ensure(
            &raw mut (*world).store.entity_index,
            e as uint64_t as uint64_t,
        );
        flecs_add_to_root_table(world, e);
    }
    return e;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_new_w_table(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            749 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                749 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_table(ecs_world_t *, ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if table.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            750 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                750 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_table(ecs_world_t *, ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    let mut entity: ecs_entity_t = flecs_new_id(world);
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    let mut flags: ecs_flags32_t = (*table).flags & EcsTableAddEdgeFlags as ecs_flags32_t;
    if (*table).flags & EcsTableHasIsA as ecs_flags32_t != 0 {
        flags = (flags as ::core::ffi::c_uint | EcsTableHasOnAdd) as ecs_flags32_t;
    }
    let mut table_diff: ecs_table_diff_t = ecs_table_diff_t {
        added: (*table).type_0,
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: flags,
        removed_flags: 0,
    };
    flecs_commands_begin(world, stage);
    flecs_new_entity(
        world,
        entity,
        r,
        table,
        &raw mut table_diff,
        true_0 != 0,
        0 as ecs_flags32_t,
    );
    flecs_commands_end(world, stage);
    return entity;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_new_w_id(
    mut world: *mut ecs_world_t,
    mut component: ecs_id_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            780 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                780 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_id(ecs_world_t *, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            784 as int32_t,
            b"invalid component '%s' passed to new_w(): %s\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            flecs_id_invalid_reason(world, component),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if ecs_id_is_valid(world, component) {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                784 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_id(ecs_world_t *, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if flecs_defer_cmd(stage, deferred) {
        let mut e: ecs_entity_t = ecs_new(world);
        ecs_add_id(stage as *mut ecs_world_t, e, component);
        return e;
    }
    let mut table_diff: ecs_table_diff_t = ecs_table_diff_t {
        added: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    let mut table: *mut ecs_table_t = flecs_table_traverse_add(
        world,
        &raw mut (*world).store.root,
        &raw mut component,
        &raw mut table_diff,
    );
    let mut entity: ecs_entity_t = flecs_new_id(world);
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    flecs_new_entity(
        world,
        entity,
        r,
        table,
        &raw mut table_diff,
        true_0 != 0,
        0 as ecs_flags32_t,
    );
    flecs_commands_end(world, stage);
    return entity;
}
unsafe extern "C" fn flecs_copy_id(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut r: *mut ecs_record_t,
    mut component: ecs_id_t,
    mut size: size_t,
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *const ::core::ffi::c_void,
    mut ti: *const ecs_type_info_t,
) {
    if dst_ptr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"dst_ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            820 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !dst_ptr.is_null() {
        } else {
            __assert_fail(
                b"dst_ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                820 as ::core::ffi::c_uint,
                b"void flecs_copy_id(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_id_t, size_t, void *, const void *, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if src_ptr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"src_ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            821 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !src_ptr.is_null() {
        } else {
            __assert_fail(
                b"src_ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                821 as ::core::ffi::c_uint,
                b"void flecs_copy_id(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_id_t, size_t, void *, const void *, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*ti).hooks.on_replace.is_some() {
        flecs_invoke_replace_hook(world, (*r).table, entity, component, dst_ptr, src_ptr, ti);
    }
    ecs_table_lock(world, (*r).table);
    flecs_type_info_copy(dst_ptr, src_ptr, 1 as int32_t, ti);
    ecs_table_unlock(world, (*r).table);
    flecs_table_mark_dirty(world, (*r).table, component as ecs_entity_t as ecs_entity_t);
    let mut table: *mut ecs_table_t = (*r).table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            836 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                836 as ::core::ffi::c_uint,
                b"void flecs_copy_id(ecs_world_t *, ecs_entity_t, ecs_record_t *, ecs_id_t, size_t, void *, const void *, const ecs_type_info_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_notify_on_set(
        world,
        table,
        ((*r).row & 0x7ffffff as uint32_t) as int32_t,
        component,
        true_0 != 0,
        dst_ptr,
    );
}
unsafe extern "C" fn flecs_entity_init_name(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
    mut desc: *const ecs_entity_desc_t,
    mut scope: ecs_entity_t,
    mut new_entity: bool,
    mut name_assigned: bool,
) -> ::core::ffi::c_int {
    let mut deferred: bool = ecs_is_stage(world);
    let mut symbol: *const ::core::ffi::c_char = (*desc).symbol;
    if !symbol.is_null()
        && (deferred as ::core::ffi::c_int != 0
            || *symbol.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0)
    {
        let mut existing: *const ::core::ffi::c_char = ecs_get_symbol(world, entity);
        if !deferred && !existing.is_null() {
            if strcmp(symbol, existing) != 0 {
                ecs_assert_log_(
                    20 as int32_t,
                    b"!ecs_os_strcmp(symbol, existing)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    858 as int32_t,
                    b"entity symbol inconsistent: %s (provided) vs. %s (existing)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    symbol,
                    existing,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if strcmp(symbol, existing) == 0 {
                } else {
                    __assert_fail(
                        b"!strcmp(symbol, existing)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        858 as ::core::ffi::c_uint,
                        b"int flecs_entity_init_name(ecs_world_t *, ecs_entity_t, const char *, const ecs_entity_desc_t *, ecs_entity_t, _Bool, _Bool)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
        } else if existing.is_null() || strcmp(existing, symbol) != 0 {
            if deferred as ::core::ffi::c_int != 0 && ecs_get_stage_count(world) <= 1 as int32_t {
                let mut state: ecs_suspend_readonly_state_t = ecs_suspend_readonly_state_t {
                    is_readonly: false,
                    scope: 0,
                };
                let mut real_world: *mut ecs_world_t =
                    flecs_suspend_readonly(world, &raw mut state);
                ecs_set_symbol(world, entity, symbol);
                flecs_resume_readonly(real_world, &raw mut state);
            } else {
                ecs_set_symbol(world, entity, symbol);
            }
        }
    }
    if !name.is_null() && !name_assigned {
        if ecs_add_path_w_sep(world, entity, scope, name, (*desc).sep, (*desc).root_sep) == 0
            && !deferred
            && *name.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '#' as i32
        {
            return -(1 as ::core::ffi::c_int);
        }
    } else if new_entity as ::core::ffi::c_int != 0 && scope != 0 {
        ecs_add_id(
            world,
            entity,
            ECS_PAIR
                | ((EcsChildOf as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(scope as uint32_t as ecs_id_t),
        );
    }
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_entity_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_entity_desc_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            888 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                888 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_entity_init(ecs_world_t *, const ecs_entity_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            889 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !desc.is_null() {
        } else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                889 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_entity_init(ecs_world_t *, const ecs_entity_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc)._canary == 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            891 as int32_t,
            b"ecs_entity_desc_t is uninitialized, initialize to {0} before using\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*desc)._canary == 0 as int32_t {
        } else {
            __assert_fail(
                b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                891 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_entity_init(ecs_world_t *, const ecs_entity_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    let mut scope: ecs_entity_t = (*stage).scope;
    let mut result: ecs_entity_t = (*desc).id;
    let mut name: *const ::core::ffi::c_char = (*desc).name;
    let mut sep: *const ::core::ffi::c_char = (*desc).sep;
    if sep.is_null() {
        sep = b".\0" as *const u8 as *const ::core::ffi::c_char;
    }
    if !name.is_null() {
        if *name.offset(0 as ::core::ffi::c_int as isize) == 0 {
            name = ::core::ptr::null::<::core::ffi::c_char>();
        } else if flecs_name_is_id(name) {
            let mut id: ecs_entity_t = flecs_name_to_id(name);
            if id == 0 {
                return 0 as ecs_entity_t;
            }
            if result != 0 && id != result {
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    916 as int32_t,
                    b"the '#xxx' string provided to ecs_entity_desc_t::name does not match the id provided to ecs_entity_desc_t::id\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                return 0 as ecs_entity_t;
            }
            name = ::core::ptr::null::<::core::ffi::c_char>();
            result = id;
        }
    }
    let mut root_sep: *const ::core::ffi::c_char = (*desc).root_sep;
    let mut new_entity: bool = false_0 != 0;
    let mut name_assigned: bool = false_0 != 0;
    let mut prefix: *const ::core::ffi::c_char = (*world).info.name_prefix;
    if !name.is_null() && !prefix.is_null() {
        let mut len: ecs_size_t = strlen(prefix) as ecs_size_t;
        if strncmp(name, prefix, len as size_t) == 0
            && (*(*__ctype_b_loc())
                .offset(*name.offset(len as isize) as ::core::ffi::c_int as isize)
                as ::core::ffi::c_int
                & _ISupper as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
                || *name.offset(len as isize) as ::core::ffi::c_int == '_' as i32)
        {
            if *name.offset(len as isize) as ::core::ffi::c_int == '_' as i32 {
                name = name
                    .offset(len as isize)
                    .offset(1 as ::core::ffi::c_int as isize);
            } else {
                name = name.offset(len as isize);
            }
        }
    }
    if (*desc).parent != 0 {
        scope = (*desc).parent;
        if !ecs_is_valid(world, (*desc).parent) {
            ecs_assert_log_(
                2 as int32_t,
                b"ecs_is_valid(world, desc->parent)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                954 as int32_t,
                b"the entity provided in ecs_entity_desc_t::parent is not valid\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if ecs_is_valid(world, (*desc).parent) {
            } else {
                __assert_fail(
                    b"ecs_is_valid(world, desc->parent)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    954 as ::core::ffi::c_uint,
                    b"ecs_entity_t ecs_entity_init(ecs_world_t *, const ecs_entity_desc_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    if result == 0 {
        if !name.is_null() {
            result = ecs_lookup_path_w_sep(world, scope, name, sep, root_sep, false_0 != 0);
            if result != 0 {
                name_assigned = true_0 != 0;
            }
        }
        if result == 0 {
            if (*desc).use_low_id {
                result = ecs_new_low_id(world);
            } else {
                result = ecs_new(world);
            }
            new_entity = true_0 != 0;
            if ecs_get_type(world, result).is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ecs_get_type(world, result) != NULL\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    977 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_3: {
                if !ecs_get_type(world, result).is_null() {
                } else {
                    __assert_fail(
                        b"ecs_get_type(world, result) != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        977 as ::core::ffi::c_uint,
                        b"ecs_entity_t ecs_entity_init(ecs_world_t *, const ecs_entity_desc_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if !((*ecs_get_type(world, result)).count == 0 as int32_t) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ecs_get_type(world, result)->count == 0\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    979 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_4: {
                if (*ecs_get_type(world, result)).count == 0 as int32_t {
                } else {
                    __assert_fail(
                        b"ecs_get_type(world, result)->count == 0\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        979 as ::core::ffi::c_uint,
                        b"ecs_entity_t ecs_entity_init(ecs_world_t *, const ecs_entity_desc_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
        }
    } else {
        ecs_make_alive(world, result);
        name_assigned = ecs_has_id(
            world,
            result,
            ECS_PAIR
                | ((FLECS_IDEcsIdentifierID_ as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsName as uint32_t as ecs_id_t),
        );
        if !name.is_null() && name_assigned as ::core::ffi::c_int != 0 {
            let mut path: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut root_sep_len: ecs_size_t = if !root_sep.is_null() {
                strlen(root_sep) as ecs_size_t
            } else {
                0 as ecs_size_t
            };
            if !root_sep.is_null() && strncmp(name, root_sep, root_sep_len as size_t) == 0 {
                path = ecs_get_path_w_sep(world, 0 as ecs_entity_t, result, sep, root_sep);
            } else if sep.is_null()
                || *sep.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
            {
                path = ecs_get_path_w_sep(
                    world,
                    scope,
                    result,
                    sep,
                    b"\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                path = ecs_get_name(world, result) as uintptr_t as *mut ::core::ffi::c_char;
            }
            if !path.is_null() {
                if strcmp(path, name) != 0 {
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1012 as int32_t,
                        b"existing entity '%s' is initialized with conflicting name '%s'\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        path,
                        name,
                    );
                    if sep.is_null()
                        || *sep.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
                    {
                        ecs_os_api.free_.expect("non-null function pointer")(
                            path as *mut ::core::ffi::c_void,
                        );
                    }
                    return 0 as ecs_entity_t;
                }
                if sep.is_null()
                    || *sep.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
                {
                    ecs_os_api.free_.expect("non-null function pointer")(
                        path as *mut ::core::ffi::c_void,
                    );
                }
            }
        }
    }
    if !(name_assigned as ::core::ffi::c_int
        == ecs_has_id(
            world,
            result,
            ECS_PAIR
                | ((FLECS_IDEcsIdentifierID_ as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsName as uint32_t as ecs_id_t),
        ) as ::core::ffi::c_int)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"name_assigned == ecs_has_pair( world, result, ecs_id(EcsIdentifier), EcsName)\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1029 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_5: {
        if name_assigned as ::core::ffi::c_int
            == ecs_has_id(
                world,
                result,
                ECS_PAIR
                    | ((FLECS_IDEcsIdentifierID_ as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsName as uint32_t as ecs_id_t),
            ) as ::core::ffi::c_int
        {
        } else {
            __assert_fail(
                b"name_assigned == ecs_has_id(world, result, (ECS_PAIR | ((((uint64_t)(FLECS_IDEcsIdentifierID_)) << 32) + ((uint32_t)(EcsName)))))\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1029 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_entity_init(ecs_world_t *, const ecs_entity_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_entity_init_name(
        if deferred as ::core::ffi::c_int != 0 {
            stage as *mut ecs_world_t
        } else {
            world
        },
        result,
        name,
        desc,
        scope,
        new_entity,
        name_assigned,
    ) != 0
    {
        return 0 as ecs_entity_t;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_insert_w_values(
    mut world: *mut ecs_world_t,
    mut values: *const ecs_value_t,
) -> ecs_entity_t {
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
    let mut result: ecs_entity_t = ecs_entity_init(world, &raw mut fresh1);
    if result == 0 {
        return 0 as ecs_entity_t;
    } else {
        if !values.is_null() {
            let mut i: int32_t = 0;
            i = 0 as ::core::ffi::c_int as int32_t;
            while (*values.offset(i as isize)).type_0 != 0 {
                if !(*values.offset(i as isize)).ptr.is_null() {
                    let mut ti: *const ecs_type_info_t = ecs_get_type_info(
                        world,
                        (*values.offset(i as isize)).type_0 as ecs_id_t as ecs_id_t,
                    );
                    if ti.is_null() {
                        ecs_assert_log_(
                            2 as int32_t,
                            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            1060 as int32_t,
                            b"component '%s' passed to ecs_insert is a tag/zero sized\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            flecs_errstr(ecs_id_str(
                                world,
                                (*values.offset(i as isize)).type_0 as ecs_id_t as ecs_id_t,
                            )),
                        );
                        ecs_os_api.abort_.expect("non-null function pointer")();
                    }
                    '_c2rust_label: {
                        if !ti.is_null() {
                        } else {
                            __assert_fail(
                                b"ti != ((void*)0)\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                1060 as ::core::ffi::c_uint,
                                b"ecs_entity_t ecs_insert_w_values(ecs_world_t *, const ecs_value_t *)\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    };
                    ecs_set_id(
                        world,
                        result,
                        (*values.offset(i as isize)).type_0 as ecs_id_t as ecs_id_t,
                        flecs_ito_(
                            ::core::mem::size_of::<size_t>() as size_t,
                            flecs_signed_size_t__ != 0,
                            (*ti).size < 0 as ecs_size_t,
                            (*ti).size as uint64_t,
                            b"illegal conversion from value (ti->size) to type size_t\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        ) as size_t,
                        (*values.offset(i as isize)).ptr,
                    );
                } else {
                    ecs_add_id(
                        world,
                        result,
                        (*values.offset(i as isize)).type_0 as ecs_id_t as ecs_id_t,
                    );
                }
                i += 1;
            }
        }
        return result;
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_bulk_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_bulk_desc_t,
) -> *const ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1078 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1078 as ::core::ffi::c_uint,
                b"const ecs_entity_t *ecs_bulk_init(ecs_world_t *, const ecs_bulk_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637377 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_world_t_magic\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1078 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637377 as int32_t {
        } else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1078 as ::core::ffi::c_uint,
                b"const ecs_entity_t *ecs_bulk_init(ecs_world_t *, const ecs_bulk_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*world).flags & (1 as ecs_flags32_t) << 1 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            7 as int32_t,
            b"!(world->flags & EcsWorldReadonly)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1079 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*world).flags & (1 as ecs_flags32_t) << 1 as ::core::ffi::c_int == 0 {
        } else {
            __assert_fail(
                b"!(world->flags & (1u << 1))\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1079 as ::core::ffi::c_uint,
                b"const ecs_entity_t *ecs_bulk_init(ecs_world_t *, const ecs_bulk_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1080 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !desc.is_null() {
        } else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1080 as ::core::ffi::c_uint,
                b"const ecs_entity_t *ecs_bulk_init(ecs_world_t *, const ecs_bulk_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc)._canary == 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1082 as int32_t,
            b"ecs_bulk_desc_t is uninitialized, set to {0} before using\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*desc)._canary == 0 as int32_t {
        } else {
            __assert_fail(
                b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1082 as ::core::ffi::c_uint,
                b"const ecs_entity_t *ecs_bulk_init(ecs_world_t *, const ecs_bulk_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_check_exclusive_world_access_write(world);
    let mut entities: *const ecs_entity_t = (*desc).entities;
    let mut count: int32_t = (*desc).count;
    let mut sparse_count: int32_t = 0 as int32_t;
    if entities.is_null() {
        sparse_count = flecs_entity_index_count(&raw mut (*world).store.entity_index);
        entities = flecs_entity_index_new_ids(&raw mut (*world).store.entity_index, count);
        if entities.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"entities != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1093 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_4: {
            if !entities.is_null() {
            } else {
                __assert_fail(
                    b"entities != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1093 as ::core::ffi::c_uint,
                    b"const ecs_entity_t *ecs_bulk_init(ecs_world_t *, const ecs_bulk_desc_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    } else {
        let mut i: ::core::ffi::c_int = 0;
        i = 0 as ::core::ffi::c_int;
        while (i as int32_t) < count {
            if ecs_is_alive(world, *entities.offset(i as isize)) {
                ecs_assert_log_(
                    2 as int32_t,
                    b"!ecs_is_alive(world, entities[i])\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1098 as int32_t,
                    b"cannot pass alive entities to ecs_bulk_init()\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_5: {
                if !ecs_is_alive(world, *entities.offset(i as isize)) {
                } else {
                    __assert_fail(
                        b"!ecs_is_alive(world, entities[i])\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1098 as ::core::ffi::c_uint,
                        b"const ecs_entity_t *ecs_bulk_init(ecs_world_t *, const ecs_bulk_desc_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            flecs_entity_index_ensure(
                &raw mut (*world).store.entity_index,
                *entities.offset(i as isize) as uint64_t as uint64_t,
            );
            i += 1;
        }
    }
    let mut ids: ecs_type_t = ecs_type_t {
        array: ::core::ptr::null_mut::<ecs_id_t>(),
        count: 0,
    };
    let mut table: *mut ecs_table_t = (*desc).table;
    if table.is_null() {
        table = &raw mut (*world).store.root;
    }
    if (*table).type_0.count == 0 {
        let mut diff: ecs_table_diff_builder_t = ecs_table_diff_builder_t {
            added: ecs_vec_t {
                array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                count: 0,
                size: 0,
            },
            removed: ecs_vec_t {
                array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
                count: 0,
                size: 0,
            },
            added_flags: 0,
            removed_flags: 0,
        };
        flecs_table_diff_builder_init(world, &raw mut diff);
        let mut i_0: int32_t = 0 as int32_t;
        let mut component: ecs_id_t = 0;
        loop {
            component = (*desc).ids[i_0 as usize];
            if !(component != 0) {
                break;
            }
            table = flecs_find_table_add(world, table, component, &raw mut diff);
            i_0 += 1;
        }
        ids.array = &raw const (*desc).ids as *const ecs_id_t as uintptr_t as *mut ecs_id_t;
        ids.count = i_0;
        let mut table_diff: ecs_table_diff_t = ecs_table_diff_t {
            added: ecs_type_t {
                array: ::core::ptr::null_mut::<ecs_id_t>(),
                count: 0,
            },
            removed: ecs_type_t {
                array: ::core::ptr::null_mut::<ecs_id_t>(),
                count: 0,
            },
            added_flags: 0,
            removed_flags: 0,
        };
        flecs_table_diff_build_noalloc(&raw mut diff, &raw mut table_diff);
        flecs_bulk_new(
            world,
            table,
            entities,
            &raw mut ids,
            count,
            (*desc).data,
            true_0 != 0,
            ::core::ptr::null_mut::<int32_t>(),
            &raw mut table_diff,
        );
        flecs_table_diff_builder_fini(world, &raw mut diff);
    } else {
        let mut diff_0: ecs_table_diff_t = ecs_table_diff_t {
            added: ecs_type_t {
                array: (*table).type_0.array,
                count: (*table).type_0.count,
            },
            removed: ecs_type_t {
                array: ::core::ptr::null_mut::<ecs_id_t>(),
                count: 0,
            },
            added_flags: 0,
            removed_flags: 0,
        };
        let mut i_1: int32_t = 0 as int32_t;
        while (*desc).ids[i_1 as usize] != 0 {
            i_1 += 1;
        }
        ids.array = &raw const (*desc).ids as *const ecs_id_t as uintptr_t as *mut ecs_id_t;
        ids.count = i_1;
        flecs_bulk_new(
            world,
            table,
            entities,
            &raw mut ids,
            count,
            (*desc).data,
            true_0 != 0,
            ::core::ptr::null_mut::<int32_t>(),
            &raw mut diff_0,
        );
    }
    if sparse_count == 0 {
        return entities;
    } else {
        entities =
            flecs_entity_index_ids(&raw mut (*world).store.entity_index) as *const ecs_entity_t;
        return entities.offset(sparse_count as isize) as *const ecs_entity_t;
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_bulk_new_w_id(
    mut world: *mut ecs_world_t,
    mut component: ecs_id_t,
    mut count: int32_t,
) -> *const ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1163 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1163 as ::core::ffi::c_uint,
                b"const ecs_entity_t *ecs_bulk_new_w_id(ecs_world_t *, ecs_id_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    let mut ids: *const ecs_entity_t = ::core::ptr::null::<ecs_entity_t>();
    if flecs_defer_bulk_new(world, stage, deferred, count, component, &raw mut ids) {
        return ids;
    }
    let mut table: *mut ecs_table_t = &raw mut (*world).store.root;
    let mut diff: ecs_table_diff_builder_t = ecs_table_diff_builder_t {
        added: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        removed: ecs_vec_t {
            array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
            count: 0,
            size: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    flecs_table_diff_builder_init(world, &raw mut diff);
    if component != 0 {
        table = flecs_find_table_add(world, table, component, &raw mut diff);
    }
    let mut td: ecs_table_diff_t = ecs_table_diff_t {
        added: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: 0,
        removed_flags: 0,
    };
    flecs_table_diff_build_noalloc(&raw mut diff, &raw mut td);
    ids = flecs_bulk_new(
        world,
        table,
        ::core::ptr::null::<ecs_entity_t>(),
        ::core::ptr::null_mut::<ecs_type_t>(),
        count,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_void>(),
        false_0 != 0,
        ::core::ptr::null_mut::<int32_t>(),
        &raw mut td,
    );
    flecs_table_diff_builder_fini(world, &raw mut diff);
    flecs_commands_end(world, stage);
    return ids;
}
unsafe extern "C" fn flecs_check_component(
    mut world: *mut ecs_world_t,
    mut result: ecs_entity_t,
    mut ptr: *const EcsComponent,
    mut size: ecs_size_t,
    mut alignment: ecs_size_t,
) {
    if (*ptr).size != size {
        let mut path: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            world,
            0 as ecs_entity_t,
            result,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_abort_(
            23 as int32_t,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1200 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            path,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
        abort();
    }
    if (*ptr).alignment != alignment {
        let mut path_0: *mut ::core::ffi::c_char = ecs_get_path_w_sep(
            world,
            0 as ecs_entity_t,
            result,
            b".\0" as *const u8 as *const ::core::ffi::c_char,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_abort_(
            24 as int32_t,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1206 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            path_0,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
        abort();
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_component_init(
    mut world: *mut ecs_world_t,
    mut desc: *const ecs_component_desc_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1215 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1215 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_component_init(ecs_world_t *, const ecs_component_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if desc.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"desc != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1216 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !desc.is_null() {
        } else {
            __assert_fail(
                b"desc != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1216 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_component_init(ecs_world_t *, const ecs_component_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*desc)._canary == 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1218 as int32_t,
            b"ecs_component_desc_t is uninitialized, set to {0} before using\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*desc)._canary == 0 as int32_t {
        } else {
            __assert_fail(
                b"desc->_canary == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1218 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_component_init(ecs_world_t *, const ecs_component_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: ecs_entity_t = (*desc).entity;
    if result != 0 && ecs_is_alive(world, result) as ::core::ffi::c_int != 0 {
        let mut const_ptr: *const EcsComponent = ecs_get_id(
            world,
            result,
            FLECS_IDEcsComponentID_ as ecs_id_t as ecs_id_t,
        ) as *const EcsComponent;
        if !const_ptr.is_null() {
            flecs_check_component(
                world,
                result,
                const_ptr,
                (*desc).type_0.size,
                (*desc).type_0.alignment,
            );
            return result;
        }
    }
    let mut readonly_state: ecs_suspend_readonly_state_t = ecs_suspend_readonly_state_t {
        is_readonly: false,
        scope: 0,
    };
    world = flecs_suspend_readonly(world, &raw mut readonly_state);
    let mut new_component: bool = true_0 != 0;
    if result == 0 {
        result = ecs_new_low_id(world);
    } else {
        ecs_make_alive(world, result);
        new_component = ecs_has_id(
            world,
            result,
            FLECS_IDEcsComponentID_ as ecs_id_t as ecs_id_t,
        );
    }
    let mut ptr: *mut EcsComponent = ecs_ensure_id(
        world,
        result,
        FLECS_IDEcsComponentID_ as ecs_id_t as ecs_id_t,
        ::core::mem::size_of::<EcsComponent>() as size_t,
    ) as *mut EcsComponent;
    if (*ptr).size == 0 {
        if !((*ptr).alignment == 0 as ecs_size_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"ptr->alignment == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1247 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if (*ptr).alignment == 0 as ecs_size_t {
            } else {
                __assert_fail(
                    b"ptr->alignment == 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1247 as ::core::ffi::c_uint,
                    b"ecs_entity_t ecs_component_init(ecs_world_t *, const ecs_component_desc_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*ptr).size = (*desc).type_0.size;
        (*ptr).alignment = (*desc).type_0.alignment;
        if !new_component || (*ptr).size != (*desc).type_0.size {
            if (*ptr).size == 0 {
                ecs_log_(
                    0 as int32_t,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1253 as int32_t,
                    b"#[green]tag#[reset] %s registered\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ecs_get_name(world, result),
                );
            } else {
                ecs_log_(
                    0 as int32_t,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1256 as int32_t,
                    b"#[green]component#[reset] %s registered\0" as *const u8
                        as *const ::core::ffi::c_char,
                    ecs_get_name(world, result),
                );
            }
        }
    } else {
        flecs_check_component(
            world,
            result,
            ptr,
            (*desc).type_0.size,
            (*desc).type_0.alignment,
        );
    }
    if !(*desc).type_0.name.is_null() && new_component as ::core::ffi::c_int != 0 {
        let mut fresh3: ecs_entity_desc_t = ecs_entity_desc_t {
            _canary: 0,
            id: result,
            parent: 0,
            name: (*desc).type_0.name,
            sep: ::core::ptr::null::<::core::ffi::c_char>(),
            root_sep: ::core::ptr::null::<::core::ffi::c_char>(),
            symbol: ::core::ptr::null::<::core::ffi::c_char>(),
            use_low_id: false,
        };
        ecs_entity_init(world, &raw mut fresh3);
    }
    ecs_modified_id(
        world,
        result,
        FLECS_IDEcsComponentID_ as ecs_id_t as ecs_id_t,
    );
    if (*desc).type_0.size != 0
        && !ecs_id_in_use(world, result as ecs_id_t as ecs_id_t)
        && !ecs_id_in_use(
            world,
            ECS_PAIR
                | ((result as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
        )
    {
        ecs_set_hooks_id(world, result, &raw const (*desc).type_0.hooks);
    }
    if result >= (*world).info.last_component_id && result < FLECS_HI_COMPONENT_ID as ecs_entity_t {
        (*world).info.last_component_id = result.wrapping_add(1 as ecs_entity_t);
    }
    flecs_resume_readonly(world, &raw mut readonly_state);
    if !(result != 0 as ecs_entity_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"result != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1285 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if result != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"result != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1285 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_component_init(ecs_world_t *, const ecs_component_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_has_id(
        world,
        result,
        FLECS_IDEcsComponentID_ as ecs_id_t as ecs_id_t,
    ) {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_has(world, result, EcsComponent)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1286 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if ecs_has_id(
            world,
            result,
            FLECS_IDEcsComponentID_ as ecs_id_t as ecs_id_t,
        ) {
        } else {
            __assert_fail(
                b"ecs_has_id(world, result, FLECS_IDEcsComponentID_)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1286 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_component_init(ecs_world_t *, const ecs_component_desc_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_clear(mut world: *mut ecs_world_t, mut entity: ecs_entity_t) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1297 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1297 as ::core::ffi::c_uint,
                b"void ecs_clear(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_is_valid(world, entity) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_is_valid(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1298 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if ecs_is_valid(world, entity) {
        } else {
            __assert_fail(
                b"ecs_is_valid(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1298 as ::core::ffi::c_uint,
                b"void ecs_clear(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if flecs_defer_clear(stage, deferred, entity) {
        return;
    }
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1307 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1307 as ::core::ffi::c_uint,
                b"void ecs_clear(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut table: *mut ecs_table_t = (*r).table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1310 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1310 as ::core::ffi::c_uint,
                b"void ecs_clear(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*table).type_0.count != 0 {
        let mut diff: ecs_table_diff_t = ecs_table_diff_t {
            added: ecs_type_t {
                array: ::core::ptr::null_mut::<ecs_id_t>(),
                count: 0,
            },
            removed: (*table).type_0,
            added_flags: 0,
            removed_flags: (*table).flags & EcsTableRemoveEdgeFlags as ecs_flags32_t,
        };
        flecs_commit(
            world,
            entity,
            r,
            &raw mut (*world).store.root,
            &raw mut diff,
            0 as ecs_id_t,
            0 as ecs_flags32_t,
        );
    }
    flecs_entity_remove_non_fragmenting(world, entity, ::core::ptr::null_mut::<ecs_record_t>());
    flecs_commands_end(world, stage);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_delete(mut world: *mut ecs_world_t, mut entity: ecs_entity_t) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1331 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1331 as ::core::ffi::c_uint,
                b"void ecs_delete(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1332 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1332 as ::core::ffi::c_uint,
                b"void ecs_delete(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if flecs_defer_delete(stage, deferred, entity) {
        return;
    }
    let mut r: *mut ecs_record_t = flecs_entity_index_try_get(
        &raw mut (*world).store.entity_index,
        entity as uint64_t as uint64_t,
    );
    if !r.is_null() {
        if ecs_has_id(
            world,
            entity,
            ECS_PAIR
                | ((EcsOnDelete as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsPanic as uint32_t as ecs_id_t),
        ) {
            ecs_assert_log_(
                3 as int32_t,
                b"!ecs_has_pair(world, entity, EcsOnDelete, EcsPanic)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1347 as int32_t,
                b"cannot delete entity '%s' with (OnDelete, Panic) trait\0" as *const u8
                    as *const ::core::ffi::c_char,
                flecs_errstr(ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    entity,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                )),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if !ecs_has_id(
                world,
                entity,
                ECS_PAIR
                    | ((EcsOnDelete as ecs_id_t) << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsPanic as uint32_t as ecs_id_t),
            ) {
            } else {
                __assert_fail(
                    b"!ecs_has_id(world, entity, (ECS_PAIR | ((((uint64_t)(EcsOnDelete)) << 32) + ((uint32_t)(EcsPanic)))))\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1347 as ::core::ffi::c_uint,
                    b"void ecs_delete(ecs_world_t *, ecs_entity_t)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        let mut row_flags: ecs_flags32_t =
            (*r).row as ecs_flags32_t & ECS_ROW_FLAGS_MASK as ecs_flags32_t;
        let mut table: *mut ecs_table_t = ::core::ptr::null_mut::<ecs_table_t>();
        if row_flags != 0 {
            if row_flags & EcsEntityIsTarget as ecs_flags32_t != 0 {
                if (*world).cr_flag_count != 0 {
                    flecs_on_delete(
                        world,
                        ECS_PAIR
                            | ((EcsFlag as ecs_id_t) << 32 as ::core::ffi::c_int)
                                .wrapping_add(entity as uint32_t as ecs_id_t),
                        0 as ecs_entity_t,
                        true_0 != 0,
                        true_0 != 0,
                    );
                }
                flecs_on_delete(
                    world,
                    ECS_PAIR
                        | ((EcsWildcard as ecs_id_t) << 32 as ::core::ffi::c_int)
                            .wrapping_add(entity as uint32_t as ecs_id_t),
                    0 as ecs_entity_t,
                    true_0 != 0,
                    true_0 != 0,
                );
            }
            if row_flags & EcsEntityIsId as ecs_flags32_t != 0 {
                flecs_on_delete(
                    world,
                    entity as ecs_id_t as ecs_id_t,
                    0 as ecs_entity_t,
                    true_0 != 0,
                    true_0 != 0,
                );
                flecs_on_delete(
                    world,
                    ECS_PAIR
                        | ((entity as ecs_id_t) << 32 as ::core::ffi::c_int)
                            .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
                    0 as ecs_entity_t,
                    true_0 != 0,
                    true_0 != 0,
                );
            }
            flecs_commands_end(world, stage);
            flecs_commands_begin(world, stage);
        }
        if !((*world).flags & (1 as ecs_flags32_t) << 3 as ::core::ffi::c_int != 0
            || !flecs_component_is_delete_locked(world, entity as ecs_id_t as ecs_id_t))
        {
            ecs_assert_log_(
                1 as int32_t,
                b"(world->flags & EcsWorldQuit) || !flecs_component_is_delete_locked(world, entity)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1378 as int32_t,
                b"cannot delete '%s' as it is still in use by queries\0" as *const u8
                    as *const ::core::ffi::c_char,
                flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if (*world).flags & (1 as ecs_flags32_t) << 3 as ::core::ffi::c_int != 0
                || !flecs_component_is_delete_locked(world, entity as ecs_id_t as ecs_id_t)
            {
            } else {
                __assert_fail(
                    b"(world->flags & (1u << 3)) || !flecs_component_is_delete_locked(world, entity)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1378 as ::core::ffi::c_uint,
                    b"void ecs_delete(ecs_world_t *, ecs_entity_t)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        table = (*r).table;
        if !table.is_null() {
            let mut diff: ecs_table_diff_t = ecs_table_diff_t {
                added: ecs_type_t {
                    array: ::core::ptr::null_mut::<ecs_id_t>(),
                    count: 0,
                },
                removed: (*table).type_0,
                added_flags: 0,
                removed_flags: (*table).flags & EcsTableRemoveEdgeFlags as ecs_flags32_t,
            };
            flecs_actions_move_remove(
                world,
                table,
                &raw mut (*world).store.root,
                ((*r).row & 0x7ffffff as uint32_t) as int32_t,
                1 as int32_t,
                &raw mut diff,
            );
            flecs_entity_remove_non_fragmenting(world, entity, r);
            flecs_table_delete(
                world,
                table,
                ((*r).row & 0x7ffffff as uint32_t) as int32_t,
                true_0 != 0,
            );
            if row_flags & EcsEntityIsTraversable as ecs_flags32_t != 0 {
                flecs_table_traversable_add(table, -(1 as int32_t));
            }
        }
        flecs_entity_index_remove(
            &raw mut (*world).store.entity_index,
            entity as uint64_t as uint64_t,
        );
    }
    flecs_commands_end(world, stage);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_add_id(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1414 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1414 as ::core::ffi::c_uint,
                b"void ecs_add_id(ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1415 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"add\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1415 as ::core::ffi::c_uint,
                b"void ecs_add_id(ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1416 as int32_t,
            b"invalid component '%s' passed to %s() for entity '%s': %s\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            b"add\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr_1(ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                entity,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )),
            flecs_id_invalid_reason(world, component),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_id_is_valid(world, component) {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1416 as ::core::ffi::c_uint,
                b"void ecs_add_id(ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_add_id(world, entity, component);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_remove_id(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1427 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1427 as ::core::ffi::c_uint,
                b"void ecs_remove_id(ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1428 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"remove\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1428 as ::core::ffi::c_uint,
                b"void ecs_remove_id(ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(ecs_id_is_valid(world, component) as ::core::ffi::c_int != 0
        || ecs_id_is_wildcard(component) as ::core::ffi::c_int != 0)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component) || ecs_id_is_wildcard(component)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1437 as int32_t,
            b"invalid component '%s' passed to remove() for entity '%s': %s\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            flecs_errstr_1(ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                entity,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )),
            flecs_id_invalid_reason(world, component),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_id_is_valid(world, component) as ::core::ffi::c_int != 0
            || ecs_id_is_wildcard(component) as ::core::ffi::c_int != 0
        {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component) || ecs_id_is_wildcard(component)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1437 as ::core::ffi::c_uint,
                b"void ecs_remove_id(ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_remove_id(world, entity, component);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_auto_override_id(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) {
    if !ecs_id_is_valid(world, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1449 as int32_t,
            b"invalid component '%s' passed to %s() for entity '%s': %s\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            b"auto_override\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr_1(ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                entity,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )),
            flecs_id_invalid_reason(world, component),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if ecs_id_is_valid(world, component) {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1449 as ::core::ffi::c_uint,
                b"void ecs_auto_override_id(ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_add_id(world, entity, ECS_AUTO_OVERRIDE | component);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_clone(
    mut world: *mut ecs_world_t,
    mut dst: ecs_entity_t,
    mut src: ecs_entity_t,
    mut copy_value: bool,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1461 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1461 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_clone(ecs_world_t *, ecs_entity_t, ecs_entity_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_is_alive(world, src) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_is_alive(world, src)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1462 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if ecs_is_alive(world, src) {
        } else {
            __assert_fail(
                b"ecs_is_alive(world, src)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1462 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_clone(ecs_world_t *, ecs_entity_t, ecs_entity_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(dst == 0 || (*ecs_get_table(world, dst)).type_0.count == 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"!dst || (ecs_get_table(world, dst)->type.count == 0)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1465 as int32_t,
            b"target entity for clone() cannot have components\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if dst == 0 || (*ecs_get_table(world, dst)).type_0.count == 0 as int32_t {
        } else {
            __assert_fail(
                b"!dst || (ecs_get_table(world, dst)->type.count == 0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1465 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_clone(ecs_world_t *, ecs_entity_t, ecs_entity_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if dst == 0 {
        dst = ecs_new(world);
    }
    if flecs_defer_clone(stage, deferred, dst, src, copy_value) {
        return dst;
    }
    let mut src_r: *mut ecs_record_t = flecs_entities_get(world, src);
    if src_r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"src_r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1478 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !src_r.is_null() {
        } else {
            __assert_fail(
                b"src_r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1478 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_clone(ecs_world_t *, ecs_entity_t, ecs_entity_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut src_table: *mut ecs_table_t = (*src_r).table;
    if src_table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"src_table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1480 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !src_table.is_null() {
        } else {
            __assert_fail(
                b"src_table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1480 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_clone(ecs_world_t *, ecs_entity_t, ecs_entity_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut dst_table: *mut ecs_table_t = src_table;
    if (*src_table).flags & EcsTableHasName as ecs_flags32_t != 0 {
        dst_table = ecs_table_remove_id(
            world,
            src_table,
            ECS_PAIR
                | ((FLECS_IDEcsIdentifierID_ as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsName as uint32_t as ecs_id_t),
        );
        dst_table = ecs_table_remove_id(
            world,
            dst_table,
            ECS_PAIR
                | ((FLECS_IDEcsIdentifierID_ as ecs_id_t) << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsSymbol as uint32_t as ecs_id_t),
        );
    }
    let mut dst_type: ecs_type_t = (*dst_table).type_0;
    let mut diff: ecs_table_diff_t = ecs_table_diff_t {
        added: dst_type,
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: (*dst_table).flags & EcsTableAddEdgeFlags as ecs_flags32_t,
        removed_flags: 0,
    };
    let mut dst_r: *mut ecs_record_t = flecs_entities_get(world, dst);
    if dst_table != (*dst_r).table {
        flecs_move_entity(
            world,
            dst,
            dst_r,
            dst_table,
            &raw mut diff,
            0 as ecs_id_t,
            0 as ecs_flags32_t,
        );
    }
    if copy_value {
        let mut row: int32_t = ((*dst_r).row & 0x7ffffff as uint32_t) as int32_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = (*dst_table).column_count as int32_t;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut index: int32_t = ecs_table_column_to_type_index(dst_table, i);
            let mut component: ecs_id_t = *(*dst_table).type_0.array.offset(index as isize);
            let mut dst_ptr: *mut ::core::ffi::c_void = ecs_get_mut_id(world, dst, component);
            if !dst_ptr.is_null() {
                let mut src_ptr: *const ::core::ffi::c_void = ecs_get_id(world, src, component);
                let mut ti: *const ecs_type_info_t =
                    (*(*dst_table).data.columns.offset(i as isize)).ti;
                ecs_table_lock(world, dst_table);
                flecs_type_info_copy(dst_ptr, src_ptr, 1 as int32_t, ti);
                ecs_table_unlock(world, dst_table);
                flecs_notify_on_set(world, dst_table, row, component, true_0 != 0, dst_ptr);
            }
            i += 1;
        }
        if (*dst_table).flags & EcsTableHasSparse as ecs_flags32_t != 0 {
            count = (*dst_table).type_0.count;
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < count {
                let mut tr: *const ecs_table_record_t =
                    (*(*dst_table).__0).records.offset(i as isize) as *mut ecs_table_record_t;
                let mut cr: *mut ecs_component_record_t =
                    (*tr).hdr.cr as *mut ecs_component_record_t;
                if !(*cr).sparse.is_null() {
                    let mut src_ptr_0: *mut ::core::ffi::c_void =
                        flecs_component_sparse_get(world, cr, src_table, src);
                    if !src_ptr_0.is_null() {
                        ecs_set_id(
                            world,
                            dst,
                            (*cr).id,
                            flecs_ito_(
                                ::core::mem::size_of::<size_t>() as size_t,
                                flecs_signed_size_t__ != 0,
                                (*(*cr).type_info).size < 0 as ecs_size_t,
                                (*(*cr).type_info).size as uint64_t,
                                b"illegal conversion from value (cr->type_info->size) to type size_t\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            ) as size_t,
                            src_ptr_0,
                        );
                    }
                }
                i += 1;
            }
        }
    }
    if (*src_r).row & EcsEntityHasDontFragment as uint32_t != 0 {
        let mut cur: *mut ecs_component_record_t = (*world).cr_non_fragmenting_head;
        while !cur.is_null() {
            if !ecs_id_is_wildcard((*cur).id) {
                if (*cur).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int == 0 {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"cur->flags & EcsIdSparse\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1545 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_4: {
                    if (*cur).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int != 0 {
                    } else {
                        __assert_fail(
                            b"cur->flags & (1u << 21)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            1545 as ::core::ffi::c_uint,
                            b"ecs_entity_t ecs_clone(ecs_world_t *, ecs_entity_t, ecs_entity_t, _Bool)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                if !(*cur).sparse.is_null() {
                    if !(*cur).type_info.is_null() {
                        let mut src_ptr_1: *mut ::core::ffi::c_void = flecs_sparse_get(
                            (*cur).sparse as *const ecs_sparse_t,
                            (*(*cur).type_info).size,
                            src as uint64_t as uint64_t,
                        );
                        if !src_ptr_1.is_null() {
                            ecs_set_id(
                                world,
                                dst,
                                (*cur).id,
                                flecs_ito_(
                                    ::core::mem::size_of::<size_t>() as size_t,
                                    flecs_signed_size_t__ != 0,
                                    (*(*cur).type_info).size < 0 as ecs_size_t,
                                    (*(*cur).type_info).size as uint64_t,
                                    b"illegal conversion from value (cur->type_info->size) to type size_t\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                ) as size_t,
                                src_ptr_1,
                            );
                        }
                    } else if flecs_sparse_has(
                        (*cur).sparse as *const ecs_sparse_t,
                        src as uint64_t as uint64_t,
                    ) {
                        ecs_add_id(world, dst, (*cur).id);
                    }
                }
            }
            cur = (*cur).non_fragmenting.next as *mut ecs_component_record_t;
        }
    }
    flecs_commands_end(world, stage);
    return dst;
}
#[no_mangle]
#[inline(always)]
pub unsafe extern "C" fn ecs_get_id(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) -> *const ::core::ffi::c_void {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1577 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1577 as ::core::ffi::c_uint,
                b"const void *ecs_get_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1578 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"get\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1578 as ::core::ffi::c_uint,
                b"const void *ecs_get_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(ecs_id_is_valid(world, component) as ::core::ffi::c_int != 0
        || ecs_id_is_wildcard(component) as ::core::ffi::c_int != 0)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component) || ecs_id_is_wildcard(component)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1580 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_id_is_valid(world, component) as ::core::ffi::c_int != 0
            || ecs_id_is_wildcard(component) as ::core::ffi::c_int != 0
        {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component) || ecs_id_is_wildcard(component)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1580 as ::core::ffi::c_uint,
                b"const void *ecs_get_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    if r.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1585 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1585 as ::core::ffi::c_uint,
                b"const void *ecs_get_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut table: *mut ecs_table_t = (*r).table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1588 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1588 as ::core::ffi::c_uint,
                b"const void *ecs_get_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if component < FLECS_HI_COMPONENT_ID as ecs_id_t {
        if (*world).non_trivial_lookup[component as usize] == 0 {
            if (*table).component_map.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"table->component_map != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1592 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_4: {
                if !(*table).component_map.is_null() {
                } else {
                    __assert_fail(
                        b"table->component_map != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1592 as ::core::ffi::c_uint,
                        b"const void *ecs_get_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut column_index: int16_t = *(*table).component_map.offset(component as isize);
            if column_index as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
                let mut column: *mut ecs_column_t =
                    (*table).data.columns.offset(
                        (column_index as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as isize,
                    ) as *mut ecs_column_t;
                return ((*column).data as uintptr_t).wrapping_add(
                    ((*(*column).ti).size * ((*r).row & 0x7ffffff as uint32_t) as ecs_size_t)
                        as uintptr_t,
                ) as *mut ::core::ffi::c_void;
            }
            return ::core::ptr::null::<::core::ffi::c_void>();
        }
    }
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, component);
    if cr.is_null() {
        return ::core::ptr::null::<::core::ffi::c_void>();
    }
    if (*cr).flags & EcsIdDontFragment as ecs_flags32_t != 0 {
        let mut ptr: *mut ::core::ffi::c_void =
            flecs_component_sparse_get(world, cr, table, entity);
        if !ptr.is_null() {
            return ptr;
        }
    }
    let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, table);
    if tr.is_null() {
        return flecs_get_base_component(world, table, component, cr, 0 as int32_t);
    } else {
        if (*tr).column as ::core::ffi::c_int == -(1 as ::core::ffi::c_int)
            || (*cr).flags & EcsIdSparse as ecs_flags32_t != 0
        {
            let mut derived_tr: *const ecs_table_record_t =
                flecs_get_derived_record(world, table, tr, &raw mut cr);
            if !derived_tr.is_null() {
                tr = derived_tr;
            }
        }
        if (*cr).flags & EcsIdSparse as ecs_flags32_t != 0 {
            return flecs_component_sparse_get(world, cr, table, entity);
        }
        if !((*tr).column as ::core::ffi::c_int != -(1 as ::core::ffi::c_int)) {
            ecs_assert_log_(
                2 as int32_t,
                b"tr->column != -1\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1627 as int32_t,
                b"component '%s' passed to get() is a tag/zero sized\0" as *const u8
                    as *const ::core::ffi::c_char,
                flecs_errstr(ecs_id_str(world, component)),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_5: {
            if (*tr).column as ::core::ffi::c_int != -(1 as ::core::ffi::c_int) {
            } else {
                __assert_fail(
                    b"tr->column != -1\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1627 as ::core::ffi::c_uint,
                    b"const void *ecs_get_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut row: int32_t = ((*r).row & 0x7ffffff as uint32_t) as int32_t;
        return flecs_table_get_component(table, (*tr).column as int32_t, row).ptr;
    };
}
unsafe extern "C" fn flecs_component_has_on_replace(
    mut world: *const ecs_world_t,
    mut component: ecs_id_t,
    mut funcname: *const ::core::ffi::c_char,
) -> bool {
    let mut ti: *const ecs_type_info_t = ecs_get_type_info(world, component);
    if ti.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1645 as int32_t,
            b"invalid component '%s' for %s(): component cannot be a tag/zero sized\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            funcname,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !ti.is_null() {
        } else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1645 as ::core::ffi::c_uint,
                b"_Bool flecs_component_has_on_replace(const ecs_world_t *, ecs_id_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*ti).hooks.on_replace.is_some();
}
#[no_mangle]
#[inline(always)]
pub unsafe extern "C" fn ecs_get_mut_id(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) -> *mut ::core::ffi::c_void {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1657 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1657 as ::core::ffi::c_uint,
                b"void *ecs_get_mut_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1658 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"get_mut\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1658 as ::core::ffi::c_uint,
                b"void *ecs_get_mut_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1659 as int32_t,
            b"invalid component '%s' passed to %s() for entity '%s': %s\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            b"get_mut\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr_1(ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                entity,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )),
            flecs_id_invalid_reason(world, component),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_id_is_valid(world, component) {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1659 as ::core::ffi::c_uint,
                b"void *ecs_get_mut_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_component_has_on_replace(
        world,
        component,
        b"get_mut\0" as *const u8 as *const ::core::ffi::c_char,
    ) {
        ecs_assert_log_(
            2 as int32_t,
            b"!flecs_component_has_on_replace(world, component, \"get_mut\")\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1664 as int32_t,
            b"cannot call get_mut() for component '%s' which has an on_replace hook (use set()/assign())\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !flecs_component_has_on_replace(
            world,
            component,
            b"get_mut\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
        } else {
            __assert_fail(
                b"!flecs_component_has_on_replace(world, component, \"get_mut\")\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1664 as ::core::ffi::c_uint,
                b"void *ecs_get_mut_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    flecs_check_exclusive_world_access_write(world);
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    if r.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1671 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1671 as ::core::ffi::c_uint,
                b"void *ecs_get_mut_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if component < FLECS_HI_COMPONENT_ID as ecs_id_t {
        if (*world).non_trivial_lookup[component as usize] == 0 {
            if (*(*r).table).component_map.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"r->table->component_map != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1675 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_4: {
                if !(*(*r).table).component_map.is_null() {
                } else {
                    __assert_fail(
                        b"r->table->component_map != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        1675 as ::core::ffi::c_uint,
                        b"void *ecs_get_mut_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut column_index: int16_t = *(*(*r).table).component_map.offset(component as isize);
            if column_index as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
                let mut column: *mut ecs_column_t =
                    (*(*r).table).data.columns.offset(
                        (column_index as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as isize,
                    ) as *mut ecs_column_t;
                return ((*column).data as uintptr_t).wrapping_add(
                    ((*(*column).ti).size * ((*r).row & 0x7ffffff as uint32_t) as ecs_size_t)
                        as uintptr_t,
                ) as *mut ::core::ffi::c_void;
            }
            return NULL;
        }
    }
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, component);
    let mut row: int32_t = ((*r).row & 0x7ffffff as uint32_t) as int32_t;
    return flecs_get_component_ptr(world, (*r).table, row, cr).ptr;
}
#[no_mangle]
#[inline(always)]
pub unsafe extern "C" fn ecs_get_sparse_id(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1693 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1693 as ::core::ffi::c_uint,
                b"void *ecs_get_sparse_id(const ecs_world_t *, ecs_entity_t, ecs_id_t, size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1694 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"get_sparse\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1694 as ::core::ffi::c_uint,
                b"void *ecs_get_sparse_id(const ecs_world_t *, ecs_entity_t, ecs_id_t, size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if ecs_id_is_wildcard(component) {
        ecs_assert_log_(
            2 as int32_t,
            b"!ecs_id_is_wildcard(component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1697 as int32_t,
            b"cannot call get_sparse() with wildcard component '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !ecs_id_is_wildcard(component) {
        } else {
            __assert_fail(
                b"!ecs_id_is_wildcard(component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1697 as ::core::ffi::c_uint,
                b"void *ecs_get_sparse_id(const ecs_world_t *, ecs_entity_t, ecs_id_t, size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1698 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if ecs_id_is_valid(world, component) {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1698 as ::core::ffi::c_uint,
                b"void *ecs_get_sparse_id(const ecs_world_t *, ecs_entity_t, ecs_id_t, size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, component);
    if cr.is_null() {
        return NULL;
    }
    if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int == 0 {
        ecs_assert_log_(
            2 as int32_t,
            b"cr->flags & EcsIdSparse\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1710 as int32_t,
            b"cannot call get_sparse() for non-sparse component '%s' (use get()/get_mut())\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*cr).flags & (1 as ecs_flags32_t) << 21 as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"cr->flags & (1u << 21)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1710 as ::core::ffi::c_uint,
                b"void *ecs_get_sparse_id(const ecs_world_t *, ecs_entity_t, ecs_id_t, size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            2 as int32_t,
            b"!(cr->flags & EcsIdOnInstantiateInherit)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1714 as int32_t,
            b"cannot call get_sparse() for component '%s' with the (OnInstantiate, Inherit) trait (use get())\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if (*cr).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int == 0 {
        } else {
            __assert_fail(
                b"!(cr->flags & (1u << 7))\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1714 as ::core::ffi::c_uint,
                b"void *ecs_get_sparse_id(const ecs_world_t *, ecs_entity_t, ecs_id_t, size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).sparse.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1715 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_5: {
        if !(*cr).sparse.is_null() {
        } else {
            __assert_fail(
                b"cr->sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1715 as ::core::ffi::c_uint,
                b"void *ecs_get_sparse_id(const ecs_world_t *, ecs_entity_t, ecs_id_t, size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_sparse_get(
        (*cr).sparse as *const ecs_sparse_t,
        flecs_ito_(
            ::core::mem::size_of::<ecs_size_t>() as size_t,
            flecs_signed_ecs_size_t__ != 0,
            false_0 != 0,
            size as uint64_t,
            b"illegal conversion from value ((size)) to type ecs_size_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as ecs_size_t,
        entity as uint64_t as uint64_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_ensure_id(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1728 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1728 as ::core::ffi::c_uint,
                b"void *ecs_ensure_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1729 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"ensure\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1729 as ::core::ffi::c_uint,
                b"void *ecs_ensure_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1730 as int32_t,
            b"invalid component '%s' passed to %s() for entity '%s': %s\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            b"ensure\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr_1(ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                entity,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )),
            flecs_id_invalid_reason(world, component),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_id_is_valid(world, component) {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1730 as ::core::ffi::c_uint,
                b"void *ecs_ensure_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if flecs_defer_cmd(stage, deferred) {
        return flecs_defer_ensure(
            world,
            stage,
            entity,
            component,
            flecs_ito_(
                ::core::mem::size_of::<int32_t>() as size_t,
                flecs_signed_int32_t__ != 0,
                false_0 != 0,
                size as uint64_t,
                b"illegal conversion from value (size) to type int32_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as ecs_size_t,
        );
    }
    if flecs_component_has_on_replace(
        world,
        component,
        b"ensure\0" as *const u8 as *const ::core::ffi::c_char,
    ) {
        ecs_assert_log_(
            2 as int32_t,
            b"!flecs_component_has_on_replace(world, component, \"ensure\")\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1743 as int32_t,
            b"cannot call ensure() for component '%s' which has an on_replace hook (use set()/assign())\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !flecs_component_has_on_replace(
            world,
            component,
            b"ensure\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
        } else {
            __assert_fail(
                b"!flecs_component_has_on_replace(world, component, \"ensure\")\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1743 as ::core::ffi::c_uint,
                b"void *ecs_ensure_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1746 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1746 as ::core::ffi::c_uint,
                b"void *ecs_ensure_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: *mut ::core::ffi::c_void = flecs_ensure(
        world,
        entity,
        component,
        r,
        flecs_ito_(
            ::core::mem::size_of::<int32_t>() as size_t,
            flecs_signed_int32_t__ != 0,
            false_0 != 0,
            size as uint64_t,
            b"illegal conversion from value (size) to type int32_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as ecs_size_t,
    )
    .ptr;
    if result.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"result != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1753 as int32_t,
            b"component '%s' ensured on entity '%s' was removed during the operation, make sure not to remove the component in hooks/observers\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            flecs_errstr_2(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    entity,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if !result.is_null() {
        } else {
            __assert_fail(
                b"result != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1753 as ::core::ffi::c_uint,
                b"void *ecs_ensure_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_commands_end(world, stage);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_emplace_id(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
    mut size: size_t,
    mut is_new: *mut bool,
) -> *mut ::core::ffi::c_void {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1768 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1768 as ::core::ffi::c_uint,
                b"void *ecs_emplace_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1769 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"emplace\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1769 as ::core::ffi::c_uint,
                b"void *ecs_emplace_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1770 as int32_t,
            b"invalid component '%s' passed to %s() for entity '%s': %s\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            b"emplace\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr_1(ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                entity,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )),
            flecs_id_invalid_reason(world, component),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_id_is_valid(world, component) {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1770 as ::core::ffi::c_uint,
                b"void *ecs_emplace_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if flecs_component_has_on_replace(
        world,
        component,
        b"emplace\0" as *const u8 as *const ::core::ffi::c_char,
    ) {
        ecs_assert_log_(
            2 as int32_t,
            b"!flecs_component_has_on_replace(world, component, \"emplace\")\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1775 as int32_t,
            b"cannot call emplace() for component '%s' which has an on_replace hook (use set()/entity::replace())\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !flecs_component_has_on_replace(
            world,
            component,
            b"emplace\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
        } else {
            __assert_fail(
                b"!flecs_component_has_on_replace(world, component, \"emplace\")\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1775 as ::core::ffi::c_uint,
                b"void *ecs_emplace_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if flecs_defer_cmd(stage, deferred) {
        return flecs_defer_emplace(
            world,
            stage,
            entity,
            component,
            flecs_ito_(
                ::core::mem::size_of::<int32_t>() as size_t,
                flecs_signed_int32_t__ != 0,
                false_0 != 0,
                size as uint64_t,
                b"illegal conversion from value (size) to type int32_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as ecs_size_t,
            is_new,
        );
    }
    if !(!is_new.is_null() || !ecs_has_id(world, entity, component)) {
        ecs_assert_log_(
            2 as int32_t,
            b"is_new || !ecs_has_id(world, entity, component)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1790 as int32_t,
            b"cannot emplace() existing component '%s' for entity '%s' unless 'is_new' argument is provided\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            flecs_errstr_2(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    entity,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !is_new.is_null() || !ecs_has_id(world, entity, component) {
        } else {
            __assert_fail(
                b"is_new || !ecs_has_id(world, entity, component)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1790 as ::core::ffi::c_uint,
                b"void *ecs_emplace_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    let mut table: *mut ecs_table_t = (*r).table;
    let mut cr: *mut ecs_component_record_t = flecs_components_ensure(world, component);
    if (*cr).flags & EcsIdDontFragment as ecs_flags32_t != 0 {
        let mut ptr: *mut ::core::ffi::c_void =
            flecs_component_sparse_get(world, cr, table, entity);
        if !ptr.is_null() {
            if !is_new.is_null() {
                *is_new = false_0 != 0;
            }
            flecs_commands_end(world, stage);
            return ptr;
        }
        if !is_new.is_null() {
            *is_new = true_0 != 0;
        }
        is_new = ::core::ptr::null_mut::<bool>();
    }
    flecs_add_id_w_record(world, entity, r, component, component);
    flecs_commands_end(world, stage);
    let mut ptr_0: *mut ::core::ffi::c_void = flecs_get_component(
        world,
        (*r).table,
        ((*r).row & 0x7ffffff as uint32_t) as int32_t,
        cr,
    );
    if ptr_0.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1822 as int32_t,
            b"component '%s' emplaced on entity '%s' was removed during the operation, make sure not to remove the component in hooks/observers\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            flecs_errstr_2(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    entity,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if !ptr_0.is_null() {
        } else {
            __assert_fail(
                b"ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1822 as ::core::ffi::c_uint,
                b"void *ecs_emplace_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !is_new.is_null() {
        *is_new = table != (*r).table;
    }
    return ptr_0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_entity_get_id(mut r: *const ecs_record_t) -> ecs_entity_t {
    if r.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1836 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1836 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_entity_get_id(const ecs_record_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut table: *mut ecs_table_t = (*r).table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1838 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1838 as ::core::ffi::c_uint,
                b"ecs_entity_t flecs_entity_get_id(const ecs_record_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return *(*table)
        .data
        .entities
        .offset(((*r).row & 0x7ffffff as uint32_t) as int32_t as isize);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_entity_get(
    mut world: *const ecs_world_t,
    mut r: *const ecs_record_t,
    mut component: ecs_id_t,
) -> *const ::core::ffi::c_void {
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, component);
    return flecs_get_component(
        world,
        (*r).table,
        ((*r).row & 0x7ffffff as uint32_t) as int32_t,
        cr,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_modified_id_if(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
    mut invoke_hook: bool,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1860 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1860 as ::core::ffi::c_uint,
                b"void flecs_modified_id_if(ecs_world_t *, ecs_entity_t, ecs_id_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1861 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"modified\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1861 as ::core::ffi::c_uint,
                b"void flecs_modified_id_if(ecs_world_t *, ecs_entity_t, ecs_id_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1862 as int32_t,
            b"invalid component '%s' passed to %s() for entity '%s': %s\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            b"modified\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr_1(ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                entity,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )),
            flecs_id_invalid_reason(world, component),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_id_is_valid(world, component) {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1862 as ::core::ffi::c_uint,
                b"void flecs_modified_id_if(ecs_world_t *, ecs_entity_t, ecs_id_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1864 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1864 as ::core::ffi::c_uint,
                b"void flecs_modified_id_if(ecs_world_t *, ecs_entity_t, ecs_id_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637377 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_world_t_magic\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1864 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*hdr).type_0 == 0x65637377 as int32_t {
        } else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1864 as ::core::ffi::c_uint,
                b"void flecs_modified_id_if(ecs_world_t *, ecs_entity_t, ecs_id_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_check_exclusive_world_access_write(world);
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    let mut table: *mut ecs_table_t = (*r).table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1869 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1869 as ::core::ffi::c_uint,
                b"void flecs_modified_id_if(ecs_world_t *, ecs_entity_t, ecs_id_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, component);
    let mut row: int32_t = ((*r).row & 0x7ffffff as uint32_t) as int32_t;
    let mut ptr: *mut ::core::ffi::c_void = NULL;
    if !cr.is_null() {
        ptr = flecs_get_component(world, table, row, cr);
    }
    if ptr.is_null() {
        return;
    }
    flecs_notify_on_set(world, table, row, component, invoke_hook, ptr);
    flecs_table_mark_dirty(world, table, component as ecs_entity_t as ecs_entity_t);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_modified_id(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1894 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1894 as ::core::ffi::c_uint,
                b"void ecs_modified_id(ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1895 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"modified\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1895 as ::core::ffi::c_uint,
                b"void ecs_modified_id(ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1896 as int32_t,
            b"invalid component '%s' passed to %s() for entity '%s': %s\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            b"modified\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr_1(ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                entity,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )),
            flecs_id_invalid_reason(world, component),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_id_is_valid(world, component) {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1896 as ::core::ffi::c_uint,
                b"void ecs_modified_id(ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if component < FLECS_HI_COMPONENT_ID as ecs_id_t {
        if (*world).non_trivial_set[component as usize] == 0 {
            return;
        }
    }
    if flecs_defer_modified(
        stage,
        deferred,
        entity,
        component as ecs_entity_t as ecs_entity_t,
    ) {
        return;
    }
    if !ecs_has_id(world, entity, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_has_id(world, entity, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1918 as int32_t,
            b"invalid call to modified(), entity '%s' does not have component '%s'\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                entity,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )),
            flecs_errstr_2(ecs_id_str(world, component)),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if ecs_has_id(world, entity, component) {
        } else {
            __assert_fail(
                b"ecs_has_id(world, entity, component)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1918 as ::core::ffi::c_uint,
                b"void ecs_modified_id(ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    let mut table: *mut ecs_table_t = (*r).table;
    flecs_notify_on_set(
        world,
        table,
        ((*r).row & 0x7ffffff as uint32_t) as int32_t,
        component,
        true_0 != 0,
        NULL,
    );
    flecs_table_mark_dirty(world, table, component as ecs_entity_t as ecs_entity_t);
    flecs_commands_end(world, stage);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_set_id_move(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
    mut size: size_t,
    mut ptr: *mut ::core::ffi::c_void,
    mut cmd_kind: ecs_cmd_kind_t,
) {
    flecs_check_exclusive_world_access_write(world);
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    let mut dst: flecs_component_ptr_t = flecs_ensure(
        world,
        entity,
        component,
        r,
        flecs_ito_(
            ::core::mem::size_of::<int32_t>() as size_t,
            flecs_signed_int32_t__ != 0,
            false_0 != 0,
            size as uint64_t,
            b"illegal conversion from value (size) to type int32_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as ecs_size_t,
    );
    if dst.ptr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"dst.ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1944 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !dst.ptr.is_null() {
        } else {
            __assert_fail(
                b"dst.ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1944 as ::core::ffi::c_uint,
                b"void flecs_set_id_move(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, void *, ecs_cmd_kind_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ti: *const ecs_type_info_t = dst.ti;
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1947 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !ti.is_null() {
        } else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1947 as ::core::ffi::c_uint,
                b"void flecs_set_id_move(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, void *, ecs_cmd_kind_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*ti).hooks.on_replace.is_some() {
        flecs_invoke_replace_hook(world, (*r).table, entity, component, dst.ptr, ptr, ti);
    }
    ecs_table_lock(world, (*r).table);
    if cmd_kind as ::core::ffi::c_uint != EcsCmdEmplace as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_type_info_move_dtor(dst.ptr, ptr, 1 as int32_t, ti);
    } else {
        flecs_type_info_ctor_move_dtor(dst.ptr, ptr, 1 as int32_t, ti);
    }
    ecs_table_unlock(world, (*r).table);
    flecs_table_mark_dirty(world, (*r).table, component as ecs_entity_t as ecs_entity_t);
    if cmd_kind as ::core::ffi::c_uint == EcsCmdSet as ::core::ffi::c_int as ::core::ffi::c_uint {
        let mut table: *mut ecs_table_t = (*r).table;
        if (*table).flags & EcsTableHasOnSet as ecs_flags32_t != 0 || (*ti).hooks.on_set.is_some() {
            flecs_notify_on_set(
                world,
                table,
                ((*r).row & 0x7ffffff as uint32_t) as int32_t,
                component,
                true_0 != 0,
                dst.ptr,
            );
        }
    } else if cmd_kind as ::core::ffi::c_uint
        == EcsCmdSetDontFragment as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        flecs_notify_on_set(
            world,
            (*r).table,
            ((*r).row & 0x7ffffff as uint32_t) as int32_t,
            component,
            true_0 != 0,
            dst.ptr,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_set_id(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
    mut size: size_t,
    mut ptr: *const ::core::ffi::c_void,
) {
    let mut current_block: u64;
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1988 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1988 as ::core::ffi::c_uint,
                b"void ecs_set_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1989 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"set\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1989 as ::core::ffi::c_uint,
                b"void ecs_set_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1990 as int32_t,
            b"invalid component '%s' passed to %s() for entity '%s': %s\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            b"set\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr_1(ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                entity,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )),
            flecs_id_invalid_reason(world, component),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_id_is_valid(world, component) {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1990 as ::core::ffi::c_uint,
                b"void ecs_set_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size != 0 as size_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1991 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if size != 0 as size_t {
        } else {
            __assert_fail(
                b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1991 as ::core::ffi::c_uint,
                b"void ecs_set_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if ptr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1996 as int32_t,
            b"invalid call to set() for component '%s' and entity '%s': no component value provided\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            flecs_errstr_1(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !ptr.is_null() {
        } else {
            __assert_fail(
                b"ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1996 as ::core::ffi::c_uint,
                b"void ecs_set_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if component == FLECS_IDEcsParentID_ {
        if !((*(ptr as *const EcsParent)).value != 0 as ecs_entity_t
            && ecs_is_alive(world, (*(ptr as *const EcsParent)).value) as ::core::ffi::c_int != 0)
        {
            ecs_assert_log_(
                1 as int32_t,
                b"((const EcsParent*)ptr)->value != 0 && ecs_is_alive(world, ((const EcsParent*)ptr)->value)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2002 as int32_t,
                b"cannot set Parent component to 0 or to entity that is not alive\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_4: {
            if (*(ptr as *const EcsParent)).value != 0 as ecs_entity_t
                && ecs_is_alive(world, (*(ptr as *const EcsParent)).value) as ::core::ffi::c_int
                    != 0
            {
            } else {
                __assert_fail(
                    b"((const EcsParent*)ptr)->value != 0 && ecs_is_alive(world, ((const EcsParent*)ptr)->value)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2002 as ::core::ffi::c_uint,
                    b"void ecs_set_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, const void *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if flecs_defer_cmd(stage, deferred) {
        flecs_defer_set(
            world,
            stage,
            entity,
            component,
            flecs_ito_(
                ::core::mem::size_of::<ecs_size_t>() as size_t,
                flecs_signed_ecs_size_t__ != 0,
                false_0 != 0,
                size as uint64_t,
                b"illegal conversion from value ((size)) to type ecs_size_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as ecs_size_t,
            ptr as uintptr_t as *mut ::core::ffi::c_void,
        );
        return;
    }
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    let mut dst: flecs_component_ptr_t = flecs_ensure(
        world,
        entity,
        component,
        r,
        flecs_ito_(
            ::core::mem::size_of::<int32_t>() as size_t,
            flecs_signed_int32_t__ != 0,
            false_0 != 0,
            size as uint64_t,
            b"illegal conversion from value (size) to type int32_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as ecs_size_t,
    );
    if dst.ptr.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"dst.ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2017 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_5: {
        if !dst.ptr.is_null() {
        } else {
            __assert_fail(
                b"dst.ptr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2017 as ::core::ffi::c_uint,
                b"void ecs_set_id(ecs_world_t *, ecs_entity_t, ecs_id_t, size_t, const void *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if component < FLECS_HI_COMPONENT_ID as ecs_id_t {
        if (*world).non_trivial_set[component as usize] == 0 {
            memcpy(dst.ptr, ptr, size);
            current_block = 13604020568709278931;
        } else {
            current_block = 1924505913685386279;
        }
    } else {
        current_block = 1924505913685386279;
    }
    match current_block {
        1924505913685386279 => {
            flecs_copy_id(world, entity, r, component, size, dst.ptr, ptr, dst.ti);
        }
        _ => {}
    }
    flecs_commands_end(world, stage);
}
unsafe extern "C" fn flecs_can_toggle(
    mut world: *mut ecs_world_t,
    mut component: ecs_id_t,
) -> bool {
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, component);
    if cr.is_null() {
        return ecs_has_id(
            world,
            component as ecs_entity_t as ecs_entity_t,
            EcsCanToggle as ecs_id_t as ecs_id_t,
        );
    }
    return (*cr).flags & EcsIdCanToggle as ecs_flags32_t != 0 as ecs_flags32_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_enable_id(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
    mut enable: bool,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2054 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2054 as ::core::ffi::c_uint,
                b"void ecs_enable_id(ecs_world_t *, ecs_entity_t, ecs_id_t, _Bool)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if !ecs_is_valid(world, entity) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_is_valid(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2058 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if ecs_is_valid(world, entity) {
        } else {
            __assert_fail(
                b"ecs_is_valid(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2058 as ::core::ffi::c_uint,
                b"void ecs_enable_id(ecs_world_t *, ecs_entity_t, ecs_id_t, _Bool)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2059 as int32_t,
            b"invalid component '%s' passed to %s() for entity '%s': %s\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            b"enable_component\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr_1(ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                entity,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )),
            flecs_id_invalid_reason(world, component),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_id_is_valid(world, component) {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2059 as ::core::ffi::c_uint,
                b"void ecs_enable_id(ecs_world_t *, ecs_entity_t, ecs_id_t, _Bool)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !flecs_can_toggle(world, component) {
        ecs_assert_log_(
            1 as int32_t,
            b"flecs_can_toggle(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2062 as int32_t,
            b"cannot enable/disable component '%s' as it does not have the CanToggle trait\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if flecs_can_toggle(world, component) {
        } else {
            __assert_fail(
                b"flecs_can_toggle(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2062 as ::core::ffi::c_uint,
                b"void ecs_enable_id(ecs_world_t *, ecs_entity_t, ecs_id_t, _Bool)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut bs_id: ecs_entity_t =
        component as ecs_entity_t as ecs_entity_t | ECS_TOGGLE as ecs_entity_t as ecs_entity_t;
    ecs_add_id(
        if deferred as ::core::ffi::c_int != 0 {
            stage as *mut ecs_world_t
        } else {
            world
        },
        entity,
        bs_id as ecs_id_t as ecs_id_t,
    );
    if flecs_defer_enable(
        stage,
        deferred,
        entity,
        component as ecs_entity_t as ecs_entity_t,
        enable,
    ) {
        return;
    }
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    let mut table: *mut ecs_table_t = (*r).table;
    if (*table).__0.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table->_ != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2074 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !(*table).__0.is_null() {
        } else {
            __assert_fail(
                b"table->_ != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2074 as ::core::ffi::c_uint,
                b"void ecs_enable_id(ecs_world_t *, ecs_entity_t, ecs_id_t, _Bool)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut bs: *mut ecs_bitset_t = flecs_table_get_toggle(table, component);
    if bs.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"bs != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2078 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if !bs.is_null() {
        } else {
            __assert_fail(
                b"bs != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2078 as ::core::ffi::c_uint,
                b"void ecs_enable_id(ecs_world_t *, ecs_entity_t, ecs_id_t, _Bool)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_bitset_set(bs, ((*r).row & 0x7ffffff as uint32_t) as int32_t, enable);
    flecs_commands_end(world, stage);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_is_enabled_id(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) -> bool {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2092 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2092 as ::core::ffi::c_uint,
                b"_Bool ecs_is_enabled_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2093 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"is_enabled\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2093 as ::core::ffi::c_uint,
                b"_Bool ecs_is_enabled_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, component) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2094 as int32_t,
            b"invalid component '%s' passed to %s() for entity '%s': %s\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, component)),
            b"is_enabled\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr_1(ecs_get_path_w_sep(
                world,
                0 as ecs_entity_t,
                entity,
                b".\0" as *const u8 as *const ::core::ffi::c_char,
                ::core::ptr::null::<::core::ffi::c_char>(),
            )),
            flecs_id_invalid_reason(world, component),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_id_is_valid(world, component) {
        } else {
            __assert_fail(
                b"ecs_id_is_valid(world, component)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2094 as ::core::ffi::c_uint,
                b"_Bool ecs_is_enabled_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2100 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2100 as ::core::ffi::c_uint,
                b"_Bool ecs_is_enabled_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut table: *mut ecs_table_t = (*r).table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2102 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2102 as ::core::ffi::c_uint,
                b"_Bool ecs_is_enabled_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut bs: *mut ecs_bitset_t = flecs_table_get_toggle(table, component);
    if bs.is_null() {
        return ecs_has_id(world, entity, component);
    }
    return flecs_bitset_get(bs, ((*r).row & 0x7ffffff as uint32_t) as int32_t);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_set_child_order(
    mut world: *mut ecs_world_t,
    mut parent: ecs_entity_t,
    mut children: *const ecs_entity_t,
    mut child_count: int32_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2122 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2122 as ::core::ffi::c_uint,
                b"void ecs_set_child_order(ecs_world_t *, ecs_entity_t, const ecs_entity_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_is_alive(world, parent) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_is_alive(world, parent)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2123 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if ecs_is_alive(world, parent) {
        } else {
            __assert_fail(
                b"ecs_is_alive(world, parent)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2123 as ::core::ffi::c_uint,
                b"void ecs_set_child_order(ecs_world_t *, ecs_entity_t, const ecs_entity_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(children.is_null() || child_count != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"children == NULL || child_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2126 as int32_t,
            b"children array passed to set_child_order() cannot be NULL if child_count is not 0\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if children.is_null() || child_count != 0 {
        } else {
            __assert_fail(
                b"children == ((void*)0) || child_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2126 as ::core::ffi::c_uint,
                b"void ecs_set_child_order(ecs_world_t *, ecs_entity_t, const ecs_entity_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(!children.is_null() || child_count == 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"children != NULL || !child_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2129 as int32_t,
            b"children array passed to set_child_order() cannot be not-NULL if child_count is 0\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !children.is_null() || child_count == 0 {
        } else {
            __assert_fail(
                b"children != ((void*)0) || !child_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2129 as ::core::ffi::c_uint,
                b"void ecs_set_child_order(ecs_world_t *, ecs_entity_t, const ecs_entity_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"!(world->flags & EcsWorldMultiThreaded)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2131 as int32_t,
            b"cannot call set_child_order() while in multithreaded mode\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int == 0 {
        } else {
            __assert_fail(
                b"!(world->flags & (1u << 7))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2131 as ::core::ffi::c_uint,
                b"void ecs_set_child_order(ecs_world_t *, ecs_entity_t, const ecs_entity_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_stage_from_world(&raw mut world);
    flecs_check_exclusive_world_access_write(world);
    flecs_ordered_children_reorder(world, parent, children, child_count);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_ordered_children(
    mut world: *const ecs_world_t,
    mut parent: ecs_entity_t,
) -> ecs_entities_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2147 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2147 as ::core::ffi::c_uint,
                b"ecs_entities_t ecs_get_ordered_children(const ecs_world_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_is_alive(world, parent) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_is_alive(world, parent)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2148 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if ecs_is_alive(world, parent) {
        } else {
            __assert_fail(
                b"ecs_is_alive(world, parent)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2148 as ::core::ffi::c_uint,
                b"ecs_entities_t ecs_get_ordered_children(const ecs_world_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    flecs_check_exclusive_world_access_read(world);
    let mut cr: *mut ecs_component_record_t = flecs_components_get(
        world,
        ECS_PAIR
            | ((EcsChildOf as ecs_id_t) << 32 as ::core::ffi::c_int)
                .wrapping_add(parent as uint32_t as ecs_id_t),
    );
    if !(!cr.is_null() && (*cr).flags & (1 as ecs_flags32_t) << 24 as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"cr != NULL && (cr->flags & EcsIdOrderedChildren)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2161 as int32_t,
            b"invalid call to get_ordered_children(): parent '%s' does not have the OrderedChildren trait\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    parent,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !cr.is_null() && (*cr).flags & (1 as ecs_flags32_t) << 24 as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"cr != ((void*)0) && (cr->flags & (1u << 24))\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2161 as ::core::ffi::c_uint,
                b"ecs_entities_t ecs_get_ordered_children(const ecs_world_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*cr).pair.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr->pair != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2163 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !(*cr).pair.is_null() {
        } else {
            __assert_fail(
                b"cr->pair != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2163 as ::core::ffi::c_uint,
                b"ecs_entities_t ecs_get_ordered_children(const ecs_world_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return ecs_entities_t {
        ids: ecs_vec_first(&raw mut (*(*cr).pair).ordered_children) as *const ecs_entity_t,
        count: ecs_vec_count(&raw mut (*(*cr).pair).ordered_children),
        alive_count: ecs_vec_count(&raw mut (*(*cr).pair).ordered_children),
    };
}
unsafe extern "C" fn flecs_parent_matches_childof(
    mut table: *mut ecs_table_t,
    mut r: *const ecs_record_t,
    mut component: ecs_id_t,
) -> bool {
    if component as uint32_t as ecs_entity_t == EcsWildcard {
        return true_0 != 0;
    }
    let mut column: int32_t =
        *(*table).component_map.offset(FLECS_IDEcsParentID_ as isize) as int32_t;
    let mut p: *mut EcsParent = flecs_table_get_component(
        table,
        column - 1 as int32_t,
        ((*r).row & 0x7ffffff as uint32_t) as int32_t,
    )
    .ptr as *mut EcsParent;
    return (*p).value as uint32_t == component as uint32_t;
}
#[no_mangle]
#[inline(always)]
pub unsafe extern "C" fn ecs_has_id(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) -> bool {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2194 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2194 as ::core::ffi::c_uint,
                b"_Bool ecs_has_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2195 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"has\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2195 as ::core::ffi::c_uint,
                b"_Bool ecs_has_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(component != 0 as ecs_id_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"component != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2197 as int32_t,
            b"invalid component passed to has(): component cannot be 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if component != 0 as ecs_id_t {
        } else {
            __assert_fail(
                b"component != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2197 as ::core::ffi::c_uint,
                b"_Bool ecs_has_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut trivial_lookup: bool = component < FLECS_HI_COMPONENT_ID as ecs_id_t
        && (*world).non_trivial_lookup[component as usize] == 0;
    let mut r: *mut ecs_record_t = flecs_entity_index_get_any(
        &raw const (*world).store.entity_index,
        entity as uint64_t as uint64_t,
    );
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2206 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2206 as ::core::ffi::c_uint,
                b"_Bool ecs_has_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut table: *mut ecs_table_t = (*r).table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2208 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2208 as ::core::ffi::c_uint,
                b"_Bool ecs_has_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if trivial_lookup {
        return *(*table).component_map.offset(component as isize) as ::core::ffi::c_int
            != 0 as ::core::ffi::c_int;
    }
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, component);
    let mut can_inherit: bool = false_0 != 0;
    if !cr.is_null() {
        let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, table);
        if !tr.is_null() {
            return true_0 != 0;
        }
        if (*cr).flags
            & (EcsIdDontFragment as ecs_flags32_t | EcsIdMatchDontFragment as ecs_flags32_t)
            != 0
        {
            if flecs_component_sparse_has(cr, entity) {
                return true_0 != 0;
            } else {
                return !flecs_get_base_component(world, table, component, cr, 0 as int32_t)
                    .is_null();
            }
        }
        if ((component as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
            == EcsChildOf
            && (*table).flags & EcsTableHasParent as ecs_flags32_t != 0
        {
            return flecs_parent_matches_childof(table, r, component);
        }
        can_inherit = (*cr).flags & EcsIdOnInstantiateInherit as ecs_flags32_t != 0;
    }
    if (*table).flags & EcsTableHasIsA as ecs_flags32_t == 0 {
        return false_0 != 0;
    }
    if !can_inherit {
        return false_0 != 0;
    }
    let mut tr_0: *mut ecs_table_record_t = ::core::ptr::null_mut::<ecs_table_record_t>();
    let mut column: int32_t = ecs_search_relation(
        world,
        table,
        0 as int32_t,
        component,
        EcsIsA,
        0 as ecs_flags64_t,
        ::core::ptr::null_mut::<ecs_entity_t>(),
        ::core::ptr::null_mut::<ecs_id_t>(),
        &raw mut tr_0,
    );
    if column == -(1 as int32_t) {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
#[inline(always)]
pub unsafe extern "C" fn ecs_owns_id(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut component: ecs_id_t,
) -> bool {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2268 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2268 as ::core::ffi::c_uint,
                b"_Bool ecs_owns_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2269 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"owns\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2269 as ::core::ffi::c_uint,
                b"_Bool ecs_owns_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(component != 0 as ecs_id_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"component != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2271 as int32_t,
            b"invalid component passed to owns(): component cannot be 0\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if component != 0 as ecs_id_t {
        } else {
            __assert_fail(
                b"component != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2271 as ::core::ffi::c_uint,
                b"_Bool ecs_owns_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut trivial_lookup: bool = component < FLECS_HI_COMPONENT_ID as ecs_id_t
        && (*world).non_trivial_lookup[component as usize] == 0;
    let mut r: *mut ecs_record_t = flecs_entity_index_get_any(
        &raw const (*world).store.entity_index,
        entity as uint64_t as uint64_t,
    );
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2280 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2280 as ::core::ffi::c_uint,
                b"_Bool ecs_owns_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut table: *mut ecs_table_t = (*r).table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2282 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2282 as ::core::ffi::c_uint,
                b"_Bool ecs_owns_id(const ecs_world_t *, ecs_entity_t, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if component < FLECS_HI_COMPONENT_ID as ecs_id_t {
        let mut column: int16_t = *(*table).component_map.offset(component as isize);
        if trivial_lookup {
            return column as ::core::ffi::c_int != 0 as ::core::ffi::c_int;
        }
        if column as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
            return true_0 != 0;
        }
    }
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, component);
    if !cr.is_null() {
        let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, table);
        if !tr.is_null() {
            return true_0 != 0;
        }
        if (*cr).flags
            & (EcsIdDontFragment as ecs_flags32_t | EcsIdMatchDontFragment as ecs_flags32_t)
            != 0
        {
            return flecs_component_sparse_has(cr, entity);
        }
        if ((component as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t
            == EcsChildOf
            && (*table).flags & EcsTableHasParent as ecs_flags32_t != 0
        {
            return flecs_parent_matches_childof(table, r, component);
        }
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_target(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut rel: ecs_entity_t,
    mut index: int32_t,
) -> ecs_entity_t {
    let mut pair_id: ecs_id_t = 0;
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2322 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2322 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_target(const ecs_world_t *, ecs_entity_t, ecs_entity_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2323 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"get_target\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2323 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_target(const ecs_world_t *, ecs_entity_t, ecs_entity_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(rel != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"rel != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2324 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if rel != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"rel != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2324 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_target(const ecs_world_t *, ecs_entity_t, ecs_entity_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if index < 0 as int32_t {
        return 0 as ecs_entity_t;
    }
    if rel == EcsChildOf {
        if index > 0 as int32_t {
            return 0 as ecs_entity_t;
        }
        return ecs_get_parent(world, entity);
    }
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2340 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2340 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_target(const ecs_world_t *, ecs_entity_t, ecs_entity_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut table: *mut ecs_table_t = (*r).table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2342 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2342 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_target(const ecs_world_t *, ecs_entity_t, ecs_entity_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut wc: ecs_id_t = ECS_PAIR
        | ((rel as ecs_id_t) << 32 as ::core::ffi::c_int)
            .wrapping_add(EcsWildcard as uint32_t as ecs_id_t);
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, wc);
    if cr.is_null() {
        if index == 0 {
            return flecs_get_prefab_instance_child(world, entity, rel);
        }
        return 0 as ecs_entity_t;
    }
    let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, table);
    if tr.is_null() {
        if (*cr).flags & EcsIdDontFragment as ecs_flags32_t != 0 {
            if (*cr).flags & EcsIdExclusive as ecs_flags32_t != 0 {
                if index > 0 as int32_t {
                    return 0 as ecs_entity_t;
                }
                let mut tgt: *mut ecs_entity_t = flecs_sparse_get(
                    (*cr).sparse as *const ecs_sparse_t,
                    ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
                    entity as uint64_t as uint64_t,
                ) as *mut ecs_entity_t;
                if !tgt.is_null() {
                    return *tgt;
                }
            } else {
                let mut type_0: *mut ecs_type_t = flecs_sparse_get(
                    (*cr).sparse as *const ecs_sparse_t,
                    ::core::mem::size_of::<ecs_type_t>() as ecs_size_t,
                    entity as uint64_t as uint64_t,
                ) as *mut ecs_type_t;
                if !type_0.is_null() && index < (*type_0).count {
                    return *(*type_0).array.offset(index as isize) as ecs_entity_t as ecs_entity_t;
                }
            }
        }
        if !((*cr).flags & EcsIdOnInstantiateInherit as ecs_flags32_t != 0) {
            return 0 as ecs_entity_t;
        }
    } else if index >= (*tr).count as int32_t {
        index = (index as ::core::ffi::c_int - (*tr).count as ::core::ffi::c_int) as int32_t;
    } else {
        pair_id = *(*table)
            .type_0
            .array
            .offset(((*tr).index as int32_t + index) as isize);
        if !(pair_id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        {
            return flecs_entity_index_get_alive(
                &raw const (*world).store.entity_index,
                pair_id as uint64_t as uint64_t,
            ) as ecs_entity_t;
        } else {
            return pair_id as uint32_t as ecs_entity_t;
        }
    }
    if (*table).flags & EcsTableHasIsA as ecs_flags32_t != 0 {
        let mut tr_isa: *const ecs_table_record_t =
            flecs_component_get_table((*world).cr_isa_wildcard, table);
        if tr_isa.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"tr_isa != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2399 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_4: {
            if !tr_isa.is_null() {
            } else {
                __assert_fail(
                    b"tr_isa != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2399 as ::core::ffi::c_uint,
                    b"ecs_entity_t ecs_get_target(const ecs_world_t *, ecs_entity_t, ecs_entity_t, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut ids: *mut ecs_id_t = (*table).type_0.array;
        let mut i: int32_t = (*tr_isa).index as int32_t;
        let mut end: int32_t = i + (*tr_isa).count as int32_t;
        while i < end {
            let mut isa_pair: ecs_id_t = *ids.offset(i as isize);
            let mut base: ecs_entity_t = ecs_get_alive(world, isa_pair as uint32_t as ecs_entity_t);
            if !(base != 0 as ecs_entity_t) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"base != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2406 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_5: {
                if base != 0 as ecs_entity_t {
                } else {
                    __assert_fail(
                        b"base != 0\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        2406 as ::core::ffi::c_uint,
                        b"ecs_entity_t ecs_get_target(const ecs_world_t *, ecs_entity_t, ecs_entity_t, int32_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut t: ecs_entity_t = ecs_get_target(world, base, rel, index);
            if t != 0 {
                return t;
            }
            i += 1;
        }
    }
    return 0 as ecs_entity_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_parent(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2422 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2422 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_parent(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2423 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"get_parent\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2423 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_parent(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2428 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2428 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_parent(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut table: *mut ecs_table_t = (*r).table;
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2430 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2430 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_parent(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*table).flags & EcsTableHasParent as ecs_flags32_t != 0 {
        let mut column: int32_t =
            *(*table).component_map.offset(FLECS_IDEcsParentID_ as isize) as int32_t;
        if !(column > 0 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"column > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2434 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if column > 0 as int32_t {
            } else {
                __assert_fail(
                    b"column > 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2434 as ::core::ffi::c_uint,
                    b"ecs_entity_t ecs_get_parent(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        let mut p: *mut EcsParent = ecs_table_get_column(
            table,
            column - 1 as int32_t,
            ((*r).row & 0x7ffffff as uint32_t) as int32_t,
        ) as *mut EcsParent;
        if !ecs_is_valid(world, (*p).value) {
            ecs_assert_log_(
                1 as int32_t,
                b"ecs_is_valid(world, p->value)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2439 as int32_t,
                b"Parent component points to invalid parent %u\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*p).value,
                entity,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_4: {
            if ecs_is_valid(world, (*p).value) {
            } else {
                __assert_fail(
                    b"ecs_is_valid(world, p->value)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2439 as ::core::ffi::c_uint,
                    b"ecs_entity_t ecs_get_parent(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        return (*p).value;
    }
    let mut cr: *mut ecs_component_record_t = (*world).cr_childof_wildcard;
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2444 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_5: {
        if !cr.is_null() {
        } else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2444 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_parent(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, table);
    if tr.is_null() {
        return 0 as ecs_entity_t;
    }
    let mut id: ecs_entity_t =
        *(*table).type_0.array.offset((*tr).index as isize) as ecs_entity_t as ecs_entity_t;
    return flecs_entity_index_get_alive(
        &raw const (*world).store.entity_index,
        id as uint32_t as uint64_t,
    ) as ecs_entity_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_new_w_parent(
    mut world: *mut ecs_world_t,
    mut parent: ecs_entity_t,
    mut name: *const ::core::ffi::c_char,
) -> ecs_entity_t {
    let mut deferred: bool = ecs_is_stage(world);
    let mut stage: *mut ecs_stage_t = flecs_stage_from_world(&raw mut world);
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2464 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2464 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_parent(ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637377 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_world_t_magic\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2464 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637377 as int32_t {
        } else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2464 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_parent(ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"!(world->flags & EcsWorldMultiThreaded)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2466 as int32_t,
            b"cannot create new entity while world is multithreaded\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int == 0 {
        } else {
            __assert_fail(
                b"!(world->flags & (1u << 7))\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2466 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_parent(ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(parent != 0 as ecs_entity_t) {
        ecs_assert_log_(
            1 as int32_t,
            b"parent != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2468 as int32_t,
            b"cannot set Parent component with 0 entity\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if parent != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"parent != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2468 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_parent(ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_is_alive(world, parent) {
        ecs_assert_log_(
            1 as int32_t,
            b"ecs_is_alive(world, parent)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2470 as int32_t,
            b"cannot set Parent component to entity that is not alive\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if ecs_is_alive(world, parent) {
        } else {
            __assert_fail(
                b"ecs_is_alive(world, parent)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2470 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_parent(ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut cr: *mut ecs_component_record_t = flecs_components_ensure(
        world,
        ECS_PAIR
            | ((EcsChildOf as ecs_id_t) << 32 as ::core::ffi::c_int)
                .wrapping_add(parent as uint32_t as ecs_id_t),
    );
    if cr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2474 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if !cr.is_null() {
        } else {
            __assert_fail(
                b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2474 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_parent(ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut pr: *mut ecs_pair_record_t = (*cr).pair;
    if pr.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"pr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2477 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_5: {
        if !pr.is_null() {
        } else {
            __assert_fail(
                b"pr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2477 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_parent(ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut entity: ecs_entity_t = 0 as ecs_entity_t;
    if !name.is_null() {
        let mut name_index: *mut ecs_hashmap_t = (*pr).name_index;
        if !name_index.is_null() {
            entity = flecs_name_index_find(name_index, name, 0 as ecs_size_t, 0 as uint64_t)
                as ecs_entity_t;
            if entity != 0 {
                return entity;
            }
        }
    }
    if deferred {
        if !name.is_null() {
            let mut cmd: *mut ecs_commands_t = (*stage).cmd;
            while !cmd.is_null() {
                let mut commands: *mut ecs_cmd_t =
                    ecs_vec_first(&raw mut (*cmd).queue) as *mut ecs_cmd_t;
                let mut i: int32_t = 0;
                let mut count: int32_t = ecs_vec_count(&raw mut (*cmd).queue);
                i = count - 1 as int32_t;
                while i >= 0 as int32_t {
                    let mut c: *mut ecs_cmd_t = commands.offset(i as isize) as *mut ecs_cmd_t;
                    if (*c).kind as ::core::ffi::c_uint
                        == EcsCmdPath as ::core::ffi::c_int as ::core::ffi::c_uint
                        && (*c).id == parent
                        && !(*c).is._1.value.is_null()
                        && strcmp((*c).is._1.value as *const ::core::ffi::c_char, name) == 0
                    {
                        return (*c).entity;
                    }
                    i -= 1;
                }
                cmd = (*cmd).prev as *mut ecs_commands_t;
            }
        }
        let mut stage_world: *mut ecs_world_t = stage as *mut ecs_world_t;
        entity = ecs_new(stage_world);
        let mut fresh2: EcsParent = EcsParent { value: parent };
        ecs_set_id(
            stage_world,
            entity,
            FLECS_IDEcsParentID_ as ecs_id_t as ecs_id_t,
            ::core::mem::size_of::<EcsParent>() as size_t,
            &raw mut fresh2 as *const ::core::ffi::c_void,
        );
        if !name.is_null() {
            flecs_defer_path(stage, parent, entity, name);
        }
        return entity;
    }
    if (*world).flags & (1 as ecs_flags32_t) << 1 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"!(world->flags & EcsWorldReadonly)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2517 as int32_t,
            b"cannot create entity while world is readonly\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_6: {
        if (*world).flags & (1 as ecs_flags32_t) << 1 as ::core::ffi::c_int == 0 {
        } else {
            __assert_fail(
                b"!(world->flags & (1u << 1))\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2517 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_parent(ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut type_ids: [ecs_id_t; 2] = [
        FLECS_IDEcsParentID_,
        ECS_VALUE_PAIR
            | ((EcsParentDepth as ecs_id_t) << 32 as ::core::ffi::c_int)
                .wrapping_add((*pr).depth as uint32_t as ecs_id_t),
    ];
    let mut type_0: ecs_type_t = ecs_type_t {
        array: &raw mut type_ids as *mut ecs_id_t,
        count: 2 as int32_t,
    };
    let mut table: *mut ecs_table_t = flecs_table_find_or_create(world, &raw mut type_0);
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2525 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_7: {
        if !table.is_null() {
        } else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2525 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_parent(ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !name.is_null() {
        let mut name_diff: ecs_table_diff_t = ecs_table_diff_t {
            added: ecs_type_t {
                array: ::core::ptr::null_mut::<ecs_id_t>(),
                count: 0,
            },
            removed: ecs_type_t {
                array: ::core::ptr::null_mut::<ecs_id_t>(),
                count: 0,
            },
            added_flags: 0,
            removed_flags: 0,
        };
        let mut name_id: ecs_id_t = ECS_PAIR
            | ((FLECS_IDEcsIdentifierID_ as ecs_id_t) << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsName as uint32_t as ecs_id_t);
        table = flecs_table_traverse_add(world, table, &raw mut name_id, &raw mut name_diff);
        if table.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2531 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_8: {
            if !table.is_null() {
            } else {
                __assert_fail(
                    b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2531 as ::core::ffi::c_uint,
                    b"ecs_entity_t ecs_new_w_parent(ecs_world_t *, ecs_entity_t, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    entity = flecs_new_id(world);
    let mut r: *mut ecs_record_t = flecs_entities_get(world, entity);
    let mut flags: ecs_flags32_t = (*table).flags & EcsTableAddEdgeFlags as ecs_flags32_t;
    let mut table_diff: ecs_table_diff_t = ecs_table_diff_t {
        added: (*table).type_0,
        removed: ecs_type_t {
            array: ::core::ptr::null_mut::<ecs_id_t>(),
            count: 0,
        },
        added_flags: flags,
        removed_flags: 0,
    };
    let mut row: int32_t = ecs_table_count(table);
    flecs_table_append(world, table, entity, true_0 != 0, false_0 != 0);
    (*r).table = table;
    (*r).row = row as uint32_t;
    let mut parent_column: int32_t =
        *(*table).component_map.offset(FLECS_IDEcsParentID_ as isize) as int32_t;
    if !(parent_column > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"parent_column > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2549 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_9: {
        if parent_column > 0 as int32_t {
        } else {
            __assert_fail(
                b"parent_column > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2549 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_new_w_parent(ecs_world_t *, ecs_entity_t, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut parent_ptr: *mut EcsParent = (*(*table)
        .data
        .columns
        .offset((parent_column - 1 as int32_t) as isize))
    .data as *mut EcsParent;
    parent_ptr = parent_ptr.offset(row as isize) as *mut EcsParent;
    (*parent_ptr).value = parent;
    flecs_commands_begin(world, stage);
    flecs_actions_new(
        world,
        table,
        row,
        1 as int32_t,
        &raw mut table_diff,
        0 as ecs_flags32_t,
        true_0 != 0,
        EcsWildcard as ecs_id_t as ecs_id_t,
    );
    if !name.is_null() {
        flecs_set_identifier(
            world,
            ::core::ptr::null_mut::<ecs_stage_t>(),
            entity,
            EcsName,
            name,
        );
    }
    flecs_add_non_fragmenting_child_w_records(world, parent, entity, cr, r);
    flecs_notify_on_set(
        world,
        table,
        row,
        FLECS_IDEcsParentID_ as ecs_id_t as ecs_id_t,
        true_0 != 0,
        parent_ptr as *mut ::core::ffi::c_void,
    );
    flecs_commands_end(world, stage);
    return entity;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_target_for_id(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut rel: ecs_entity_t,
    mut component: ecs_id_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2582 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2582 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_target_for_id(const ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2583 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"get_target_for_id\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2583 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_target_for_id(const ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if component == 0 {
        return ecs_get_target(world, entity, rel, 0 as int32_t);
    }
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut table: *mut ecs_table_t = ecs_get_table(world, entity);
    let mut src: ecs_entity_t = 0 as ecs_entity_t;
    if rel != 0 {
        let mut cr: *mut ecs_component_record_t = flecs_components_get(world, component);
        if cr.is_null() {
            return 0 as ecs_entity_t;
        }
        let mut column: int32_t = ecs_search_relation_for_entity(
            world,
            entity,
            component,
            ECS_PAIR as ecs_entity_t as ecs_entity_t
                | (rel << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_entity_t),
            true_0 != 0,
            cr,
            &raw mut src,
            ::core::ptr::null_mut::<ecs_id_t>(),
            ::core::ptr::null_mut::<*mut ecs_table_record_t>(),
        );
        if column == -(1 as int32_t) {
            return 0 as ecs_entity_t;
        }
    } else if !table.is_null() {
        let mut ids: *mut ecs_id_t = (*table).type_0.array;
        let mut i: int32_t = 0;
        let mut count: int32_t = (*table).type_0.count;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut ent: ecs_id_t = *ids.offset(i as isize);
            if ent as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK != 0 {
                break;
            }
            if ecs_has_id(world, ent as ecs_entity_t as ecs_entity_t, component) {
                src = ent as ecs_entity_t;
                break;
            } else {
                i += 1;
            }
        }
    }
    return src;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_depth(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
    mut rel: ecs_entity_t,
) -> int32_t {
    if !ecs_is_valid(world, rel) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_is_valid(world, rel)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2635 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if ecs_is_valid(world, rel) {
        } else {
            __assert_fail(
                b"ecs_is_valid(world, rel)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2635 as ::core::ffi::c_uint,
                b"int32_t ecs_get_depth(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2636 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"get_depth\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2636 as ::core::ffi::c_uint,
                b"int32_t ecs_get_depth(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_has_id(world, rel, EcsAcyclic as ecs_id_t as ecs_id_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_has_id(world, rel, EcsAcyclic)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2641 as int32_t,
            b"cannot determine depth for non-acyclic relationship '%s' (add Acyclic trait to relationship)\0"
                as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(
                ecs_get_path_w_sep(
                    world,
                    0 as ecs_entity_t,
                    rel,
                    b".\0" as *const u8 as *const ::core::ffi::c_char,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                ),
            ),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_has_id(world, rel, EcsAcyclic as ecs_id_t as ecs_id_t) {
        } else {
            __assert_fail(
                b"ecs_has_id(world, rel, EcsAcyclic)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2641 as ::core::ffi::c_uint,
                b"int32_t ecs_get_depth(const ecs_world_t *, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut table: *mut ecs_table_t = ecs_get_table(world, entity);
    if !table.is_null() {
        return ecs_table_get_depth(world, table, rel);
    }
    return 0 as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_is_valid(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> bool {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2658 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2658 as ::core::ffi::c_uint,
                b"_Bool ecs_is_valid(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    flecs_check_exclusive_world_access_read(world);
    if entity == 0 {
        return false_0 != 0;
    }
    if entity as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK != 0 {
        return false_0 != 0;
    }
    if entity & !(0xff00ffffffffffff as ecs_entity_t) != 0 {
        return false_0 != 0;
    }
    return ecs_is_alive(world, entity);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strip_generation(mut e: ecs_entity_t) -> ecs_id_t {
    if e as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK == 0 {
        e = (e as ::core::ffi::c_ulonglong & !ECS_GENERATION_MASK) as ecs_entity_t;
    }
    return e as ecs_id_t as ecs_id_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_is_alive(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> bool {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2701 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2701 as ::core::ffi::c_uint,
                b"_Bool ecs_is_alive(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2702 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2702 as ::core::ffi::c_uint,
                b"_Bool ecs_is_alive(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    flecs_check_exclusive_world_access_read(world);
    return flecs_entity_index_is_alive(
        &raw const (*world).store.entity_index,
        entity as uint64_t as uint64_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_alive(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2717 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2717 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_get_alive(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if entity == 0 {
        return 0 as ecs_entity_t;
    }
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    flecs_check_exclusive_world_access_read(world);
    if flecs_entity_index_is_alive(
        &raw const (*world).store.entity_index,
        entity as uint64_t as uint64_t,
    ) {
        return entity;
    }
    if entity as uint32_t as ecs_entity_t != entity {
        return 0 as ecs_entity_t;
    }
    let mut current: ecs_entity_t = flecs_entity_index_get_alive(
        &raw const (*world).store.entity_index,
        entity as uint64_t as uint64_t,
    ) as ecs_entity_t;
    if current == 0
        || !flecs_entity_index_is_alive(
            &raw const (*world).store.entity_index,
            current as uint64_t as uint64_t,
        )
    {
        return 0 as ecs_entity_t;
    }
    return current;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_make_alive(mut world: *mut ecs_world_t, mut entity: ecs_entity_t) {
    if world.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2752 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2752 as ::core::ffi::c_uint,
                b"void ecs_make_alive(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2753 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2753 as ::core::ffi::c_uint,
                b"void ecs_make_alive(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void) as uintptr_t as *mut ecs_world_t;
    flecs_check_exclusive_world_access_write(world);
    if (*world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"!(world->flags & EcsWorldMultiThreaded)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2764 as int32_t,
            b"cannot call make_alive() while world is in multithreaded mode\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*world).flags & (1 as ecs_flags32_t) << 7 as ::core::ffi::c_int == 0 {
        } else {
            __assert_fail(
                b"!(world->flags & (1u << 7))\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2764 as ::core::ffi::c_uint,
                b"void ecs_make_alive(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut current: ecs_entity_t = ecs_get_alive(world, entity as uint32_t as ecs_entity_t);
    if current == entity {
        return;
    }
    if current != 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"!current\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2779 as int32_t,
            b"invalid call to make_alive(): entity %u is alive with different generation (%u vs %u)\0"
                as *const u8 as *const ::core::ffi::c_char,
            entity as uint32_t,
            (current >> 32 as ::core::ffi::c_int) as uint32_t,
            (entity >> 32 as ::core::ffi::c_int) as uint32_t,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if current == 0 {
        } else {
            __assert_fail(
                b"!current\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2779 as ::core::ffi::c_uint,
                b"void ecs_make_alive(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_entity_index_make_alive(
        &raw mut (*world).store.entity_index,
        entity as uint64_t as uint64_t,
    );
    let mut r: *mut ecs_record_t = flecs_entity_index_ensure(
        &raw mut (*world).store.entity_index,
        entity as uint64_t as uint64_t,
    );
    if r.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2795 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !r.is_null() {
        } else {
            __assert_fail(
                b"r != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2795 as ::core::ffi::c_uint,
                b"void ecs_make_alive(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*r).table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"r->table == NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2796 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if (*r).table.is_null() {
        } else {
            __assert_fail(
                b"r->table == ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2796 as ::core::ffi::c_uint,
                b"void ecs_make_alive(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut row: int32_t = ecs_table_count(&raw mut (*world).store.root);
    flecs_table_append(
        world,
        &raw mut (*world).store.root,
        entity,
        false_0 != 0,
        false_0 != 0,
    );
    (*r).table = &raw mut (*world).store.root;
    (*r).row = row as uint32_t | (*r).row & !(0x7ffffff as uint32_t);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_make_alive_id(mut world: *mut ecs_world_t, mut component: ecs_id_t) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2810 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2810 as ::core::ffi::c_uint,
                b"void ecs_make_alive_id(ecs_world_t *, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637377 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_world_t_magic\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2810 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637377 as int32_t {
        } else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2810 as ::core::ffi::c_uint,
                b"void ecs_make_alive_id(ecs_world_t *, ecs_id_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if component & ECS_PAIR != 0 {
        let mut r: ecs_entity_t = ((component as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t
            as ecs_entity_t;
        let mut t: ecs_entity_t = component as uint32_t as ecs_entity_t;
        if !(r != 0 as ecs_entity_t) {
            ecs_assert_log_(
                2 as int32_t,
                b"r != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2816 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if r != 0 as ecs_entity_t {
            } else {
                __assert_fail(
                    b"r != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2816 as ::core::ffi::c_uint,
                    b"void ecs_make_alive_id(ecs_world_t *, ecs_id_t)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        if !(component as ::core::ffi::c_ulonglong
            & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
            || t != 0 as ecs_entity_t)
        {
            ecs_assert_log_(
                2 as int32_t,
                b"ECS_IS_VALUE_PAIR(component) || t != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2818 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if component as ::core::ffi::c_ulonglong
                & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
                || t != 0 as ecs_entity_t
            {
            } else {
                __assert_fail(
                    b"(((component) & (0xFFull << 60)) == ECS_VALUE_PAIR) || t != 0\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2818 as ::core::ffi::c_uint,
                    b"void ecs_make_alive_id(ecs_world_t *, ecs_id_t)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        if flecs_entity_index_get_alive(
            &raw mut (*world).store.entity_index,
            r as uint64_t as uint64_t,
        ) == 0 as uint64_t
        {
            if ecs_exists(world, r) {
                ecs_assert_log_(
                    2 as int32_t,
                    b"!ecs_exists(world, r)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2822 as int32_t,
                    b"first element of pair is not alive\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_3: {
                if !ecs_exists(world, r) {
                } else {
                    __assert_fail(
                        b"!ecs_exists(world, r)\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        2822 as ::core::ffi::c_uint,
                        b"void ecs_make_alive_id(ecs_world_t *, ecs_id_t)\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            };
            ecs_make_alive(world, r);
        }
        if !(component as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
        {
            if flecs_entity_index_get_alive(
                &raw mut (*world).store.entity_index,
                t as uint64_t as uint64_t,
            ) == 0 as uint64_t
            {
                if ecs_exists(world, t) {
                    ecs_assert_log_(
                        2 as int32_t,
                        b"!ecs_exists(world, t)\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        2829 as int32_t,
                        b"second element of pair is not alive\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_4: {
                    if !ecs_exists(world, t) {
                    } else {
                        __assert_fail(
                            b"!ecs_exists(world, t)\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            2829 as ::core::ffi::c_uint,
                            b"void ecs_make_alive_id(ecs_world_t *, ecs_id_t)\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                };
                ecs_make_alive(world, t);
            }
        }
    } else {
        ecs_make_alive(
            world,
            (component as ::core::ffi::c_ulonglong & ECS_COMPONENT_MASK) as ecs_entity_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_exists(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> bool {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2845 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2845 as ::core::ffi::c_uint,
                b"_Bool ecs_exists(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 as ecs_entity_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2846 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 as ecs_entity_t {
        } else {
            __assert_fail(
                b"entity != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2846 as ::core::ffi::c_uint,
                b"_Bool ecs_exists(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    flecs_check_exclusive_world_access_read(world);
    return flecs_entity_index_exists(
        &raw const (*world).store.entity_index,
        entity as uint64_t as uint64_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_set_version(
    mut world: *mut ecs_world_t,
    mut entity_with_generation: ecs_entity_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2861 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2861 as ::core::ffi::c_uint,
                b"void ecs_set_version(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: *const ecs_header_t = world as *const ecs_header_t;
    let mut type_name: *const ::core::ffi::c_char = (*(*hdr).mixins).type_name;
    if !((*hdr).type_0 == 0x65637377 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"hdr->type == ecs_world_t_magic\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2861 as int32_t,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            type_name,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*hdr).type_0 == 0x65637377 as int32_t {
        } else {
            __assert_fail(
                b"hdr->type == (0x65637377)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2861 as ::core::ffi::c_uint,
                b"void ecs_set_version(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*world).flags & (1 as ecs_flags32_t) << 1 as ::core::ffi::c_int != 0 {
        ecs_assert_log_(
            1 as int32_t,
            b"!(world->flags & EcsWorldReadonly)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2864 as int32_t,
            b"cannot change generation for entity %u when world is in readonly mode\0" as *const u8
                as *const ::core::ffi::c_char,
            entity_with_generation as uint32_t,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*world).flags & (1 as ecs_flags32_t) << 1 as ::core::ffi::c_int == 0 {
        } else {
            __assert_fail(
                b"!(world->flags & (1u << 1))\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2864 as ::core::ffi::c_uint,
                b"void ecs_set_version(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if ecs_is_stage(world) {
        ecs_assert_log_(
            1 as int32_t,
            b"!(ecs_is_stage(world))\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2867 as int32_t,
            b"cannot change generation for entity %u through a stage\0" as *const u8
                as *const ::core::ffi::c_char,
            entity_with_generation as uint32_t,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !ecs_is_stage(world) {
        } else {
            __assert_fail(
                b"!(ecs_is_stage(world))\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2867 as ::core::ffi::c_uint,
                b"void ecs_set_version(ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_check_exclusive_world_access_write(world);
    flecs_entity_index_make_alive(
        &raw mut (*world).store.entity_index,
        entity_with_generation as uint64_t as uint64_t,
    );
    if flecs_entity_index_is_alive(
        &raw mut (*world).store.entity_index,
        entity_with_generation as uint64_t as uint64_t,
    ) {
        let mut r: *mut ecs_record_t = flecs_entities_get(world, entity_with_generation);
        if !r.is_null() && !(*r).table.is_null() {
            let mut row: int32_t = ((*r).row & 0x7ffffff as uint32_t) as int32_t;
            let mut entities: *mut ecs_entity_t = (*(*r).table).data.entities;
            *entities.offset(row as isize) = entity_with_generation;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_version(mut entity: ecs_entity_t) -> uint32_t {
    return flecs_ito_(
        ::core::mem::size_of::<uint32_t>() as size_t,
        flecs_signed_uint32_t__ != 0,
        false_0 != 0,
        ((entity as ::core::ffi::c_ulonglong
            & (0xffff as ::core::ffi::c_ulonglong) << 32 as ::core::ffi::c_int)
            >> 32 as ::core::ffi::c_int) as uint64_t,
        b"illegal conversion from value (((entity & (0xFFFFull << 32)) >> 32)) to type uint32_t\0"
            as *const u8 as *const ::core::ffi::c_char,
    ) as uint32_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_table(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> *mut ecs_table_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2894 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2894 as ::core::ffi::c_uint,
                b"ecs_table_t *ecs_get_table(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2895 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"get_table\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2895 as ::core::ffi::c_uint,
                b"ecs_table_t *ecs_get_table(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_is_valid(world, entity) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_is_valid(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2896 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_is_valid(world, entity) {
        } else {
            __assert_fail(
                b"ecs_is_valid(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2896 as ::core::ffi::c_uint,
                b"ecs_table_t *ecs_get_table(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    flecs_check_exclusive_world_access_read(world);
    let mut record: *mut ecs_record_t = flecs_entities_get(world, entity);
    if record.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"record != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2903 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !record.is_null() {
        } else {
            __assert_fail(
                b"record != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2903 as ::core::ffi::c_uint,
                b"ecs_table_t *ecs_get_table(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*record).table;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_get_type(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> *const ecs_type_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2913 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2913 as ::core::ffi::c_uint,
                b"const ecs_type_t *ecs_get_type(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2914 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"get_type\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2914 as ::core::ffi::c_uint,
                b"const ecs_type_t *ecs_get_type(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut table: *mut ecs_table_t = ecs_get_table(world, entity);
    if !table.is_null() {
        return &raw mut (*table).type_0;
    }
    return ::core::ptr::null::<ecs_type_t>();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_enable(
    mut world: *mut ecs_world_t,
    mut entity: ecs_entity_t,
    mut enabled: bool,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2929 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {
        } else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2929 as ::core::ffi::c_uint,
                b"void ecs_enable(ecs_world_t *, ecs_entity_t, _Bool)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2930 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"enable\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2930 as ::core::ffi::c_uint,
                b"void ecs_enable(ecs_world_t *, ecs_entity_t, _Bool)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if enabled {
        ecs_remove_id(world, entity, EcsDisabled as ecs_id_t as ecs_id_t);
    } else {
        ecs_add_id(world, entity, EcsDisabled as ecs_id_t as ecs_id_t);
    };
}
unsafe extern "C" fn ecs_type_str_buf(
    mut world: *const ecs_world_t,
    mut type_0: *const ecs_type_t,
    mut buf: *mut ecs_strbuf_t,
) {
    let mut ids: *mut ecs_entity_t = (*type_0).array as *mut ecs_entity_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*type_0).count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut id: ecs_entity_t = *ids.offset(i as isize);
        if i != 0 {
            ecs_strbuf_appendch(buf, ',' as i32 as ::core::ffi::c_char);
            ecs_strbuf_appendch(buf, ' ' as i32 as ::core::ffi::c_char);
        }
        if id == 1 as ecs_entity_t {
            ecs_strbuf_appendstrn(
                buf,
                b"Component\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        } else {
            ecs_id_str_buf(world, id as ecs_id_t as ecs_id_t, buf);
        }
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_type_str(
    mut world: *const ecs_world_t,
    mut type_0: *const ecs_type_t,
) -> *mut ::core::ffi::c_char {
    if type_0.is_null() {
        return ecs_os_strdup_(b"\0" as *const u8 as *const ::core::ffi::c_char);
    }
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    ecs_type_str_buf(world, type_0, &raw mut buf);
    return ecs_strbuf_get(&raw mut buf);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_entity_str(
    mut world: *const ecs_world_t,
    mut entity: ecs_entity_t,
) -> *mut ::core::ffi::c_char {
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    if !(entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"entity && ecs_is_alive(world, entity)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2984 as int32_t,
            b"invalid entity '%s' passed to %s(): %s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_errstr(ecs_id_str(world, entity as ecs_id_t as ecs_id_t)),
            b"entity_str\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_entity_invalid_reason(world, entity),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if entity != 0 && ecs_is_alive(world, entity) as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"entity && ecs_is_alive(world, entity)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/entity.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2984 as ::core::ffi::c_uint,
                b"char *ecs_entity_str(const ecs_world_t *, ecs_entity_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_get_path_w_sep_buf(
        world,
        0 as ecs_entity_t,
        entity,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut buf,
        false_0 != 0,
    );
    ecs_strbuf_appendstrn(
        &raw mut buf,
        b" [\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize).wrapping_sub(1 as usize)
            as int32_t,
    );
    let mut type_0: *const ecs_type_t = ecs_get_type(world, entity);
    if !type_0.is_null() {
        ecs_type_str_buf(world, type_0, &raw mut buf);
    }
    ecs_strbuf_appendch(&raw mut buf, ']' as i32 as ::core::ffi::c_char);
    return ecs_strbuf_get(&raw mut buf);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_range_from_entity(
    mut world: *const ecs_world_t,
    mut e: ecs_entity_t,
) -> ecs_table_range_t {
    let mut r: *mut ecs_record_t = flecs_entities_get(world, e);
    if r.is_null() {
        return ecs_table_range_t {
            table: ::core::ptr::null_mut::<ecs_table_t>(),
            offset: 0,
            count: 0,
        };
    }
    return ecs_table_range_t {
        table: (*r).table,
        offset: ((*r).row & 0x7ffffff as uint32_t) as int32_t,
        count: 1 as int32_t,
    };
}

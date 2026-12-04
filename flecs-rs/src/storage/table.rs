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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_fini(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    );
    fn ecs_vec_reset(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ecs_vec_t;
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_set_min_size(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
    );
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
    fn flecs_sparse_remove_w_gen(
        sparse: *mut ecs_sparse_t,
        size: ecs_size_t,
        id: uint64_t,
    ) -> bool;
    fn flecs_sparse_is_alive(sparse: *const ecs_sparse_t, id: uint64_t) -> bool;
    fn flecs_balloc(allocator: *mut ecs_block_allocator_t) -> *mut ::core::ffi::c_void;
    fn flecs_balloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bcalloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bfree(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
    );
    fn flecs_bfree_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
        type_name: *const ::core::ffi::c_char,
    );
    fn flecs_allocator_get(
        a: *mut ecs_allocator_t,
        size: ecs_size_t,
    ) -> *mut ecs_block_allocator_t;
    fn flecs_dup(
        a: *mut ecs_allocator_t,
        size: ecs_size_t,
        src: *const ::core::ffi::c_void,
    ) -> *mut ::core::ffi::c_void;
    static mut ecs_os_api: ecs_os_api_t;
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
    fn flecs_type_info_move(
        dst: *mut ::core::ffi::c_void,
        src: *mut ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_type_info_copy_ctor(
        dst: *mut ::core::ffi::c_void,
        src: *const ::core::ffi::c_void,
        count: int32_t,
        type_info: *const ecs_type_info_t,
    );
    fn flecs_type_info_move_ctor(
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
    fn flecs_commands_end(world: *mut ecs_world_t, stage: *mut ecs_stage_t) -> bool;
    fn flecs_hashmap_remove_w_hash_(
        map: *mut ecs_hashmap_t,
        key_size: ecs_size_t,
        key: *const ::core::ffi::c_void,
        value_size: ecs_size_t,
        hash: uint64_t,
    );
    fn flecs_entities_get(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
    ) -> *mut ecs_record_t;
    fn flecs_components_get(
        world: *const ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_components_ensure(
        world: *mut ecs_world_t,
        id: ecs_id_t,
    ) -> *mut ecs_component_record_t;
    fn flecs_component_get_table(
        cr: *const ecs_component_record_t,
        table: *const ecs_table_t,
    ) -> *const ecs_table_record_t;
    static ECS_PAIR: ecs_id_t;
    static ECS_AUTO_OVERRIDE: ecs_id_t;
    static ECS_TOGGLE: ecs_id_t;
    static ECS_VALUE_PAIR: ecs_id_t;
    static FLECS_IDEcsIdentifierID_: ecs_entity_t;
    static FLECS_IDEcsPolyID_: ecs_entity_t;
    static FLECS_IDEcsParentID_: ecs_entity_t;
    static FLECS_IDEcsTreeSpawnerID_: ecs_entity_t;
    static EcsFlecsCore: ecs_entity_t;
    static EcsWildcard: ecs_entity_t;
    static EcsTransitive: ecs_entity_t;
    static EcsInheritable: ecs_entity_t;
    static EcsOnInstantiate: ecs_entity_t;
    static EcsCopy: ecs_entity_t;
    static EcsInherit: ecs_entity_t;
    static EcsDontInherit: ecs_entity_t;
    static EcsExclusive: ecs_entity_t;
    static EcsTraversable: ecs_entity_t;
    static EcsWith: ecs_entity_t;
    static EcsCanToggle: ecs_entity_t;
    static EcsPairIsTag: ecs_entity_t;
    static EcsName: ecs_entity_t;
    static EcsChildOf: ecs_entity_t;
    static EcsIsA: ecs_entity_t;
    static EcsModule: ecs_entity_t;
    static EcsPrefab: ecs_entity_t;
    static EcsDisabled: ecs_entity_t;
    static EcsNotQueryable: ecs_entity_t;
    static EcsOnAdd: ecs_entity_t;
    static EcsOnRemove: ecs_entity_t;
    static EcsOnSet: ecs_entity_t;
    static EcsOnTableCreate: ecs_entity_t;
    static EcsOnTableDelete: ecs_entity_t;
    static EcsOnDelete: ecs_entity_t;
    static EcsOnDeleteTarget: ecs_entity_t;
    static EcsRemove: ecs_entity_t;
    static EcsDelete: ecs_entity_t;
    static EcsPanic: ecs_entity_t;
    static EcsSparse: ecs_entity_t;
    static EcsDontFragment: ecs_entity_t;
    fn ecs_get_world(poly: *const ::core::ffi::c_void) -> *const ecs_world_t;
    fn flecs_poly_is_(object: *const ::core::ffi::c_void, type_0: int32_t) -> bool;
    fn ecs_delete(world: *mut ecs_world_t, entity: ecs_entity_t);
    fn ecs_ref_init_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> ecs_ref_t;
    fn ecs_ref_get_id(
        world: *const ecs_world_t,
        ref_0: *mut ecs_ref_t,
        component: ecs_id_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_is_valid(world: *const ecs_world_t, e: ecs_entity_t) -> bool;
    fn ecs_get_alive(world: *const ecs_world_t, e: ecs_entity_t) -> ecs_entity_t;
    fn ecs_type_str(
        world: *const ecs_world_t,
        type_0: *const ecs_type_t,
    ) -> *mut ::core::ffi::c_char;
    fn ecs_has_id(
        world: *const ecs_world_t,
        entity: ecs_entity_t,
        component: ecs_id_t,
    ) -> bool;
    fn ecs_id_match(component: ecs_id_t, pattern: ecs_id_t) -> bool;
    fn ecs_id_is_wildcard(component: ecs_id_t) -> bool;
    fn ecs_id_is_valid(world: *const ecs_world_t, component: ecs_id_t) -> bool;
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
    fn ecs_log_push_(level: int32_t);
    fn ecs_log_pop_(level: int32_t);
    fn ecs_should_log(level: int32_t) -> bool;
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
    static EcsAcyclic: ecs_entity_t;
    static EcsSingleton: ecs_entity_t;
    static FLECS_IDEcsDocDescriptionID_: ecs_entity_t;
    fn flecs_bitset_init(bs: *mut ecs_bitset_t);
    fn flecs_bitset_fini(bs: *mut ecs_bitset_t);
    fn flecs_bitset_addn(bs: *mut ecs_bitset_t, count: int32_t);
    fn flecs_bitset_ensure(bs: *mut ecs_bitset_t, count: int32_t);
    fn flecs_bitset_set(bs: *mut ecs_bitset_t, elem: int32_t, value: bool);
    fn flecs_bitset_get(bs: *const ecs_bitset_t, elem: int32_t) -> bool;
    fn flecs_bitset_count(bs: *const ecs_bitset_t) -> int32_t;
    fn flecs_bitset_remove(bs: *mut ecs_bitset_t, elem: int32_t);
    fn flecs_bitset_swap(bs: *mut ecs_bitset_t, elem_a: int32_t, elem_b: int32_t);
    fn flecs_entity_index_remove(index: *mut ecs_entity_index_t, entity: uint64_t);
    fn flecs_entity_index_get_alive(
        index: *const ecs_entity_index_t,
        entity: uint64_t,
    ) -> uint64_t;
    fn ecs_table_cache_insert(
        cache: *mut ecs_table_cache_t,
        table: *const ecs_table_t,
        result: *mut ecs_table_cache_hdr_t,
    );
    fn flecs_table_cache_set_column(
        cache: *mut ecs_table_cache_t,
        table: *const ecs_table_t,
        column: int16_t,
    );
    fn ecs_table_cache_remove(
        cache: *mut ecs_table_cache_t,
        table_id: uint64_t,
        elem: *mut ecs_table_cache_hdr_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_component_claim(world: *mut ecs_world_t, cr: *mut ecs_component_record_t);
    fn flecs_component_release(
        world: *mut ecs_world_t,
        cr: *mut ecs_component_record_t,
    ) -> int32_t;
    fn flecs_component_name_index_ensure(
        world: *mut ecs_world_t,
        cr: *mut ecs_component_record_t,
    ) -> *mut ecs_hashmap_t;
    fn flecs_table_clear_edges(world: *mut ecs_world_t, table: *mut ecs_table_t);
    fn flecs_invoke_hook(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        cr: *const ecs_component_record_t,
        column: int16_t,
        count: int32_t,
        row: int32_t,
        entities: *const ecs_entity_t,
        id: ecs_id_t,
        ti: *const ecs_type_info_t,
        event: ecs_entity_t,
        hook: ecs_iter_action_t,
        ptr: *mut ::core::ffi::c_void,
    );
    fn flecs_actions_move_remove(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        other_table: *mut ecs_table_t,
        row: int32_t,
        count: int32_t,
        diff: *const ecs_table_diff_t,
    );
    fn flecs_commands_grow(stage: *mut ecs_stage_t);
    fn flecs_relation_depth(
        world: *const ecs_world_t,
        r: ecs_entity_t,
        table: *const ecs_table_t,
    ) -> int32_t;
    fn flecs_entity_remove_non_fragmenting(
        world: *mut ecs_world_t,
        e: ecs_entity_t,
        r: *mut ecs_record_t,
    );
    fn flecs_emit(
        world: *mut ecs_world_t,
        stage: *mut ecs_world_t,
        desc: *mut ecs_event_desc_t,
    );
    fn flecs_emit_propagate_invalidate(
        world: *mut ecs_world_t,
        table: *mut ecs_table_t,
        offset: int32_t,
        count: int32_t,
    );
    fn flecs_stage_from_readonly_world(world: *const ecs_world_t) -> *mut ecs_stage_t;
    fn flecs_increment_table_version(world: *mut ecs_world_t, table: *mut ecs_table_t);
    static EcsFlag: ecs_entity_t;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_errstr(str: *mut ::core::ffi::c_char) -> *const ::core::ffi::c_char;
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
pub type ecs_poly_t = ();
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
pub struct ecs_table_records_t {
    pub array: *const ecs_table_record_t,
    pub count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_event_desc_t {
    pub event: ecs_entity_t,
    pub ids: *const ecs_type_t,
    pub table: *mut ecs_table_t,
    pub other_table: *mut ecs_table_t,
    pub offset: int32_t,
    pub count: int32_t,
    pub entity: ecs_entity_t,
    pub param: *mut ::core::ffi::c_void,
    pub const_param: *const ::core::ffi::c_void,
    pub set_ptr: *mut ::core::ffi::c_void,
    pub observable: *mut ::core::ffi::c_void,
    pub flags: ecs_flags32_t,
}
pub const FLECS_HI_COMPONENT_ID: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const EcsWorldReadonly: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_int;
pub const EcsWorldQuit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_int;
pub const EcsWorldFini: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 4 as ::core::ffi::c_int;
pub const EcsEntityIsId: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_int;
pub const EcsEntityIsTarget: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_int;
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
pub const EcsIdOnInstantiateMask: ::core::ffi::c_uint = EcsIdOnInstantiateCopy
    | EcsIdOnInstantiateInherit | EcsIdOnInstantiateDontInherit;
pub const EcsIdExclusive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_int;
pub const EcsIdTraversable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 10 as ::core::ffi::c_int;
pub const EcsIdPairIsTag: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 11 as ::core::ffi::c_int;
pub const EcsIdWith: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 12 as ::core::ffi::c_int;
pub const EcsIdCanToggle: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 13 as ::core::ffi::c_int;
pub const EcsIdIsTransitive: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 14 as ::core::ffi::c_int;
pub const EcsIdInheritable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 15 as ::core::ffi::c_int;
pub const EcsIdHasOnAdd: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 16 as ::core::ffi::c_int;
pub const EcsIdHasOnRemove: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 17 as ::core::ffi::c_int;
pub const EcsIdHasOnSet: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 18 as ::core::ffi::c_int;
pub const EcsIdHasOnTableCreate: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 19 as ::core::ffi::c_int;
pub const EcsIdHasOnTableDelete: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 20 as ::core::ffi::c_int;
pub const EcsIdSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 21 as ::core::ffi::c_int;
pub const EcsIdDontFragment: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 22 as ::core::ffi::c_int;
pub const EcsIdOrderedChildren: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 24 as ::core::ffi::c_int;
pub const EcsIdSingleton: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 25 as ::core::ffi::c_int;
pub const EcsIdHasUpNotify: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_int;
pub const EcsIdEventMask: ::core::ffi::c_uint = EcsIdHasOnAdd | EcsIdHasOnRemove
    | EcsIdHasOnSet | EcsIdHasOnTableCreate | EcsIdHasOnTableDelete | EcsIdSparse
    | EcsIdOrderedChildren | EcsIdHasUpNotify;
pub const EcsIdHasBases: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 27 as ::core::ffi::c_int;
pub const EcsIdHasDerived: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 28 as ::core::ffi::c_int;
pub const EcsNonTrivialIdInherit: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_int;
pub const EcsEventTableOnly: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 20 as ::core::ffi::c_uint;
pub const EcsTableHasBuiltins: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 0 as ::core::ffi::c_uint;
pub const EcsTableIsPrefab: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 1 as ::core::ffi::c_uint;
pub const EcsTableHasIsA: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 2 as ::core::ffi::c_uint;
pub const EcsTableHasDerived: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 3 as ::core::ffi::c_uint;
pub const EcsTableHasChildOf: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 4 as ::core::ffi::c_uint;
pub const EcsTableHasParent: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 5 as ::core::ffi::c_uint;
pub const EcsTableHasName: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 6 as ::core::ffi::c_uint;
pub const EcsTableHasPairs: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 7 as ::core::ffi::c_uint;
pub const EcsTableHasModule: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 8 as ::core::ffi::c_uint;
pub const EcsTableIsDisabled: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 9 as ::core::ffi::c_uint;
pub const EcsTableNotQueryable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 10 as ::core::ffi::c_uint;
pub const EcsTableHasCtors: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 11 as ::core::ffi::c_uint;
pub const EcsTableHasDtors: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 12 as ::core::ffi::c_uint;
pub const EcsTableHasCopy: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 13 as ::core::ffi::c_uint;
pub const EcsTableHasMove: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 14 as ::core::ffi::c_uint;
pub const EcsTableHasToggle: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 15 as ::core::ffi::c_uint;
pub const EcsTableHasOnRemove: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 17 as ::core::ffi::c_uint;
pub const EcsTableHasOnTableCreate: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 19 as ::core::ffi::c_uint;
pub const EcsTableHasOnTableDelete: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 20 as ::core::ffi::c_uint;
pub const EcsTableHasSparse: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 21 as ::core::ffi::c_uint;
pub const EcsTableHasOrderedChildren: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 24 as ::core::ffi::c_uint;
pub const EcsTableHasOverrides: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 25 as ::core::ffi::c_uint;
pub const EcsTableEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 26 as ::core::ffi::c_uint;
pub const EcsTableHasTraversable: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 27 as ::core::ffi::c_uint;
pub const EcsTableNotEmpty: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_uint;
pub const EcsTableHasUpNotify: ::core::ffi::c_uint = (1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_uint;
pub const EcsTableHasLifecycle: ::core::ffi::c_uint = EcsTableHasCtors
    | EcsTableHasDtors;
pub const EcsTableIsComplex: ::core::ffi::c_uint = EcsTableHasLifecycle
    | EcsTableHasToggle | EcsTableHasSparse;
pub const EcsTableRemoveEdgeFlags: ::core::ffi::c_uint = EcsTableHasOnRemove
    | EcsTableHasSparse | EcsTableHasOrderedChildren | EcsTableHasUpNotify;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ecs_world_t_magic: ::core::ffi::c_int = 0x65637377 as ::core::ffi::c_int;
pub const ECS_ROW_MASK: ::core::ffi::c_uint = 0x7ffffff as ::core::ffi::c_uint;
pub const ECS_ROW_FLAGS_MASK: ::core::ffi::c_uint = !ECS_ROW_MASK;
pub const ECS_ID_FLAGS_MASK: ::core::ffi::c_ulonglong = (0xff
    as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int;
pub const ECS_COMPONENT_MASK: ::core::ffi::c_ulonglong = !ECS_ID_FLAGS_MASK;
pub const EcsUp: ::core::ffi::c_ulonglong = (1 as ::core::ffi::c_ulonglong)
    << 62 as ::core::ffi::c_int;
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
#[no_mangle]
pub static mut flecs_table_empty_component_map: [int16_t; 256] = [
    0 as ::core::ffi::c_int as int16_t,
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
    0,
    0,
    0,
    0,
    0,
    0,
    0,
];
unsafe extern "C" fn flecs_type_info_flags(
    mut ti: *const ecs_type_info_t,
) -> ecs_flags32_t {
    let mut flags: ecs_flags32_t = 0 as ecs_flags32_t;
    if (*ti).hooks.ctor.is_some() {
        flags = (flags as ::core::ffi::c_uint | EcsTableHasCtors) as ecs_flags32_t;
    }
    if (*ti).hooks.on_add.is_some() {
        flags = (flags as ::core::ffi::c_uint | EcsTableHasCtors) as ecs_flags32_t;
    }
    if (*ti).hooks.dtor.is_some() {
        flags = (flags as ::core::ffi::c_uint | EcsTableHasDtors) as ecs_flags32_t;
    }
    if (*ti).hooks.on_remove.is_some() {
        flags = (flags as ::core::ffi::c_uint | EcsTableHasDtors) as ecs_flags32_t;
    }
    if (*ti).hooks.copy.is_some() {
        flags = (flags as ::core::ffi::c_uint | EcsTableHasCopy) as ecs_flags32_t;
    }
    if (*ti).hooks.move_0.is_some() {
        flags = (flags as ::core::ffi::c_uint | EcsTableHasMove) as ecs_flags32_t;
    }
    return flags;
}
unsafe extern "C" fn flecs_table_init_columns(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut column_count: int32_t,
) {
    let mut i: int16_t = 0;
    let mut cur: int16_t = 0 as int16_t;
    let mut ids_count: int16_t = flecs_ito_(
        ::core::mem::size_of::<int16_t>() as size_t,
        flecs_signed_int16_t__ != 0,
        (*table).type_0.count < 0 as int32_t,
        (*table).type_0.count as uint64_t,
        b"illegal conversion from value (table->type.count) to type int16_t\0"
            as *const u8 as *const ::core::ffi::c_char,
    ) as int16_t;
    i = 0 as int16_t;
    while (i as ::core::ffi::c_int) < ids_count as ::core::ffi::c_int {
        let mut id: ecs_id_t = *(*table).type_0.array.offset(i as isize);
        if id < FLECS_HI_COMPONENT_ID as ecs_id_t {
            *(*table).component_map.offset(id as isize) = flecs_ito_(
                ::core::mem::size_of::<int16_t>() as size_t,
                flecs_signed_int16_t__ != 0,
                -(i as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                    < 0 as ::core::ffi::c_int,
                -(i as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as uint64_t,
                b"illegal conversion from value (-(i + 1)) to type int16_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as int16_t;
        }
        i += 1;
    }
    if column_count == 0 {
        return;
    }
    let mut columns: *mut ecs_column_t = flecs_bcalloc_w_dbg_info(
        flecs_allocator_get(
            &raw mut (*world).allocator,
            ::core::mem::size_of::<ecs_column_t>() as ecs_size_t
                * column_count as ecs_size_t,
        ),
        b"ecs_column_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_column_t;
    (*table).data.columns = columns;
    let mut ids: *mut ecs_id_t = (*table).type_0.array;
    let mut records: *mut ecs_table_record_t = (*(*table)._).records
        as *mut ecs_table_record_t;
    let mut t2s: *mut int16_t = (*table).column_map;
    let mut s2t: *mut int16_t = (*table).column_map.offset(ids_count as isize)
        as *mut int16_t;
    i = 0 as int16_t;
    while (i as ::core::ffi::c_int) < ids_count as ::core::ffi::c_int {
        let mut id_0: ecs_id_t = *ids.offset(i as isize);
        let mut tr: *mut ecs_table_record_t = records.offset(i as isize)
            as *mut ecs_table_record_t;
        let mut cr: *mut ecs_component_record_t = (*tr).hdr.cr
            as *mut ecs_component_record_t;
        let mut ti: *const ecs_type_info_t = (*cr).type_info;
        if ti.is_null() || (*cr).flags & EcsIdSparse as ecs_flags32_t != 0 {
            *t2s.offset(i as isize) = -(1 as ::core::ffi::c_int) as int16_t;
        } else {
            *t2s.offset(i as isize) = cur;
            *s2t.offset(cur as isize) = i;
            (*tr).column = flecs_ito_(
                ::core::mem::size_of::<int16_t>() as size_t,
                flecs_signed_int16_t__ != 0,
                (cur as ::core::ffi::c_int) < 0 as ::core::ffi::c_int,
                cur as uint64_t,
                b"illegal conversion from value (cur) to type int16_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as int16_t;
            flecs_table_cache_set_column(&raw mut (*cr).cache, table, (*tr).column);
            let ref mut fresh4 = (*columns.offset(cur as isize)).ti;
            *fresh4 = ti as uintptr_t as *mut ecs_type_info_t;
            if id_0 < FLECS_HI_COMPONENT_ID as ecs_id_t {
                *(*table).component_map.offset(id_0 as isize) = flecs_ito_(
                    ::core::mem::size_of::<int16_t>() as size_t,
                    flecs_signed_int16_t__ != 0,
                    (cur as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                        < 0 as ::core::ffi::c_int,
                    (cur as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as uint64_t,
                    b"illegal conversion from value (cur + 1) to type int16_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                ) as int16_t;
            }
            (*table).flags |= flecs_type_info_flags(ti);
            cur += 1;
        }
        i += 1;
    }
    let mut record_count: int32_t = (*(*table)._).record_count as int32_t;
    while (i as int32_t) < record_count {
        let mut tr_0: *mut ecs_table_record_t = records.offset(i as isize)
            as *mut ecs_table_record_t;
        let mut cr_0: *mut ecs_component_record_t = (*tr_0).hdr.cr
            as *mut ecs_component_record_t;
        let mut id_1: ecs_id_t = (*cr_0).id;
        if ecs_id_is_wildcard(id_1) {
            let mut first_tr: *mut ecs_table_record_t = records
                .offset((*tr_0).index as isize) as *mut ecs_table_record_t;
            (*tr_0).column = (*first_tr).column;
            flecs_table_cache_set_column(&raw mut (*cr_0).cache, table, (*tr_0).column);
        }
        i += 1;
    }
    if (*(*table)._).name_column as ::core::ffi::c_int != -(1 as ::core::ffi::c_int) {
        (*(*table)._).name_column = *(*table)
            .column_map
            .offset((*(*table)._).name_column as isize);
    }
    if (*(*table)._).doc_name_column as ::core::ffi::c_int != -(1 as ::core::ffi::c_int)
    {
        (*(*table)._).doc_name_column = *(*table)
            .column_map
            .offset((*(*table)._).doc_name_column as isize);
    }
}
unsafe extern "C" fn flecs_table_init_data(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    flecs_table_init_columns(world, table, (*table).column_count as int32_t);
    let mut meta: *mut ecs_table__t = (*table)._;
    let mut i: int32_t = 0;
    let mut bs_count: int32_t = (*meta).bs_count as int32_t;
    if bs_count != 0 {
        (*meta).bs_columns = flecs_bcalloc_w_dbg_info(
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<ecs_bitset_t>() as ecs_size_t
                    * bs_count as ecs_size_t,
            ),
            b"ecs_bitset_t\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ecs_bitset_t;
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < bs_count {
            flecs_bitset_init(
                (*meta).bs_columns.offset(i as isize) as *mut ecs_bitset_t,
            );
            i += 1;
        }
    }
}
unsafe extern "C" fn flecs_table_init_flags(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    let mut ids: *mut ecs_id_t = (*table).type_0.array;
    let mut count: int32_t = (*table).type_0.count;
    (*(*table)._).name_column = -(1 as ::core::ffi::c_int) as int16_t;
    (*(*table)._).doc_name_column = -(1 as ::core::ffi::c_int) as int16_t;
    (*(*table)._).parent.world = world;
    (*(*table)._).parent.id = 0 as ecs_entity_t;
    (*table).childof_index = -(1 as ::core::ffi::c_int) as int16_t;
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut id: ecs_id_t = *ids.offset(i as isize);
        let mut check_id: ecs_id_t = if id as ::core::ffi::c_ulonglong
            & ECS_ID_FLAGS_MASK == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
            ECS_PAIR
                | ((((id as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ecs_id_t)
                    << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t)
        } else {
            id
        };
        let mut id_cr: *mut ecs_component_record_t = flecs_components_ensure(
            world,
            check_id,
        );
        if (*id_cr).flags & (1 as ecs_flags32_t) << 22 as ::core::ffi::c_int != 0 {
            ecs_assert_log_(
                1 as int32_t,
                b"!(id_cr->flags & EcsIdDontFragment)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                258 as int32_t,
                b"table type cannot contain DontFragment components\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*id_cr).flags & (1 as ecs_flags32_t) << 22 as ::core::ffi::c_int == 0
            {} else {
                __assert_fail(
                    b"!(id_cr->flags & (1u << 22))\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    258 as ::core::ffi::c_uint,
                    b"void flecs_table_init_flags(ecs_world_t *, ecs_table_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if id <= FLECS_IDEcsTreeSpawnerID_ {
            (*table).flags = ((*table).flags as ::core::ffi::c_uint | EcsTableHasModule)
                as ecs_flags32_t;
        }
        if id == EcsModule {
            (*table).flags = ((*table).flags as ::core::ffi::c_uint | EcsTableHasModule)
                as ecs_flags32_t;
        } else if id == EcsPrefab {
            (*table).flags = ((*table).flags as ::core::ffi::c_uint | EcsTableIsPrefab)
                as ecs_flags32_t;
        } else if id == EcsDisabled {
            (*table).flags = ((*table).flags as ::core::ffi::c_uint | EcsTableIsDisabled)
                as ecs_flags32_t;
        } else if id == EcsNotQueryable {
            (*table).flags = ((*table).flags as ::core::ffi::c_uint
                | EcsTableNotQueryable) as ecs_flags32_t;
        } else if id == FLECS_IDEcsParentID_ {
            (*table).flags = ((*table).flags as ::core::ffi::c_uint | EcsTableHasParent)
                as ecs_flags32_t;
            (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                | EcsIdTraversable) as ecs_flags32_t;
        } else if ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsWith
        {
            (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                | EcsIdWith) as ecs_flags32_t;
        } else if ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsOnDelete
        {
            let mut on_delete_kind: ecs_entity_t = id as uint32_t as ecs_entity_t;
            if on_delete_kind == EcsRemove {
                (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                    | EcsIdOnDeleteRemove) as ecs_flags32_t;
            } else if on_delete_kind == EcsDelete {
                (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                    | EcsIdOnDeleteDelete) as ecs_flags32_t;
            } else if on_delete_kind == EcsPanic {
                (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                    | EcsIdOnDeletePanic) as ecs_flags32_t;
            }
        } else if ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsOnDeleteTarget
        {
            let mut on_delete_kind_0: ecs_entity_t = id as uint32_t as ecs_entity_t;
            if on_delete_kind_0 == EcsRemove {
                (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                    | EcsIdOnDeleteTargetRemove) as ecs_flags32_t;
            } else if on_delete_kind_0 == EcsDelete {
                (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                    | EcsIdOnDeleteTargetDelete) as ecs_flags32_t;
            } else if on_delete_kind_0 == EcsPanic {
                (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                    | EcsIdOnDeleteTargetPanic) as ecs_flags32_t;
            }
        } else if ((id as ::core::ffi::c_ulonglong
            & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
            >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t == EcsOnInstantiate
        {
            let mut inherit_kind: ecs_entity_t = id as uint32_t as ecs_entity_t;
            if inherit_kind == EcsInherit {
                (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                    | EcsIdOnInstantiateInherit) as ecs_flags32_t;
            } else if inherit_kind == EcsCopy {
                (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                    | EcsIdOnInstantiateCopy) as ecs_flags32_t;
            }
            if inherit_kind == EcsDontInherit {
                (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                    | EcsIdOnInstantiateDontInherit) as ecs_flags32_t;
            }
        } else if id == EcsCanToggle {
            (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                | EcsIdCanToggle) as ecs_flags32_t;
        } else if id == EcsInheritable {
            (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                | EcsIdInheritable) as ecs_flags32_t;
        } else if id == EcsSingleton {
            (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                | EcsIdSingleton) as ecs_flags32_t;
        } else if id == EcsSparse {
            (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                | EcsIdSparse) as ecs_flags32_t;
        } else if id == EcsDontFragment {
            (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                | EcsIdDontFragment) as ecs_flags32_t;
        } else if id == EcsExclusive {
            (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                | EcsIdExclusive) as ecs_flags32_t;
        } else if id == EcsTraversable {
            (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                | EcsIdTraversable) as ecs_flags32_t;
        } else if id == EcsPairIsTag {
            (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                | EcsIdPairIsTag) as ecs_flags32_t;
        } else if id == EcsTransitive {
            (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                | EcsIdIsTransitive) as ecs_flags32_t;
        } else if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
            let mut r: ecs_entity_t = ((id as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t;
            (*table).flags = ((*table).flags as ::core::ffi::c_uint | EcsTableHasPairs)
                as ecs_flags32_t;
            if r == EcsIsA {
                (*table).flags = ((*table).flags as ::core::ffi::c_uint | EcsTableHasIsA)
                    as ecs_flags32_t;
                (*table).trait_flags = ((*table).trait_flags as ::core::ffi::c_uint
                    | EcsIdHasBases) as ecs_flags32_t;
            } else if r == EcsChildOf {
                (*table).flags = ((*table).flags as ::core::ffi::c_uint
                    | EcsTableHasChildOf) as ecs_flags32_t;
                (*table).childof_index = flecs_ito_(
                    ::core::mem::size_of::<int16_t>() as size_t,
                    flecs_signed_int16_t__ != 0,
                    i < 0 as int32_t,
                    i as uint64_t,
                    b"illegal conversion from value (i) to type int16_t\0" as *const u8
                        as *const ::core::ffi::c_char,
                ) as int16_t;
                let mut tgt: ecs_entity_t = ecs_get_alive(
                    world,
                    id as uint32_t as ecs_entity_t,
                );
                if !(tgt != 0 as ecs_entity_t) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"tgt != 0\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        346 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_0: {
                    if tgt != 0 as ecs_entity_t {} else {
                        __assert_fail(
                            b"tgt != 0\0" as *const u8 as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            346 as ::core::ffi::c_uint,
                            b"void flecs_table_init_flags(ecs_world_t *, ecs_table_t *)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                if tgt == EcsFlecsCore {
                    (*table).flags = ((*table).flags as ::core::ffi::c_uint
                        | EcsTableHasBuiltins) as ecs_flags32_t;
                }
                if ecs_has_id(world, tgt, EcsModule as ecs_id_t) {
                    (*table).flags = ((*table).flags as ::core::ffi::c_uint
                        | EcsTableHasModule) as ecs_flags32_t;
                }
                (*(*table)._).parent.id = tgt;
            } else if id
                == ECS_PAIR
                    | (FLECS_IDEcsIdentifierID_ << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsName as uint32_t as ecs_id_t)
            {
                (*table).flags = ((*table).flags as ::core::ffi::c_uint
                    | EcsTableHasName) as ecs_flags32_t;
                (*(*table)._).name_column = flecs_ito_(
                    ::core::mem::size_of::<int16_t>() as size_t,
                    flecs_signed_int16_t__ != 0,
                    i < 0 as int32_t,
                    i as uint64_t,
                    b"illegal conversion from value (i) to type int16_t\0" as *const u8
                        as *const ::core::ffi::c_char,
                ) as int16_t;
            } else if r == FLECS_IDEcsPolyID_ {
                (*table).flags = ((*table).flags as ::core::ffi::c_uint
                    | EcsTableHasModule) as ecs_flags32_t;
            } else if id
                == ECS_PAIR
                    | (FLECS_IDEcsDocDescriptionID_ << 32 as ::core::ffi::c_int)
                        .wrapping_add(EcsName as uint32_t as ecs_id_t)
            {
                (*(*table)._).doc_name_column = flecs_ito_(
                    ::core::mem::size_of::<int16_t>() as size_t,
                    flecs_signed_int16_t__ != 0,
                    i < 0 as int32_t,
                    i as uint64_t,
                    b"illegal conversion from value (i) to type int16_t\0" as *const u8
                        as *const ::core::ffi::c_char,
                ) as int16_t;
            }
        } else {
            if id & ECS_TOGGLE != 0 {
                let mut meta: *mut ecs_table__t = (*table)._;
                (*table).flags = ((*table).flags as ::core::ffi::c_uint
                    | EcsTableHasToggle) as ecs_flags32_t;
                if (*meta).bs_count == 0 {
                    (*meta).bs_offset = flecs_ito_(
                        ::core::mem::size_of::<int16_t>() as size_t,
                        flecs_signed_int16_t__ != 0,
                        i < 0 as int32_t,
                        i as uint64_t,
                        b"illegal conversion from value (i) to type int16_t\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ) as int16_t;
                }
                (*meta).bs_count += 1;
            }
            if id & ECS_AUTO_OVERRIDE != 0 {
                (*table).flags = ((*table).flags as ::core::ffi::c_uint
                    | EcsTableHasOverrides) as ecs_flags32_t;
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_table_add_record(
    mut world: *mut ecs_world_t,
    mut records: *mut ecs_vec_t,
    mut cr: *mut ecs_component_record_t,
    mut index: int32_t,
    mut count: int32_t,
) -> *mut ecs_table_record_t {
    let mut tr: *mut ecs_table_record_t = ecs_vec_append(
        &raw mut (*world).allocator,
        records,
        ::core::mem::size_of::<ecs_table_record_t>() as ecs_size_t,
    ) as *mut ecs_table_record_t;
    (*tr).hdr.cr = cr as *mut ecs_component_record_t;
    (*tr).index = flecs_ito_(
        ::core::mem::size_of::<int16_t>() as size_t,
        flecs_signed_int16_t__ != 0,
        index < 0 as int32_t,
        index as uint64_t,
        b"illegal conversion from value (index) to type int16_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int16_t;
    (*tr).count = flecs_ito_(
        ::core::mem::size_of::<int16_t>() as size_t,
        flecs_signed_int16_t__ != 0,
        count < 0 as int32_t,
        count as uint64_t,
        b"illegal conversion from value (count) to type int16_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int16_t;
    return tr;
}
unsafe extern "C" fn flecs_table_append_to_records(
    mut world: *mut ecs_world_t,
    mut records: *mut ecs_vec_t,
    mut id: ecs_id_t,
    mut column: int32_t,
    mut scan_start: int32_t,
) {
    let mut cr: *mut ecs_component_record_t = flecs_components_ensure(world, id);
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(records);
    let mut array: *mut ecs_table_record_t = ecs_vec_first(records)
        as *mut ecs_table_record_t;
    let mut tr: *mut ecs_table_record_t = ::core::ptr::null_mut::<ecs_table_record_t>();
    i = scan_start;
    while i < count {
        if (*array.offset(i as isize)).hdr.cr == cr {
            tr = array.offset(i as isize) as *mut ecs_table_record_t;
            break;
        } else {
            i += 1;
        }
    }
    if tr.is_null() {
        flecs_table_add_record(world, records, cr, column, 1 as int32_t);
    } else {
        (*tr).count += 1;
    };
}
unsafe extern "C" fn flecs_table_init_overrides(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut tr: *const ecs_table_record_t,
) {
    if (*table).column_count == 0 {
        return;
    }
    let mut bases_size: ecs_size_t = ::core::mem::size_of::<ecs_table_overrides_t>()
        as ecs_size_t
        + ((*tr).count as ecs_size_t - 1 as ecs_size_t)
            * ::core::mem::size_of::<ecs_table_override_base_t>() as ecs_size_t;
    let mut size: ecs_size_t = bases_size
        + (*table).column_count as ecs_size_t
            * ::core::mem::size_of::<ecs_ref_t>() as ecs_size_t;
    let mut o: *mut ecs_table_overrides_t = flecs_balloc(
        flecs_allocator_get(&raw mut (*world).allocator, size),
    ) as *mut ecs_table_overrides_t;
    (*o).count = (*tr).count as int32_t;
    (*o).size = size;
    (*o).refs = (o as uintptr_t).wrapping_add(bases_size as uintptr_t)
        as *mut ::core::ffi::c_void as *mut ecs_ref_t;
    memset(
        (*o).refs as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        (::core::mem::size_of::<ecs_ref_t>() as ecs_size_t as size_t)
            .wrapping_mul((*table).column_count as size_t),
    );
    let mut i: int32_t = 0 as int32_t;
    while i < (*o).count {
        let ref mut fresh3 = (*(&raw mut (*o).bases as *mut ecs_table_override_base_t)
            .offset(i as isize))
            .pair;
        *fresh3 = (*(*(*(*table)._)
            .records
            .offset(((*tr).index as int32_t + i) as isize))
            .hdr
            .cr)
            .pair;
        (*(&raw mut (*o).bases as *mut ecs_table_override_base_t).offset(i as isize))
            .generation = -(1 as ::core::ffi::c_int) as int32_t;
        i += 1;
    }
    (*table).data.overrides = o;
}
unsafe extern "C" fn flecs_table_fini_overrides(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    let mut o: *mut ecs_table_overrides_t = (*table).data.overrides;
    if !o.is_null() {
        flecs_bfree(
            if !o.is_null() {
                flecs_allocator_get(&raw mut (*world).allocator, (*o).size)
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            o as *mut ::core::ffi::c_void,
        );
    }
}
unsafe extern "C" fn flecs_table_update_overrides(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    let mut o: *mut ecs_table_overrides_t = (*table).data.overrides;
    if o.is_null() {
        return;
    }
    let mut base_index: int32_t = 0 as int32_t;
    while base_index < (*o).count {
        let mut base: *mut ecs_table_override_base_t = (&raw mut (*o).bases
            as *mut ecs_table_override_base_t)
            .offset(base_index as isize) as *mut ecs_table_override_base_t;
        if (*base).generation != (*(*base).pair).reachable.generation {
            break;
        }
        base_index += 1;
    }
    if base_index == (*o).count {
        return;
    }
    while base_index < (*o).count {
        let mut base_0: *mut ecs_table_override_base_t = (&raw mut (*o).bases
            as *mut ecs_table_override_base_t)
            .offset(base_index as isize) as *mut ecs_table_override_base_t;
        (*base_0).generation = (*(*base_0).pair).reachable.generation;
        base_index += 1;
    }
    let mut map: *mut int16_t = (*table)
        .column_map
        .offset((*table).type_0.count as isize) as *mut int16_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*table).column_count as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut id: ecs_id_t = *(*table)
            .type_0
            .array
            .offset(*map.offset(i as isize) as isize);
        let mut base_1: ecs_entity_t = 0 as ecs_entity_t;
        if ecs_search_relation(
            world,
            table,
            0 as int32_t,
            id,
            EcsIsA,
            EcsUp as ecs_flags64_t,
            &raw mut base_1,
            ::core::ptr::null_mut::<ecs_id_t>(),
            ::core::ptr::null_mut::<*mut ecs_table_record_t>(),
        ) != -(1 as int32_t)
        {
            *(*o).refs.offset(i as isize) = ecs_ref_init_id(world, base_1, id);
        } else {
            memset(
                (*o).refs.offset(i as isize) as *mut ecs_ref_t
                    as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<ecs_ref_t>() as ecs_size_t as size_t,
            );
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_table_add_inherited_record(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut records: *mut ecs_vec_t,
    mut inherited_start: int32_t,
    mut type_index: int32_t,
    mut base_id: ecs_id_t,
) -> bool {
    let mut cr: *mut ecs_component_record_t = flecs_components_ensure(world, base_id);
    (*cr).flags = ((*cr).flags as ::core::ffi::c_uint | EcsIdHasDerived)
        as ecs_flags32_t;
    let mut ids: *mut ecs_id_t = (*table).type_0.array;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*table).type_0.count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if ecs_id_match(*ids.offset(i as isize), base_id) {
            return false_0 != 0;
        }
        i += 1;
    }
    count = ecs_vec_count(records);
    i = inherited_start;
    while i < count {
        let mut existing: *mut ecs_table_record_t = ecs_vec_get(
            records,
            ::core::mem::size_of::<ecs_table_record_t>() as ecs_size_t,
            i,
        ) as *mut ecs_table_record_t;
        if (*existing).hdr.cr == cr {
            if (*existing).index as int32_t == type_index {
                return false_0 != 0;
            }
            (*existing).count += 1;
            (*existing).index = flecs_ito_(
                ::core::mem::size_of::<int16_t>() as size_t,
                flecs_signed_int16_t__ != 0,
                type_index < 0 as int32_t,
                type_index as uint64_t,
                b"illegal conversion from value (type_index) to type int16_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as int16_t;
            return true_0 != 0;
        }
        i += 1;
    }
    flecs_table_add_record(world, records, cr, type_index, 1 as int32_t);
    if base_id < FLECS_HI_COMPONENT_ID as ecs_id_t {
        (*world).non_trivial_lookup[base_id as usize] = ((*world)
            .non_trivial_lookup[base_id as usize] as ::core::ffi::c_uint
            | EcsNonTrivialIdInherit) as ecs_flags8_t;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_table_add_inherited_records(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut records: *mut ecs_vec_t,
    mut inherited_start: int32_t,
    mut type_index: int32_t,
    mut rel: ecs_entity_t,
    mut tgt: ecs_entity_t,
) {
    let mut r: *mut ecs_record_t = flecs_entities_get(world, rel);
    let mut src: *mut ecs_table_t = if !r.is_null() {
        (*r).table
    } else {
        ::core::ptr::null_mut::<ecs_table_t>()
    };
    if src.is_null() || (*src).flags & EcsTableHasIsA as ecs_flags32_t == 0 {
        return;
    }
    let mut tr_isa: *const ecs_table_record_t = flecs_component_get_table(
        (*world).cr_isa_wildcard,
        src,
    );
    if tr_isa.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"tr_isa != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            584 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !tr_isa.is_null() {} else {
            __assert_fail(
                b"tr_isa != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                584 as ::core::ffi::c_uint,
                b"void flecs_table_add_inherited_records(ecs_world_t *, ecs_table_t *, ecs_vec_t *, int32_t, int32_t, ecs_entity_t, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ids: *mut ecs_id_t = (*src).type_0.array;
    let mut i: int32_t = (*tr_isa).index as int32_t;
    let mut end: int32_t = i + (*tr_isa).count as int32_t;
    while i < end {
        let mut base: ecs_entity_t = ecs_get_alive(
            world,
            *ids.offset(i as isize) as uint32_t as ecs_entity_t,
        );
        if !(base == 0) {
            let mut recurse: bool = flecs_table_add_inherited_record(
                world,
                table,
                records,
                inherited_start,
                type_index,
                if tgt != 0 {
                    ECS_PAIR
                        | (base << 32 as ::core::ffi::c_int)
                            .wrapping_add(tgt as uint32_t as ecs_id_t)
                } else {
                    base as ecs_id_t
                },
            );
            if tgt != 0 {
                recurse = (recurse as ::core::ffi::c_int
                    | flecs_table_add_inherited_record(
                        world,
                        table,
                        records,
                        inherited_start,
                        type_index,
                        ECS_PAIR
                            | (base << 32 as ::core::ffi::c_int)
                                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
                    ) as ::core::ffi::c_int) as bool;
            }
            if recurse {
                flecs_table_add_inherited_records(
                    world,
                    table,
                    records,
                    inherited_start,
                    type_index,
                    base,
                    tgt,
                );
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_table_init_inherited(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut records: *mut ecs_vec_t,
    mut inherited_start: int32_t,
) {
    let mut type_0: ecs_type_t = (*table).type_0;
    let mut ti: int32_t = 0;
    let mut current_block_3: u64;
    ti = type_0.count - 1 as int32_t;
    while ti >= 0 as int32_t {
        let mut tr: *mut ecs_table_record_t = ecs_vec_get(
            records,
            ::core::mem::size_of::<ecs_table_record_t>() as ecs_size_t,
            ti,
        ) as *mut ecs_table_record_t;
        if !((*(*tr).hdr.cr).flags & EcsIdHasBases as ecs_flags32_t == 0) {
            let mut id: ecs_id_t = *type_0.array.offset(ti as isize);
            let mut rel: ecs_entity_t = id as ecs_entity_t;
            let mut tgt: ecs_entity_t = 0 as ecs_entity_t;
            if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK != 0 {
                if !(id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                    == ECS_PAIR as ::core::ffi::c_ulonglong
                    || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                        == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
                {
                    current_block_3 = 16668937799742929182;
                } else {
                    rel = ecs_get_alive(
                        world,
                        ((id as ::core::ffi::c_ulonglong
                            & !((0xff as ::core::ffi::c_ulonglong)
                                << 60 as ::core::ffi::c_int)) >> 32 as ::core::ffi::c_int)
                            as uint32_t as ecs_entity_t,
                    );
                    tgt = id as uint32_t as ecs_entity_t;
                    current_block_3 = 5720623009719927633;
                }
            } else {
                current_block_3 = 5720623009719927633;
            }
            match current_block_3 {
                16668937799742929182 => {}
                _ => {
                    flecs_table_add_inherited_records(
                        world,
                        table,
                        records,
                        inherited_start,
                        ti,
                        rel,
                        tgt,
                    );
                }
            }
        }
        ti -= 1;
    }
}
unsafe extern "C" fn flecs_table_emit(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut event: ecs_entity_t,
) {
    let mut ids: ecs_type_t = (*table).type_0;
    let mut inherited_start: int32_t = (*(*table)._).inherited_start as int32_t;
    let mut record_count: int32_t = (*(*table)._).record_count as int32_t;
    let mut base_ids: *mut ecs_id_t = ::core::ptr::null_mut::<ecs_id_t>();
    if inherited_start != record_count {
        let mut records: *mut ecs_table_record_t = (*(*table)._).records
            as *mut ecs_table_record_t;
        let mut i: int32_t = 0;
        let mut count: int32_t = ids.count;
        base_ids = flecs_balloc_w_dbg_info(
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                    * (count as ecs_size_t + record_count as ecs_size_t
                        - inherited_start as ecs_size_t),
            ),
            b"ecs_id_t\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut ecs_id_t;
        memcpy(
            base_ids as *mut ::core::ffi::c_void,
            ids.array as *const ::core::ffi::c_void,
            (::core::mem::size_of::<ecs_id_t>() as ecs_size_t as size_t)
                .wrapping_mul(count as size_t),
        );
        i = inherited_start;
        while i < record_count {
            let mut base_id: ecs_id_t = (*(*records.offset(i as isize)).hdr.cr).id;
            if !ecs_id_is_wildcard(base_id) {
                let fresh1 = count;
                count = count + 1;
                *base_ids.offset(fresh1 as isize) = base_id;
            }
            i += 1;
        }
        ids.array = base_ids;
        ids.count = count;
    }
    flecs_commands_begin(world, flecs_stage_from_readonly_world(world));
    let mut fresh2: ecs_event_desc_t = ecs_event_desc_t {
        event: event,
        ids: &raw mut ids,
        table: table,
        other_table: ::core::ptr::null_mut::<ecs_table_t>(),
        offset: 0,
        count: 0,
        entity: 0,
        param: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        const_param: ::core::ptr::null::<::core::ffi::c_void>(),
        set_ptr: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        observable: world as *mut ::core::ffi::c_void,
        flags: EcsEventTableOnly as ecs_flags32_t,
    };
    flecs_emit(world, world, &raw mut fresh2);
    flecs_commands_end(world, flecs_stage_from_readonly_world(world));
    if !base_ids.is_null() {
        flecs_bfree_w_dbg_info(
            if !base_ids.is_null() {
                flecs_allocator_get(
                    &raw mut (*world).allocator,
                    ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                        * ((*table).type_0.count as ecs_size_t
                            + record_count as ecs_size_t - inherited_start as ecs_size_t),
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            base_ids as *mut ::core::ffi::c_void,
            b"ecs_id_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_init(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut from: *mut ecs_table_t,
) {
    flecs_table_init_flags(world, table);
    let mut dst_count: int32_t = (*table).type_0.count;
    let mut src_i: int32_t = 0 as int32_t;
    let mut dst_ids: *mut ecs_id_t = (*table).type_0.array;
    let mut records: *mut ecs_vec_t = &raw mut (*world).store.records;
    ecs_vec_reset(
        &raw mut (*world).allocator,
        records,
        ::core::mem::size_of::<ecs_table_record_t>() as ecs_size_t,
    );
    let mut first_pair: int32_t = -(1 as int32_t);
    let mut pair_count: int32_t = 0 as int32_t;
    let mut id_count: int32_t = 0 as int32_t;
    let mut first_role: int32_t = dst_count;
    let mut has_low_id: bool = false_0 != 0;
    let mut all_flags: ecs_flags32_t = 0 as ecs_flags32_t;
    let mut cr: *mut ecs_component_record_t = ::core::ptr::null_mut::<
        ecs_component_record_t,
    >();
    let mut childof_cr: *mut ecs_component_record_t = ::core::ptr::null_mut::<
        ecs_component_record_t,
    >();
    let mut tr: *mut ecs_table_record_t = ::core::ptr::null_mut::<ecs_table_record_t>();
    let mut i: int32_t = 0 as int32_t;
    while i < dst_count {
        let mut id: ecs_id_t = *dst_ids.offset(i as isize);
        while !from.is_null() && src_i < (*from).type_0.count
            && *(*from).type_0.array.offset(src_i as isize) < id
        {
            src_i += 1;
        }
        cr = (if !from.is_null() && src_i < (*from).type_0.count
            && *(*from).type_0.array.offset(src_i as isize) == id
        {
            (*(*(*from)._).records.offset(src_i as isize)).hdr.cr
        } else {
            flecs_components_ensure(world, id) as *mut ecs_component_record_t
        }) as *mut ecs_component_record_t;
        flecs_table_add_record(world, records, cr, i, 1 as int32_t);
        all_flags |= (*cr).flags;
        if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK == 0 {
            id_count += 1;
        } else if id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
            if first_pair == -(1 as int32_t) {
                first_pair = i;
            }
            pair_count += 1;
        } else if first_role == dst_count {
            first_role = i;
        }
        has_low_id = (has_low_id as ::core::ffi::c_int
            | (id < FLECS_HI_COMPONENT_ID as ecs_id_t) as ::core::ffi::c_int) as bool;
        (*table).bloom_filter = flecs_table_bloom_filter_add(
            (*table).bloom_filter,
            id as uint64_t,
        );
        i += 1;
    }
    let mut start: int32_t = if first_pair == -(1 as int32_t) || first_role < first_pair
    {
        first_role
    } else {
        first_pair
    };
    ecs_vec_set_min_size(
        &raw mut (*world).allocator,
        records,
        ::core::mem::size_of::<ecs_table_record_t>() as ecs_size_t,
        start + 3 as int32_t * (dst_count - start) + 4 as int32_t,
    );
    let mut relationship: *mut ecs_table_record_t = ::core::ptr::null_mut::<
        ecs_table_record_t,
    >();
    let mut last_relationship: ecs_entity_t = 0 as ecs_entity_t;
    let mut i_0: int32_t = start;
    while i_0 < dst_count {
        let mut id_0: ecs_id_t = *dst_ids.offset(i_0 as isize);
        if id_0 as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id_0 as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {
            let mut r: ecs_entity_t = ((id_0 as ::core::ffi::c_ulonglong
                & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                >> 32 as ::core::ffi::c_int) as uint32_t as ecs_entity_t;
            if r != last_relationship {
                cr = (*(ecs_vec_get(
                    records,
                    ::core::mem::size_of::<ecs_table_record_t>() as ecs_size_t,
                    i_0,
                ) as *mut ecs_table_record_t))
                    .hdr
                    .cr as *mut ecs_component_record_t;
                if r == EcsChildOf {
                    childof_cr = cr;
                }
                relationship = flecs_table_add_record(
                    world,
                    records,
                    (*(*cr).pair).parent,
                    i_0,
                    0 as int32_t,
                );
                last_relationship = r;
            }
            (*relationship).count += 1;
            if !(id_0 as ::core::ffi::c_ulonglong & ECS_ID_FLAGS_MASK
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
            {
                flecs_table_append_to_records(
                    world,
                    records,
                    ECS_PAIR
                        | (EcsWildcard << 32 as ::core::ffi::c_int)
                            .wrapping_add(id_0 as uint32_t as ecs_id_t),
                    i_0,
                    dst_count,
                );
            }
        } else {
            let mut first: ecs_entity_t = (if id_0 & ECS_PAIR != 0 {
                ((id_0 as ::core::ffi::c_ulonglong
                    & !((0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int))
                    >> 32 as ::core::ffi::c_int) as uint32_t as ::core::ffi::c_ulonglong
            } else {
                id_0 as ::core::ffi::c_ulonglong & ECS_COMPONENT_MASK
            }) as ecs_entity_t;
            let mut second: ecs_entity_t = (if id_0 & ECS_PAIR != 0 {
                id_0 as uint32_t
            } else {
                0 as uint32_t
            }) as ecs_entity_t;
            if first != 0 {
                flecs_table_append_to_records(
                    world,
                    records,
                    ECS_PAIR
                        | (EcsFlag << 32 as ::core::ffi::c_int)
                            .wrapping_add(first as uint32_t as ecs_id_t),
                    i_0,
                    dst_count,
                );
            }
            if second != 0 {
                flecs_table_append_to_records(
                    world,
                    records,
                    ECS_PAIR
                        | (EcsFlag << 32 as ::core::ffi::c_int)
                            .wrapping_add(second as uint32_t as ecs_id_t),
                    i_0,
                    dst_count,
                );
            }
        }
        i_0 += 1;
    }
    if id_count != 0 {
        flecs_table_add_record(
            world,
            records,
            (*world).cr_wildcard,
            0 as int32_t,
            id_count,
        );
    }
    if pair_count != 0 {
        flecs_table_add_record(
            world,
            records,
            (*world).cr_wildcard_wildcard,
            first_pair,
            pair_count,
        );
    }
    if (*table).flags
        & (EcsTableHasChildOf as ecs_flags32_t | EcsTableHasParent as ecs_flags32_t) == 0
    {
        childof_cr = (*world).cr_childof_0;
        flecs_table_add_record(
            world,
            records,
            childof_cr,
            -(1 as int32_t),
            0 as int32_t,
        );
        (*table).bloom_filter = flecs_table_bloom_filter_add(
            (*table).bloom_filter,
            ECS_PAIR as uint64_t
                | (EcsChildOf << 32 as ::core::ffi::c_int)
                    .wrapping_add(0 as ::core::ffi::c_int as uint32_t as uint64_t),
        );
    }
    let mut inherited_start: int32_t = ecs_vec_count(records);
    if all_flags & EcsIdHasBases as ecs_flags32_t != 0 {
        (*table).flags = ((*table).flags as ::core::ffi::c_uint | EcsTableHasDerived)
            as ecs_flags32_t;
        flecs_table_init_inherited(world, table, records, inherited_start);
    }
    let mut i_1: int32_t = 0;
    let mut dst_record_count: int32_t = ecs_vec_count(records);
    let mut dst_tr: *mut ecs_table_record_t = flecs_dup(
        &raw mut (*world).allocator,
        ::core::mem::size_of::<ecs_table_record_t>() as ecs_size_t
            * dst_record_count as ecs_size_t,
        ecs_vec_first(records) as *mut ecs_table_record_t as *const ::core::ffi::c_void,
    ) as *mut ecs_table_record_t;
    (*(*table)._).record_count = flecs_ito_(
        ::core::mem::size_of::<int16_t>() as size_t,
        flecs_signed_int16_t__ != 0,
        dst_record_count < 0 as int32_t,
        dst_record_count as uint64_t,
        b"illegal conversion from value (dst_record_count) to type int16_t\0"
            as *const u8 as *const ::core::ffi::c_char,
    ) as int16_t;
    (*(*table)._).inherited_start = flecs_ito_(
        ::core::mem::size_of::<int16_t>() as size_t,
        flecs_signed_int16_t__ != 0,
        inherited_start < 0 as int32_t,
        inherited_start as uint64_t,
        b"illegal conversion from value (inherited_start) to type int16_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int16_t;
    (*(*table)._).records = dst_tr as *mut ecs_table_record_t;
    let mut column_count: int32_t = 0 as int32_t;
    let mut isa_tr: *mut ecs_table_record_t = ::core::ptr::null_mut::<
        ecs_table_record_t,
    >();
    i_1 = 0 as ::core::ffi::c_int as int32_t;
    while i_1 < dst_record_count {
        tr = dst_tr.offset(i_1 as isize) as *mut ecs_table_record_t;
        cr = (*dst_tr.offset(i_1 as isize)).hdr.cr as *mut ecs_component_record_t;
        if cr.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"cr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                815 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !cr.is_null() {} else {
                __assert_fail(
                    b"cr != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    815 as ::core::ffi::c_uint,
                    b"void flecs_table_init(ecs_world_t *, ecs_table_t *, ecs_table_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        ecs_table_cache_insert(&raw mut (*cr).cache, table, &raw mut (*tr).hdr);
        flecs_component_claim(world, cr);
        if i_1 >= inherited_start {
            (*table).flags = ((*table).flags as ::core::ffi::c_uint
                | ((*cr).flags
                    & (EcsIdHasOnTableCreate as ecs_flags32_t
                        | EcsIdHasOnTableDelete as ecs_flags32_t))
                    as ::core::ffi::c_uint) as ecs_flags32_t;
        } else {
            (*table).flags = ((*table).flags as ::core::ffi::c_uint
                | ((*cr).flags & EcsIdEventMask as ecs_flags32_t) as ::core::ffi::c_uint)
                as ecs_flags32_t;
            if [
                EcsCopy,
                EcsCopy,
                EcsInherit,
                0 as ::core::ffi::c_int as ecs_entity_t,
                EcsDontInherit,
            ][(((*cr).flags & EcsIdOnInstantiateMask as ecs_flags32_t)
                >> 6 as ::core::ffi::c_int) as usize] == EcsCopy
            {
                (*table).flags = ((*table).flags as ::core::ffi::c_uint
                    | EcsTableHasOverrides) as ecs_flags32_t;
            }
        }
        (*tr).column = -(1 as ::core::ffi::c_int) as int16_t;
        if i_1 < (*table).type_0.count && !(*cr).type_info.is_null() {
            if (*cr).flags & EcsIdSparse as ecs_flags32_t == 0 {
                column_count += 1;
            }
        }
        if (*cr).id
            == ECS_PAIR
                | (EcsIsA << 32 as ::core::ffi::c_int)
                    .wrapping_add(EcsWildcard as uint32_t as ecs_id_t)
        {
            isa_tr = tr;
        }
        i_1 += 1;
    }
    (*table).flags = ((*table).flags as ::core::ffi::c_uint
        | ((*(*world).cr_any).flags & EcsIdEventMask as ecs_flags32_t)
            as ::core::ffi::c_uint) as ecs_flags32_t;
    if has_low_id {
        (*table).component_map = ecs_os_api
            .calloc_
            .expect(
                "non-null function pointer",
            )(::core::mem::size_of::<int16_t>() as ecs_size_t * 256 as ecs_size_t)
            as *mut int16_t;
    } else {
        (*table).component_map = &raw const flecs_table_empty_component_map
            as *const int16_t as uintptr_t as *mut int16_t;
    }
    if column_count != 0 {
        (*table).column_map = ecs_os_api
            .calloc_
            .expect(
                "non-null function pointer",
            )(
            ::core::mem::size_of::<int16_t>() as ecs_size_t
                * (dst_count as ecs_size_t + column_count as ecs_size_t),
        ) as *mut int16_t;
    }
    (*table).column_count = flecs_ito_(
        ::core::mem::size_of::<int16_t>() as size_t,
        flecs_signed_int16_t__ != 0,
        column_count < 0 as int32_t,
        column_count as uint64_t,
        b"illegal conversion from value (column_count) to type int16_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int16_t;
    (*table).version = 1 as uint16_t;
    flecs_table_init_data(world, table);
    i_1 = inherited_start;
    while i_1 < dst_record_count {
        tr = dst_tr.offset(i_1 as isize) as *mut ecs_table_record_t;
        (*tr).column = (*dst_tr.offset((*tr).index as isize)).column;
        flecs_table_cache_set_column(
            &raw mut (*(*tr).hdr.cr).cache,
            table,
            (*tr).column,
        );
        if !ecs_id_is_wildcard((*(*tr).hdr.cr).id) {
            (*table).bloom_filter = flecs_table_bloom_filter_add(
                (*table).bloom_filter,
                (*(*tr).hdr.cr).id as uint64_t,
            );
        }
        i_1 += 1;
    }
    if !childof_cr.is_null() {
        if (*table).flags & EcsTableHasName as ecs_flags32_t != 0 {
            flecs_component_name_index_ensure(world, childof_cr);
            if (*(*childof_cr).pair).name_index.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"childof_cr->pair->name_index != NULL\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    886 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if !(*(*childof_cr).pair).name_index.is_null() {} else {
                    __assert_fail(
                        b"childof_cr->pair->name_index != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        886 as ::core::ffi::c_uint,
                        b"void flecs_table_init(ecs_world_t *, ecs_table_t *, ecs_table_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
        }
    }
    if !isa_tr.is_null() {
        flecs_table_init_overrides(world, table, isa_tr);
    }
    if (*table).flags & EcsTableHasOnTableCreate as ecs_flags32_t != 0 {
        flecs_table_emit(world, table, EcsOnTableCreate);
    }
}
unsafe extern "C" fn flecs_table_records_unregister(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    let mut table_id: uint64_t = (*table).id;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*(*table)._).record_count as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut tr: *mut ecs_table_record_t = (*(*table)._).records.offset(i as isize)
            as *mut ecs_table_record_t;
        let mut cr: *mut ecs_component_record_t = (*tr).hdr.cr
            as *mut ecs_component_record_t;
        let mut id: ecs_id_t = (*cr).id;
        if !((*tr).hdr.cr == cr) {
            ecs_assert_log_(
                7 as int32_t,
                b"tr->hdr.cr == cr\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                912 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*tr).hdr.cr == cr {} else {
                __assert_fail(
                    b"tr->hdr.cr == cr\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    912 as ::core::ffi::c_uint,
                    b"void flecs_table_records_unregister(ecs_world_t *, ecs_table_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !((*tr).hdr.table == table) {
            ecs_assert_log_(
                7 as int32_t,
                b"tr->hdr.table == table\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                913 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if (*tr).hdr.table == table {} else {
                __assert_fail(
                    b"tr->hdr.table == table\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    913 as ::core::ffi::c_uint,
                    b"void flecs_table_records_unregister(ecs_world_t *, ecs_table_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(flecs_components_get(world, id) == cr) {
            ecs_assert_log_(
                7 as int32_t,
                b"flecs_components_get(world, id) == cr\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                915 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if flecs_components_get(world, id) == cr {} else {
                __assert_fail(
                    b"flecs_components_get(world, id) == cr\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    915 as ::core::ffi::c_uint,
                    b"void flecs_table_records_unregister(ecs_world_t *, ecs_table_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        ecs_table_cache_remove(&raw mut (*cr).cache, table_id, &raw mut (*tr).hdr);
        flecs_component_release(world, cr);
        i += 1;
    }
    flecs_bfree_w_dbg_info(
        if !(*(*table)._).records.is_null() {
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<ecs_table_record_t>() as ecs_size_t
                    * count as ecs_size_t,
            )
        } else {
            ::core::ptr::null_mut::<ecs_block_allocator_t>()
        },
        (*(*table)._).records as *mut ::core::ffi::c_void,
        b"ecs_table_record_t\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn flecs_table_notify_on_remove(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    let mut count: int32_t = ecs_table_count(table);
    if count != 0 {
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
        diff.removed = (*table).type_0;
        diff.removed_flags = (*table).flags & EcsTableRemoveEdgeFlags as ecs_flags32_t;
        flecs_actions_move_remove(
            world,
            table,
            &raw mut (*world).store.root,
            0 as int32_t,
            count,
            &raw mut diff,
        );
    }
}
unsafe extern "C" fn flecs_table_invoke_hook(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut callback: ecs_iter_action_t,
    mut event: ecs_entity_t,
    mut column: *mut ecs_column_t,
    mut entities: *const ecs_entity_t,
    mut row: int32_t,
    mut count: int32_t,
) {
    let mut column_index: int32_t = flecs_ito_(
        ::core::mem::size_of::<int32_t>() as size_t,
        flecs_signed_int32_t__ != 0,
        (column.offset_from((*table).data.columns) as ::core::ffi::c_long)
            < 0 as ::core::ffi::c_long,
        column.offset_from((*table).data.columns) as ::core::ffi::c_long as uint64_t,
        b"illegal conversion from value (column - table->data.columns) to type int32_t\0"
            as *const u8 as *const ::core::ffi::c_char,
    ) as int32_t;
    if !(column_index >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"column_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            952 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if column_index >= 0 as int32_t {} else {
            __assert_fail(
                b"column_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                952 as ::core::ffi::c_uint,
                b"void flecs_table_invoke_hook(ecs_world_t *, ecs_table_t *, ecs_iter_action_t, ecs_entity_t, ecs_column_t *, const ecs_entity_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(column_index < (*table).column_count as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"column_index < table->column_count\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            953 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if column_index < (*table).column_count as int32_t {} else {
            __assert_fail(
                b"column_index < table->column_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                953 as ::core::ffi::c_uint,
                b"void flecs_table_invoke_hook(ecs_world_t *, ecs_table_t *, ecs_iter_action_t, ecs_entity_t, ecs_column_t *, const ecs_entity_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut type_index: int32_t = *(*table)
        .column_map
        .offset(((*table).type_0.count + column_index) as isize) as int32_t;
    if !(type_index >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"type_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            955 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if type_index >= 0 as int32_t {} else {
            __assert_fail(
                b"type_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                955 as ::core::ffi::c_uint,
                b"void flecs_table_invoke_hook(ecs_world_t *, ecs_table_t *, ecs_iter_action_t, ecs_entity_t, ecs_column_t *, const ecs_entity_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(type_index < (*table).type_0.count) {
        ecs_assert_log_(
            7 as int32_t,
            b"type_index < table->type.count\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            956 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if type_index < (*table).type_0.count {} else {
            __assert_fail(
                b"type_index < table->type.count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                956 as ::core::ffi::c_uint,
                b"void flecs_table_invoke_hook(ecs_world_t *, ecs_table_t *, ecs_iter_action_t, ecs_entity_t, ecs_column_t *, const ecs_entity_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut tr: *const ecs_table_record_t = (*(*table)._)
        .records
        .offset(type_index as isize) as *mut ecs_table_record_t;
    let mut cr: *mut ecs_component_record_t = (*tr).hdr.cr
        as *mut ecs_component_record_t;
    flecs_invoke_hook(
        world,
        table,
        cr,
        (*tr).column,
        count,
        row,
        entities,
        *(*table).type_0.array.offset(type_index as isize),
        (*column).ti,
        event,
        callback,
        NULL,
    );
}
unsafe extern "C" fn flecs_table_invoke_ctor(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut column_index: int32_t,
    mut row: int32_t,
    mut count: int32_t,
) {
    let mut column: *mut ecs_column_t = (*table)
        .data
        .columns
        .offset(column_index as isize) as *mut ecs_column_t;
    let mut ti: *const ecs_type_info_t = (*column).ti;
    let mut ptr: *mut ::core::ffi::c_void = ((*column).data as uintptr_t)
        .wrapping_add(((*ti).size * row as ecs_size_t) as uintptr_t)
        as *mut ::core::ffi::c_void;
    let mut o: *mut ecs_table_overrides_t = (*table).data.overrides;
    let mut r: *mut ecs_ref_t = if !o.is_null() {
        (*o).refs.offset(column_index as isize) as *mut ecs_ref_t
    } else {
        ::core::ptr::null_mut::<ecs_ref_t>()
    };
    if !r.is_null() && (*r).entity != 0 {
        let mut record_index: int32_t = *(*table)
            .column_map
            .offset(((*table).type_0.count + column_index) as isize) as int32_t;
        let mut tr: *const ecs_table_record_t = (*(*table)._)
            .records
            .offset(record_index as isize) as *mut ecs_table_record_t;
        let mut base_ptr: *mut ::core::ffi::c_void = ecs_ref_get_id(
            world,
            r,
            *(*table).type_0.array.offset(record_index as isize),
        );
        if base_ptr.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"base_ptr != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                979 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !base_ptr.is_null() {} else {
                __assert_fail(
                    b"base_ptr != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    979 as ::core::ffi::c_uint,
                    b"void flecs_table_invoke_ctor(ecs_world_t *, ecs_table_t *, int32_t, int32_t, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut i: int32_t = 0 as int32_t;
        while i < count {
            flecs_type_info_copy_ctor(
                (ptr as uintptr_t)
                    .wrapping_add(((*ti).size * i as ecs_size_t) as uintptr_t)
                    as *mut ::core::ffi::c_void,
                base_ptr,
                1 as int32_t,
                ti,
            );
            i += 1;
        }
        if (*ti).hooks.on_set.is_some() {
            flecs_invoke_hook(
                world,
                table,
                (*tr).hdr.cr,
                (*tr).column,
                count,
                row,
                (*table).data.entities.offset(row as isize) as *mut ecs_entity_t,
                (*ti).component as ecs_id_t,
                ti,
                EcsOnSet,
                (*ti).hooks.on_set,
                ptr,
            );
        }
    } else {
        flecs_type_info_ctor(ptr, count, ti);
    };
}
unsafe extern "C" fn flecs_table_invoke_dtor(
    mut column: *mut ecs_column_t,
    mut row: int32_t,
    mut count: int32_t,
) {
    if column.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"column != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1000 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !column.is_null() {} else {
            __assert_fail(
                b"column != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1000 as ::core::ffi::c_uint,
                b"void flecs_table_invoke_dtor(ecs_column_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*column).data.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"column->data != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1001 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*column).data.is_null() {} else {
            __assert_fail(
                b"column->data != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1001 as ::core::ffi::c_uint,
                b"void flecs_table_invoke_dtor(ecs_column_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ti: *mut ecs_type_info_t = (*column).ti;
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1003 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1003 as ::core::ffi::c_uint,
                b"void flecs_table_invoke_dtor(ecs_column_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ptr: *mut ::core::ffi::c_void = ((*column).data as uintptr_t)
        .wrapping_add(((*ti).size * row as ecs_size_t) as uintptr_t)
        as *mut ::core::ffi::c_void;
    flecs_type_info_dtor(ptr, count, ti);
}
unsafe extern "C" fn flecs_table_invoke_add_hooks(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut column_index: int32_t,
    mut entities: *mut ecs_entity_t,
    mut row: int32_t,
    mut count: int32_t,
    mut construct: bool,
) {
    let mut column: *mut ecs_column_t = (*table)
        .data
        .columns
        .offset(column_index as isize) as *mut ecs_column_t;
    if column.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"column != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1019 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !column.is_null() {} else {
            __assert_fail(
                b"column != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1019 as ::core::ffi::c_uint,
                b"void flecs_table_invoke_add_hooks(ecs_world_t *, ecs_table_t *, int32_t, ecs_entity_t *, int32_t, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*column).data.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"column->data != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1020 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*column).data.is_null() {} else {
            __assert_fail(
                b"column->data != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1020 as ::core::ffi::c_uint,
                b"void flecs_table_invoke_add_hooks(ecs_world_t *, ecs_table_t *, int32_t, ecs_entity_t *, int32_t, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ti: *mut ecs_type_info_t = (*column).ti;
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1022 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1022 as ::core::ffi::c_uint,
                b"void flecs_table_invoke_add_hooks(ecs_world_t *, ecs_table_t *, int32_t, ecs_entity_t *, int32_t, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if construct {
        flecs_table_invoke_ctor(world, table, column_index, row, count);
    }
    let mut on_add: ecs_iter_action_t = (*ti).hooks.on_add;
    if on_add.is_some() {
        flecs_table_invoke_hook(
            world,
            table,
            on_add,
            EcsOnAdd,
            column,
            entities,
            row,
            count,
        );
    }
}
unsafe extern "C" fn flecs_table_invoke_remove_hooks(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut column: *mut ecs_column_t,
    mut entities: *mut ecs_entity_t,
    mut row: int32_t,
    mut count: int32_t,
    mut dtor: bool,
) {
    if column.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"column != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1045 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !column.is_null() {} else {
            __assert_fail(
                b"column != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1045 as ::core::ffi::c_uint,
                b"void flecs_table_invoke_remove_hooks(ecs_world_t *, ecs_table_t *, ecs_column_t *, ecs_entity_t *, int32_t, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*column).data.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"column->data != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1046 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*column).data.is_null() {} else {
            __assert_fail(
                b"column->data != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1046 as ::core::ffi::c_uint,
                b"void flecs_table_invoke_remove_hooks(ecs_world_t *, ecs_table_t *, ecs_column_t *, ecs_entity_t *, int32_t, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ti: *mut ecs_type_info_t = (*column).ti;
    if ti.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1048 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !ti.is_null() {} else {
            __assert_fail(
                b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1048 as ::core::ffi::c_uint,
                b"void flecs_table_invoke_remove_hooks(ecs_world_t *, ecs_table_t *, ecs_column_t *, ecs_entity_t *, int32_t, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut on_remove: ecs_iter_action_t = (*ti).hooks.on_remove;
    if on_remove.is_some() {
        flecs_table_invoke_hook(
            world,
            table,
            on_remove,
            EcsOnRemove,
            column,
            entities,
            row,
            count,
        );
    }
    if dtor {
        flecs_table_invoke_dtor(column, row, count);
    }
}
unsafe extern "C" fn flecs_table_remove_dont_fragment(
    mut world: *mut ecs_world_t,
    mut e: ecs_entity_t,
) {
    let mut r: *mut ecs_record_t = flecs_entities_get(world, e);
    flecs_entity_remove_non_fragmenting(world, e, r);
}
unsafe extern "C" fn flecs_table_dtor_all(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    let mut i: int32_t = 0;
    let mut c: int32_t = 0;
    let mut count: int32_t = ecs_table_count(table);
    if count == 0 {
        return;
    }
    let mut entities: *const ecs_entity_t = ecs_table_entities(table);
    let mut column_count: int32_t = (*table).column_count as int32_t;
    if !(column_count == 0 || !(*table).data.columns.is_null()) {
        ecs_assert_log_(
            7 as int32_t,
            b"!column_count || table->data.columns != NULL\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1083 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if column_count == 0 || !(*table).data.columns.is_null() {} else {
            __assert_fail(
                b"!column_count || table->data.columns != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1083 as ::core::ffi::c_uint,
                b"void flecs_table_dtor_all(ecs_world_t *, ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*table).flags & EcsTableHasDtors as ecs_flags32_t != 0 {
        c = 0 as ::core::ffi::c_int as int32_t;
        while c < column_count {
            let mut column: *mut ecs_column_t = (*table).data.columns.offset(c as isize)
                as *mut ecs_column_t;
            let mut on_remove: ecs_iter_action_t = (*(*column).ti).hooks.on_remove;
            if on_remove.is_some() {
                flecs_table_invoke_hook(
                    world,
                    table,
                    on_remove,
                    EcsOnRemove,
                    column,
                    entities.offset(0 as ::core::ffi::c_int as isize)
                        as *const ecs_entity_t,
                    0 as int32_t,
                    count,
                );
            }
            c += 1;
        }
    }
    if (*(*table)._).traversable_count != 0 {
        flecs_emit_propagate_invalidate(world, table, 0 as int32_t, count);
    }
    if (*table).flags & EcsTableHasDtors as ecs_flags32_t != 0 {
        ecs_table_lock(world, table);
        c = 0 as ::core::ffi::c_int as int32_t;
        while c < column_count {
            flecs_table_invoke_dtor(
                (*table).data.columns.offset(c as isize) as *mut ecs_column_t,
                0 as int32_t,
                count,
            );
            c += 1;
        }
        ecs_table_unlock(world, table);
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut e: ecs_entity_t = *entities.offset(i as isize);
            if !(e == 0 || ecs_is_valid(world, e) as ::core::ffi::c_int != 0) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"!e || ecs_is_valid(world, e)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1117 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if e == 0 || ecs_is_valid(world, e) as ::core::ffi::c_int != 0 {} else {
                    __assert_fail(
                        b"!e || ecs_is_valid(world, e)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1117 as ::core::ffi::c_uint,
                        b"void flecs_table_dtor_all(ecs_world_t *, ecs_table_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            flecs_table_remove_dont_fragment(world, e);
            flecs_entity_index_remove(
                &raw mut (*world).store.entity_index,
                e as uint64_t,
            );
            if !(ecs_is_valid(world, e) as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ecs_is_valid(world, e) == false\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1122 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_1: {
                if ecs_is_valid(world, e) as ::core::ffi::c_int
                    == 0 as ::core::ffi::c_int
                {} else {
                    __assert_fail(
                        b"ecs_is_valid(world, e) == 0\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1122 as ::core::ffi::c_uint,
                        b"void flecs_table_dtor_all(ecs_world_t *, ecs_table_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            i += 1;
        }
    } else {
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < count {
            let mut e_0: ecs_entity_t = *entities.offset(i as isize);
            if !(e_0 == 0 || ecs_is_valid(world, e_0) as ::core::ffi::c_int != 0) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"!e || ecs_is_valid(world, e)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1129 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_2: {
                if e_0 == 0 || ecs_is_valid(world, e_0) as ::core::ffi::c_int != 0
                {} else {
                    __assert_fail(
                        b"!e || ecs_is_valid(world, e)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1129 as ::core::ffi::c_uint,
                        b"void flecs_table_dtor_all(ecs_world_t *, ecs_table_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            flecs_table_remove_dont_fragment(world, e_0);
            flecs_entity_index_remove(
                &raw mut (*world).store.entity_index,
                e_0 as uint64_t,
            );
            if ecs_is_valid(world, e_0) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"!ecs_is_valid(world, e)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1132 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_3: {
                if !ecs_is_valid(world, e_0) {} else {
                    __assert_fail(
                        b"!ecs_is_valid(world, e)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1132 as ::core::ffi::c_uint,
                        b"void flecs_table_dtor_all(ecs_world_t *, ecs_table_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            i += 1;
        }
    };
}
unsafe extern "C" fn flecs_table_fini_data(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut do_on_remove: bool,
    mut deallocate: bool,
) {
    if (*(*table)._).lock != 0 {
        ecs_assert_log_(
            71 as int32_t,
            b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1148 as int32_t,
            b"a \"table data cleanup\" failed because the table is locked, to defer pass a stage to the operation instead of a world\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*(*table)._).lock == 0 {} else {
            __assert_fail(
                b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1148 as ::core::ffi::c_uint,
                b"void flecs_table_fini_data(ecs_world_t *, ecs_table_t *, _Bool, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if do_on_remove {
        flecs_table_notify_on_remove(world, table);
    }
    flecs_table_dtor_all(world, table);
    if deallocate {
        let mut columns: *mut ecs_column_t = (*table).data.columns;
        if !columns.is_null() {
            let mut c: int32_t = 0;
            let mut column_count: int32_t = (*table).column_count as int32_t;
            c = 0 as ::core::ffi::c_int as int32_t;
            while c < column_count {
                let mut column: *mut ecs_column_t = columns.offset(c as isize)
                    as *mut ecs_column_t;
                ecs_os_api.free_.expect("non-null function pointer")((*column).data);
                (*column).data = NULL;
                c += 1;
            }
            flecs_bfree_w_dbg_info(
                if !columns.is_null() {
                    flecs_allocator_get(
                        &raw mut (*world).allocator,
                        ::core::mem::size_of::<ecs_column_t>() as ecs_size_t
                            * (*table).column_count as ecs_size_t,
                    )
                } else {
                    ::core::ptr::null_mut::<ecs_block_allocator_t>()
                },
                columns as *mut ::core::ffi::c_void,
                b"ecs_column_t\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*table).data.columns = ::core::ptr::null_mut::<ecs_column_t>();
        }
    }
    let mut meta: *mut ecs_table__t = (*table)._;
    let mut bs_columns: *mut ecs_bitset_t = (*meta).bs_columns;
    if !bs_columns.is_null() {
        let mut c_0: int32_t = 0;
        let mut column_count_0: int32_t = (*meta).bs_count as int32_t;
        if deallocate {
            c_0 = 0 as ::core::ffi::c_int as int32_t;
            while c_0 < column_count_0 {
                flecs_bitset_fini(bs_columns.offset(c_0 as isize) as *mut ecs_bitset_t);
                c_0 += 1;
            }
        } else {
            c_0 = 0 as ::core::ffi::c_int as int32_t;
            while c_0 < column_count_0 {
                let mut bs: *mut ecs_bitset_t = bs_columns.offset(c_0 as isize)
                    as *mut ecs_bitset_t;
                if !(*bs).data.is_null() {
                    memset(
                        (*bs).data as *mut ::core::ffi::c_void,
                        0 as ::core::ffi::c_int,
                        (((*bs).size >> 6 as ::core::ffi::c_int)
                            * ::core::mem::size_of::<uint64_t>() as ecs_size_t) as size_t,
                    );
                }
                (*bs).count = 0 as ::core::ffi::c_int as int32_t;
                c_0 += 1;
            }
        }
        if deallocate {
            flecs_bfree_w_dbg_info(
                if !bs_columns.is_null() {
                    flecs_allocator_get(
                        &raw mut (*world).allocator,
                        ::core::mem::size_of::<ecs_bitset_t>() as ecs_size_t
                            * column_count_0 as ecs_size_t,
                    )
                } else {
                    ::core::ptr::null_mut::<ecs_block_allocator_t>()
                },
                bs_columns as *mut ::core::ffi::c_void,
                b"ecs_bitset_t\0" as *const u8 as *const ::core::ffi::c_char,
            );
            (*meta).bs_columns = ::core::ptr::null_mut::<ecs_bitset_t>();
        }
    }
    if deallocate {
        let mut v: ecs_vec_t = ecs_vec_t {
            array: (*table).data.entities as *mut ::core::ffi::c_void,
            count: (*table).data.count,
            size: (*table).data.size,
        };
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut v,
            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        );
        (*table).data.entities = ::core::ptr::null_mut::<ecs_entity_t>();
        (*table).data.size = 0 as ::core::ffi::c_int as int32_t;
    }
    (*table).data.count = 0 as ::core::ffi::c_int as int32_t;
    (*(*table)._).traversable_count = 0 as ::core::ffi::c_int as int32_t;
    (*table).flags = ((*table).flags as ::core::ffi::c_uint & !EcsTableHasTraversable)
        as ecs_flags32_t;
    (*table).flags = ((*table).flags as ::core::ffi::c_uint | EcsTableEmpty)
        as ecs_flags32_t;
    (*table).flags = ((*table).flags as ::core::ffi::c_uint & !EcsTableNotEmpty)
        as ecs_flags32_t;
    flecs_increment_table_version(world, table);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_entities(
    mut table: *const ecs_table_t,
) -> *const ecs_entity_t {
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1217 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1217 as ::core::ffi::c_uint,
                b"const ecs_entity_t *ecs_table_entities(const ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*table).data.entities;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_clear_entities(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    flecs_table_fini_data(world, table, true_0 != 0, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_clear_entities(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_table_count(table);
    let mut entities: *const ecs_entity_t = ecs_table_entities(table);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut r: *mut ecs_record_t = flecs_entities_get(
            world,
            *entities.offset(i as isize),
        );
        if (*r).row & ECS_ROW_FLAGS_MASK as uint32_t
            & (EcsEntityIsId as uint32_t | EcsEntityIsTarget as uint32_t) != 0
        {
            break;
        }
        i += 1;
    }
    if i == count {
        flecs_commands_begin(
            world,
            *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
        );
        flecs_table_clear_entities(world, table);
        flecs_commands_end(
            world,
            *(*world).stages.offset(0 as ::core::ffi::c_int as isize),
        );
        return;
    }
    let mut ids: *mut ecs_entity_t = flecs_balloc_w_dbg_info(
        flecs_allocator_get(
            &raw mut (*world).allocator,
            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t * count as ecs_size_t,
        ),
        b"ecs_entity_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_entity_t;
    memcpy(
        ids as *mut ::core::ffi::c_void,
        entities as *const ::core::ffi::c_void,
        (::core::mem::size_of::<ecs_entity_t>() as ecs_size_t as size_t)
            .wrapping_mul(count as size_t),
    );
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        ecs_delete(world, *ids.offset(i as isize));
        i += 1;
    }
    flecs_bfree_w_dbg_info(
        if !ids.is_null() {
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t
                    * count as ecs_size_t,
            )
        } else {
            ::core::ptr::null_mut::<ecs_block_allocator_t>()
        },
        ids as *mut ::core::ffi::c_void,
        b"ecs_entity_t\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_remove_actions(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    flecs_table_notify_on_remove(world, table);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_fini(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1272 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1272 as ::core::ffi::c_uint,
                b"void flecs_table_fini(ecs_world_t *, ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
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
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1272 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1272 as ::core::ffi::c_uint,
                b"void flecs_table_fini(ecs_world_t *, ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_increment_table_version(world, table);
    let mut is_root: bool = table == &raw mut (*world).store.root;
    if (*(*table)._).lock != 0 {
        ecs_assert_log_(
            71 as int32_t,
            b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1277 as int32_t,
            b"a \"table deletion\" failed because the table is locked, to defer pass a stage to the operation instead of a world\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*(*table)._).lock == 0 {} else {
            __assert_fail(
                b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1277 as ::core::ffi::c_uint,
                b"void flecs_table_fini(ecs_world_t *, ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*world).flags & (1 as ecs_flags32_t) << 4 as ::core::ffi::c_int != 0
        || (*table).keep == 0)
    {
        ecs_assert_log_(
            1 as int32_t,
            b"(world->flags & EcsWorldFini) || !table->keep\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1280 as int32_t,
            b"cannot delete table (still in use): '[%s]'\0" as *const u8
                as *const ::core::ffi::c_char,
            flecs_errstr(ecs_table_str(world, table)),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*world).flags & (1 as ecs_flags32_t) << 4 as ::core::ffi::c_int != 0
            || (*table).keep == 0
        {} else {
            __assert_fail(
                b"(world->flags & (1u << 4)) || !table->keep\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1280 as ::core::ffi::c_uint,
                b"void flecs_table_fini(ecs_world_t *, ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(is_root as ::core::ffi::c_int != 0 || (*table).id != 0 as uint64_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"is_root || table->id != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1281 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if is_root as ::core::ffi::c_int != 0 || (*table).id != 0 as uint64_t {} else {
            __assert_fail(
                b"is_root || table->id != 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1281 as ::core::ffi::c_uint,
                b"void flecs_table_fini(ecs_world_t *, ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(is_root as ::core::ffi::c_int != 0
        || flecs_sparse_is_alive(&raw mut (*world).store.tables, (*table).id)
            as ::core::ffi::c_int != 0)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"is_root || flecs_sparse_is_alive(&world->store.tables, table->id)\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1283 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if is_root as ::core::ffi::c_int != 0
            || flecs_sparse_is_alive(&raw mut (*world).store.tables, (*table).id)
                as ::core::ffi::c_int != 0
        {} else {
            __assert_fail(
                b"is_root || flecs_sparse_is_alive(&world->store.tables, table->id)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1283 as ::core::ffi::c_uint,
                b"void flecs_table_fini(ecs_world_t *, ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !is_root && (*world).flags & EcsWorldQuit as ecs_flags32_t == 0 {
        if (*table).flags & EcsTableHasOnTableDelete as ecs_flags32_t != 0 {
            flecs_table_emit(world, table, EcsOnTableDelete);
        }
    }
    if ecs_should_log(2 as int32_t) {
        let mut expr: *mut ::core::ffi::c_char = ecs_type_str(
            world,
            &raw mut (*table).type_0,
        );
        ecs_log_(
            2 as int32_t,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1298 as int32_t,
            b"#[green]table#[normal] [%s] #[red]deleted#[reset] with id %d\0"
                as *const u8 as *const ::core::ffi::c_char,
            expr,
            (*table).id,
        );
        ecs_os_api
            .free_
            .expect("non-null function pointer")(expr as *mut ::core::ffi::c_void);
        ecs_log_push_(2 as int32_t);
    }
    flecs_table_fini_data(world, table, false_0 != 0, true_0 != 0);
    flecs_table_clear_edges(world, table);
    if !is_root {
        let mut ids: ecs_type_t = ecs_type_t {
            array: (*table).type_0.array,
            count: (*table).type_0.count,
        };
        flecs_hashmap_remove_w_hash_(
            &raw mut (*world).store.table_map,
            ::core::mem::size_of::<ecs_type_t>() as ecs_size_t,
            &raw mut ids as *const ::core::ffi::c_void,
            ::core::mem::size_of::<*mut ecs_table_t>() as ecs_size_t,
            (*(*table)._).hash,
        );
    }
    flecs_table_fini_overrides(world, table);
    flecs_bfree_w_dbg_info(
        if !(*table).dirty_state.is_null() {
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<int32_t>() as ecs_size_t
                    * ((*table).column_count as ecs_size_t + 1 as ecs_size_t),
            )
        } else {
            ::core::ptr::null_mut::<ecs_block_allocator_t>()
        },
        (*table).dirty_state as *mut ::core::ffi::c_void,
        b"int32_t\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_os_api
        .free_
        .expect(
            "non-null function pointer",
        )((*table).column_map as *mut ::core::ffi::c_void);
    if (*table).component_map
        != &raw const flecs_table_empty_component_map as *const int16_t as *mut int16_t
    {
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )((*table).component_map as *mut ::core::ffi::c_void);
    }
    flecs_table_records_unregister(world, table);
    (*world).info.table_count -= 1;
    (*world).info.table_delete_total += 1;
    flecs_bfree_w_dbg_info(
        if !(*table)._.is_null() {
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<ecs_table__t>() as ecs_size_t,
            )
        } else {
            ::core::ptr::null_mut::<ecs_block_allocator_t>()
        },
        (*table)._ as *mut ::core::ffi::c_void,
        b"ecs_table__t\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if (*world).flags & EcsWorldFini as ecs_flags32_t == 0 {
        if is_root {
            ecs_assert_log_(
                7 as int32_t,
                b"!is_root\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1333 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_5: {
            if !is_root {} else {
                __assert_fail(
                    b"!is_root\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1333 as ::core::ffi::c_uint,
                    b"void flecs_table_fini(ecs_world_t *, ecs_table_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        flecs_table_free_type(world, table);
        flecs_sparse_remove_w_gen(
            &raw mut (*world).store.tables,
            ::core::mem::size_of::<ecs_table_t>() as ecs_size_t,
            (*table).id,
        );
    }
    ecs_log_pop_(2 as int32_t);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_free_type(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    flecs_bfree_w_dbg_info(
        if !(*table).type_0.array.is_null() {
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<ecs_id_t>() as ecs_size_t
                    * (*table).type_0.count as ecs_size_t,
            )
        } else {
            ::core::ptr::null_mut::<ecs_block_allocator_t>()
        },
        (*table).type_0.array as *mut ::core::ffi::c_void,
        b"ecs_id_t\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_reset(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    if (*(*table)._).lock != 0 {
        ecs_assert_log_(
            71 as int32_t,
            b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1359 as int32_t,
            b"a \"table reset\" failed because the table is locked, to defer pass a stage to the operation instead of a world\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*(*table)._).lock == 0 {} else {
            __assert_fail(
                b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1359 as ::core::ffi::c_uint,
                b"void flecs_table_reset(ecs_world_t *, ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_table_clear_edges(world, table);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_traversable_add(
    mut table: *mut ecs_table_t,
    mut value: int32_t,
) {
    (*(*table)._).traversable_count += value;
    let mut result: int32_t = (*(*table)._).traversable_count;
    if !(result >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"result >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1372 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if result >= 0 as int32_t {} else {
            __assert_fail(
                b"result >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1372 as ::core::ffi::c_uint,
                b"void flecs_table_traversable_add(ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if result == 0 as int32_t {
        (*table).flags = ((*table).flags as ::core::ffi::c_uint
            & !EcsTableHasTraversable) as ecs_flags32_t;
    } else if result == value {
        (*table).flags = ((*table).flags as ::core::ffi::c_uint | EcsTableHasTraversable)
            as ecs_flags32_t;
    }
}
unsafe extern "C" fn flecs_table_mark_table_dirty(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut index: int32_t,
) {
    if !(*table).dirty_state.is_null() {
        let ref mut fresh0 = *(*table).dirty_state.offset(index as isize);
        *fresh0 += 1;
    }
    if index == 0 {
        flecs_increment_table_version(world, table);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_mark_dirty(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut component: ecs_entity_t,
) {
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1402 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1402 as ::core::ffi::c_uint,
                b"void flecs_table_mark_dirty(ecs_world_t *, ecs_table_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*table).dirty_state.is_null() {
        let mut column: int32_t = 0;
        if component < FLECS_HI_COMPONENT_ID as ecs_entity_t {
            column = *(*table).component_map.offset(component as isize) as int32_t;
            if column <= 0 as int32_t {
                return;
            }
        } else {
            let mut cr: *mut ecs_component_record_t = flecs_components_get(
                world,
                component as ecs_id_t,
            );
            if cr.is_null() {
                return;
            }
            let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, table);
            if tr.is_null()
                || (*tr).column as ::core::ffi::c_int == -(1 as ::core::ffi::c_int)
            {
                return;
            }
            column = ((*tr).column as ::core::ffi::c_int + 1 as ::core::ffi::c_int)
                as int32_t;
        }
        let ref mut fresh6 = *(*table).dirty_state.offset(column as isize);
        *fresh6 += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_get_dirty_state(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) -> *mut int32_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1436 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1436 as ::core::ffi::c_uint,
                b"int32_t *flecs_table_get_dirty_state(ecs_world_t *, ecs_table_t *)\0"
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
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1436 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1436 as ::core::ffi::c_uint,
                b"int32_t *flecs_table_get_dirty_state(ecs_world_t *, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1437 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1437 as ::core::ffi::c_uint,
                b"int32_t *flecs_table_get_dirty_state(ecs_world_t *, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*table).dirty_state.is_null() {
        let mut column_count: int32_t = (*table).column_count as int32_t;
        (*world).has_dirty_state = true_0 != 0;
        (*table).dirty_state = flecs_balloc_w_dbg_info(
            flecs_allocator_get(
                &raw mut (*world).allocator,
                ::core::mem::size_of::<int32_t>() as ecs_size_t
                    * (column_count as ecs_size_t + 1 as ecs_size_t),
            ),
            b"int32_t\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut int32_t;
        if (*table).dirty_state.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"table->dirty_state != NULL\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1443 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !(*table).dirty_state.is_null() {} else {
                __assert_fail(
                    b"table->dirty_state != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1443 as ::core::ffi::c_uint,
                    b"int32_t *flecs_table_get_dirty_state(ecs_world_t *, ecs_table_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
        while (i as int32_t) < column_count + 1 as int32_t {
            *(*table).dirty_state.offset(i as isize) = 1 as ::core::ffi::c_int
                as int32_t;
            i += 1;
        }
    }
    return (*table).dirty_state;
}
unsafe extern "C" fn flecs_table_move_bitset_columns(
    mut dst_table: *mut ecs_table_t,
    mut dst_index: int32_t,
    mut src_table: *mut ecs_table_t,
    mut src_index: int32_t,
    mut count: int32_t,
    mut clear: bool,
) {
    let mut src: *mut ecs_table__t = (*src_table)._;
    let mut dst: *mut ecs_table__t = (*dst_table)._;
    let mut dst_type: int32_t = (*dst).bs_offset as int32_t;
    let mut dst_column: int32_t = 0 as int32_t;
    let mut src_column: int32_t = 0 as int32_t;
    let mut i: int32_t = (*src).bs_offset as int32_t;
    while src_column < (*src).bs_count as int32_t {
        let mut id: ecs_id_t = *(*src_table).type_0.array.offset(i as isize);
        if !(id & ECS_TOGGLE == 0) {
            let fresh5 = src_column;
            src_column = src_column + 1;
            let mut src_bs: *mut ecs_bitset_t = (*src).bs_columns.offset(fresh5 as isize)
                as *mut ecs_bitset_t;
            while dst_type < (*dst_table).type_0.count
                && *(*dst_table).type_0.array.offset(dst_type as isize) < id
            {
                dst_column = (dst_column as ::core::ffi::c_int
                    + (*(*dst_table).type_0.array.offset(dst_type as isize) & ECS_TOGGLE
                        != 0 as ecs_id_t) as ::core::ffi::c_int) as int32_t;
                dst_type += 1;
            }
            if dst_type < (*dst_table).type_0.count
                && *(*dst_table).type_0.array.offset(dst_type as isize) == id
            {
                let mut dst_bs: *mut ecs_bitset_t = (*dst)
                    .bs_columns
                    .offset(dst_column as isize) as *mut ecs_bitset_t;
                flecs_bitset_ensure(dst_bs, dst_index + count);
                let mut j: int32_t = 0 as int32_t;
                while j < count {
                    flecs_bitset_set(
                        dst_bs,
                        dst_index + j,
                        flecs_bitset_get(src_bs, src_index + j),
                    );
                    j += 1;
                }
            }
            if clear {
                if !(count == flecs_bitset_count(src_bs)) {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"count == flecs_bitset_count(src_bs)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1489 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label: {
                    if count == flecs_bitset_count(src_bs) {} else {
                        __assert_fail(
                            b"count == flecs_bitset_count(src_bs)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            1489 as ::core::ffi::c_uint,
                            b"void flecs_table_move_bitset_columns(ecs_table_t *, int32_t, ecs_table_t *, int32_t, int32_t, _Bool)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                flecs_bitset_fini(src_bs);
            }
        }
        i += 1;
    }
}
unsafe extern "C" fn flecs_table_resize_column(
    mut column: *mut ecs_column_t,
    mut count: int32_t,
    mut old_size: int32_t,
    mut new_size: int32_t,
) {
    if old_size == new_size {
        return;
    }
    let mut ti: *const ecs_type_info_t = (*column).ti;
    let mut old: *mut ::core::ffi::c_void = (*column).data;
    if new_size == 0 {
        (*column).data = NULL;
    } else if count != 0 && ((*ti).hooks.ctor_move_dtor.is_some() || new_size < old_size)
    {
        let mut ptr: *mut ::core::ffi::c_void = ecs_os_api
            .malloc_
            .expect("non-null function pointer")((*ti).size * new_size as ecs_size_t);
        flecs_type_info_ctor_move_dtor(ptr, old, count, ti);
        (*column).data = ptr;
    } else {
        (*column).data = ecs_os_api
            .realloc_
            .expect(
                "non-null function pointer",
            )(old, (*ti).size * new_size as ecs_size_t);
        return;
    }
    ecs_os_api.free_.expect("non-null function pointer")(old);
}
#[inline(always)]
unsafe extern "C" fn flecs_table_grow_data(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut to_add: int32_t,
    mut ids: *const ecs_entity_t,
    mut construct: bool,
    mut on_add: bool,
) -> int32_t {
    if (*(*table)._).lock != 0 {
        ecs_assert_log_(
            71 as int32_t,
            b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1530 as int32_t,
            b"a \"table append\" failed because the table is locked, to defer pass a stage to the operation instead of a world\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*(*table)._).lock == 0 {} else {
            __assert_fail(
                b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1530 as ::core::ffi::c_uint,
                b"int32_t flecs_table_grow_data(ecs_world_t *, ecs_table_t *, int32_t, const ecs_entity_t *, _Bool, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut count: int32_t = (*table).data.count;
    let mut prev_size: int32_t = (*table).data.size;
    let mut entities: ecs_vec_t = ecs_vec_t {
        array: (*table).data.entities as *mut ::core::ffi::c_void,
        count: (*table).data.count,
        size: (*table).data.size,
    };
    ecs_vec_grow(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut entities,
        ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
        to_add,
    );
    let mut e: *mut ecs_entity_t = (entities.array as uintptr_t)
        .wrapping_add(
            (::core::mem::size_of::<ecs_entity_t>() as ecs_size_t * count as ecs_size_t)
                as uintptr_t,
        ) as *mut ::core::ffi::c_void as *mut ecs_entity_t;
    memcpy(
        e as *mut ::core::ffi::c_void,
        ids as *const ::core::ffi::c_void,
        (::core::mem::size_of::<ecs_entity_t>() as ecs_size_t as size_t)
            .wrapping_mul(to_add as size_t),
    );
    (*table).data.entities = entities.array as *mut ecs_entity_t;
    if count == 0 && to_add != 0 {
        (*table).flags = ((*table).flags as ::core::ffi::c_uint & !EcsTableEmpty)
            as ecs_flags32_t;
        (*table).flags = ((*table).flags as ::core::ffi::c_uint | EcsTableNotEmpty)
            as ecs_flags32_t;
    }
    let mut complex: bool = (*table).flags
        & (EcsTableIsComplex as ecs_flags32_t | EcsTableHasIsA as ecs_flags32_t) != 0;
    if !complex {
        if prev_size != entities.size {
            let mut i: int32_t = 0 as int32_t;
            while i < (*table).column_count as int32_t {
                let mut column: *mut ecs_column_t = (*table)
                    .data
                    .columns
                    .offset(i as isize) as *mut ecs_column_t;
                (*column).data = ecs_os_api
                    .realloc_
                    .expect(
                        "non-null function pointer",
                    )(
                    (*column).data,
                    (*(*column).ti).size * entities.size as ecs_size_t,
                );
                i += 1;
            }
        }
        (*table).data.count = entities.count;
        (*table).data.size = entities.size;
        flecs_table_mark_table_dirty(world, table, 0 as int32_t);
        return count;
    }
    flecs_table_update_overrides(world, table);
    (*table).data.count = entities.count;
    (*table).data.size = entities.size;
    ecs_table_lock(world, table);
    let mut i_0: int32_t = 0 as int32_t;
    while i_0 < (*table).column_count as int32_t {
        let mut column_0: *mut ecs_column_t = (*table).data.columns.offset(i_0 as isize)
            as *mut ecs_column_t;
        let mut ti: *const ecs_type_info_t = (*column_0).ti;
        flecs_table_resize_column(column_0, count, prev_size, entities.size);
        if construct {
            flecs_table_invoke_ctor(world, table, i_0, count, to_add);
        }
        if on_add as ::core::ffi::c_int != 0 && to_add != 0
            && (*ti).hooks.on_add.is_some()
        {
            flecs_table_invoke_hook(
                world,
                table,
                (*ti).hooks.on_add,
                EcsOnAdd,
                column_0,
                e,
                count,
                to_add,
            );
        }
        i_0 += 1;
    }
    ecs_table_unlock(world, table);
    let mut i_1: int32_t = 0 as int32_t;
    while i_1 < (*(*table)._).bs_count as int32_t {
        flecs_bitset_addn(
            (*(*table)._).bs_columns.offset(i_1 as isize) as *mut ecs_bitset_t,
            to_add,
        );
        i_1 += 1;
    }
    flecs_table_mark_table_dirty(world, table, 0 as int32_t);
    return count;
}
unsafe extern "C" fn flecs_table_copy_elem(
    mut dst_ptr: *mut ::core::ffi::c_void,
    mut src_ptr: *const ::core::ffi::c_void,
    mut size: ecs_size_t,
) {
    let mut dst: *mut ::core::ffi::c_char = dst_ptr as *mut ::core::ffi::c_char;
    let mut src: *const ::core::ffi::c_char = src_ptr as *const ::core::ffi::c_char;
    if size == 16 as ecs_size_t {
        memcpy(
            dst as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            16 as ::core::ffi::c_int as size_t,
        );
    } else if size == 8 as ecs_size_t {
        memcpy(
            dst as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            8 as ::core::ffi::c_int as size_t,
        );
    } else if size == 4 as ecs_size_t {
        memcpy(
            dst as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            4 as ::core::ffi::c_int as size_t,
        );
    } else if size > 32 as ecs_size_t {
        memcpy(
            dst as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            size as size_t,
        );
    } else if size > 16 as ecs_size_t {
        memcpy(
            dst as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            16 as ::core::ffi::c_int as size_t,
        );
        memcpy(
            dst.offset((size - 16 as ecs_size_t) as isize) as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            src.offset((size - 16 as ecs_size_t) as isize) as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            16 as ::core::ffi::c_int as size_t,
        );
    } else if size > 8 as ecs_size_t {
        memcpy(
            dst as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            8 as ::core::ffi::c_int as size_t,
        );
        memcpy(
            dst.offset((size - 8 as ecs_size_t) as isize) as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            src.offset((size - 8 as ecs_size_t) as isize) as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            8 as ::core::ffi::c_int as size_t,
        );
    } else if size > 4 as ecs_size_t {
        memcpy(
            dst as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            4 as ::core::ffi::c_int as size_t,
        );
        memcpy(
            dst.offset((size - 4 as ecs_size_t) as isize) as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            src.offset((size - 4 as ecs_size_t) as isize) as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            4 as ::core::ffi::c_int as size_t,
        );
    } else if size > 2 as ecs_size_t {
        memcpy(
            dst as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            2 as ::core::ffi::c_int as size_t,
        );
        memcpy(
            dst.offset((size - 2 as ecs_size_t) as isize) as *mut ::core::ffi::c_char
                as *mut ::core::ffi::c_void,
            src.offset((size - 2 as ecs_size_t) as isize) as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            2 as ::core::ffi::c_int as size_t,
        );
    } else if size == 2 as ecs_size_t {
        memcpy(
            dst as *mut ::core::ffi::c_void,
            src as *const ::core::ffi::c_void,
            2 as ::core::ffi::c_int as size_t,
        );
    } else {
        *dst.offset(0 as ::core::ffi::c_int as isize) = *src
            .offset(0 as ::core::ffi::c_int as isize);
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_append(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut entity: ecs_entity_t,
    mut construct: bool,
    mut on_add: bool,
) {
    flecs_table_grow_data(
        world,
        table,
        1 as int32_t,
        &raw mut entity,
        construct,
        on_add,
    );
}
unsafe extern "C" fn flecs_table_fast_delete(
    mut table: *mut ecs_table_t,
    mut row: int32_t,
) {
    let mut columns: *mut ecs_column_t = (*table).data.columns;
    let mut last: int32_t = (*table).data.count - 1 as int32_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = (*table).column_count as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut column: *mut ecs_column_t = columns.offset(i as isize)
            as *mut ecs_column_t;
        let mut size: ecs_size_t = (*(*column).ti).size;
        flecs_table_copy_elem(
            ((*column).data as uintptr_t)
                .wrapping_add((size * row as ecs_size_t) as uintptr_t)
                as *mut ::core::ffi::c_void,
            ((*column).data as uintptr_t)
                .wrapping_add((size * last as ecs_size_t) as uintptr_t)
                as *mut ::core::ffi::c_void,
            size,
        );
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_delete(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut row: int32_t,
    mut destruct: bool,
) {
    if world.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1659 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1659 as ::core::ffi::c_uint,
                b"void flecs_table_delete(ecs_world_t *, ecs_table_t *, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1660 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1660 as ::core::ffi::c_uint,
                b"void flecs_table_delete(ecs_world_t *, ecs_table_t *, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*(*table)._).lock != 0 {
        ecs_assert_log_(
            71 as int32_t,
            b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1662 as int32_t,
            b"a \"table delete\" failed because the table is locked, to defer pass a stage to the operation instead of a world\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*(*table)._).lock == 0 {} else {
            __assert_fail(
                b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1662 as ::core::ffi::c_uint,
                b"void flecs_table_delete(ecs_world_t *, ecs_table_t *, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut count: int32_t = ecs_table_count(table);
    if !(count > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"count > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1667 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if count > 0 as int32_t {} else {
            __assert_fail(
                b"count > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1667 as ::core::ffi::c_uint,
                b"void flecs_table_delete(ecs_world_t *, ecs_table_t *, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    count -= 1;
    if !(row <= count) {
        ecs_assert_log_(
            7 as int32_t,
            b"row <= count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1669 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if row <= count {} else {
            __assert_fail(
                b"row <= count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1669 as ::core::ffi::c_uint,
                b"void flecs_table_delete(ecs_world_t *, ecs_table_t *, int32_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut entities: *mut ecs_entity_t = (*table).data.entities;
    let mut entity_to_move: ecs_entity_t = *entities.offset(count as isize);
    let mut entity_to_delete: ecs_entity_t = *entities.offset(row as isize);
    *entities.offset(row as isize) = entity_to_move;
    if row != count {
        let mut record_to_move: *mut ecs_record_t = flecs_entities_get(
            world,
            entity_to_move,
        );
        if !record_to_move.is_null() {
            let mut row_flags: uint32_t = (*record_to_move).row
                & ECS_ROW_FLAGS_MASK as uint32_t;
            (*record_to_move).row = row as uint32_t | row_flags;
            if (*record_to_move).table.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"record_to_move->table != NULL\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1683 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_4: {
                if !(*record_to_move).table.is_null() {} else {
                    __assert_fail(
                        b"record_to_move->table != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1683 as ::core::ffi::c_uint,
                        b"void flecs_table_delete(ecs_world_t *, ecs_table_t *, int32_t, _Bool)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if !((*record_to_move).table == table) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"record_to_move->table == table\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1684 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_5: {
                if (*record_to_move).table == table {} else {
                    __assert_fail(
                        b"record_to_move->table == table\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1684 as ::core::ffi::c_uint,
                        b"void flecs_table_delete(ecs_world_t *, ecs_table_t *, int32_t, _Bool)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
        }
    }
    flecs_table_mark_table_dirty(world, table, 0 as int32_t);
    let mut columns: *mut ecs_column_t = (*table).data.columns;
    let mut column_count: int32_t = (*table).column_count as int32_t;
    let mut i: int32_t = 0;
    if (*table).flags & EcsTableIsComplex as ecs_flags32_t == 0 {
        if row != count {
            flecs_table_fast_delete(table, row);
        }
        (*table).data.count -= 1;
        if count == 0 {
            (*table).flags = ((*table).flags as ::core::ffi::c_uint | EcsTableEmpty)
                as ecs_flags32_t;
            (*table).flags = ((*table).flags as ::core::ffi::c_uint & !EcsTableNotEmpty)
                as ecs_flags32_t;
        }
        return;
    }
    ecs_table_lock(world, table);
    if row == count {
        if destruct as ::core::ffi::c_int != 0
            && (*table).flags & EcsTableHasDtors as ecs_flags32_t != 0
        {
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < column_count {
                flecs_table_invoke_remove_hooks(
                    world,
                    table,
                    columns.offset(i as isize) as *mut ecs_column_t,
                    &raw mut entity_to_delete,
                    row,
                    1 as int32_t,
                    true_0 != 0,
                );
                i += 1;
            }
        }
    } else if (*table).flags
        & (EcsTableHasDtors as ecs_flags32_t | EcsTableHasMove as ecs_flags32_t) != 0
    {
        if destruct {
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < column_count {
                let mut column: *mut ecs_column_t = columns.offset(i as isize)
                    as *mut ecs_column_t;
                let mut on_remove: ecs_iter_action_t = (*(*column).ti).hooks.on_remove;
                if on_remove.is_some() {
                    flecs_table_invoke_hook(
                        world,
                        table,
                        on_remove,
                        EcsOnRemove,
                        column,
                        &raw mut entity_to_delete,
                        row,
                        1 as int32_t,
                    );
                }
                i += 1;
            }
        }
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < column_count {
            let mut column_0: *mut ecs_column_t = columns.offset(i as isize)
                as *mut ecs_column_t;
            let mut ti: *mut ecs_type_info_t = (*column_0).ti;
            let mut size: ecs_size_t = (*ti).size;
            let mut dst: *mut ::core::ffi::c_void = ((*column_0).data as uintptr_t)
                .wrapping_add((size * row as ecs_size_t) as uintptr_t)
                as *mut ::core::ffi::c_void;
            let mut src: *mut ::core::ffi::c_void = ((*column_0).data as uintptr_t)
                .wrapping_add((size * count as ecs_size_t) as uintptr_t)
                as *mut ::core::ffi::c_void;
            if !destruct && (*ti).hooks.move_ctor.is_none() {
                flecs_type_info_ctor_move_dtor(dst, src, 1 as int32_t, ti);
            } else {
                flecs_type_info_move_dtor(dst, src, 1 as int32_t, ti);
            }
            i += 1;
        }
    } else {
        flecs_table_fast_delete(table, row);
    }
    ecs_table_unlock(world, table);
    let mut meta: *mut ecs_table__t = (*table)._;
    let mut bs_columns: *mut ecs_bitset_t = (*meta).bs_columns;
    let mut bs_count: int32_t = (*meta).bs_count as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < bs_count {
        flecs_bitset_remove(bs_columns.offset(i as isize) as *mut ecs_bitset_t, row);
        i += 1;
    }
    (*table).data.count -= 1;
    if count == 0 {
        (*table).flags = ((*table).flags as ::core::ffi::c_uint | EcsTableEmpty)
            as ecs_flags32_t;
        (*table).flags = ((*table).flags as ::core::ffi::c_uint & !EcsTableNotEmpty)
            as ecs_flags32_t;
    }
}
unsafe extern "C" fn flecs_table_fast_move(
    mut dst_table: *mut ecs_table_t,
    mut dst_index: int32_t,
    mut src_table: *mut ecs_table_t,
    mut src_index: int32_t,
) {
    let mut i_new: int32_t = 0 as int32_t;
    let mut dst_column_count: int32_t = (*dst_table).column_count as int32_t;
    let mut i_old: int32_t = 0 as int32_t;
    let mut src_column_count: int32_t = (*src_table).column_count as int32_t;
    let mut src_columns: *mut ecs_column_t = (*src_table).data.columns;
    let mut dst_columns: *mut ecs_column_t = (*dst_table).data.columns;
    while i_new < dst_column_count && i_old < src_column_count {
        let mut dst_column: *mut ecs_column_t = dst_columns.offset(i_new as isize)
            as *mut ecs_column_t;
        let mut src_column: *mut ecs_column_t = src_columns.offset(i_old as isize)
            as *mut ecs_column_t;
        let mut dst_id: ecs_id_t = flecs_column_id(dst_table, i_new);
        let mut src_id: ecs_id_t = flecs_column_id(src_table, i_old);
        if dst_id == src_id {
            let mut size: int32_t = (*(*dst_column).ti).size as int32_t;
            let mut dst: *mut ::core::ffi::c_void = ((*dst_column).data as uintptr_t)
                .wrapping_add((size * dst_index) as uintptr_t)
                as *mut ::core::ffi::c_void;
            let mut src: *mut ::core::ffi::c_void = ((*src_column).data as uintptr_t)
                .wrapping_add((size * src_index) as uintptr_t)
                as *mut ::core::ffi::c_void;
            flecs_table_copy_elem(dst, src, size as ecs_size_t);
        }
        i_new = (i_new as ::core::ffi::c_int + (dst_id <= src_id) as ::core::ffi::c_int)
            as int32_t;
        i_old = (i_old as ::core::ffi::c_int + (dst_id >= src_id) as ::core::ffi::c_int)
            as int32_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_move(
    mut world: *mut ecs_world_t,
    mut dst_entity: ecs_entity_t,
    mut src_entity: ecs_entity_t,
    mut dst_table: *mut ecs_table_t,
    mut dst_index: int32_t,
    mut src_table: *mut ecs_table_t,
    mut src_index: int32_t,
    mut emplace_id: ecs_id_t,
) {
    if dst_table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"dst_table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1827 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !dst_table.is_null() {} else {
            __assert_fail(
                b"dst_table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1827 as ::core::ffi::c_uint,
                b"void flecs_table_move(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_table_t *, int32_t, ecs_table_t *, int32_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if src_table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"src_table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1828 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !src_table.is_null() {} else {
            __assert_fail(
                b"src_table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1828 as ::core::ffi::c_uint,
                b"void flecs_table_move(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_table_t *, int32_t, ecs_table_t *, int32_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*(*dst_table)._).lock != 0 {
        ecs_assert_log_(
            71 as int32_t,
            b"!dst_table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1829 as int32_t,
            b"a \"move\" failed because the table is locked, to defer pass a stage to the operation instead of a world\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*(*dst_table)._).lock == 0 {} else {
            __assert_fail(
                b"!dst_table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1829 as ::core::ffi::c_uint,
                b"void flecs_table_move(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_table_t *, int32_t, ecs_table_t *, int32_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*(*src_table)._).lock != 0 {
        ecs_assert_log_(
            71 as int32_t,
            b"!src_table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1830 as int32_t,
            b"a \"move\" failed because the table is locked, to defer pass a stage to the operation instead of a world\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*(*src_table)._).lock == 0 {} else {
            __assert_fail(
                b"!src_table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1830 as ::core::ffi::c_uint,
                b"void flecs_table_move(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_table_t *, int32_t, ecs_table_t *, int32_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(src_index >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"src_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1832 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if src_index >= 0 as int32_t {} else {
            __assert_fail(
                b"src_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1832 as ::core::ffi::c_uint,
                b"void flecs_table_move(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_table_t *, int32_t, ecs_table_t *, int32_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(dst_index >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"dst_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1833 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_4: {
        if dst_index >= 0 as int32_t {} else {
            __assert_fail(
                b"dst_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1833 as ::core::ffi::c_uint,
                b"void flecs_table_move(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_table_t *, int32_t, ecs_table_t *, int32_t, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if ((*dst_table).flags | (*src_table).flags)
        & (EcsTableIsComplex as ecs_flags32_t | EcsTableHasIsA as ecs_flags32_t) == 0
    {
        flecs_table_fast_move(dst_table, dst_index, src_table, src_index);
        return;
    }
    flecs_table_update_overrides(world, dst_table);
    ecs_table_lock(world, dst_table);
    ecs_table_lock(world, src_table);
    flecs_table_move_bitset_columns(
        dst_table,
        dst_index,
        src_table,
        src_index,
        1 as int32_t,
        false_0 != 0,
    );
    let mut use_move_dtor: bool = ecs_table_count(src_table) == src_index + 1 as int32_t;
    let mut i_new: int32_t = 0 as int32_t;
    let mut dst_column_count: int32_t = (*dst_table).column_count as int32_t;
    let mut i_old: int32_t = 0 as int32_t;
    let mut src_column_count: int32_t = (*src_table).column_count as int32_t;
    let mut src_columns: *mut ecs_column_t = (*src_table).data.columns;
    let mut dst_columns: *mut ecs_column_t = (*dst_table).data.columns;
    while i_new < dst_column_count && i_old < src_column_count {
        let mut dst_column: *mut ecs_column_t = dst_columns.offset(i_new as isize)
            as *mut ecs_column_t;
        let mut src_column: *mut ecs_column_t = src_columns.offset(i_old as isize)
            as *mut ecs_column_t;
        let mut dst_id: ecs_id_t = flecs_column_id(dst_table, i_new);
        let mut src_id: ecs_id_t = flecs_column_id(src_table, i_old);
        if dst_id == src_id {
            let mut ti: *mut ecs_type_info_t = (*dst_column).ti;
            let mut size: int32_t = (*ti).size as int32_t;
            if !(size != 0 as int32_t) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1875 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_5: {
                if size != 0 as int32_t {} else {
                    __assert_fail(
                        b"size != 0\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        1875 as ::core::ffi::c_uint,
                        b"void flecs_table_move(ecs_world_t *, ecs_entity_t, ecs_entity_t, ecs_table_t *, int32_t, ecs_table_t *, int32_t, ecs_id_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            let mut dst: *mut ::core::ffi::c_void = ((*dst_column).data as uintptr_t)
                .wrapping_add((size * dst_index) as uintptr_t)
                as *mut ::core::ffi::c_void;
            let mut src: *mut ::core::ffi::c_void = ((*src_column).data as uintptr_t)
                .wrapping_add((size * src_index) as uintptr_t)
                as *mut ::core::ffi::c_void;
            let mut use_ctor_move_dtor: bool = use_move_dtor as ::core::ffi::c_int != 0
                || (*ti).hooks.move_ctor.is_none();
            if use_ctor_move_dtor {
                flecs_type_info_ctor_move_dtor(dst, src, 1 as int32_t, ti);
            } else {
                flecs_type_info_move_ctor(dst, src, 1 as int32_t, ti);
            }
        } else if dst_id < src_id {
            flecs_table_invoke_add_hooks(
                world,
                dst_table,
                i_new,
                &raw mut dst_entity,
                dst_index,
                1 as int32_t,
                dst_id != emplace_id,
            );
        } else {
            flecs_table_invoke_remove_hooks(
                world,
                src_table,
                src_column,
                &raw mut src_entity,
                src_index,
                1 as int32_t,
                use_move_dtor as ::core::ffi::c_int != 0
                    || (*(*src_column).ti).hooks.move_ctor.is_none(),
            );
        }
        i_new = (i_new as ::core::ffi::c_int + (dst_id <= src_id) as ::core::ffi::c_int)
            as int32_t;
        i_old = (i_old as ::core::ffi::c_int + (dst_id >= src_id) as ::core::ffi::c_int)
            as int32_t;
    }
    while i_new < dst_column_count {
        flecs_table_invoke_add_hooks(
            world,
            dst_table,
            i_new,
            &raw mut dst_entity,
            dst_index,
            1 as int32_t,
            flecs_column_id(dst_table, i_new) != emplace_id,
        );
        i_new += 1;
    }
    while i_old < src_column_count {
        let mut src_column_0: *mut ecs_column_t = src_columns.offset(i_old as isize)
            as *mut ecs_column_t;
        flecs_table_invoke_remove_hooks(
            world,
            src_table,
            src_column_0,
            &raw mut src_entity,
            src_index,
            1 as int32_t,
            use_move_dtor as ::core::ffi::c_int != 0
                || (*(*src_column_0).ti).hooks.move_ctor.is_none(),
        );
        i_old += 1;
    }
    ecs_table_unlock(world, src_table);
    ecs_table_unlock(world, dst_table);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_appendn(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut to_add: int32_t,
    mut ids: *const ecs_entity_t,
) -> int32_t {
    if (*(*table)._).lock != 0 {
        ecs_assert_log_(
            71 as int32_t,
            b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1931 as int32_t,
            b"a \"table bulk append\" failed because the table is locked, to defer pass a stage to the operation instead of a world\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*(*table)._).lock == 0 {} else {
            __assert_fail(
                b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1931 as ::core::ffi::c_uint,
                b"int32_t flecs_table_appendn(ecs_world_t *, ecs_table_t *, int32_t, const ecs_entity_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < to_add {
        let mut r: *mut ecs_record_t = flecs_entities_get(
            world,
            *ids.offset(i as isize),
        );
        (*r).table = table;
        (*r).row = (ecs_table_count(table) + i) as uint32_t | 0 as uint32_t;
        i += 1;
    }
    let mut result: int32_t = flecs_table_grow_data(
        world,
        table,
        to_add,
        ids,
        true_0 != 0,
        true_0 != 0,
    );
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_shrink(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) -> bool {
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1954 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1954 as ::core::ffi::c_uint,
                b"_Bool flecs_table_shrink(ecs_world_t *, ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*(*table)._).lock != 0 {
        ecs_assert_log_(
            71 as int32_t,
            b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1956 as int32_t,
            b"a \"table shrink\" failed because the table is locked, to defer pass a stage to the operation instead of a world\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*(*table)._).lock == 0 {} else {
            __assert_fail(
                b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1956 as ::core::ffi::c_uint,
                b"_Bool flecs_table_shrink(ecs_world_t *, ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut has_payload: bool = !(*table).data.entities.is_null();
    let mut count: int32_t = (*table).data.count;
    if count == (*table).data.size {
        return has_payload;
    }
    let mut columns: *mut ecs_column_t = (*table).data.columns;
    let mut entities: *mut ecs_entity_t = (*table).data.entities;
    if count != 0 {
        if (*table).data.entities.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"table->data.entities != NULL\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1972 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if !(*table).data.entities.is_null() {} else {
                __assert_fail(
                    b"table->data.entities != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1972 as ::core::ffi::c_uint,
                    b"_Bool flecs_table_shrink(ecs_world_t *, ecs_table_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        (*table).data.entities = ecs_os_api
            .malloc_
            .expect(
                "non-null function pointer",
            )(::core::mem::size_of::<ecs_entity_t>() as ecs_size_t * count as ecs_size_t)
            as *mut ecs_entity_t;
        memcpy(
            (*table).data.entities as *mut ::core::ffi::c_void,
            entities as *const ::core::ffi::c_void,
            (::core::mem::size_of::<ecs_entity_t>() as ecs_size_t as size_t)
                .wrapping_mul(count as size_t),
        );
    } else {
        (*table).data.entities = ::core::ptr::null_mut::<ecs_entity_t>();
    }
    ecs_os_api
        .free_
        .expect("non-null function pointer")(entities as *mut ::core::ffi::c_void);
    let mut i: int32_t = 0 as int32_t;
    while i < (*table).column_count as int32_t {
        flecs_table_resize_column(
            columns.offset(i as isize) as *mut ecs_column_t,
            count,
            (*table).data.size,
            count,
        );
        i += 1;
    }
    (*table).data.size = count;
    flecs_table_mark_table_dirty(world, table, 0 as int32_t);
    return has_payload;
}
unsafe extern "C" fn flecs_table_swap_bitset_columns(
    mut table: *mut ecs_table_t,
    mut row_1: int32_t,
    mut row_2: int32_t,
) {
    let mut i: int32_t = 0 as int32_t;
    let mut column_count: int32_t = (*(*table)._).bs_count as int32_t;
    if column_count == 0 {
        return;
    }
    let mut columns: *mut ecs_bitset_t = (*(*table)._).bs_columns;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < column_count {
        let mut bs: *mut ecs_bitset_t = columns.offset(i as isize) as *mut ecs_bitset_t;
        flecs_bitset_swap(bs, row_1, row_2);
        i += 1;
    }
}
unsafe extern "C" fn flecs_table_swap(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut row_1: int32_t,
    mut row_2: int32_t,
) {
    let mut alloca_allocations: Vec<Vec<u8>> = Vec::new();
    if (*(*table)._).lock != 0 {
        ecs_assert_log_(
            71 as int32_t,
            b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2023 as int32_t,
            b"a \"table swap\" failed because the table is locked, to defer pass a stage to the operation instead of a world\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*(*table)._).lock == 0 {} else {
            __assert_fail(
                b"!table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2023 as ::core::ffi::c_uint,
                b"void flecs_table_swap(ecs_world_t *, ecs_table_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(row_1 >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"row_1 >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2024 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if row_1 >= 0 as int32_t {} else {
            __assert_fail(
                b"row_1 >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2024 as ::core::ffi::c_uint,
                b"void flecs_table_swap(ecs_world_t *, ecs_table_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(row_2 >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"row_2 >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2025 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if row_2 >= 0 as int32_t {} else {
            __assert_fail(
                b"row_2 >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2025 as ::core::ffi::c_uint,
                b"void flecs_table_swap(ecs_world_t *, ecs_table_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if row_1 == row_2 {
        return;
    }
    flecs_table_mark_table_dirty(world, table, 0 as int32_t);
    let mut entities: *mut ecs_entity_t = (*table).data.entities;
    let mut e1: ecs_entity_t = *entities.offset(row_1 as isize);
    let mut e2: ecs_entity_t = *entities.offset(row_2 as isize);
    let mut record_ptr_1: *mut ecs_record_t = flecs_entities_get(world, e1);
    let mut record_ptr_2: *mut ecs_record_t = flecs_entities_get(world, e2);
    if record_ptr_1.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"record_ptr_1 != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2043 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !record_ptr_1.is_null() {} else {
            __assert_fail(
                b"record_ptr_1 != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2043 as ::core::ffi::c_uint,
                b"void flecs_table_swap(ecs_world_t *, ecs_table_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if record_ptr_2.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"record_ptr_2 != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2044 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !record_ptr_2.is_null() {} else {
            __assert_fail(
                b"record_ptr_2 != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2044 as ::core::ffi::c_uint,
                b"void flecs_table_swap(ecs_world_t *, ecs_table_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut flags_1: uint32_t = (*record_ptr_1).row & ECS_ROW_FLAGS_MASK as uint32_t;
    let mut flags_2: uint32_t = (*record_ptr_2).row & ECS_ROW_FLAGS_MASK as uint32_t;
    *entities.offset(row_1 as isize) = e2;
    *entities.offset(row_2 as isize) = e1;
    (*record_ptr_1).row = row_2 as uint32_t | flags_1;
    (*record_ptr_2).row = row_1 as uint32_t | flags_2;
    flecs_table_swap_bitset_columns(table, row_1, row_2);
    let mut columns: *mut ecs_column_t = (*table).data.columns;
    if columns.is_null() {
        return;
    }
    let mut i: int32_t = 0;
    let mut temp_buffer_size: int32_t = ::core::mem::size_of::<uint64_t>() as int32_t;
    let mut column_count: int32_t = (*table).column_count as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < column_count {
        temp_buffer_size = if temp_buffer_size > (*(*columns.offset(i as isize)).ti).size
        {
            temp_buffer_size
        } else {
            (*(*columns.offset(i as isize)).ti).size as int32_t
        };
        i += 1;
    }
    alloca_allocations
        .push(::std::vec::from_elem(0, temp_buffer_size as size_t as usize));
    let mut tmp: *mut ::core::ffi::c_void = alloca_allocations
        .last_mut()
        .unwrap()
        .as_mut_ptr();
    ecs_table_lock(world, table);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < column_count {
        let mut size: int32_t = (*(*columns.offset(i as isize)).ti).size as int32_t;
        let mut column: *mut ecs_column_t = columns.offset(i as isize)
            as *mut ecs_column_t;
        let mut ptr: *mut ::core::ffi::c_void = (*column).data;
        let mut ti: *const ecs_type_info_t = (*column).ti;
        if ti.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"ti != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2080 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_4: {
            if !ti.is_null() {} else {
                __assert_fail(
                    b"ti != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2080 as ::core::ffi::c_uint,
                    b"void flecs_table_swap(ecs_world_t *, ecs_table_t *, int32_t, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        let mut el_1: *mut ::core::ffi::c_void = (ptr as uintptr_t)
            .wrapping_add((size * row_1) as uintptr_t) as *mut ::core::ffi::c_void;
        let mut el_2: *mut ::core::ffi::c_void = (ptr as uintptr_t)
            .wrapping_add((size * row_2) as uintptr_t) as *mut ::core::ffi::c_void;
        let mut move_hook: bool = (*ti).hooks.move_0.is_some();
        if !move_hook {
            memcpy(tmp, el_1, size as size_t);
            memcpy(el_1, el_2, size as size_t);
            memcpy(el_2, tmp, size as size_t);
        } else {
            if (*ti).hooks.move_ctor.is_none() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ti->hooks.move_ctor != NULL\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2091 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_5: {
                if (*ti).hooks.move_ctor.is_some() {} else {
                    __assert_fail(
                        b"ti->hooks.move_ctor != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        2091 as ::core::ffi::c_uint,
                        b"void flecs_table_swap(ecs_world_t *, ecs_table_t *, int32_t, int32_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if (*ti).hooks.move_dtor.is_none() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ti->hooks.move_dtor != NULL\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2092 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_6: {
                if (*ti).hooks.move_dtor.is_some() {} else {
                    __assert_fail(
                        b"ti->hooks.move_dtor != ((void*)0)\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        2092 as ::core::ffi::c_uint,
                        b"void flecs_table_swap(ecs_world_t *, ecs_table_t *, int32_t, int32_t)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            flecs_type_info_move_ctor(tmp, el_1, 1 as int32_t, ti);
            flecs_type_info_move(el_1, el_2, 1 as int32_t, ti);
            flecs_type_info_move_dtor(el_2, tmp, 1 as int32_t, ti);
        }
        i += 1;
    }
    ecs_table_unlock(world, table);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_merge(
    mut world: *mut ecs_world_t,
    mut dst_table: *mut ecs_table_t,
    mut src_table: *mut ecs_table_t,
) {
    if (*(*src_table)._).lock != 0 {
        ecs_assert_log_(
            71 as int32_t,
            b"!src_table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2109 as int32_t,
            b"a \"table merge\" failed because the table is locked, to defer pass a stage to the operation instead of a world\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*(*src_table)._).lock == 0 {} else {
            __assert_fail(
                b"!src_table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2109 as ::core::ffi::c_uint,
                b"void flecs_table_merge(ecs_world_t *, ecs_table_t *, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*(*dst_table)._).lock != 0 {
        ecs_assert_log_(
            71 as int32_t,
            b"!dst_table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2111 as int32_t,
            b"a \"table merge\" failed because the table is locked, to defer pass a stage to the operation instead of a world\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*(*dst_table)._).lock == 0 {} else {
            __assert_fail(
                b"!dst_table->_->lock\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2111 as ::core::ffi::c_uint,
                b"void flecs_table_merge(ecs_world_t *, ecs_table_t *, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut src_count: int32_t = (*src_table).data.count;
    let mut dst_count: int32_t = (*dst_table).data.count;
    if src_count == 0 {
        return;
    }
    let mut src_traversable_count: int32_t = (*(*src_table)._).traversable_count;
    let mut src_entities: *mut ecs_entity_t = (*src_table).data.entities;
    let mut i: int32_t = 0 as int32_t;
    while i < src_count {
        let mut r: *mut ecs_record_t = flecs_entities_get(
            world,
            *src_entities.offset(i as isize),
        );
        (*r).row = (dst_count + i) as uint32_t | (*r).row & !(0x7ffffff as uint32_t);
        (*r).table = dst_table;
        i += 1;
    }
    let mut entities: ecs_vec_t = ecs_vec_t {
        array: (*dst_table).data.entities as *mut ::core::ffi::c_void,
        count: (*dst_table).data.count,
        size: (*dst_table).data.size,
    };
    if dst_count != 0 {
        ecs_vec_grow(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut entities,
            ::core::mem::size_of::<ecs_entity_t>() as ecs_size_t,
            src_count,
        );
        memcpy(
            (entities.array as uintptr_t)
                .wrapping_add(
                    (::core::mem::size_of::<ecs_entity_t>() as ecs_size_t
                        * dst_count as ecs_size_t) as uintptr_t,
                ) as *mut ::core::ffi::c_void,
            src_entities as *const ::core::ffi::c_void,
            (::core::mem::size_of::<ecs_entity_t>() as ecs_size_t as size_t)
                .wrapping_mul(src_count as size_t),
        );
        ecs_os_api
            .free_
            .expect(
                "non-null function pointer",
            )(src_entities as *mut ::core::ffi::c_void);
    } else {
        ecs_os_api.free_.expect("non-null function pointer")(entities.array);
        entities.array = src_entities as *mut ::core::ffi::c_void;
        entities.count = src_count;
        entities.size = (*src_table).data.size;
    }
    ecs_table_lock(world, dst_table);
    ecs_table_lock(world, src_table);
    let mut dst_i: int32_t = 0 as int32_t;
    let mut src_i: int32_t = 0 as int32_t;
    while src_i < (*src_table).column_count as int32_t {
        let mut src: *mut ecs_column_t = (*src_table).data.columns.offset(src_i as isize)
            as *mut ecs_column_t;
        let mut ti: *const ecs_type_info_t = (*src).ti;
        if dst_i < (*dst_table).column_count as int32_t
            && flecs_column_id(dst_table, dst_i) == flecs_column_id(src_table, src_i)
        {
            let mut dst: *mut ecs_column_t = (*dst_table)
                .data
                .columns
                .offset(dst_i as isize) as *mut ecs_column_t;
            if !((*dst).ti == ti as *mut ecs_type_info_t) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"dst->ti == ti\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2154 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_1: {
                if (*dst).ti == ti as *mut ecs_type_info_t {} else {
                    __assert_fail(
                        b"dst->ti == ti\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        2154 as ::core::ffi::c_uint,
                        b"void flecs_table_merge(ecs_world_t *, ecs_table_t *, ecs_table_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if dst_count != 0 {
                flecs_table_resize_column(
                    dst,
                    dst_count,
                    (*dst_table).data.size,
                    entities.size,
                );
                flecs_type_info_ctor_move_dtor(
                    ((*dst).data as uintptr_t)
                        .wrapping_add(
                            ((*ti).size * dst_count as ecs_size_t) as uintptr_t,
                        ) as *mut ::core::ffi::c_void,
                    (*src).data,
                    src_count,
                    ti,
                );
                ecs_os_api.free_.expect("non-null function pointer")((*src).data);
            } else {
                ecs_os_api.free_.expect("non-null function pointer")((*dst).data);
                (*dst).data = (*src).data;
            }
            dst_i += 1;
            flecs_table_mark_table_dirty(world, dst_table, dst_i);
        } else {
            flecs_table_invoke_dtor(src, 0 as int32_t, src_count);
            ecs_os_api.free_.expect("non-null function pointer")((*src).data);
        }
        (*src).data = NULL;
        src_i += 1;
    }
    ecs_table_unlock(world, src_table);
    ecs_table_unlock(world, dst_table);
    if !(dst_i == (*dst_table).column_count as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"dst_i == dst_table->column_count\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2179 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if dst_i == (*dst_table).column_count as int32_t {} else {
            __assert_fail(
                b"dst_i == dst_table->column_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2179 as ::core::ffi::c_uint,
                b"void flecs_table_merge(ecs_world_t *, ecs_table_t *, ecs_table_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_table_move_bitset_columns(
        dst_table,
        dst_count,
        src_table,
        0 as int32_t,
        src_count,
        true_0 != 0,
    );
    flecs_table_mark_table_dirty(world, dst_table, 0 as int32_t);
    (*dst_table).data.entities = entities.array as *mut ecs_entity_t;
    (*dst_table).data.count = entities.count;
    (*dst_table).data.size = entities.size;
    (*src_table).data.entities = ::core::ptr::null_mut::<ecs_entity_t>();
    (*src_table).data.count = 0 as ::core::ffi::c_int as int32_t;
    (*src_table).data.size = 0 as ::core::ffi::c_int as int32_t;
    flecs_table_traversable_add(dst_table, (*(*src_table)._).traversable_count);
    flecs_table_traversable_add(src_table, -(*(*src_table)._).traversable_count);
    (*dst_table).flags = ((*dst_table).flags as ::core::ffi::c_uint & !EcsTableEmpty)
        as ecs_flags32_t;
    (*dst_table).flags = ((*dst_table).flags as ::core::ffi::c_uint | EcsTableNotEmpty)
        as ecs_flags32_t;
    (*src_table).flags = ((*src_table).flags as ::core::ffi::c_uint | EcsTableEmpty)
        as ecs_flags32_t;
    (*src_table).flags = ((*src_table).flags as ::core::ffi::c_uint & !EcsTableNotEmpty)
        as ecs_flags32_t;
    if src_traversable_count != 0 {
        flecs_emit_propagate_invalidate(world, dst_table, dst_count, src_count);
    }
}
unsafe extern "C" fn flecs_table_get_toggle_column(
    mut table: *mut ecs_table_t,
    mut id: ecs_id_t,
) -> int32_t {
    let mut bs_id: ecs_id_t = ECS_TOGGLE | id;
    let mut ids: *mut ecs_id_t = (*table).type_0.array;
    let mut i: int32_t = (*(*table)._).bs_offset as int32_t;
    let mut end: int32_t = (*table).type_0.count;
    let mut column: int32_t = 0 as int32_t;
    while i < end {
        let mut cur: ecs_id_t = *ids.offset(i as isize);
        if !(cur & ECS_TOGGLE == 0) {
            if cur == bs_id {
                return column;
            }
            column += 1;
        }
        i += 1;
    }
    return -(1 as int32_t);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_get_toggle(
    mut table: *mut ecs_table_t,
    mut id: ecs_id_t,
) -> *mut ecs_bitset_t {
    let mut toggle_column: int32_t = flecs_table_get_toggle_column(table, id);
    if toggle_column == -(1 as int32_t) {
        return ::core::ptr::null_mut::<ecs_bitset_t>();
    }
    if !(toggle_column < (*(*table)._).bs_count as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"toggle_column < table->_->bs_count\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2241 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if toggle_column < (*(*table)._).bs_count as int32_t {} else {
            __assert_fail(
                b"toggle_column < table->_->bs_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2241 as ::core::ffi::c_uint,
                b"ecs_bitset_t *flecs_table_get_toggle(ecs_table_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*(*table)._).bs_columns.offset(toggle_column as isize) as *mut ecs_bitset_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_column_id(
    mut table: *mut ecs_table_t,
    mut column_index: int32_t,
) -> ecs_id_t {
    let mut type_index: int32_t = *(*table)
        .column_map
        .offset(((*table).type_0.count + column_index) as isize) as int32_t;
    return *(*table).type_0.array.offset(type_index as isize);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_observed_count(
    mut table: *const ecs_table_t,
) -> int32_t {
    return (*(*table)._).traversable_count;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_bloom_filter_add(
    mut filter: uint64_t,
    mut value: uint64_t,
) -> uint64_t {
    filter = (filter as ::core::ffi::c_ulonglong
        | (1 as ::core::ffi::c_ulonglong) << value.wrapping_rem(64 as uint64_t))
        as uint64_t;
    return filter;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_bloom_filter_test(
    mut table: *const ecs_table_t,
    mut filter: uint64_t,
) -> bool {
    return (*table).bloom_filter & filter == filter;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_records(
    mut table: *mut ecs_table_t,
) -> ecs_table_records_t {
    return ecs_table_records_t {
        array: (*(*table)._).records,
        count: (*(*table)._).record_count as int32_t,
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_record_get_component(
    mut tr: *const ecs_table_record_t,
) -> *mut ecs_component_record_t {
    return (*tr).hdr.cr as *mut ecs_component_record_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_id(mut table: *mut ecs_table_t) -> uint64_t {
    return (*table).id;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_flags(
    mut table: *const ecs_table_t,
) -> ecs_flags32_t {
    return (*table).flags;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_get_override(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut id: ecs_id_t,
    mut cr: *const ecs_component_record_t,
    mut storage: *mut ecs_ref_t,
) -> *const ecs_ref_t {
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2309 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2309 as ::core::ffi::c_uint,
                b"const ecs_ref_t *flecs_table_get_override(ecs_world_t *, ecs_table_t *, ecs_id_t, const ecs_component_record_t *, ecs_ref_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*table)._.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table->_ != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2310 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*table)._.is_null() {} else {
            __assert_fail(
                b"table->_ != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2310 as ::core::ffi::c_uint,
                b"const ecs_ref_t *flecs_table_get_override(ecs_world_t *, ecs_table_t *, ecs_id_t, const ecs_component_record_t *, ecs_ref_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*table).flags & EcsTableHasIsA as ecs_flags32_t == 0 {
        return ::core::ptr::null::<ecs_ref_t>();
    }
    if (*cr).flags & EcsIdSparse as ecs_flags32_t != 0 {
        let mut base: ecs_entity_t = 0 as ecs_entity_t;
        if ecs_search_relation(
            world,
            table,
            0 as int32_t,
            id,
            EcsIsA,
            EcsUp as ecs_flags64_t,
            &raw mut base,
            ::core::ptr::null_mut::<ecs_id_t>(),
            ::core::ptr::null_mut::<*mut ecs_table_record_t>(),
        ) != -(1 as int32_t)
        {
            *storage = ecs_ref_init_id(world, base, id);
            return storage;
        }
    }
    let mut o: *mut ecs_table_overrides_t = (*table).data.overrides;
    if o.is_null() {
        return ::core::ptr::null::<ecs_ref_t>();
    }
    let mut column_index: int32_t = ecs_table_get_column_index(world, table, id);
    if column_index == -(1 as int32_t) {
        return ::core::ptr::null::<ecs_ref_t>();
    }
    flecs_table_update_overrides(world, table);
    let mut r: *mut ecs_ref_t = (*o).refs.offset(column_index as isize)
        as *mut ecs_ref_t;
    if (*r).entity == 0 {
        return ::core::ptr::null::<ecs_ref_t>();
    }
    return r;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_keep(mut table: *mut ecs_table_t) {
    (*table).keep += 1;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_release(mut table: *mut ecs_table_t) {
    (*table).keep -= 1;
    if !((*table).keep as ::core::ffi::c_int >= 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"table->keep >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2355 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*table).keep as ::core::ffi::c_int >= 0 as ::core::ffi::c_int {} else {
            __assert_fail(
                b"table->keep >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2355 as ::core::ffi::c_uint,
                b"void flecs_table_release(ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_get_childof_cr(
    mut world: *const ecs_world_t,
    mut table: *const ecs_table_t,
) -> *mut ecs_component_record_t {
    if table.is_null() {
        return ::core::ptr::null_mut::<ecs_component_record_t>();
    }
    let mut index: int16_t = (*table).childof_index;
    if index as ::core::ffi::c_int == -(1 as ::core::ffi::c_int) {
        return (*world).cr_childof_0
    } else {
        return (*(*(*table)._).records.offset(index as isize)).hdr.cr
            as *mut ecs_component_record_t
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_get_childof_pr(
    mut world: *const ecs_world_t,
    mut table: *const ecs_table_t,
) -> *mut ecs_pair_record_t {
    if table.is_null() {
        return ::core::ptr::null_mut::<ecs_pair_record_t>();
    }
    let mut cr: *mut ecs_component_record_t = flecs_table_get_childof_cr(world, table);
    if !cr.is_null() {
        return (*cr).pair;
    }
    return ::core::ptr::null_mut::<ecs_pair_record_t>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_table_get_name_index(
    mut world: *const ecs_world_t,
    mut table: *const ecs_table_t,
) -> *mut ecs_hashmap_t {
    if table.is_null() {
        return ::core::ptr::null_mut::<ecs_hashmap_t>();
    }
    let mut pr: *mut ecs_pair_record_t = flecs_table_get_childof_pr(world, table);
    if !pr.is_null() {
        return (*pr).name_index;
    }
    return ::core::ptr::null_mut::<ecs_hashmap_t>();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_lock(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    if !table.is_null() {
        if flecs_poly_is_(
            world as *const ::core::ffi::c_void,
            ecs_world_t_magic as int32_t,
        ) as ::core::ffi::c_int != 0
            && (*world).flags & EcsWorldReadonly as ecs_flags32_t == 0
        {
            (*(*table)._).lock += 1;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_unlock(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
) {
    if !table.is_null() {
        if flecs_poly_is_(
            world as *const ::core::ffi::c_void,
            ecs_world_t_magic as int32_t,
        ) as ::core::ffi::c_int != 0
            && (*world).flags & EcsWorldReadonly as ecs_flags32_t == 0
        {
            (*(*table)._).lock -= 1;
            if !((*(*table)._).lock >= 0 as int32_t) {
                ecs_assert_log_(
                    1 as int32_t,
                    b"table->_->lock >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    2428 as int32_t,
                    b"table_unlock called more often than table_lock\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if (*(*table)._).lock >= 0 as int32_t {} else {
                    __assert_fail(
                        b"table->_->lock >= 0\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/storage/table.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        2428 as ::core::ffi::c_uint,
                        b"void ecs_table_unlock(ecs_world_t *, ecs_table_t *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_get_type(
    mut table: *const ecs_table_t,
) -> *const ecs_type_t {
    if !table.is_null() {
        return &raw const (*table).type_0
    } else {
        return ::core::ptr::null::<ecs_type_t>()
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_get_type_index(
    mut world: *const ecs_world_t,
    mut table: *const ecs_table_t,
    mut id: ecs_id_t,
) -> int32_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2448 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2448 as ::core::ffi::c_uint,
                b"int32_t ecs_table_get_type_index(const ecs_world_t *, const ecs_table_t *, ecs_id_t)\0"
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
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2448 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2448 as ::core::ffi::c_uint,
                b"int32_t ecs_table_get_type_index(const ecs_world_t *, const ecs_table_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if table.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2449 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2449 as ::core::ffi::c_uint,
                b"int32_t ecs_table_get_type_index(const ecs_world_t *, const ecs_table_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if id < FLECS_HI_COMPONENT_ID as ecs_id_t {
        let mut res: int16_t = *(*table).component_map.offset(id as isize);
        if res as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
            return *(*table)
                .column_map
                .offset(
                    ((*table).type_0.count + (res as int32_t - 1 as int32_t)) as isize,
                ) as int32_t;
        }
        return -(res as int32_t) - 1 as int32_t;
    }
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, id);
    if cr.is_null() {
        return -(1 as int32_t);
    }
    let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, table);
    if tr.is_null() {
        return -(1 as int32_t);
    }
    return (*tr).index as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_get_column_index(
    mut world: *const ecs_world_t,
    mut table: *const ecs_table_t,
    mut id: ecs_id_t,
) -> int32_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2480 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2480 as ::core::ffi::c_uint,
                b"int32_t ecs_table_get_column_index(const ecs_world_t *, const ecs_table_t *, ecs_id_t)\0"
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
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2480 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2480 as ::core::ffi::c_uint,
                b"int32_t ecs_table_get_column_index(const ecs_world_t *, const ecs_table_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if table.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2481 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2481 as ::core::ffi::c_uint,
                b"int32_t ecs_table_get_column_index(const ecs_world_t *, const ecs_table_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, id) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, id)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2482 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if ecs_id_is_valid(world, id) {} else {
            __assert_fail(
                b"ecs_id_is_valid(world, id)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2482 as ::core::ffi::c_uint,
                b"int32_t ecs_table_get_column_index(const ecs_world_t *, const ecs_table_t *, ecs_id_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if id < FLECS_HI_COMPONENT_ID as ecs_id_t {
        let mut res: int16_t = *(*table).component_map.offset(id as isize);
        if res as ::core::ffi::c_int > 0 as ::core::ffi::c_int {
            return res as int32_t - 1 as int32_t;
        }
        return -(1 as int32_t);
    }
    let mut cr: *mut ecs_component_record_t = flecs_components_get(world, id);
    if cr.is_null() {
        return -(1 as int32_t);
    }
    let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, table);
    if tr.is_null() {
        return -(1 as int32_t);
    }
    return (*tr).column as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_column_count(
    mut table: *const ecs_table_t,
) -> int32_t {
    return (*table).column_count as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_type_to_column_index(
    mut table: *const ecs_table_t,
    mut index: int32_t,
) -> int32_t {
    if !(index >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2518 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if index >= 0 as int32_t {} else {
            __assert_fail(
                b"index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2518 as ::core::ffi::c_uint,
                b"int32_t ecs_table_type_to_column_index(const ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(index < (*table).type_0.count) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < table->type.count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2519 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if index < (*table).type_0.count {} else {
            __assert_fail(
                b"index < table->type.count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2519 as ::core::ffi::c_uint,
                b"int32_t ecs_table_type_to_column_index(const ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut column_map: *mut int16_t = (*table).column_map;
    if !column_map.is_null() {
        return *column_map.offset(index as isize) as int32_t;
    }
    return -(1 as int32_t);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_column_to_type_index(
    mut table: *const ecs_table_t,
    mut index: int32_t,
) -> int32_t {
    if !(index < (*table).column_count as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < table->column_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2533 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if index < (*table).column_count as int32_t {} else {
            __assert_fail(
                b"index < table->column_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2533 as ::core::ffi::c_uint,
                b"int32_t ecs_table_column_to_type_index(const ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*table).column_map.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"table->column_map != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2534 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !(*table).column_map.is_null() {} else {
            __assert_fail(
                b"table->column_map != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2534 as ::core::ffi::c_uint,
                b"int32_t ecs_table_column_to_type_index(const ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut offset: int32_t = (*table).type_0.count;
    return *(*table).column_map.offset((offset + index) as isize) as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_get_column(
    mut table: *const ecs_table_t,
    mut index: int32_t,
    mut offset: int32_t,
) -> *mut ::core::ffi::c_void {
    if table.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2546 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2546 as ::core::ffi::c_uint,
                b"void *ecs_table_get_column(const ecs_table_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(index < (*table).column_count as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < table->column_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2548 as int32_t,
            b"column index %d out of range for table\0" as *const u8
                as *const ::core::ffi::c_char,
            index,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if index < (*table).column_count as int32_t {} else {
            __assert_fail(
                b"index < table->column_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2548 as ::core::ffi::c_uint,
                b"void *ecs_table_get_column(const ecs_table_t *, int32_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut column: *mut ecs_column_t = (*table).data.columns.offset(index as isize)
        as *mut ecs_column_t;
    let mut result: *mut ::core::ffi::c_void = (*column).data;
    if offset != 0 {
        result = (result as uintptr_t)
            .wrapping_add(((*(*column).ti).size * offset as ecs_size_t) as uintptr_t)
            as *mut ::core::ffi::c_void;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_get_id(
    mut world: *const ecs_world_t,
    mut table: *const ecs_table_t,
    mut id: ecs_id_t,
    mut offset: int32_t,
) -> *mut ::core::ffi::c_void {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2567 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2567 as ::core::ffi::c_uint,
                b"void *ecs_table_get_id(const ecs_world_t *, const ecs_table_t *, ecs_id_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if table.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2568 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2568 as ::core::ffi::c_uint,
                b"void *ecs_table_get_id(const ecs_world_t *, const ecs_table_t *, ecs_id_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, id) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, id)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2569 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_id_is_valid(world, id) {} else {
            __assert_fail(
                b"ecs_id_is_valid(world, id)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2569 as ::core::ffi::c_uint,
                b"void *ecs_table_get_id(const ecs_world_t *, const ecs_table_t *, ecs_id_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    let mut index: int32_t = ecs_table_get_column_index(world, table, id);
    if index == -(1 as int32_t) {
        return NULL;
    }
    return ecs_table_get_column(table, index, offset);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_get_column_size(
    mut table: *const ecs_table_t,
    mut column: int32_t,
) -> size_t {
    if table.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2587 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2587 as ::core::ffi::c_uint,
                b"size_t ecs_table_get_column_size(const ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(column < (*table).column_count as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"column < table->column_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2588 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if column < (*table).column_count as int32_t {} else {
            __assert_fail(
                b"column < table->column_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2588 as ::core::ffi::c_uint,
                b"size_t ecs_table_get_column_size(const ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*table).column_map.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"table->column_map != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2589 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !(*table).column_map.is_null() {} else {
            __assert_fail(
                b"table->column_map != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2589 as ::core::ffi::c_uint,
                b"size_t ecs_table_get_column_size(const ecs_table_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_ito_(
        ::core::mem::size_of::<size_t>() as size_t,
        flecs_signed_size_t__ != 0,
        (*(*(*table).data.columns.offset(column as isize)).ti).size < 0 as ecs_size_t,
        (*(*(*table).data.columns.offset(column as isize)).ti).size as uint64_t,
        b"illegal conversion from value (table->data.columns[column].ti->size) to type size_t\0"
            as *const u8 as *const ::core::ffi::c_char,
    ) as size_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_count(mut table: *const ecs_table_t) -> int32_t {
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2599 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2599 as ::core::ffi::c_uint,
                b"int32_t ecs_table_count(const ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*table).data.count;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_size(mut table: *const ecs_table_t) -> int32_t {
    if table.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2606 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2606 as ::core::ffi::c_uint,
                b"int32_t ecs_table_size(const ecs_table_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*table).data.size;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_has_id(
    mut world: *const ecs_world_t,
    mut table: *const ecs_table_t,
    mut id: ecs_id_t,
) -> bool {
    return ecs_table_get_type_index(world, table, id) != -(1 as int32_t);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_get_target(
    mut world: *const ecs_world_t,
    mut table: *const ecs_table_t,
    mut relationship: ecs_entity_t,
    mut index: int32_t,
) -> ecs_entity_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2624 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2624 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_table_get_target(const ecs_world_t *, const ecs_table_t *, ecs_entity_t, int32_t)\0"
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
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2624 as int32_t,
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
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2624 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_table_get_target(const ecs_world_t *, const ecs_table_t *, ecs_entity_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut cr: *mut ecs_component_record_t = flecs_components_get(
        world,
        ECS_PAIR
            | (relationship << 32 as ::core::ffi::c_int)
                .wrapping_add(EcsWildcard as uint32_t as ecs_id_t),
    );
    if cr.is_null() {
        return 0 as ecs_entity_t;
    }
    let mut tr: *const ecs_table_record_t = flecs_component_get_table(cr, table);
    if tr.is_null() {
        return 0 as ecs_entity_t;
    }
    if index < 0 as int32_t || index >= (*tr).count as int32_t {
        return 0 as ecs_entity_t;
    }
    let mut id: ecs_id_t = *(*table)
        .type_0
        .array
        .offset(((*tr).index as int32_t + index) as isize);
    if !(id as ::core::ffi::c_ulonglong
        & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
        == ECS_PAIR as ::core::ffi::c_ulonglong
        || id as ::core::ffi::c_ulonglong
            & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
            == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"ECS_IS_PAIR(id)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2642 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if id as ::core::ffi::c_ulonglong
            & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
            == ECS_PAIR as ::core::ffi::c_ulonglong
            || id as ::core::ffi::c_ulonglong
                & (0xff as ::core::ffi::c_ulonglong) << 60 as ::core::ffi::c_int
                == ECS_VALUE_PAIR as ::core::ffi::c_ulonglong
        {} else {
            __assert_fail(
                b"((((id) & (0xFFull << 60)) == ECS_PAIR) || (((id) & (0xFFull << 60)) == ECS_VALUE_PAIR))\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2642 as ::core::ffi::c_uint,
                b"ecs_entity_t ecs_table_get_target(const ecs_world_t *, const ecs_table_t *, ecs_entity_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut tgt: ecs_entity_t = id as uint32_t as ecs_entity_t;
    return flecs_entity_index_get_alive(
        &raw const (*world).store.entity_index,
        tgt as uint64_t,
    ) as ecs_entity_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_get_depth(
    mut world: *const ecs_world_t,
    mut table: *const ecs_table_t,
    mut rel: ecs_entity_t,
) -> int32_t {
    if world.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"world != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2652 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !world.is_null() {} else {
            __assert_fail(
                b"world != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2652 as ::core::ffi::c_uint,
                b"int32_t ecs_table_get_depth(const ecs_world_t *, const ecs_table_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if table.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"table != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2653 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !table.is_null() {} else {
            __assert_fail(
                b"table != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2653 as ::core::ffi::c_uint,
                b"int32_t ecs_table_get_depth(const ecs_world_t *, const ecs_table_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_id_is_valid(world, rel as ecs_id_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_id_is_valid(world, rel)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2654 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_id_is_valid(world, rel as ecs_id_t) {} else {
            __assert_fail(
                b"ecs_id_is_valid(world, rel)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2654 as ::core::ffi::c_uint,
                b"int32_t ecs_table_get_depth(const ecs_world_t *, const ecs_table_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_has_id(world, rel, EcsAcyclic as ecs_id_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_has_id(world, rel, EcsAcyclic)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2658 as int32_t,
            b"cannot safely determine depth for relationship that is not acyclic (add Acyclic property to relationship)\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if ecs_has_id(world, rel, EcsAcyclic as ecs_id_t) {} else {
            __assert_fail(
                b"ecs_has_id(world, rel, EcsAcyclic)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2658 as ::core::ffi::c_uint,
                b"int32_t ecs_table_get_depth(const ecs_world_t *, const ecs_table_t *, ecs_entity_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    world = ecs_get_world(world as *const ::core::ffi::c_void);
    return flecs_relation_depth(world, rel, table);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_has_flags(
    mut table: *mut ecs_table_t,
    mut flags: ecs_flags32_t,
) -> bool {
    return (*table).flags & flags == flags;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_has_traversable(
    mut table: *const ecs_table_t,
) -> bool {
    return (*(*table)._).traversable_count != 0 as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_swap_rows(
    mut world: *mut ecs_world_t,
    mut table: *mut ecs_table_t,
    mut row_1: int32_t,
    mut row_2: int32_t,
) {
    flecs_table_swap(world, table, row_1, row_2);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_entity_get_column(
    mut r: *const ecs_record_t,
    mut index: int32_t,
    mut c_size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut table: *mut ecs_table_t = (*r).table;
    if !(index < (*table).column_count as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"index < table->column_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2698 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if index < (*table).column_count as int32_t {} else {
            __assert_fail(
                b"index < table->column_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2698 as ::core::ffi::c_uint,
                b"void *flecs_entity_get_column(const ecs_record_t *, int32_t, size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut column: *mut ecs_column_t = (*table).data.columns.offset(index as isize)
        as *mut ecs_column_t;
    let mut size: ecs_size_t = (*(*column).ti).size;
    if !(flecs_ito_(
        ::core::mem::size_of::<ecs_size_t>() as size_t,
        1 as ::core::ffi::c_int != 0,
        0 as ::core::ffi::c_int != 0,
        c_size as uint64_t,
        b"illegal conversion from value ((c_size)) to type ecs_size_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as ecs_size_t == 0
        || flecs_ito_(
            ::core::mem::size_of::<ecs_size_t>() as size_t,
            1 as ::core::ffi::c_int != 0,
            0 as ::core::ffi::c_int != 0,
            c_size as uint64_t,
            b"illegal conversion from value ((c_size)) to type ecs_size_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as ecs_size_t == size)
    {
        ecs_assert_log_(
            2 as int32_t,
            b"!flecs_utosize(c_size) || flecs_utosize(c_size) == size\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                as *const ::core::ffi::c_char,
            2703 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if flecs_ito_(
            ::core::mem::size_of::<ecs_size_t>() as size_t,
            1 as ::core::ffi::c_int != 0,
            0 as ::core::ffi::c_int != 0,
            c_size as uint64_t,
            b"illegal conversion from value ((c_size)) to type ecs_size_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as ecs_size_t == 0
            || flecs_ito_(
                ::core::mem::size_of::<ecs_size_t>() as size_t,
                1 as ::core::ffi::c_int != 0,
                0 as ::core::ffi::c_int != 0,
                c_size as uint64_t,
                b"illegal conversion from value ((c_size)) to type ecs_size_t\0"
                    as *const u8 as *const ::core::ffi::c_char,
            ) as ecs_size_t == size
        {} else {
            __assert_fail(
                b"!(ecs_size_t)flecs_ito_( sizeof(ecs_size_t), 1, 0, (uint64_t)((c_size)), \"illegal conversion from value \" \"((c_size))\" \" to type \" \"ecs_size_t\") || (ecs_size_t)flecs_ito_( sizeof(ecs_size_t), 1, 0, (uint64_t)((c_size)), \"illegal conversion from value \" \"((c_size))\" \" to type \" \"ecs_size_t\") == size\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/storage/table.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                2703 as ::core::ffi::c_uint,
                b"void *flecs_entity_get_column(const ecs_record_t *, int32_t, size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return ((*column).data as uintptr_t)
        .wrapping_add(
            (size * ((*r).row & 0x7ffffff as uint32_t) as ecs_size_t) as uintptr_t,
        ) as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_table_str(
    mut world: *const ecs_world_t,
    mut table: *const ecs_table_t,
) -> *mut ::core::ffi::c_char {
    if !table.is_null() {
        return ecs_type_str(world, &raw const (*table).type_0)
    } else {
        return ::core::ptr::null_mut::<::core::ffi::c_char>()
    };
}

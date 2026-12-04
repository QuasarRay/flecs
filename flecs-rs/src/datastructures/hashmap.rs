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
    fn flecs_bcalloc(allocator: *mut ecs_block_allocator_t) -> *mut ::core::ffi::c_void;
    fn flecs_bfree(allocator: *mut ecs_block_allocator_t, memory: *mut ::core::ffi::c_void);
    fn ecs_map_init(map: *mut ecs_map_t, allocator: *mut ecs_allocator_t);
    fn ecs_map_fini(map: *mut ecs_map_t);
    fn ecs_map_get(map: *const ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_get_deref_(map: *const ecs_map_t, key: ecs_map_key_t) -> *mut ::core::ffi::c_void;
    fn ecs_map_ensure(map: *mut ecs_map_t, key: ecs_map_key_t) -> *mut ecs_map_val_t;
    fn ecs_map_remove(map: *mut ecs_map_t, key: ecs_map_key_t) -> ecs_map_val_t;
    fn ecs_map_iter(map: *const ecs_map_t) -> ecs_map_iter_t;
    fn ecs_map_next(iter: *mut ecs_map_iter_t) -> bool;
    fn ecs_map_copy(dst: *mut ecs_map_t, src: *const ecs_map_t);
    fn flecs_allocator_get(a: *mut ecs_allocator_t, size: ecs_size_t)
        -> *mut ecs_block_allocator_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
}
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
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type ecs_flags32_t = uint32_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_time_t {
    pub sec: uint32_t,
    pub nanosec: uint32_t,
}
pub type ecs_os_thread_id_t = uint64_t;
pub type ecs_os_mutex_t = uintptr_t;
pub type ecs_os_cond_t = uintptr_t;
pub type ecs_os_thread_t = uintptr_t;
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
pub struct ecs_map_iter_t {
    pub map: *const ecs_map_t,
    pub bucket: *mut ecs_bucket_t,
    pub entry: *mut ecs_bucket_entry_t,
    pub res: *mut ecs_map_data_t,
    pub change_count: int32_t,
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
pub struct ecs_hm_bucket_t {
    pub next: *mut ecs_hm_bucket_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_hashmap_iter_t {
    pub it: ecs_map_iter_t,
    pub bucket: *mut ecs_hm_bucket_t,
    pub map: *const ecs_hashmap_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_hashmap_result_t {
    pub key: *mut ::core::ffi::c_void,
    pub value: *mut ::core::ffi::c_void,
    pub hash: uint64_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
unsafe extern "C" fn flecs_hashmap_find_key(
    mut map: *const ecs_hashmap_t,
    mut bucket: *mut ecs_hm_bucket_t,
    mut key: *const ::core::ffi::c_void,
) -> *mut ecs_hm_bucket_t {
    while !bucket.is_null() {
        if (*map).compare.expect("non-null function pointer")(
            (bucket as uintptr_t).wrapping_add(16 as ::core::ffi::c_int as uintptr_t)
                as *mut ::core::ffi::c_void,
            key,
        ) == 0
        {
            return bucket;
        }
        bucket = (*bucket).next as *mut ecs_hm_bucket_t;
    }
    return ::core::ptr::null_mut::<ecs_hm_bucket_t>();
}
unsafe extern "C" fn flecs_hm_bucket_new(mut map: *mut ecs_hashmap_t) -> *mut ecs_hm_bucket_t {
    return (if !(*map).impl_0.allocator.is_null() {
        flecs_bcalloc(flecs_allocator_get(
            (*map).impl_0.allocator as *mut ecs_allocator_t,
            (*map).bucket_size,
        ))
    } else {
        ecs_os_api.calloc_.expect("non-null function pointer")((*map).bucket_size)
    }) as *mut ecs_hm_bucket_t;
}
unsafe extern "C" fn flecs_hm_bucket_free(
    mut map: *mut ecs_hashmap_t,
    mut bucket: *mut ecs_hm_bucket_t,
) {
    if !(*map).impl_0.allocator.is_null() {
        flecs_bfree(
            if !bucket.is_null() {
                flecs_allocator_get(
                    (*map).impl_0.allocator as *mut ecs_allocator_t,
                    (*map).bucket_size,
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            bucket as *mut ::core::ffi::c_void,
        );
    } else {
        ecs_os_api.free_.expect("non-null function pointer")(bucket as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_hashmap_init_(
    mut map: *mut ecs_hashmap_t,
    mut key_size: ecs_size_t,
    mut value_size: ecs_size_t,
    mut hash: ecs_hash_value_action_t,
    mut compare: ecs_compare_action_t,
    mut allocator: *mut ecs_allocator_t,
) {
    (*map).key_size = key_size;
    (*map).value_size = value_size;
    (*map).value_offset = 16 as ecs_size_t
        + (key_size as size_t)
            .wrapping_sub(1 as size_t)
            .wrapping_div(16 as ::core::ffi::c_int as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t;
    (*map).bucket_size = (*map).value_offset + value_size;
    (*map).hash = hash;
    (*map).compare = compare;
    ecs_map_init(&raw mut (*map).impl_0, allocator as *mut ecs_allocator_t);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_hashmap_fini(mut map: *mut ecs_hashmap_t) {
    let mut it: ecs_map_iter_t = ecs_map_iter(&raw mut (*map).impl_0);
    while ecs_map_next(&raw mut it) {
        let mut bucket: *mut ecs_hm_bucket_t = *it.res.offset(1 as ::core::ffi::c_int as isize)
            as uintptr_t as *mut ::core::ffi::c_void
            as *mut ecs_hm_bucket_t;
        while !bucket.is_null() {
            let mut next: *mut ecs_hm_bucket_t = (*bucket).next as *mut ecs_hm_bucket_t;
            flecs_hm_bucket_free(map, bucket);
            bucket = next;
        }
    }
    ecs_map_fini(&raw mut (*map).impl_0);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_hashmap_copy(
    mut dst: *mut ecs_hashmap_t,
    mut src: *const ecs_hashmap_t,
) {
    if !(dst != src as *mut ecs_hashmap_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"dst != src\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0" as *const u8
                as *const ::core::ffi::c_char,
            83 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if dst != src as *mut ecs_hashmap_t {
        } else {
            __assert_fail(
                b"dst != src\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                83 as ::core::ffi::c_uint,
                b"void flecs_hashmap_copy(ecs_hashmap_t *, const ecs_hashmap_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_hashmap_init_(
        dst,
        (*src).key_size,
        (*src).value_size,
        (*src).hash,
        (*src).compare,
        (*src).impl_0.allocator as *mut ecs_allocator_t,
    );
    ecs_map_copy(&raw mut (*dst).impl_0, &raw const (*src).impl_0);
    let mut it: ecs_map_iter_t = ecs_map_iter(&raw mut (*dst).impl_0);
    while ecs_map_next(&raw mut it) {
        let mut ptr: *mut *mut ecs_hm_bucket_t = it.res.offset(1 as ::core::ffi::c_int as isize)
            as *mut ecs_map_data_t
            as *mut *mut ecs_hm_bucket_t;
        let mut src_bucket: *mut ecs_hm_bucket_t = *ptr;
        while !src_bucket.is_null() {
            *ptr = flecs_hm_bucket_new(dst);
            memcpy(
                *ptr as *mut ::core::ffi::c_void,
                src_bucket as *const ::core::ffi::c_void,
                (*dst).bucket_size as size_t,
            );
            ptr = &raw mut (**ptr).next as *mut *mut ecs_hm_bucket_t;
            src_bucket = (*src_bucket).next as *mut ecs_hm_bucket_t;
        }
        *ptr = ::core::ptr::null_mut::<ecs_hm_bucket_t>();
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_hashmap_get_(
    mut map: *const ecs_hashmap_t,
    mut key_size: ecs_size_t,
    mut key: *const ::core::ffi::c_void,
    mut value_size: ecs_size_t,
) -> *mut ::core::ffi::c_void {
    if !((*map).key_size == key_size) {
        ecs_assert_log_(
            2 as int32_t,
            b"map->key_size == key_size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0" as *const u8
                as *const ::core::ffi::c_char,
            110 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*map).key_size == key_size {
        } else {
            __assert_fail(
                b"map->key_size == key_size\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                110 as ::core::ffi::c_uint,
                b"void *flecs_hashmap_get_(const ecs_hashmap_t *, ecs_size_t, const void *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*map).value_size == value_size) {
        ecs_assert_log_(
            2 as int32_t,
            b"map->value_size == value_size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0" as *const u8
                as *const ::core::ffi::c_char,
            111 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*map).value_size == value_size {
        } else {
            __assert_fail(
                b"map->value_size == value_size\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                111 as ::core::ffi::c_uint,
                b"void *flecs_hashmap_get_(const ecs_hashmap_t *, ecs_size_t, const void *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hash: uint64_t = (*map).hash.expect("non-null function pointer")(key);
    let mut bucket: *mut ecs_hm_bucket_t =
        flecs_hashmap_find_key(map, flecs_hashmap_get_bucket(map, hash), key);
    return if !bucket.is_null() {
        (bucket as uintptr_t).wrapping_add((*map).value_offset as uintptr_t)
            as *mut ::core::ffi::c_void
    } else {
        NULL
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_hashmap_ensure_(
    mut map: *mut ecs_hashmap_t,
    mut key_size: ecs_size_t,
    mut key: *const ::core::ffi::c_void,
    mut value_size: ecs_size_t,
) -> flecs_hashmap_result_t {
    if !((*map).key_size == key_size) {
        ecs_assert_log_(
            2 as int32_t,
            b"map->key_size == key_size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0" as *const u8
                as *const ::core::ffi::c_char,
            127 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*map).key_size == key_size {
        } else {
            __assert_fail(
                b"map->key_size == key_size\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                127 as ::core::ffi::c_uint,
                b"flecs_hashmap_result_t flecs_hashmap_ensure_(ecs_hashmap_t *, ecs_size_t, const void *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*map).value_size == value_size) {
        ecs_assert_log_(
            2 as int32_t,
            b"map->value_size == value_size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0" as *const u8
                as *const ::core::ffi::c_char,
            128 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*map).value_size == value_size {
        } else {
            __assert_fail(
                b"map->value_size == value_size\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                128 as ::core::ffi::c_uint,
                b"flecs_hashmap_result_t flecs_hashmap_ensure_(ecs_hashmap_t *, ecs_size_t, const void *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hash: uint64_t = (*map).hash.expect("non-null function pointer")(key);
    let mut r: *mut *mut ecs_hm_bucket_t = ecs_map_ensure(
        &raw mut (*map).impl_0,
        hash as ecs_map_key_t as ecs_map_key_t,
    ) as *mut *mut ecs_hm_bucket_t;
    while !(*r).is_null()
        && (*map).compare.expect("non-null function pointer")(
            (*r as uintptr_t).wrapping_add(16 as ::core::ffi::c_int as uintptr_t)
                as *mut ::core::ffi::c_void,
            key,
        ) != 0
    {
        r = &raw mut (**r).next as *mut *mut ecs_hm_bucket_t;
    }
    let mut bucket: *mut ecs_hm_bucket_t = *r;
    if bucket.is_null() {
        *r = flecs_hm_bucket_new(map);
        bucket = *r;
        memcpy(
            (bucket as uintptr_t).wrapping_add(16 as ::core::ffi::c_int as uintptr_t)
                as *mut ::core::ffi::c_void,
            key,
            key_size as size_t,
        );
    }
    return flecs_hashmap_result_t {
        key: (bucket as uintptr_t).wrapping_add(16 as ::core::ffi::c_int as uintptr_t)
            as *mut ::core::ffi::c_void,
        value: (bucket as uintptr_t).wrapping_add((*map).value_offset as uintptr_t)
            as *mut ::core::ffi::c_void,
        hash: hash,
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_hashmap_get_bucket(
    mut map: *const ecs_hashmap_t,
    mut hash: uint64_t,
) -> *mut ecs_hm_bucket_t {
    if map.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"map != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0" as *const u8
                as *const ::core::ffi::c_char,
            152 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !map.is_null() {
        } else {
            __assert_fail(
                b"map != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                152 as ::core::ffi::c_uint,
                b"ecs_hm_bucket_t *flecs_hashmap_get_bucket(const ecs_hashmap_t *, uint64_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return ecs_map_get_deref_(
        &raw const (*map).impl_0,
        hash as ecs_map_key_t as ecs_map_key_t,
    ) as *mut ecs_hm_bucket_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_hm_bucket_remove(
    mut map: *mut ecs_hashmap_t,
    mut bucket: *mut ecs_hm_bucket_t,
    mut hash: uint64_t,
) {
    let mut head: *mut *mut ecs_hm_bucket_t = ecs_map_get(
        &raw mut (*map).impl_0,
        hash as ecs_map_key_t as ecs_map_key_t,
    ) as *mut *mut ecs_hm_bucket_t;
    let mut ptr: *mut *mut ecs_hm_bucket_t = head;
    while *ptr != bucket {
        ptr = &raw mut (**ptr).next as *mut *mut ecs_hm_bucket_t;
    }
    *ptr = (*bucket).next as *mut ecs_hm_bucket_t;
    if (*head).is_null() {
        ecs_map_remove(
            &raw mut (*map).impl_0,
            hash as ecs_map_key_t as ecs_map_key_t,
        );
    }
    flecs_hm_bucket_free(map, bucket);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_hashmap_remove_w_hash_(
    mut map: *mut ecs_hashmap_t,
    mut key_size: ecs_size_t,
    mut key: *const ::core::ffi::c_void,
    mut value_size: ecs_size_t,
    mut hash: uint64_t,
) {
    if !((*map).key_size == key_size) {
        ecs_assert_log_(
            2 as int32_t,
            b"map->key_size == key_size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0" as *const u8
                as *const ::core::ffi::c_char,
            181 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*map).key_size == key_size {
        } else {
            __assert_fail(
                b"map->key_size == key_size\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                181 as ::core::ffi::c_uint,
                b"void flecs_hashmap_remove_w_hash_(ecs_hashmap_t *, ecs_size_t, const void *, ecs_size_t, uint64_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*map).value_size == value_size) {
        ecs_assert_log_(
            2 as int32_t,
            b"map->value_size == value_size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0" as *const u8
                as *const ::core::ffi::c_char,
            182 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*map).value_size == value_size {
        } else {
            __assert_fail(
                b"map->value_size == value_size\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/hashmap.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                182 as ::core::ffi::c_uint,
                b"void flecs_hashmap_remove_w_hash_(ecs_hashmap_t *, ecs_size_t, const void *, ecs_size_t, uint64_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut bucket: *mut ecs_hm_bucket_t =
        flecs_hashmap_find_key(map, flecs_hashmap_get_bucket(map, hash), key);
    if !bucket.is_null() {
        flecs_hm_bucket_remove(map, bucket, hash);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_hashmap_iter(mut map: *mut ecs_hashmap_t) -> flecs_hashmap_iter_t {
    return flecs_hashmap_iter_t {
        it: ecs_map_iter(&raw mut (*map).impl_0),
        bucket: ::core::ptr::null_mut::<ecs_hm_bucket_t>(),
        map: map,
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_hashmap_next_(
    mut it: *mut flecs_hashmap_iter_t,
    mut key_size: ecs_size_t,
    mut key_out: *mut ::core::ffi::c_void,
    mut value_size: ecs_size_t,
) -> *mut ::core::ffi::c_void {
    let mut bucket: *mut ecs_hm_bucket_t = (*it).bucket;
    if bucket.is_null() {
        if !ecs_map_next(&raw mut (*it).it) {
            return NULL;
        }
        bucket = *(*it).it.res.offset(1 as ::core::ffi::c_int as isize) as uintptr_t
            as *mut ::core::ffi::c_void as *mut ecs_hm_bucket_t;
    }
    (*it).bucket = (*bucket).next as *mut ecs_hm_bucket_t;
    if !key_out.is_null() {
        let ref mut fresh0 = *(key_out as *mut *mut ::core::ffi::c_void);
        *fresh0 = (bucket as uintptr_t).wrapping_add(16 as ::core::ffi::c_int as uintptr_t)
            as *mut ::core::ffi::c_void;
    }
    return (bucket as uintptr_t).wrapping_add((*(*it).map).value_offset as uintptr_t)
        as *mut ::core::ffi::c_void;
}

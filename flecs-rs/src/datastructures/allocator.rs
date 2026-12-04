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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn flecs_sparse_init(
        result: *mut ecs_sparse_t,
        allocator: *mut ecs_allocator_t,
        page_allocator: *mut ecs_block_allocator_t,
        size: ecs_size_t,
    );
    fn flecs_sparse_fini(sparse: *mut ecs_sparse_t);
    fn flecs_sparse_get_dense(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_count(sparse: *const ecs_sparse_t) -> int32_t;
    fn flecs_sparse_get(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        id: uint64_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_ensure_fast(
        sparse: *mut ecs_sparse_t,
        elem_size: ecs_size_t,
        id: uint64_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_ballocator_init(ba: *mut ecs_block_allocator_t, size: ecs_size_t);
    fn flecs_ballocator_fini(ba: *mut ecs_block_allocator_t);
    fn flecs_balloc(allocator: *mut ecs_block_allocator_t) -> *mut ::core::ffi::c_void;
    fn flecs_balloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bfree_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
        type_name: *const ::core::ffi::c_char,
    );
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
pub type ecs_os_api_abort_t = Option<unsafe extern "C" fn() -> ()>;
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
pub type ecs_os_api_perf_trace_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, size_t, *const ::core::ffi::c_char) -> (),
>;
pub type ecs_os_api_remove_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int>;
pub type ecs_os_api_mkdir_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int>;
pub type ecs_os_api_fwrite_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_void, size_t, size_t, *mut FILE) -> size_t>;
pub type ecs_os_api_fread_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t, size_t, *mut FILE) -> size_t>;
pub type ecs_os_api_fclose_t = Option<unsafe extern "C" fn(*mut FILE) -> ()>;
pub type ecs_os_api_fopen_t = Option<
    unsafe extern "C" fn(*const ::core::ffi::c_char, *const ::core::ffi::c_char) -> *mut FILE,
>;
pub type ecs_os_api_module_to_path_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_char>;
pub type ecs_os_api_dlclose_t = Option<unsafe extern "C" fn(ecs_os_dl_t) -> ()>;
pub type ecs_os_dl_t = uintptr_t;
pub type ecs_os_api_dlproc_t =
    Option<unsafe extern "C" fn(ecs_os_dl_t, *const ::core::ffi::c_char) -> ecs_os_proc_t>;
pub type ecs_os_proc_t = Option<unsafe extern "C" fn() -> ()>;
pub type ecs_os_api_dlopen_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> ecs_os_dl_t>;
pub type ecs_os_api_log_t = Option<
    unsafe extern "C" fn(
        int32_t,
        *const ::core::ffi::c_char,
        int32_t,
        *const ::core::ffi::c_char,
    ) -> (),
>;
pub type ecs_os_api_get_time_t = Option<unsafe extern "C" fn(*mut ecs_time_t) -> ()>;
pub type ecs_os_api_now_t = Option<unsafe extern "C" fn() -> uint64_t>;
pub type ecs_os_api_sleep_t = Option<unsafe extern "C" fn(int32_t, int32_t) -> ()>;
pub type ecs_os_api_cond_wait_t = Option<unsafe extern "C" fn(ecs_os_cond_t, ecs_os_mutex_t) -> ()>;
pub type ecs_os_api_cond_broadcast_t = Option<unsafe extern "C" fn(ecs_os_cond_t) -> ()>;
pub type ecs_os_api_cond_signal_t = Option<unsafe extern "C" fn(ecs_os_cond_t) -> ()>;
pub type ecs_os_api_cond_free_t = Option<unsafe extern "C" fn(ecs_os_cond_t) -> ()>;
pub type ecs_os_api_cond_new_t = Option<unsafe extern "C" fn() -> ecs_os_cond_t>;
pub type ecs_os_api_mutex_lock_t = Option<unsafe extern "C" fn(ecs_os_mutex_t) -> ()>;
pub type ecs_os_api_mutex_free_t = Option<unsafe extern "C" fn(ecs_os_mutex_t) -> ()>;
pub type ecs_os_api_mutex_new_t = Option<unsafe extern "C" fn() -> ecs_os_mutex_t>;
pub type ecs_os_api_lainc_t = Option<unsafe extern "C" fn(*mut int64_t) -> int64_t>;
pub type ecs_os_api_ainc_t = Option<unsafe extern "C" fn(*mut int32_t) -> int32_t>;
pub type ecs_os_api_thread_join_t =
    Option<unsafe extern "C" fn(ecs_os_thread_t) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_thread_new_t = Option<
    unsafe extern "C" fn(ecs_os_thread_callback_t, *mut ::core::ffi::c_void) -> ecs_os_thread_t,
>;
pub type ecs_os_thread_callback_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_thread_self_t = Option<unsafe extern "C" fn() -> ecs_os_thread_id_t>;
pub type ecs_os_api_strdup_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_char>;
pub type ecs_os_api_free_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
pub type ecs_os_api_calloc_t = Option<unsafe extern "C" fn(ecs_size_t) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_realloc_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, ecs_size_t) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_malloc_t = Option<unsafe extern "C" fn(ecs_size_t) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_fini_t = Option<unsafe extern "C" fn() -> ()>;
pub type ecs_os_api_init_t = Option<unsafe extern "C" fn() -> ()>;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
unsafe extern "C" fn flecs_allocator_size(mut size: ecs_size_t) -> ecs_size_t {
    return (size as size_t)
        .wrapping_sub(1 as size_t)
        .wrapping_div(16 as ::core::ffi::c_int as size_t)
        .wrapping_add(1 as size_t)
        .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t;
}
unsafe extern "C" fn flecs_allocator_size_hash(mut size: ecs_size_t) -> ecs_size_t {
    return size >> 4 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_allocator_init(mut a: *mut ecs_allocator_t) {
    flecs_ballocator_init(
        &raw mut (*a).chunks,
        ::core::mem::size_of::<ecs_block_allocator_t>() as ecs_size_t
            * ((1 as ecs_size_t) << 6 as ::core::ffi::c_int),
    );
    flecs_sparse_init(
        &raw mut (*a).sizes,
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*a).chunks,
        ::core::mem::size_of::<ecs_block_allocator_t>() as ecs_size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_allocator_fini(mut a: *mut ecs_allocator_t) {
    if a.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"a != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            40 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !a.is_null() {
        } else {
            __assert_fail(
                b"a != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                40 as ::core::ffi::c_uint,
                b"void flecs_allocator_fini(ecs_allocator_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut i: int32_t = 0 as int32_t;
    let mut count: int32_t = flecs_sparse_count(&raw mut (*a).sizes);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut ba: *mut ecs_block_allocator_t = flecs_sparse_get_dense(
            &raw mut (*a).sizes,
            ::core::mem::size_of::<ecs_block_allocator_t>() as ecs_size_t,
            i,
        ) as *mut ecs_block_allocator_t;
        flecs_ballocator_fini(ba);
        i += 1;
    }
    flecs_sparse_fini(&raw mut (*a).sizes);
    flecs_ballocator_fini(&raw mut (*a).chunks);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_allocator_get(
    mut a: *mut ecs_allocator_t,
    mut size: ecs_size_t,
) -> *mut ecs_block_allocator_t {
    if !(size >= 0 as ecs_size_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"size >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            60 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if size >= 0 as ecs_size_t {
        } else {
            __assert_fail(
                b"size >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                60 as ::core::ffi::c_uint,
                b"ecs_block_allocator_t *flecs_allocator_get(ecs_allocator_t *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if size == 0 {
        return ::core::ptr::null_mut::<ecs_block_allocator_t>();
    }
    if a.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"a != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            65 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !a.is_null() {
        } else {
            __assert_fail(
                b"a != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                65 as ::core::ffi::c_uint,
                b"ecs_block_allocator_t *flecs_allocator_get(ecs_allocator_t *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size <= flecs_allocator_size(size)) {
        ecs_assert_log_(
            7 as int32_t,
            b"size <= flecs_allocator_size(size)\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            66 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if size <= flecs_allocator_size(size) {
        } else {
            __assert_fail(
                b"size <= flecs_allocator_size(size)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                66 as ::core::ffi::c_uint,
                b"ecs_block_allocator_t *flecs_allocator_get(ecs_allocator_t *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    size = flecs_allocator_size(size);
    let mut hash: ecs_size_t = flecs_allocator_size_hash(size);
    let mut result: *mut ecs_block_allocator_t = flecs_sparse_get(
        &raw mut (*a).sizes,
        ::core::mem::size_of::<ecs_block_allocator_t>() as ecs_size_t,
        hash as uint32_t as uint64_t,
    ) as *mut ecs_block_allocator_t;
    if result.is_null() {
        result = flecs_sparse_ensure_fast(
            &raw mut (*a).sizes,
            ::core::mem::size_of::<ecs_block_allocator_t>() as ecs_size_t,
            hash as uint32_t as uint64_t,
        ) as *mut ecs_block_allocator_t;
        flecs_ballocator_init(result, size);
    }
    if !((*result).data_size == size) {
        ecs_assert_log_(
            7 as int32_t,
            b"result->data_size == size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            78 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*result).data_size == size {
        } else {
            __assert_fail(
                b"result->data_size == size\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                78 as ::core::ffi::c_uint,
                b"ecs_block_allocator_t *flecs_allocator_get(ecs_allocator_t *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_strdup(
    mut a: *mut ecs_allocator_t,
    mut str: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut len: ecs_size_t = strlen(str) as ecs_size_t;
    let mut result: *mut ::core::ffi::c_char = flecs_balloc_w_dbg_info(
        flecs_allocator_get(
            a,
            ::core::mem::size_of::<::core::ffi::c_char>() as ecs_size_t * (len + 1 as ecs_size_t),
        ),
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ::core::ffi::c_char;
    memcpy(
        result as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        (len + 1 as ecs_size_t) as size_t,
    );
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_strfree(
    mut a: *mut ecs_allocator_t,
    mut str: *mut ::core::ffi::c_char,
) {
    let mut len: ecs_size_t = strlen(str) as ecs_size_t;
    flecs_bfree_w_dbg_info(
        if !str.is_null() {
            flecs_allocator_get(
                a,
                ::core::mem::size_of::<::core::ffi::c_char>() as ecs_size_t
                    * (len + 1 as ecs_size_t),
            )
        } else {
            ::core::ptr::null_mut::<ecs_block_allocator_t>()
        },
        str as *mut ::core::ffi::c_void,
        b"char\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_dup(
    mut a: *mut ecs_allocator_t,
    mut size: ecs_size_t,
    mut src: *const ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    if size == 0 {
        return NULL;
    }
    let mut ba: *mut ecs_block_allocator_t = flecs_allocator_get(a, size);
    let mut dst: *mut ::core::ffi::c_void = flecs_balloc(ba);
    memcpy(dst, src, size as size_t);
    return dst;
}

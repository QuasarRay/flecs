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
    fn ecs_vec_init_w_dbg_info(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
        elem_count: int32_t,
        type_name: *const ::core::ffi::c_char,
    );
    fn ecs_vec_fini(allocator: *mut ecs_allocator_t, vec: *mut ecs_vec_t, size: ecs_size_t);
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_vec_reclaim(allocator: *mut ecs_allocator_t, vec: *mut ecs_vec_t, size: ecs_size_t);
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
    fn flecs_bcalloc(allocator: *mut ecs_block_allocator_t) -> *mut ::core::ffi::c_void;
    fn flecs_bfree(allocator: *mut ecs_block_allocator_t, memory: *mut ::core::ffi::c_void);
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
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_sparse_page_t {
    pub sparse: *mut int32_t,
    pub data: *mut ::core::ffi::c_void,
}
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
pub const FLECS_SPARSE_PAGE_BITS: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const UINT64_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_GENERATION_MASK: ::core::ffi::c_ulonglong =
    (0xffff as ::core::ffi::c_ulonglong) << 32 as ::core::ffi::c_int;
pub const FLECS_SPARSE_PAGE_SIZE: ::core::ffi::c_int =
    (1 as ::core::ffi::c_int) << FLECS_SPARSE_PAGE_BITS;
pub const flecs_signed_uint64_t__: ::core::ffi::c_int = false_0;
unsafe extern "C" fn flecs_sparse_page_new(
    mut sparse: *mut ecs_sparse_t,
    mut page_index: int32_t,
) -> *mut ecs_sparse_page_t {
    let mut a: *mut ecs_allocator_t = (*sparse).allocator as *mut ecs_allocator_t;
    let mut ca: *mut ecs_block_allocator_t = (*sparse).page_allocator as *mut ecs_block_allocator_t;
    let mut count: int32_t = ecs_vec_count(&raw mut (*sparse).pages);
    let mut pages: *mut ecs_sparse_page_t = ::core::ptr::null_mut::<ecs_sparse_page_t>();
    if count <= page_index {
        ecs_vec_set_count(
            a as *mut ecs_allocator_t,
            &raw mut (*sparse).pages,
            ::core::mem::size_of::<ecs_sparse_page_t>() as ecs_size_t,
            page_index + 1 as int32_t,
        );
        pages = ecs_vec_first(&raw mut (*sparse).pages) as *mut ecs_sparse_page_t;
        memset(
            pages.offset(count as isize) as *mut ecs_sparse_page_t as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (::core::mem::size_of::<ecs_sparse_page_t>() as ecs_size_t as size_t)
                .wrapping_mul((1 as int32_t + page_index - count) as size_t),
        );
    } else {
        pages = ecs_vec_first(&raw mut (*sparse).pages) as *mut ecs_sparse_page_t;
    }
    if pages.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"pages != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            28 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !pages.is_null() {
        } else {
            __assert_fail(
                b"pages != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                28 as ::core::ffi::c_uint,
                b"ecs_sparse_page_t *flecs_sparse_page_new(ecs_sparse_t *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: *mut ecs_sparse_page_t =
        pages.offset(page_index as isize) as *mut ecs_sparse_page_t;
    if !(*result).sparse.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"result->sparse == NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            31 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*result).sparse.is_null() {
        } else {
            __assert_fail(
                b"result->sparse == ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                31 as ::core::ffi::c_uint,
                b"ecs_sparse_page_t *flecs_sparse_page_new(ecs_sparse_t *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*result).data.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"result->data == NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            32 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*result).data.is_null() {
        } else {
            __assert_fail(
                b"result->data == ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                32 as ::core::ffi::c_uint,
                b"ecs_sparse_page_t *flecs_sparse_page_new(ecs_sparse_t *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*result).sparse = (if !ca.is_null() {
        flecs_bcalloc(ca)
    } else {
        ecs_os_api.calloc_.expect("non-null function pointer")(
            ::core::mem::size_of::<int32_t>() as ecs_size_t
                * ((1 as ecs_size_t) << 6 as ::core::ffi::c_int),
        ) as *mut int32_t as *mut ::core::ffi::c_void
    }) as *mut int32_t;
    if (*sparse).size != 0 {
        (*result).data = if !a.is_null() {
            flecs_bcalloc(flecs_allocator_get(
                a,
                (*sparse).size * ((1 as ecs_size_t) << 6 as ::core::ffi::c_int),
            ))
        } else {
            ecs_os_api.calloc_.expect("non-null function pointer")(
                (*sparse).size * ((1 as ecs_size_t) << 6 as ::core::ffi::c_int),
            )
        };
        if (*result).data.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"result->data != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                47 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if !(*result).data.is_null() {
            } else {
                __assert_fail(
                    b"result->data != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    47 as ::core::ffi::c_uint,
                    b"ecs_sparse_page_t *flecs_sparse_page_new(ecs_sparse_t *, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    } else {
        (*result).data = NULL;
    }
    if (*result).sparse.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"result->sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            52 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if !(*result).sparse.is_null() {
        } else {
            __assert_fail(
                b"result->sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                52 as ::core::ffi::c_uint,
                b"ecs_sparse_page_t *flecs_sparse_page_new(ecs_sparse_t *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return result;
}
unsafe extern "C" fn flecs_sparse_page_free(
    mut sparse: *mut ecs_sparse_t,
    mut page: *mut ecs_sparse_page_t,
) {
    let mut a: *mut ecs_allocator_t = (*sparse).allocator as *mut ecs_allocator_t;
    let mut ca: *mut ecs_block_allocator_t = (*sparse).page_allocator as *mut ecs_block_allocator_t;
    if !ca.is_null() {
        flecs_bfree(ca, (*page).sparse as *mut ::core::ffi::c_void);
    } else {
        ecs_os_api.free_.expect("non-null function pointer")(
            (*page).sparse as *mut ::core::ffi::c_void,
        );
    }
    if !a.is_null() {
        flecs_bfree(
            if !(*page).data.is_null() {
                flecs_allocator_get(
                    a,
                    (*sparse).size * ((1 as ecs_size_t) << 6 as ::core::ffi::c_int),
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            (*page).data,
        );
    } else {
        ecs_os_api.free_.expect("non-null function pointer")((*page).data);
    }
    (*page).sparse = ::core::ptr::null_mut::<int32_t>();
    (*page).data = NULL;
}
unsafe extern "C" fn flecs_sparse_get_page(
    mut sparse: *const ecs_sparse_t,
    mut page_index: int32_t,
) -> *mut ecs_sparse_page_t {
    if !(page_index >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"page_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            84 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if page_index >= 0 as int32_t {
        } else {
            __assert_fail(
                b"page_index >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                84 as ::core::ffi::c_uint,
                b"ecs_sparse_page_t *flecs_sparse_get_page(const ecs_sparse_t *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if page_index >= ecs_vec_count(&raw const (*sparse).pages) {
        return ::core::ptr::null_mut::<ecs_sparse_page_t>();
    }
    return ecs_vec_get(
        &raw const (*sparse).pages,
        ::core::mem::size_of::<ecs_sparse_page_t>() as ecs_size_t,
        page_index,
    ) as *mut ecs_sparse_page_t;
}
unsafe extern "C" fn flecs_sparse_get_or_create_page(
    mut sparse: *mut ecs_sparse_t,
    mut page_index: int32_t,
) -> *mut ecs_sparse_page_t {
    let mut page: *mut ecs_sparse_page_t = flecs_sparse_get_page(sparse, page_index);
    if !page.is_null() && !(*page).sparse.is_null() {
        if !((*sparse).size == 0 || !(*page).data.is_null()) {
            ecs_assert_log_(
                7 as int32_t,
                b"!sparse->size || page->data != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                99 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*sparse).size == 0 || !(*page).data.is_null() {
            } else {
                __assert_fail(
                    b"!sparse->size || page->data != ((void*)0)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    99 as ::core::ffi::c_uint,
                    b"ecs_sparse_page_t *flecs_sparse_get_or_create_page(ecs_sparse_t *, int32_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        return page;
    }
    return flecs_sparse_page_new(sparse, page_index);
}
unsafe extern "C" fn flecs_sparse_assign_index(
    mut page: *mut ecs_sparse_page_t,
    mut dense_array: *mut uint64_t,
    mut id: uint64_t,
    mut dense: int32_t,
) {
    *(*page)
        .sparse
        .offset((id as int32_t & FLECS_SPARSE_PAGE_SIZE as int32_t - 1 as int32_t) as isize) =
        dense;
    *dense_array.offset(dense as isize) = id;
}
unsafe extern "C" fn flecs_sparse_create_id(
    mut sparse: *mut ecs_sparse_t,
    mut dense: int32_t,
) -> uint64_t {
    (*sparse).max_id = (*sparse).max_id.wrapping_add(1);
    let mut id: uint64_t = (*sparse).max_id;
    ecs_vec_append(
        (*sparse).allocator,
        &raw mut (*sparse).dense,
        ::core::mem::size_of::<uint64_t>() as ecs_size_t,
    );
    let mut page: *mut ecs_sparse_page_t = flecs_sparse_get_or_create_page(
        sparse,
        (id as uint32_t >> 6 as ::core::ffi::c_int) as int32_t,
    );
    if !(*(*page).sparse.offset(
        (id as int32_t & ((1 as int32_t) << 6 as ::core::ffi::c_int) - 1 as int32_t) as isize,
    ) == 0 as int32_t)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"page->sparse[FLECS_SPARSE_OFFSET(id)] == 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            128 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if *(*page).sparse.offset(
            (id as int32_t & ((1 as int32_t) << 6 as ::core::ffi::c_int) - 1 as int32_t) as isize,
        ) == 0 as int32_t
        {
        } else {
            __assert_fail(
                b"page->sparse[(((int32_t)(id)) & ((1 << 6) - 1))] == 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                128 as ::core::ffi::c_uint,
                b"uint64_t flecs_sparse_create_id(ecs_sparse_t *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut dense_array: *mut uint64_t = ecs_vec_first(&raw mut (*sparse).dense) as *mut uint64_t;
    flecs_sparse_assign_index(page, dense_array, id, dense);
    return id;
}
unsafe extern "C" fn flecs_sparse_new_index(mut sparse: *mut ecs_sparse_t) -> uint64_t {
    let mut dense_count: int32_t = ecs_vec_count(&raw mut (*sparse).dense);
    let fresh0 = (*sparse).count;
    (*sparse).count = (*sparse).count + 1;
    let mut count: int32_t = fresh0;
    if !(count <= dense_count) {
        ecs_assert_log_(
            7 as int32_t,
            b"count <= dense_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            143 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if count <= dense_count {
        } else {
            __assert_fail(
                b"count <= dense_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                143 as ::core::ffi::c_uint,
                b"uint64_t flecs_sparse_new_index(ecs_sparse_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if count < dense_count {
        let mut dense_array: *mut uint64_t =
            ecs_vec_first(&raw mut (*sparse).dense) as *mut uint64_t;
        return *dense_array.offset(count as isize);
    } else {
        return flecs_sparse_create_id(sparse, count);
    };
}
unsafe extern "C" fn flecs_sparse_get_sparse(
    mut sparse: *const ecs_sparse_t,
    mut dense: int32_t,
    mut id: uint64_t,
) -> *mut ::core::ffi::c_void {
    let mut index: uint64_t = id as uint32_t as uint64_t;
    let mut page: *mut ecs_sparse_page_t = flecs_sparse_get_page(
        sparse,
        (index as uint32_t >> 6 as ::core::ffi::c_int) as int32_t,
    );
    if page.is_null() || (*page).sparse.is_null() {
        return NULL;
    }
    let mut offset: int32_t = index as int32_t & FLECS_SPARSE_PAGE_SIZE as int32_t - 1 as int32_t;
    if page.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"page != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            168 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !page.is_null() {
        } else {
            __assert_fail(
                b"page != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                168 as ::core::ffi::c_uint,
                b"void *flecs_sparse_get_sparse(const ecs_sparse_t *, int32_t, uint64_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(dense == *(*page).sparse.offset(offset as isize)) {
        ecs_assert_log_(
            7 as int32_t,
            b"dense == page->sparse[offset]\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            169 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if dense == *(*page).sparse.offset(offset as isize) {
        } else {
            __assert_fail(
                b"dense == page->sparse[offset]\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                169 as ::core::ffi::c_uint,
                b"void *flecs_sparse_get_sparse(const ecs_sparse_t *, int32_t, uint64_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return ((*page).data as uintptr_t)
        .wrapping_add(((*sparse).size * offset as ecs_size_t as ecs_size_t) as uintptr_t)
        as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn flecs_sparse_swap_dense(
    mut sparse: *mut ecs_sparse_t,
    mut page_a: *mut ecs_sparse_page_t,
    mut a: int32_t,
    mut b: int32_t,
) {
    let mut dense_array: *mut uint64_t = ecs_vec_first(&raw mut (*sparse).dense) as *mut uint64_t;
    let mut id_a: uint64_t = *dense_array.offset(a as isize);
    let mut id_b: uint64_t = *dense_array.offset(b as isize);
    let mut page_b: *mut ecs_sparse_page_t = flecs_sparse_get_or_create_page(
        sparse,
        (id_b as uint32_t >> 6 as ::core::ffi::c_int) as int32_t,
    );
    flecs_sparse_assign_index(page_a, dense_array, id_a, b);
    flecs_sparse_assign_index(page_b, dense_array, id_b, a);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_init(
    mut result: *mut ecs_sparse_t,
    mut allocator: *mut ecs_allocator_t,
    mut page_allocator: *mut ecs_block_allocator_t,
    mut size: ecs_size_t,
) {
    if result.is_null() {
        ecs_assert_log_(
            4 as int32_t,
            b"result != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            199 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !result.is_null() {
        } else {
            __assert_fail(
                b"result != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                199 as ::core::ffi::c_uint,
                b"void flecs_sparse_init(ecs_sparse_t *, struct ecs_allocator_t *, ecs_block_allocator_t *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*result).size = size;
    (*result).max_id = UINT64_MAX as uint64_t;
    (*result).allocator = allocator;
    (*result).page_allocator = page_allocator as *mut ecs_block_allocator_t;
    ecs_vec_init_w_dbg_info(
        allocator,
        &raw mut (*result).pages,
        ::core::mem::size_of::<ecs_sparse_page_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<ecs_sparse_page_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        allocator,
        &raw mut (*result).dense,
        ::core::mem::size_of::<uint64_t>() as ecs_size_t,
        1 as int32_t,
        b"vec<uint64_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*result).dense.count = 1 as ::core::ffi::c_int as int32_t;
    *(ecs_vec_first(&raw mut (*result).dense) as *mut uint64_t)
        .offset(0 as ::core::ffi::c_int as isize) = 0 as uint64_t;
    (*result).count = 1 as ::core::ffi::c_int as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_clear(mut sparse: *mut ecs_sparse_t) {
    if sparse.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            219 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !sparse.is_null() {
        } else {
            __assert_fail(
                b"sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                219 as ::core::ffi::c_uint,
                b"void flecs_sparse_clear(ecs_sparse_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*sparse).pages);
    let mut pages: *mut ecs_sparse_page_t =
        ecs_vec_first(&raw mut (*sparse).pages) as *mut ecs_sparse_page_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut indices: *mut int32_t = (*pages.offset(i as isize)).sparse;
        if !indices.is_null() {
            memset(
                indices as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                (::core::mem::size_of::<int32_t>() as ecs_size_t as size_t)
                    .wrapping_mul(((1 as ::core::ffi::c_int) << 6 as ::core::ffi::c_int) as size_t),
            );
        }
        i += 1;
    }
    ecs_vec_set_count(
        (*sparse).allocator,
        &raw mut (*sparse).dense,
        ::core::mem::size_of::<uint64_t>() as ecs_size_t,
        1 as int32_t,
    );
    (*sparse).count = 1 as ::core::ffi::c_int as int32_t;
    (*sparse).max_id = 0 as uint64_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_fini(mut sparse: *mut ecs_sparse_t) {
    if sparse.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            239 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !sparse.is_null() {
        } else {
            __assert_fail(
                b"sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                239 as ::core::ffi::c_uint,
                b"void flecs_sparse_fini(ecs_sparse_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut (*sparse).pages);
    let mut pages: *mut ecs_sparse_page_t =
        ecs_vec_first(&raw mut (*sparse).pages) as *mut ecs_sparse_page_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        flecs_sparse_page_free(sparse, pages.offset(i as isize) as *mut ecs_sparse_page_t);
        i += 1;
    }
    ecs_vec_fini(
        (*sparse).allocator,
        &raw mut (*sparse).pages,
        ::core::mem::size_of::<ecs_sparse_page_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        (*sparse).allocator,
        &raw mut (*sparse).dense,
        ::core::mem::size_of::<uint64_t>() as ecs_size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_new_id(mut sparse: *mut ecs_sparse_t) -> uint64_t {
    if sparse.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            254 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !sparse.is_null() {
        } else {
            __assert_fail(
                b"sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                254 as ::core::ffi::c_uint,
                b"uint64_t flecs_sparse_new_id(ecs_sparse_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return flecs_sparse_new_index(sparse);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_add(
    mut sparse: *mut ecs_sparse_t,
    mut size: ecs_size_t,
) -> *mut ::core::ffi::c_void {
    if sparse.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            262 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !sparse.is_null() {
        } else {
            __assert_fail(
                b"sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                262 as ::core::ffi::c_uint,
                b"void *flecs_sparse_add(ecs_sparse_t *, ecs_size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size == 0 || size == (*sparse).size) {
        ecs_assert_log_(
            2 as int32_t,
            b"!size || size == sparse->size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            263 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if size == 0 || size == (*sparse).size {
        } else {
            __assert_fail(
                b"!size || size == sparse->size\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                263 as ::core::ffi::c_uint,
                b"void *flecs_sparse_add(ecs_sparse_t *, ecs_size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut id: uint64_t = flecs_sparse_new_index(sparse);
    let mut page: *mut ecs_sparse_page_t = flecs_sparse_get_page(
        sparse,
        (id as uint32_t >> 6 as ::core::ffi::c_int) as int32_t,
    );
    if page.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"page != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            266 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !page.is_null() {
        } else {
            __assert_fail(
                b"page != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                266 as ::core::ffi::c_uint,
                b"void *flecs_sparse_add(ecs_sparse_t *, ecs_size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*page).data.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"page->data != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            267 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !(*page).data.is_null() {
        } else {
            __assert_fail(
                b"page->data != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                267 as ::core::ffi::c_uint,
                b"void *flecs_sparse_add(ecs_sparse_t *, ecs_size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return ((*page).data as uintptr_t).wrapping_add(
        (size
            * (id as ecs_size_t & ((1 as ecs_size_t) << 6 as ::core::ffi::c_int) - 1 as ecs_size_t))
            as uintptr_t,
    ) as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_last_id(mut sparse: *const ecs_sparse_t) -> uint64_t {
    if sparse.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            274 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !sparse.is_null() {
        } else {
            __assert_fail(
                b"sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                274 as ::core::ffi::c_uint,
                b"uint64_t flecs_sparse_last_id(const ecs_sparse_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut dense_array: *mut uint64_t = ecs_vec_first(&raw const (*sparse).dense) as *mut uint64_t;
    return *dense_array.offset(((*sparse).count - 1 as int32_t) as isize);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_ensure(
    mut sparse: *mut ecs_sparse_t,
    mut size: ecs_size_t,
    mut id: uint64_t,
    mut is_new: *mut bool,
) -> *mut ::core::ffi::c_void {
    if sparse.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            285 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !sparse.is_null() {
        } else {
            __assert_fail(
                b"sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                285 as ::core::ffi::c_uint,
                b"void *flecs_sparse_ensure(ecs_sparse_t *, ecs_size_t, uint64_t, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size == 0 || size == (*sparse).size) {
        ecs_assert_log_(
            2 as int32_t,
            b"!size || size == sparse->size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            286 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if size == 0 || size == (*sparse).size {
        } else {
            __assert_fail(
                b"!size || size == sparse->size\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                286 as ::core::ffi::c_uint,
                b"void *flecs_sparse_ensure(ecs_sparse_t *, ecs_size_t, uint64_t, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(ecs_vec_count(&raw mut (*sparse).dense) > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_vec_count(&sparse->dense) > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            287 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_vec_count(&raw mut (*sparse).dense) > 0 as int32_t {
        } else {
            __assert_fail(
                b"ecs_vec_count(&sparse->dense) > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                287 as ::core::ffi::c_uint,
                b"void *flecs_sparse_ensure(ecs_sparse_t *, ecs_size_t, uint64_t, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(is_new.is_null() || *is_new as ::core::ffi::c_int != 0) {
        ecs_assert_log_(
            2 as int32_t,
            b"!is_new || *is_new\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            289 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if is_new.is_null() || *is_new as ::core::ffi::c_int != 0 {
        } else {
            __assert_fail(
                b"!is_new || *is_new\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                289 as ::core::ffi::c_uint,
                b"void *flecs_sparse_ensure(ecs_sparse_t *, ecs_size_t, uint64_t, _Bool *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut index: uint64_t = id as uint32_t as uint64_t;
    let mut page: *mut ecs_sparse_page_t = flecs_sparse_get_or_create_page(
        sparse,
        (index as uint32_t >> 6 as ::core::ffi::c_int) as int32_t,
    );
    let mut offset: int32_t = index as int32_t & FLECS_SPARSE_PAGE_SIZE as int32_t - 1 as int32_t;
    let mut dense: int32_t = *(*page).sparse.offset(offset as isize);
    if dense != 0 && dense < (*sparse).count {
        if !is_new.is_null() {
            *is_new = false_0 != 0;
        }
    } else {
        if dense == 0 {
            dense = ecs_vec_count(&raw mut (*sparse).dense);
            ecs_vec_append(
                (*sparse).allocator,
                &raw mut (*sparse).dense,
                ::core::mem::size_of::<uint64_t>() as ecs_size_t,
            );
            let mut ids: *mut uint64_t = ecs_vec_first(&raw mut (*sparse).dense) as *mut uint64_t;
            flecs_sparse_assign_index(page, ids, id, dense);
            if index >= (*sparse).max_id {
                (*sparse).max_id = index;
            }
        }
        let fresh1 = (*sparse).count;
        (*sparse).count = (*sparse).count + 1;
        let mut count: int32_t = fresh1;
        if dense != count {
            flecs_sparse_swap_dense(sparse, page, dense, count);
        }
        *(ecs_vec_first(&raw mut (*sparse).dense) as *mut uint64_t).offset(count as isize) = id;
    }
    return ((*page).data as uintptr_t)
        .wrapping_add(((*sparse).size * offset as ecs_size_t as ecs_size_t) as uintptr_t)
        as *mut ::core::ffi::c_void;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_ensure_fast(
    mut sparse: *mut ecs_sparse_t,
    mut size: ecs_size_t,
    mut id: uint64_t,
) -> *mut ::core::ffi::c_void {
    if sparse.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            327 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !sparse.is_null() {
        } else {
            __assert_fail(
                b"sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                327 as ::core::ffi::c_uint,
                b"void *flecs_sparse_ensure_fast(ecs_sparse_t *, ecs_size_t, uint64_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size == 0 || size == (*sparse).size) {
        ecs_assert_log_(
            2 as int32_t,
            b"!size || size == sparse->size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            328 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if size == 0 || size == (*sparse).size {
        } else {
            __assert_fail(
                b"!size || size == sparse->size\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                328 as ::core::ffi::c_uint,
                b"void *flecs_sparse_ensure_fast(ecs_sparse_t *, ecs_size_t, uint64_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(ecs_vec_count(&raw mut (*sparse).dense) > 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"ecs_vec_count(&sparse->dense) > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            329 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if ecs_vec_count(&raw mut (*sparse).dense) > 0 as int32_t {
        } else {
            __assert_fail(
                b"ecs_vec_count(&sparse->dense) > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                329 as ::core::ffi::c_uint,
                b"void *flecs_sparse_ensure_fast(ecs_sparse_t *, ecs_size_t, uint64_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut index: uint32_t = id as uint32_t;
    let mut page: *mut ecs_sparse_page_t =
        flecs_sparse_get_or_create_page(sparse, (index >> 6 as ::core::ffi::c_int) as int32_t);
    let mut offset: int32_t = index as int32_t & FLECS_SPARSE_PAGE_SIZE as int32_t - 1 as int32_t;
    let mut dense: int32_t = *(*page).sparse.offset(offset as isize);
    let mut count: int32_t = (*sparse).count;
    if dense == 0 {
        (*sparse).count = count + 1 as int32_t;
        if count == ecs_vec_count(&raw mut (*sparse).dense) {
            ecs_vec_append(
                (*sparse).allocator,
                &raw mut (*sparse).dense,
                ::core::mem::size_of::<uint64_t>() as ecs_size_t,
            );
        }
        let mut dense_array: *mut uint64_t =
            ecs_vec_first(&raw mut (*sparse).dense) as *mut uint64_t;
        flecs_sparse_assign_index(page, dense_array, index as uint64_t, count);
    }
    return ((*page).data as uintptr_t)
        .wrapping_add(((*sparse).size * offset as ecs_size_t as ecs_size_t) as uintptr_t)
        as *mut ::core::ffi::c_void;
}
unsafe extern "C" fn flecs_sparse_remove_id(
    mut sparse: *mut ecs_sparse_t,
    mut size: ecs_size_t,
    mut id: uint64_t,
    mut generation: bool,
) -> bool {
    if sparse.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            359 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !sparse.is_null() {
        } else {
            __assert_fail(
                b"sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                359 as ::core::ffi::c_uint,
                b"_Bool flecs_sparse_remove_id(ecs_sparse_t *, ecs_size_t, uint64_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size == 0 || size == (*sparse).size) {
        ecs_assert_log_(
            2 as int32_t,
            b"!size || size == sparse->size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            360 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if size == 0 || size == (*sparse).size {
        } else {
            __assert_fail(
                b"!size || size == sparse->size\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                360 as ::core::ffi::c_uint,
                b"_Bool flecs_sparse_remove_id(ecs_sparse_t *, ecs_size_t, uint64_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut page: *mut ecs_sparse_page_t = flecs_sparse_get_page(
        sparse,
        (id as uint32_t >> 6 as ::core::ffi::c_int) as int32_t,
    );
    if page.is_null() || (*page).sparse.is_null() {
        return false_0 != 0;
    }
    let mut offset: int32_t = id as int32_t & FLECS_SPARSE_PAGE_SIZE as int32_t - 1 as int32_t;
    let mut dense: int32_t = *(*page).sparse.offset(offset as isize);
    if dense == 0 {
        return false_0 != 0;
    }
    if generation {
        let mut ids: *mut uint64_t = ecs_vec_first(&raw mut (*sparse).dense) as *mut uint64_t;
        if !(*ids.offset(dense as isize) == id) {
            ecs_assert_log_(
                2 as int32_t,
                b"ids[dense] == id\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                377 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if *ids.offset(dense as isize) == id {
            } else {
                __assert_fail(
                    b"ids[dense] == id\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    377 as ::core::ffi::c_uint,
                    b"_Bool flecs_sparse_remove_id(ecs_sparse_t *, ecs_size_t, uint64_t, _Bool)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        *ids.offset(dense as isize) = (id as ::core::ffi::c_ulonglong & !ECS_GENERATION_MASK
            | (0xffff as ::core::ffi::c_ulonglong
                & ((id as ::core::ffi::c_ulonglong & ECS_GENERATION_MASK)
                    >> 32 as ::core::ffi::c_int)
                    .wrapping_add(1 as ::core::ffi::c_ulonglong))
                << 32 as ::core::ffi::c_int) as uint64_t;
        if dense >= (*sparse).count {
            return false_0 != 0;
        }
    }
    if dense < (*sparse).count {
        (*sparse).count -= 1;
        let mut last: int32_t = (*sparse).count;
        if dense != last {
            flecs_sparse_swap_dense(sparse, page, dense, last);
        }
    }
    if (*sparse).size != 0 {
        memset(
            ((*page).data as uintptr_t)
                .wrapping_add(((*sparse).size * offset as ecs_size_t as ecs_size_t) as uintptr_t)
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (*sparse).size as size_t,
        );
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_remove(
    mut sparse: *mut ecs_sparse_t,
    mut size: ecs_size_t,
    mut id: uint64_t,
) -> bool {
    return flecs_sparse_remove_id(sparse, size, id, false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_remove_w_gen(
    mut sparse: *mut ecs_sparse_t,
    mut size: ecs_size_t,
    mut id: uint64_t,
) -> bool {
    return flecs_sparse_remove_id(sparse, size, id, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_get_dense(
    mut sparse: *const ecs_sparse_t,
    mut size: ecs_size_t,
    mut dense_index: int32_t,
) -> *mut ::core::ffi::c_void {
    if sparse.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            419 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !sparse.is_null() {
        } else {
            __assert_fail(
                b"sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                419 as ::core::ffi::c_uint,
                b"void *flecs_sparse_get_dense(const ecs_sparse_t *, ecs_size_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size == 0 || size == (*sparse).size) {
        ecs_assert_log_(
            2 as int32_t,
            b"!size || size == sparse->size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            420 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if size == 0 || size == (*sparse).size {
        } else {
            __assert_fail(
                b"!size || size == sparse->size\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                420 as ::core::ffi::c_uint,
                b"void *flecs_sparse_get_dense(const ecs_sparse_t *, ecs_size_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(dense_index < (*sparse).count) {
        ecs_assert_log_(
            2 as int32_t,
            b"dense_index < sparse->count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            421 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if dense_index < (*sparse).count {
        } else {
            __assert_fail(
                b"dense_index < sparse->count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                421 as ::core::ffi::c_uint,
                b"void *flecs_sparse_get_dense(const ecs_sparse_t *, ecs_size_t, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    dense_index += 1;
    let mut dense_array: *mut uint64_t = ecs_vec_first(&raw const (*sparse).dense) as *mut uint64_t;
    return flecs_sparse_get_sparse(
        sparse,
        dense_index,
        *dense_array.offset(dense_index as isize),
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_is_alive(
    mut sparse: *const ecs_sparse_t,
    mut id: uint64_t,
) -> bool {
    let mut page: *mut ecs_sparse_page_t = flecs_sparse_get_page(
        sparse,
        (id as uint32_t >> 6 as ::core::ffi::c_int) as int32_t,
    );
    if page.is_null() || (*page).sparse.is_null() {
        return false_0 != 0;
    }
    let mut offset: int32_t = id as int32_t & FLECS_SPARSE_PAGE_SIZE as int32_t - 1 as int32_t;
    let mut dense: int32_t = *(*page).sparse.offset(offset as isize);
    if dense == 0 || dense >= (*sparse).count {
        return false_0 != 0;
    }
    if !(dense == *(*page).sparse.offset(offset as isize)) {
        ecs_assert_log_(
            7 as int32_t,
            b"dense == page->sparse[offset]\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            447 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if dense == *(*page).sparse.offset(offset as isize) {
        } else {
            __assert_fail(
                b"dense == page->sparse[offset]\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                447 as ::core::ffi::c_uint,
                b"_Bool flecs_sparse_is_alive(const ecs_sparse_t *, uint64_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return true_0 != 0;
}
#[no_mangle]
#[inline(always)]
pub unsafe extern "C" fn flecs_sparse_get_w_check(
    mut sparse: *const ecs_sparse_t,
    mut size: ecs_size_t,
    mut id: uint64_t,
    mut checked: bool,
) -> *mut ::core::ffi::c_void {
    if sparse.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            457 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !sparse.is_null() {
        } else {
            __assert_fail(
                b"sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                457 as ::core::ffi::c_uint,
                b"void *flecs_sparse_get_w_check(const ecs_sparse_t *, ecs_size_t, uint64_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(size == (*sparse).size) {
        ecs_assert_log_(
            2 as int32_t,
            b"size == sparse->size\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            458 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if size == (*sparse).size {
        } else {
            __assert_fail(
                b"size == sparse->size\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                458 as ::core::ffi::c_uint,
                b"void *flecs_sparse_get_w_check(const ecs_sparse_t *, ecs_size_t, uint64_t, _Bool)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut page_index: int32_t = (id as uint32_t >> 6 as ::core::ffi::c_int) as int32_t;
    if checked as ::core::ffi::c_int != 0 && page_index >= ecs_vec_count(&raw const (*sparse).pages)
    {
        return NULL;
    }
    let mut page: *mut ecs_sparse_page_t = ecs_vec_get(
        &raw const (*sparse).pages,
        ::core::mem::size_of::<ecs_sparse_page_t>() as ecs_size_t,
        page_index,
    ) as *mut ecs_sparse_page_t;
    let mut offset: int32_t = id as int32_t & FLECS_SPARSE_PAGE_SIZE as int32_t - 1 as int32_t;
    if checked {
        if (*page).sparse.is_null() {
            return NULL;
        }
        let mut dense: int32_t = *(*page).sparse.offset(offset as isize);
        if dense == 0 || dense >= (*sparse).count {
            return NULL;
        }
    }
    return ((*page).data as uintptr_t)
        .wrapping_add((size * offset as ecs_size_t as ecs_size_t) as uintptr_t)
        as *mut ::core::ffi::c_void;
}
#[no_mangle]
#[inline(always)]
pub unsafe extern "C" fn flecs_sparse_get(
    mut sparse: *const ecs_sparse_t,
    mut size: ecs_size_t,
    mut id: uint64_t,
) -> *mut ::core::ffi::c_void {
    return flecs_sparse_get_w_check(sparse, size, id, true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_has(
    mut sparse: *const ecs_sparse_t,
    mut id: uint64_t,
) -> bool {
    if sparse.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            494 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !sparse.is_null() {
        } else {
            __assert_fail(
                b"sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                494 as ::core::ffi::c_uint,
                b"_Bool flecs_sparse_has(const ecs_sparse_t *, uint64_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut index: uint64_t = id as uint32_t as uint64_t;
    let mut page: *mut ecs_sparse_page_t = flecs_sparse_get_page(
        sparse,
        (index as uint32_t >> 6 as ::core::ffi::c_int) as int32_t,
    );
    if page.is_null() || (*page).sparse.is_null() {
        return false_0 != 0;
    }
    let mut offset: int32_t = id as int32_t & FLECS_SPARSE_PAGE_SIZE as int32_t - 1 as int32_t;
    let mut dense: int32_t = *(*page).sparse.offset(offset as isize);
    return dense != 0 && dense < (*sparse).count;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_count(mut sparse: *const ecs_sparse_t) -> int32_t {
    if sparse.is_null() || (*sparse).count == 0 {
        return 0 as int32_t;
    }
    return (*sparse).count - 1 as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_ids(mut sparse: *const ecs_sparse_t) -> *const uint64_t {
    if sparse.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"sparse != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                as *const ::core::ffi::c_char,
            521 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !sparse.is_null() {
        } else {
            __assert_fail(
                b"sparse != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                521 as ::core::ffi::c_uint,
                b"const uint64_t *flecs_sparse_ids(const ecs_sparse_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*sparse).dense.array.is_null() {
        return ((ecs_vec_first
            as unsafe extern "C" fn(*const ecs_vec_t) -> *mut ::core::ffi::c_void)(
            &raw const (*sparse).dense,
        ) as *mut uint64_t)
            .offset(1 as ::core::ffi::c_int as isize) as *mut uint64_t;
    } else {
        return ::core::ptr::null::<uint64_t>();
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_sparse_shrink(mut sparse: *mut ecs_sparse_t) {
    let mut i: int32_t = 0;
    let mut e: int32_t = 0;
    let mut max_page_index: int32_t = -(1 as int32_t);
    let mut count: int32_t = ecs_vec_count(&raw mut (*sparse).pages);
    let mut pages: *mut ecs_sparse_page_t =
        ecs_vec_first(&raw mut (*sparse).pages) as *mut ecs_sparse_page_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut page: *mut ecs_sparse_page_t = pages.offset(i as isize) as *mut ecs_sparse_page_t;
        if (*page).sparse.is_null() {
            if !(*page).data.is_null() {
                ecs_assert_log_(
                    7 as int32_t,
                    b"page->data == NULL\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    538 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if (*page).data.is_null() {
                } else {
                    __assert_fail(
                        b"page->data == ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/datastructures/sparse.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        538 as ::core::ffi::c_uint,
                        b"void flecs_sparse_shrink(ecs_sparse_t *)\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            };
        } else {
            let mut has_alive: bool = false_0 != 0;
            e = 0 as ::core::ffi::c_int as int32_t;
            while e < FLECS_SPARSE_PAGE_SIZE as int32_t {
                let mut id: uint64_t = flecs_ito_(
                    ::core::mem::size_of::<uint64_t>() as size_t,
                    flecs_signed_uint64_t__ != 0,
                    i * ((1 as int32_t) << 6 as ::core::ffi::c_int) + e < 0 as int32_t,
                    (i * ((1 as int32_t) << 6 as ::core::ffi::c_int) + e) as uint64_t,
                    b"illegal conversion from value ((i * (1 << 6)) + e) to type uint64_t\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
                if flecs_sparse_is_alive(sparse, id) {
                    has_alive = true_0 != 0;
                    break;
                } else {
                    e += 1;
                }
            }
            if !has_alive {
                flecs_sparse_page_free(sparse, page);
            } else {
                max_page_index = i;
            }
        }
        i += 1;
    }
    ecs_vec_set_count(
        (*sparse).allocator,
        &raw mut (*sparse).pages,
        ::core::mem::size_of::<ecs_sparse_page_t>() as ecs_size_t,
        max_page_index + 1 as int32_t,
    );
    ecs_vec_reclaim(
        (*sparse).allocator,
        &raw mut (*sparse).pages,
        ::core::mem::size_of::<ecs_sparse_page_t>() as ecs_size_t,
    );
    ecs_vec_set_count(
        (*sparse).allocator,
        &raw mut (*sparse).dense,
        ::core::mem::size_of::<uint64_t>() as ecs_size_t,
        (*sparse).count,
    );
    ecs_vec_reclaim(
        (*sparse).allocator,
        &raw mut (*sparse).dense,
        ::core::mem::size_of::<uint64_t>() as ecs_size_t,
    );
}

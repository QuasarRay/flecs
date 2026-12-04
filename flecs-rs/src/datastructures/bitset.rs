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
pub struct ecs_bitset_t {
    pub data: *mut uint64_t,
    pub count: int32_t,
    pub size: ecs_size_t,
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn flecs_bitset_ensure_size(mut bs: *mut ecs_bitset_t, mut size: ecs_size_t) {
    if (*bs).size == 0 {
        let mut new_size: int32_t = ((size as int32_t as int32_t - 1 as int32_t) / 64 as int32_t
            + 1 as int32_t)
            * ::core::mem::size_of::<uint64_t>() as int32_t;
        (*bs).size =
            ((size - 1 as ecs_size_t) / 64 as ecs_size_t + 1 as ecs_size_t) * 64 as ecs_size_t;
        (*bs).data = ecs_os_api.calloc_.expect("non-null function pointer")(
            new_size as ecs_size_t as ecs_size_t,
        ) as *mut uint64_t;
    } else if size > (*bs).size {
        let mut prev_size: int32_t =
            (((*bs).size as int32_t as int32_t - 1 as int32_t) / 64 as int32_t + 1 as int32_t)
                * ::core::mem::size_of::<uint64_t>() as int32_t;
        (*bs).size =
            ((size - 1 as ecs_size_t) / 64 as ecs_size_t + 1 as ecs_size_t) * 64 as ecs_size_t;
        let mut new_size_0: int32_t = ((size as int32_t as int32_t - 1 as int32_t) / 64 as int32_t
            + 1 as int32_t)
            * ::core::mem::size_of::<uint64_t>() as int32_t;
        (*bs).data = ecs_os_api.realloc_.expect("non-null function pointer")(
            (*bs).data as *mut ::core::ffi::c_void,
            new_size_0 as ecs_size_t as ecs_size_t,
        ) as *mut uint64_t;
        memset(
            ((*bs).data as uintptr_t).wrapping_add(prev_size as uintptr_t)
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            (new_size_0 - prev_size) as size_t,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_bitset_init(mut bs: *mut ecs_bitset_t) {
    (*bs).size = 0 as ::core::ffi::c_int as ecs_size_t;
    (*bs).count = 0 as ::core::ffi::c_int as int32_t;
    (*bs).data = ::core::ptr::null_mut::<uint64_t>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_bitset_ensure(mut bs: *mut ecs_bitset_t, mut count: int32_t) {
    if count > (*bs).count {
        (*bs).count = count;
        flecs_bitset_ensure_size(bs, count as ecs_size_t as ecs_size_t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_bitset_fini(mut bs: *mut ecs_bitset_t) {
    ecs_os_api.free_.expect("non-null function pointer")((*bs).data as *mut ::core::ffi::c_void);
    (*bs).data = ::core::ptr::null_mut::<uint64_t>();
    (*bs).count = 0 as ::core::ffi::c_int as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_bitset_addn(mut bs: *mut ecs_bitset_t, mut count: int32_t) {
    (*bs).count += count;
    let mut elem: int32_t = (*bs).count;
    flecs_bitset_ensure_size(bs, elem as ecs_size_t as ecs_size_t);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_bitset_set(
    mut bs: *mut ecs_bitset_t,
    mut elem: int32_t,
    mut value: bool,
) {
    if !(elem >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"elem >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                as *const ::core::ffi::c_char,
            67 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if elem >= 0 as int32_t {
        } else {
            __assert_fail(
                b"elem >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                67 as ::core::ffi::c_uint,
                b"void flecs_bitset_set(ecs_bitset_t *, int32_t, _Bool)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(elem < (*bs).count) {
        ecs_assert_log_(
            2 as int32_t,
            b"elem < bs->count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                as *const ::core::ffi::c_char,
            68 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if elem < (*bs).count {
        } else {
            __assert_fail(
                b"elem < bs->count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                68 as ::core::ffi::c_uint,
                b"void flecs_bitset_set(ecs_bitset_t *, int32_t, _Bool)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hi: uint32_t = elem as uint32_t >> 6 as ::core::ffi::c_int;
    let mut lo: uint32_t = elem as uint32_t & 0x3f as uint32_t;
    let mut v: uint64_t = *(*bs).data.offset(hi as isize);
    *(*bs).data.offset(hi as isize) =
        v & !((1 as ::core::ffi::c_int as uint64_t) << lo) | (value as uint64_t) << lo;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_bitset_get(mut bs: *const ecs_bitset_t, mut elem: int32_t) -> bool {
    if !(elem >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"elem >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                as *const ::core::ffi::c_char,
            81 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if elem >= 0 as int32_t {
        } else {
            __assert_fail(
                b"elem >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                81 as ::core::ffi::c_uint,
                b"_Bool flecs_bitset_get(const ecs_bitset_t *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(elem < (*bs).count) {
        ecs_assert_log_(
            2 as int32_t,
            b"elem < bs->count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                as *const ::core::ffi::c_char,
            82 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if elem < (*bs).count {
        } else {
            __assert_fail(
                b"elem < bs->count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                82 as ::core::ffi::c_uint,
                b"_Bool flecs_bitset_get(const ecs_bitset_t *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return *(*bs)
        .data
        .offset((elem >> 6 as ::core::ffi::c_int) as isize)
        & (1 as ::core::ffi::c_int as uint64_t) << (elem as uint64_t & 0x3f as uint64_t)
        != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_bitset_count(mut bs: *const ecs_bitset_t) -> int32_t {
    return (*bs).count;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_bitset_remove(mut bs: *mut ecs_bitset_t, mut elem: int32_t) {
    if !(elem >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"elem >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                as *const ::core::ffi::c_char,
            98 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if elem >= 0 as int32_t {
        } else {
            __assert_fail(
                b"elem >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                98 as ::core::ffi::c_uint,
                b"void flecs_bitset_remove(ecs_bitset_t *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(elem < (*bs).count) {
        ecs_assert_log_(
            2 as int32_t,
            b"elem < bs->count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                as *const ::core::ffi::c_char,
            99 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if elem < (*bs).count {
        } else {
            __assert_fail(
                b"elem < bs->count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                99 as ::core::ffi::c_uint,
                b"void flecs_bitset_remove(ecs_bitset_t *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut last: int32_t = (*bs).count - 1 as int32_t;
    let mut last_value: bool = flecs_bitset_get(bs, last);
    flecs_bitset_set(bs, elem, last_value);
    flecs_bitset_set(bs, last, 0 as ::core::ffi::c_int != 0);
    (*bs).count -= 1;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_bitset_swap(
    mut bs: *mut ecs_bitset_t,
    mut elem_a: int32_t,
    mut elem_b: int32_t,
) {
    if !(elem_a >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"elem_a >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                as *const ::core::ffi::c_char,
            114 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if elem_a >= 0 as int32_t {
        } else {
            __assert_fail(
                b"elem_a >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                114 as ::core::ffi::c_uint,
                b"void flecs_bitset_swap(ecs_bitset_t *, int32_t, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(elem_b >= 0 as int32_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"elem_b >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                as *const ::core::ffi::c_char,
            115 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if elem_b >= 0 as int32_t {
        } else {
            __assert_fail(
                b"elem_b >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                115 as ::core::ffi::c_uint,
                b"void flecs_bitset_swap(ecs_bitset_t *, int32_t, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(elem_a < (*bs).count) {
        ecs_assert_log_(
            2 as int32_t,
            b"elem_a < bs->count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                as *const ::core::ffi::c_char,
            116 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if elem_a < (*bs).count {
        } else {
            __assert_fail(
                b"elem_a < bs->count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                116 as ::core::ffi::c_uint,
                b"void flecs_bitset_swap(ecs_bitset_t *, int32_t, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(elem_b < (*bs).count) {
        ecs_assert_log_(
            2 as int32_t,
            b"elem_b < bs->count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                as *const ::core::ffi::c_char,
            117 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if elem_b < (*bs).count {
        } else {
            __assert_fail(
                b"elem_b < bs->count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/bitset.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                117 as ::core::ffi::c_uint,
                b"void flecs_bitset_swap(ecs_bitset_t *, int32_t, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut a: bool = flecs_bitset_get(bs, elem_a);
    let mut b: bool = flecs_bitset_get(bs, elem_b);
    flecs_bitset_set(bs, elem_a, b);
    flecs_bitset_set(bs, elem_b, a);
}

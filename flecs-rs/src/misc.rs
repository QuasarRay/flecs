extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn tolower(__c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn vsnprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        __arg: ::core::ffi::VaList,
    ) -> ::core::ffi::c_int;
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
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strerror(err: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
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
pub type size_t = usize;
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
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type uint32_t = __uint32_t;
pub type uint64_t = __uint64_t;
pub type uintptr_t = usize;
pub type ecs_flags32_t = uint32_t;
pub type ecs_size_t = int32_t;
pub type ecs_id_t = uint64_t;
pub type ecs_entity_t = ecs_id_t;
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
pub union C2RustUnnamed_0 {
    pub u: uint64_t,
    pub s: int64_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const INT8_MIN: ::core::ffi::c_int = -(128 as ::core::ffi::c_int);
pub const INT16_MIN: ::core::ffi::c_int = -(32767 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int;
pub const INT32_MIN: ::core::ffi::c_int =
    -(2147483647 as ::core::ffi::c_int) - 1 as ::core::ffi::c_int;
pub const INT64_MIN: ::core::ffi::c_long =
    -(9223372036854775807 as ::core::ffi::c_long) - 1 as ::core::ffi::c_long;
pub const INT8_MAX: ::core::ffi::c_int = 127 as ::core::ffi::c_int;
pub const INT16_MAX: ::core::ffi::c_int = 32767 as ::core::ffi::c_int;
pub const INT32_MAX: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
pub const UINT8_MAX: ::core::ffi::c_int = 255 as ::core::ffi::c_int;
pub const UINT16_MAX: ::core::ffi::c_int = 65535 as ::core::ffi::c_int;
pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;
pub const UINT64_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
static mut flecs_s_min: [int64_t; 9] = [
    0,
    INT8_MIN as int64_t,
    INT16_MIN as int64_t,
    0,
    INT32_MIN as int64_t,
    0,
    0,
    0,
    INT64_MIN,
];
static mut flecs_s_max: [int64_t; 9] = [
    0,
    INT8_MAX as int64_t,
    INT16_MAX as int64_t,
    0,
    INT32_MAX as int64_t,
    0,
    0,
    0,
    INT64_MAX,
];
static mut flecs_u_max: [uint64_t; 9] = [
    0,
    UINT8_MAX as uint64_t,
    UINT16_MAX as uint64_t,
    0,
    UINT32_MAX as uint64_t,
    0,
    0,
    0,
    UINT64_MAX,
];
#[no_mangle]
pub unsafe extern "C" fn flecs_ito_(
    mut size: size_t,
    mut is_signed: bool,
    mut lt_zero: bool,
    mut u: uint64_t,
    mut err: *const ::core::ffi::c_char,
) -> uint64_t {
    let mut v: C2RustUnnamed_0 = ::core::mem::transmute::<_, C2RustUnnamed_0>(
        [0u8; ::core::mem::size_of::<C2RustUnnamed_0>()],
    );
    v.u = u;
    if is_signed {
        if !(v.s >= flecs_s_min[size as usize]) {
            ecs_assert_log_(
                11 as int32_t,
                b"v.s >= flecs_s_min[size]\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/misc.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                34 as int32_t,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                err,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if v.s >= flecs_s_min[size as usize] {
            } else {
                __assert_fail(
                    b"v.s >= flecs_s_min[size]\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/misc.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    34 as ::core::ffi::c_uint,
                    b"uint64_t flecs_ito_(size_t, _Bool, _Bool, uint64_t, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(v.s <= flecs_s_max[size as usize]) {
            ecs_assert_log_(
                11 as int32_t,
                b"v.s <= flecs_s_max[size]\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/misc.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                35 as int32_t,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                err,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if v.s <= flecs_s_max[size as usize] {
            } else {
                __assert_fail(
                    b"v.s <= flecs_s_max[size]\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/misc.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    35 as ::core::ffi::c_uint,
                    b"uint64_t flecs_ito_(size_t, _Bool, _Bool, uint64_t, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    } else {
        if !(lt_zero as ::core::ffi::c_int == 0 as ::core::ffi::c_int) {
            ecs_assert_log_(
                11 as int32_t,
                b"lt_zero == false\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/misc.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                37 as int32_t,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                err,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if lt_zero as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
            } else {
                __assert_fail(
                    b"lt_zero == 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/misc.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    37 as ::core::ffi::c_uint,
                    b"uint64_t flecs_ito_(size_t, _Bool, _Bool, uint64_t, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(u <= flecs_u_max[size as usize]) {
            ecs_assert_log_(
                11 as int32_t,
                b"u <= flecs_u_max[size]\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/misc.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                38 as int32_t,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                err,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_2: {
            if u <= flecs_u_max[size as usize] {
            } else {
                __assert_fail(
                    b"u <= flecs_u_max[size]\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/misc.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    38 as ::core::ffi::c_uint,
                    b"uint64_t flecs_ito_(size_t, _Bool, _Bool, uint64_t, const char *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    return u;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_next_pow_of_2(mut n: int32_t) -> int32_t {
    n -= 1;
    n |= n >> 1 as ::core::ffi::c_int;
    n |= n >> 2 as ::core::ffi::c_int;
    n |= n >> 4 as ::core::ffi::c_int;
    n |= n >> 8 as ::core::ffi::c_int;
    n |= n >> 16 as ::core::ffi::c_int;
    n += 1;
    return n;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_time_to_double(mut t: ecs_time_t) -> ::core::ffi::c_double {
    let mut result: ::core::ffi::c_double = 0.;
    result = t.sec as ::core::ffi::c_double;
    return result
        + t.nanosec as ::core::ffi::c_double
            / 1000000000 as ::core::ffi::c_int as ::core::ffi::c_double;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_time_sub(mut t1: ecs_time_t, mut t2: ecs_time_t) -> ecs_time_t {
    let mut result: ecs_time_t = ecs_time_t { sec: 0, nanosec: 0 };
    if t1.nanosec >= t2.nanosec {
        result.nanosec = t1.nanosec.wrapping_sub(t2.nanosec);
        result.sec = t1.sec.wrapping_sub(t2.sec);
    } else {
        result.nanosec = t1
            .nanosec
            .wrapping_sub(t2.nanosec)
            .wrapping_add(1000000000 as uint32_t);
        result.sec = t1.sec.wrapping_sub(t2.sec).wrapping_sub(1 as uint32_t);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_sleepf(mut t: ::core::ffi::c_double) {
    if t > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        let mut sec: ::core::ffi::c_int = t as ::core::ffi::c_int;
        let mut nsec: ::core::ffi::c_int = ((t - sec as ::core::ffi::c_double)
            * 1000000000 as ::core::ffi::c_int as ::core::ffi::c_double)
            as ::core::ffi::c_int;
        ecs_os_api.sleep_.expect("non-null function pointer")(sec as int32_t, nsec as int32_t);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_time_measure(mut start: *mut ecs_time_t) -> ::core::ffi::c_double {
    let mut stop: ecs_time_t = ecs_time_t { sec: 0, nanosec: 0 };
    let mut temp: ecs_time_t = ecs_time_t { sec: 0, nanosec: 0 };
    ecs_os_api.get_time_.expect("non-null function pointer")(&raw mut stop);
    temp = stop;
    stop = ecs_time_sub(stop, *start);
    *start = temp;
    return ecs_time_to_double(stop);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_memdup(
    mut src: *const ::core::ffi::c_void,
    mut size: ecs_size_t,
) -> *mut ::core::ffi::c_void {
    if src.is_null() {
        return NULL;
    }
    let mut dst: *mut ::core::ffi::c_void =
        ecs_os_api.malloc_.expect("non-null function pointer")(size);
    if dst.is_null() {
        ecs_assert_log_(
            4 as int32_t,
            b"dst != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/misc.c\0" as *const u8
                as *const ::core::ffi::c_char,
            115 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !dst.is_null() {
        } else {
            __assert_fail(
                b"dst != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/misc.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                115 as ::core::ffi::c_uint,
                b"void *ecs_os_memdup(const void *, ecs_size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    memcpy(dst, src, size as size_t);
    return dst;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_entity_compare(
    mut e1: ecs_entity_t,
    mut ptr1: *const ::core::ffi::c_void,
    mut e2: ecs_entity_t,
    mut ptr2: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return (e1 > e2) as ::core::ffi::c_int - (e1 < e2) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_id_qsort_cmp(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut id_a: ecs_id_t = *(a as *const ecs_id_t);
    let mut id_b: ecs_id_t = *(b as *const ecs_id_t);
    return (id_a > id_b) as ::core::ffi::c_int - (id_a < id_b) as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_vasprintf(
    mut fmt: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) -> *mut ::core::ffi::c_char {
    let mut size: ecs_size_t = 0 as ecs_size_t;
    let mut result: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut tmpa: ::core::ffi::VaListImpl;
    tmpa = args.clone();
    size = vsnprintf(result, 0 as size_t, fmt, tmpa.as_va_list()) as ecs_size_t;
    if (size as int32_t) < 0 as int32_t {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    result = ecs_os_api.malloc_.expect("non-null function pointer")(size + 1 as ecs_size_t)
        as *mut ::core::ffi::c_char;
    if result.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    vsnprintf(
        result,
        (size + 1 as ecs_size_t) as size_t,
        fmt,
        args.as_va_list(),
    );
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_asprintf(
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) -> *mut ::core::ffi::c_char {
    let mut args_0: ::core::ffi::VaListImpl;
    args_0 = args.clone();
    let mut result: *mut ::core::ffi::c_char = flecs_vasprintf(fmt, args_0.as_va_list());
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_strstr_i(
    mut str: *const ::core::ffi::c_char,
    mut match_0: *const ::core::ffi::c_char,
) -> bool {
    if *match_0.offset(0 as ::core::ffi::c_int as isize) == 0 {
        return true_0 != 0;
    }
    while *str != 0 {
        let mut n: *const ::core::ffi::c_char = str;
        let mut m: *const ::core::ffi::c_char = match_0;
        while *n as ::core::ffi::c_int != 0
            && *m as ::core::ffi::c_int != 0
            && tolower(*n as ::core::ffi::c_uchar as ::core::ffi::c_int)
                == tolower(*m as ::core::ffi::c_uchar as ::core::ffi::c_int)
        {
            n = n.offset(1);
            m = m.offset(1);
        }
        if *m == 0 {
            return true_0 != 0;
        }
        str = str.offset(1);
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_to_snake_case(
    mut str: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut upper_count: int32_t = 0 as int32_t;
    let mut len: int32_t = 1 as int32_t;
    let mut ptr: *const ::core::ffi::c_char = str;
    let mut ch: ::core::ffi::c_char = 0;
    let mut out: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut out_ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    ptr = str.offset(1 as ::core::ffi::c_int as isize) as *const ::core::ffi::c_char;
    loop {
        ch = *ptr;
        if !(ch != 0) {
            break;
        }
        if *(*__ctype_b_loc()).offset(ch as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & _ISupper as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
        {
            upper_count += 1;
        }
        len += 1;
        ptr = ptr.offset(1);
    }
    out_ptr = ecs_os_api.malloc_.expect("non-null function pointer")(
        ::core::mem::size_of::<::core::ffi::c_char>() as ecs_size_t
            * (len as ecs_size_t as ecs_size_t
                + upper_count as ecs_size_t as ecs_size_t
                + 1 as ecs_size_t),
    ) as *mut ::core::ffi::c_char;
    out = out_ptr;
    ptr = str;
    loop {
        ch = *ptr;
        if !(ch != 0) {
            break;
        }
        if *(*__ctype_b_loc()).offset(ch as ::core::ffi::c_int as isize) as ::core::ffi::c_int
            & _ISupper as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
        {
            if ptr != str
                && *out_ptr.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                    != '_' as i32
            {
                *out_ptr.offset(0 as ::core::ffi::c_int as isize) =
                    '_' as i32 as ::core::ffi::c_char;
                out_ptr = out_ptr.offset(1);
            }
            *out_ptr.offset(0 as ::core::ffi::c_int as isize) =
                tolower(ch as ::core::ffi::c_int) as ::core::ffi::c_char;
            out_ptr = out_ptr.offset(1);
        } else {
            *out_ptr.offset(0 as ::core::ffi::c_int as isize) = ch;
            out_ptr = out_ptr.offset(1);
        }
        ptr = ptr.offset(1);
    }
    *out_ptr.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
    return out;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_load_from_file(
    mut filename: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut file: *mut FILE = ecs_os_api.fopen_.expect("non-null function pointer")(
        filename,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if file.is_null() {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/misc.c\0" as *const u8
                as *const ::core::ffi::c_char,
            240 as int32_t,
            b"%s (%s)\0" as *const u8 as *const ::core::ffi::c_char,
            ecs_os_strerror(*__errno_location()),
            filename,
        );
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut size: int32_t = 0 as int32_t;
    let mut cap: int32_t = 4096 as int32_t;
    let mut content: *mut ::core::ffi::c_char =
        ecs_os_api.malloc_.expect("non-null function pointer")(
            cap as ecs_size_t as ecs_size_t + 1 as ecs_size_t,
        ) as *mut ::core::ffi::c_char;
    let mut read: size_t = 0;
    loop {
        read = ecs_os_api.fread_.expect("non-null function pointer")(
            content.offset(size as isize) as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
            1 as size_t,
            flecs_ito_(
                ::core::mem::size_of::<size_t>() as size_t,
                0 as ::core::ffi::c_int != 0,
                cap - size < 0 as int32_t,
                (cap - size) as uint64_t,
                b"illegal conversion from value ((cap - size)) to type size_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as size_t,
            file,
        );
        if !(read != 0) {
            break;
        }
        size += flecs_ito_(
            ::core::mem::size_of::<int32_t>() as size_t,
            flecs_signed_int32_t__ != 0,
            false_0 != 0,
            read as uint64_t,
            b"illegal conversion from value (read) to type int32_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as int32_t;
        if size == cap {
            cap = (cap as ::core::ffi::c_int * 2 as ::core::ffi::c_int) as int32_t;
            content = ecs_os_api.realloc_.expect("non-null function pointer")(
                content as *mut ::core::ffi::c_void,
                cap as ecs_size_t as ecs_size_t + 1 as ecs_size_t,
            ) as *mut ::core::ffi::c_char;
        }
    }
    *content.offset(size as isize) = '\0' as i32 as ::core::ffi::c_char;
    ecs_os_api.fclose_.expect("non-null function pointer")(file);
    return content;
}
static mut flecs_errstr_bufs: [[::core::ffi::c_char; 256]; 6] = [[0; 256]; 6];
unsafe extern "C" fn flecs_errstr_intern(
    mut buf: int32_t,
    mut str: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    strncpy(
        &raw mut *(&raw mut flecs_errstr_bufs as *mut [::core::ffi::c_char; 256])
            .offset(buf as isize) as *mut ::core::ffi::c_char,
        str,
        (256 as ::core::ffi::c_int - 1 as ::core::ffi::c_int) as size_t,
    );
    ecs_os_api.free_.expect("non-null function pointer")(str as *mut ::core::ffi::c_void);
    return &raw mut *(&raw mut flecs_errstr_bufs as *mut [::core::ffi::c_char; 256])
        .offset(buf as isize) as *mut ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_errstr(
    mut str: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    return flecs_errstr_intern(0 as int32_t, str);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_errstr_1(
    mut str: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    return flecs_errstr_intern(1 as int32_t, str);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_errstr_2(
    mut str: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    return flecs_errstr_intern(2 as int32_t, str);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_errstr_3(
    mut str: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    return flecs_errstr_intern(3 as int32_t, str);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_errstr_4(
    mut str: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    return flecs_errstr_intern(4 as int32_t, str);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_errstr_5(
    mut str: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    return flecs_errstr_intern(5 as int32_t, str);
}

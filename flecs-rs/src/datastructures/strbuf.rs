extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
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
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn abort() -> !;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_memdup(src: *const ::core::ffi::c_void, size: ecs_size_t)
        -> *mut ::core::ffi::c_void;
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
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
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
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const INT32_MAX: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const INT64_MAX: ::core::ffi::c_long = 9223372036854775807 as ::core::ffi::c_long;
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
pub const ECS_STRBUF_SMALL_STRING_SIZE: ::core::ffi::c_int = 512 as ::core::ffi::c_int;
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const EXP_THRESHOLD: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const INT64_MAX_F: ::core::ffi::c_double = INT64_MAX as ::core::ffi::c_double;
unsafe extern "C" fn flecs_strbuf_itoa(
    mut buf: *mut ::core::ffi::c_char,
    mut v: int64_t,
) -> *mut ::core::ffi::c_char {
    let mut ptr: *mut ::core::ffi::c_char = buf;
    let mut p1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut c: ::core::ffi::c_char = 0;
    let mut uv: uint64_t = 0;
    if v < 0 as int64_t {
        *ptr.offset(0 as ::core::ffi::c_int as isize) = '-' as i32 as ::core::ffi::c_char;
        ptr = ptr.offset(1);
        uv = (0 as ::core::ffi::c_int as uint64_t).wrapping_sub(v as uint64_t);
    } else {
        uv = v as uint64_t;
    }
    if uv == 0 {
        let fresh0 = ptr;
        ptr = ptr.offset(1);
        *fresh0 = '0' as i32 as ::core::ffi::c_char;
    } else {
        let mut p: *mut ::core::ffi::c_char = ptr;
        while uv != 0 {
            let mut vdiv: uint64_t = uv.wrapping_div(10 as uint64_t);
            let mut vmod: uint64_t = uv.wrapping_sub(vdiv.wrapping_mul(10 as uint64_t));
            *p.offset(0 as ::core::ffi::c_int as isize) = ('0' as i32
                + vmod as ::core::ffi::c_char as ::core::ffi::c_int)
                as ::core::ffi::c_char;
            p = p.offset(1);
            uv = vdiv;
        }
        p1 = p;
        while p > ptr {
            p = p.offset(-1);
            c = *p;
            *p = *ptr;
            let fresh1 = ptr;
            ptr = ptr.offset(1);
            *fresh1 = c;
        }
        ptr = p1;
    }
    return ptr;
}
unsafe extern "C" fn flecs_strbuf_ftoa(
    mut out: *mut ecs_strbuf_t,
    mut f: ::core::ffi::c_double,
    mut nan_delim: ::core::ffi::c_char,
) {
    let mut buf: [::core::ffi::c_char; 64] = [0; 64];
    let mut ptr: *mut ::core::ffi::c_char = &raw mut buf as *mut ::core::ffi::c_char;
    let mut c: ::core::ffi::c_char = 0;
    let mut intPart: int64_t = 0;
    let mut exp: int64_t = 0 as int64_t;
    let mut nan: bool = f.is_nan() as i32 != 0;
    if nan as ::core::ffi::c_int != 0
        || if f.is_infinite() {
            if f.is_sign_positive() {
                1
            } else {
                -1
            }
        } else {
            0
        } != 0
    {
        if nan_delim != 0 {
            ecs_strbuf_appendch(out, nan_delim);
        }
        ecs_strbuf_appendstrn(
            out,
            if nan as ::core::ffi::c_int != 0 {
                b"NaN\0" as *const u8 as *const ::core::ffi::c_char
            } else {
                b"Inf\0" as *const u8 as *const ::core::ffi::c_char
            },
            3 as int32_t,
        );
        if nan_delim != 0 {
            ecs_strbuf_appendch(out, nan_delim);
        }
        return;
    }
    if f < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        f = -f;
        let fresh2 = ptr;
        ptr = ptr.offset(1);
        *fresh2 = '-' as i32 as ::core::ffi::c_char;
    }
    f += 0.00000000005f64;
    while f >= INT64_MAX_F {
        f /= (1000 as ::core::ffi::c_int * 1000 as ::core::ffi::c_int * 1000 as ::core::ffi::c_int)
            as ::core::ffi::c_double;
        exp += 9 as int64_t;
    }
    intPart = f as int64_t;
    f -= intPart as ::core::ffi::c_double;
    ptr = flecs_strbuf_itoa(ptr, intPart);
    let fresh3 = ptr;
    ptr = ptr.offset(1);
    *fresh3 = '.' as i32 as ::core::ffi::c_char;
    let mut i: int32_t = 0 as int32_t;
    while i < 10 as int32_t {
        f *= 10.0f64;
        c = f as ::core::ffi::c_char;
        let fresh4 = ptr;
        ptr = ptr.offset(1);
        *fresh4 = ('0' as i32 + c as ::core::ffi::c_int) as ::core::ffi::c_char;
        f -= c as ::core::ffi::c_int as ::core::ffi::c_double;
        i += 1;
    }
    *ptr = 0 as ::core::ffi::c_char;
    while ptr.offset(-(1 as ::core::ffi::c_int) as isize) as *mut ::core::ffi::c_char
        != &raw mut buf as *mut ::core::ffi::c_char
        && *ptr.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int == '0' as i32
    {
        *ptr.offset(-(1 as ::core::ffi::c_int) as isize) = '\0' as i32 as ::core::ffi::c_char;
        ptr = ptr.offset(-1);
    }
    if ptr != &raw mut buf as *mut ::core::ffi::c_char
        && *ptr.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int == '.' as i32
    {
        *ptr.offset(-(1 as ::core::ffi::c_int) as isize) = '\0' as i32 as ::core::ffi::c_char;
        ptr = ptr.offset(-1);
    }
    let mut cur: *mut ::core::ffi::c_char = ptr;
    while cur.offset(-(1 as ::core::ffi::c_int) as isize) as *mut ::core::ffi::c_char
        != &raw mut buf as *mut ::core::ffi::c_char
        && *cur.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int == '0' as i32
    {
        cur = cur.offset(-1);
    }
    if exp != 0
        || ptr.offset_from(cur) as ::core::ffi::c_long > EXP_THRESHOLD as ::core::ffi::c_long
    {
        *cur.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
        exp = (exp as ::core::ffi::c_long + ptr.offset_from(cur) as ::core::ffi::c_long) as int64_t;
        ptr = cur;
    }
    if exp != 0 {
        let mut p1: *mut ::core::ffi::c_char = (&raw mut buf as *mut ::core::ffi::c_char)
            .offset(1 as ::core::ffi::c_int as isize)
            as *mut ::core::ffi::c_char;
        if nan_delim != 0 {
            memmove(
                (&raw mut buf as *mut ::core::ffi::c_char).offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
                &raw mut buf as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                (1 as ::core::ffi::c_long
                    + ptr.offset_from(&raw mut buf as *mut ::core::ffi::c_char)
                        as ::core::ffi::c_long) as size_t,
            );
            buf[0 as ::core::ffi::c_int as usize] = nan_delim;
            p1 = p1.offset(1);
        }
        c = *p1.offset(0 as ::core::ffi::c_int as isize);
        if c != 0 {
            *p1.offset(0 as ::core::ffi::c_int as isize) = '.' as i32 as ::core::ffi::c_char;
            loop {
                p1 = p1.offset(1);
                let mut t: ::core::ffi::c_char = *p1.offset(0 as ::core::ffi::c_int as isize);
                if t as ::core::ffi::c_int == '.' as i32 {
                    exp += 1;
                    p1 = p1.offset(-1);
                    break;
                } else {
                    *p1.offset(0 as ::core::ffi::c_int as isize) = c;
                    c = t;
                    exp += 1;
                    if !(c != 0) {
                        break;
                    }
                }
            }
            ptr = p1.offset(1 as ::core::ffi::c_int as isize);
        } else {
            ptr = p1;
        }
        *ptr.offset(0 as ::core::ffi::c_int as isize) = 'e' as i32 as ::core::ffi::c_char;
        ptr = flecs_strbuf_itoa(ptr.offset(1 as ::core::ffi::c_int as isize), exp);
        if nan_delim != 0 {
            *ptr.offset(0 as ::core::ffi::c_int as isize) = nan_delim;
            ptr = ptr.offset(1);
        }
        *ptr.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
    }
    ecs_strbuf_appendstrn(
        out,
        &raw mut buf as *mut ::core::ffi::c_char,
        ptr.offset_from(&raw mut buf as *mut ::core::ffi::c_char) as ::core::ffi::c_long as int32_t,
    );
}
unsafe extern "C" fn flecs_strbuf_grow(mut b: *mut ecs_strbuf_t) {
    if (*b).content.is_null() {
        (*b).content = &raw mut (*b).small_string as *mut ::core::ffi::c_char;
        (*b).size = ECS_STRBUF_SMALL_STRING_SIZE as ecs_size_t;
    } else {
        let mut size: int64_t = (*b).size as int64_t * 2 as int64_t;
        if size < 16 as int64_t {
            size = 16 as int64_t;
        }
        if size > INT32_MAX as int64_t {
            size = INT32_MAX as int64_t;
        }
        if size <= (*b).size as int64_t {
            ecs_abort_(
                4 as int32_t,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                210 as int32_t,
                b"string buffer cannot grow past %d bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
                (*b).size,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
            abort();
        }
        let mut content: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
        if (*b).content == &raw mut (*b).small_string as *mut ::core::ffi::c_char {
            content = ecs_os_api.malloc_.expect("non-null function pointer")(
                ::core::mem::size_of::<::core::ffi::c_char>() as ecs_size_t * size as ecs_size_t,
            ) as *mut ::core::ffi::c_char;
            if !content.is_null() {
                memcpy(
                    content as *mut ::core::ffi::c_void,
                    &raw mut (*b).small_string as *mut ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    (*b).length as size_t,
                );
            }
        } else {
            content = ecs_os_api.realloc_.expect("non-null function pointer")(
                (*b).content as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_char>() as ecs_size_t * size as ecs_size_t,
            ) as *mut ::core::ffi::c_char;
        }
        if content.is_null() {
            ecs_abort_(
                4 as int32_t,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                225 as int32_t,
                b"string buffer: failed to allocate %d bytes\0" as *const u8
                    as *const ::core::ffi::c_char,
                size as ecs_size_t,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
            abort();
        }
        (*b).content = content;
        (*b).size = size as ecs_size_t;
    };
}
unsafe extern "C" fn flecs_strbuf_ptr(mut b: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char {
    if (*b).content.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"b->content != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            236 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !(*b).content.is_null() {
        } else {
            __assert_fail(
                b"b->content != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                236 as ::core::ffi::c_uint,
                b"char *flecs_strbuf_ptr(ecs_strbuf_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*b).content.offset((*b).length as isize) as *mut ::core::ffi::c_char;
}
unsafe extern "C" fn flecs_strbuf_vappend(
    mut b: *mut ecs_strbuf_t,
    mut str: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) {
    let mut arg_cpy: ::core::ffi::VaListImpl;
    if str.is_null() {
        return;
    }
    let mut mem_left: int32_t = (*b).size as int32_t as int32_t - (*b).length as int32_t as int32_t;
    let mut mem_required: int32_t = 0;
    arg_cpy = args.clone();
    if !(*b).content.is_null() {
        mem_required = vsnprintf(
            flecs_strbuf_ptr(b),
            flecs_ito_(
                ::core::mem::size_of::<size_t>() as size_t,
                0 as ::core::ffi::c_int != 0,
                mem_left < 0 as int32_t,
                mem_left as uint64_t,
                b"illegal conversion from value ((mem_left)) to type size_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as size_t,
            str,
            args.as_va_list(),
        ) as int32_t;
    } else {
        mem_required = vsnprintf(
            ::core::ptr::null_mut::<::core::ffi::c_char>(),
            0 as ::core::ffi::c_int as size_t,
            str,
            args.as_va_list(),
        ) as int32_t;
        mem_left = 0 as ::core::ffi::c_int as int32_t;
    }
    if !(mem_required != -(1 as int32_t)) {
        ecs_assert_log_(
            7 as int32_t,
            b"mem_required != -1\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            269 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if mem_required != -(1 as int32_t) {
        } else {
            __assert_fail(
                b"mem_required != -1\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                269 as ::core::ffi::c_uint,
                b"void flecs_strbuf_vappend(ecs_strbuf_t *, const char *, struct __va_list_tag *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if mem_required + 1 as int32_t >= mem_left {
        while mem_required + 1 as int32_t >= mem_left {
            flecs_strbuf_grow(b);
            mem_left = ((*b).size - (*b).length) as int32_t;
        }
        vsnprintf(
            flecs_strbuf_ptr(b),
            flecs_ito_(
                ::core::mem::size_of::<size_t>() as size_t,
                0 as ::core::ffi::c_int != 0,
                (mem_required + 1 as int32_t) < 0 as int32_t,
                (mem_required + 1 as int32_t) as uint64_t,
                b"illegal conversion from value ((mem_required + 1)) to type size_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as size_t,
            str,
            arg_cpy.as_va_list(),
        );
    }
    (*b).length += mem_required;
}
unsafe extern "C" fn flecs_strbuf_appendstr(
    mut b: *mut ecs_strbuf_t,
    mut str: *const ::core::ffi::c_char,
    mut n: ::core::ffi::c_int,
) {
    let mut mem_left: int32_t = (*b).size as int32_t as int32_t - (*b).length as int32_t as int32_t;
    while n as int32_t >= mem_left {
        flecs_strbuf_grow(b);
        mem_left = ((*b).size - (*b).length) as int32_t;
    }
    memcpy(
        flecs_strbuf_ptr(b) as *mut ::core::ffi::c_void,
        str as *const ::core::ffi::c_void,
        n as size_t,
    );
    (*b).length = ((*b).length as ::core::ffi::c_int + n) as ecs_size_t;
}
unsafe extern "C" fn flecs_strbuf_appendch(mut b: *mut ecs_strbuf_t, mut ch: ::core::ffi::c_char) {
    if (*b).size == (*b).length {
        flecs_strbuf_grow(b);
    }
    *flecs_strbuf_ptr(b).offset(0 as ::core::ffi::c_int as isize) = ch;
    (*b).length += 1;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_vappend(
    mut b: *mut ecs_strbuf_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            317 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                317 as ::core::ffi::c_uint,
                b"void ecs_strbuf_vappend(ecs_strbuf_t *, const char *, struct __va_list_tag *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if fmt.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"fmt != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            318 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !fmt.is_null() {
        } else {
            __assert_fail(
                b"fmt != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                318 as ::core::ffi::c_uint,
                b"void ecs_strbuf_vappend(ecs_strbuf_t *, const char *, struct __va_list_tag *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_strbuf_vappend(b, fmt, args.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_append(
    mut b: *mut ecs_strbuf_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            327 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                327 as ::core::ffi::c_uint,
                b"void ecs_strbuf_append(ecs_strbuf_t *, const char *, ...)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if fmt.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"fmt != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            328 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !fmt.is_null() {
        } else {
            __assert_fail(
                b"fmt != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                328 as ::core::ffi::c_uint,
                b"void ecs_strbuf_append(ecs_strbuf_t *, const char *, ...)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut args_0: ::core::ffi::VaListImpl;
    args_0 = args.clone();
    flecs_strbuf_vappend(b, fmt, args_0.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_appendstrn(
    mut b: *mut ecs_strbuf_t,
    mut str: *const ::core::ffi::c_char,
    mut len: int32_t,
) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            341 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                341 as ::core::ffi::c_uint,
                b"void ecs_strbuf_appendstrn(ecs_strbuf_t *, const char *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if str.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"str != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            342 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !str.is_null() {
        } else {
            __assert_fail(
                b"str != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                342 as ::core::ffi::c_uint,
                b"void ecs_strbuf_appendstrn(ecs_strbuf_t *, const char *, int32_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_strbuf_appendstr(b, str, len as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_appendch(
    mut b: *mut ecs_strbuf_t,
    mut ch: ::core::ffi::c_char,
) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            350 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                350 as ::core::ffi::c_uint,
                b"void ecs_strbuf_appendch(ecs_strbuf_t *, char)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_strbuf_appendch(b, ch);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_appendint(mut b: *mut ecs_strbuf_t, mut v: int64_t) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            358 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                358 as ::core::ffi::c_uint,
                b"void ecs_strbuf_appendint(ecs_strbuf_t *, int64_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut numbuf: [::core::ffi::c_char; 32] = [0; 32];
    let mut ptr: *mut ::core::ffi::c_char =
        flecs_strbuf_itoa(&raw mut numbuf as *mut ::core::ffi::c_char, v);
    ecs_strbuf_appendstrn(
        b,
        &raw mut numbuf as *mut ::core::ffi::c_char,
        flecs_ito_(
            ::core::mem::size_of::<int32_t>() as size_t,
            flecs_signed_int32_t__ != 0,
            (ptr.offset_from(&raw mut numbuf as *mut ::core::ffi::c_char) as ::core::ffi::c_long)
                < 0 as ::core::ffi::c_long,
            ptr.offset_from(&raw mut numbuf as *mut ::core::ffi::c_char) as ::core::ffi::c_long
                as uint64_t,
            b"illegal conversion from value (ptr - numbuf) to type int32_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as int32_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_appendflt(
    mut b: *mut ecs_strbuf_t,
    mut flt: ::core::ffi::c_double,
    mut nan_delim: ::core::ffi::c_char,
) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            369 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                369 as ::core::ffi::c_uint,
                b"void ecs_strbuf_appendflt(ecs_strbuf_t *, double, char)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_strbuf_ftoa(b, flt, nan_delim);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_appendbool(mut buffer: *mut ecs_strbuf_t, mut v: bool) {
    if buffer.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"buffer != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            377 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !buffer.is_null() {
        } else {
            __assert_fail(
                b"buffer != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                377 as ::core::ffi::c_uint,
                b"void ecs_strbuf_appendbool(ecs_strbuf_t *, _Bool)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if v {
        ecs_strbuf_appendstrn(
            buffer,
            b"true\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize).wrapping_sub(1 as usize)
                as int32_t,
        );
    } else {
        ecs_strbuf_appendstrn(
            buffer,
            b"false\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 6]>() as usize).wrapping_sub(1 as usize)
                as int32_t,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_appendstr(
    mut b: *mut ecs_strbuf_t,
    mut str: *const ::core::ffi::c_char,
) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            389 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                389 as ::core::ffi::c_uint,
                b"void ecs_strbuf_appendstr(ecs_strbuf_t *, const char *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if str.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"str != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            390 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !str.is_null() {
        } else {
            __assert_fail(
                b"str != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                390 as ::core::ffi::c_uint,
                b"void ecs_strbuf_appendstr(ecs_strbuf_t *, const char *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_strbuf_appendstr(b, str, strlen(str) as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_mergebuff(
    mut b: *mut ecs_strbuf_t,
    mut src: *mut ecs_strbuf_t,
) {
    if !(*src).content.is_null() && (*src).length != 0 {
        flecs_strbuf_appendstr(b, (*src).content, (*src).length as ::core::ffi::c_int);
    }
    ecs_strbuf_reset(src);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_get(mut b: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            408 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                408 as ::core::ffi::c_uint,
                b"char *ecs_strbuf_get(ecs_strbuf_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: *mut ::core::ffi::c_char = (*b).content;
    if result.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    ecs_strbuf_appendch(b, '\0' as i32 as ::core::ffi::c_char);
    result = (*b).content;
    if result == &raw mut (*b).small_string as *mut ::core::ffi::c_char {
        result = ecs_os_memdup(
            result as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_char>() as ecs_size_t * (*b).length,
        ) as *mut ::core::ffi::c_char;
    }
    (*b).length = 0 as ::core::ffi::c_int as ecs_size_t;
    (*b).content = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*b).size = 0 as ::core::ffi::c_int as ecs_size_t;
    (*b).list_sp = 0 as ::core::ffi::c_int as int32_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_get_small(
    mut b: *mut ecs_strbuf_t,
) -> *mut ::core::ffi::c_char {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            436 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                436 as ::core::ffi::c_uint,
                b"char *ecs_strbuf_get_small(ecs_strbuf_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: *mut ::core::ffi::c_char = (*b).content;
    *result.offset((*b).length as isize) = '\0' as i32 as ::core::ffi::c_char;
    (*b).length = 0 as ::core::ffi::c_int as ecs_size_t;
    (*b).content = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*b).size = 0 as ::core::ffi::c_int as ecs_size_t;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_reset(mut b: *mut ecs_strbuf_t) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            448 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                448 as ::core::ffi::c_uint,
                b"void ecs_strbuf_reset(ecs_strbuf_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*b).content.is_null()
        && (*b).content != &raw mut (*b).small_string as *mut ::core::ffi::c_char
    {
        ecs_os_api.free_.expect("non-null function pointer")(
            (*b).content as *mut ::core::ffi::c_void,
        );
    }
    *b = ECS_STRBUF_INIT;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_list_push(
    mut b: *mut ecs_strbuf_t,
    mut list_open: *const ::core::ffi::c_char,
    mut separator: *const ::core::ffi::c_char,
) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            461 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                461 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_push(ecs_strbuf_t *, const char *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if list_open.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"list_open != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            462 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !list_open.is_null() {
        } else {
            __assert_fail(
                b"list_open != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                462 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_push(ecs_strbuf_t *, const char *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if separator.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"separator != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            463 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !separator.is_null() {
        } else {
            __assert_fail(
                b"separator != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                463 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_push(ecs_strbuf_t *, const char *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*b).list_sp >= 0 as int32_t) {
        ecs_assert_log_(
            1 as int32_t,
            b"b->list_sp >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            465 as int32_t,
            b"strbuf list is corrupt\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*b).list_sp >= 0 as int32_t {
        } else {
            __assert_fail(
                b"b->list_sp >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                465 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_push(ecs_strbuf_t *, const char *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*b).list_sp += 1;
    if !((*b).list_sp < 32 as int32_t) {
        ecs_assert_log_(
            1 as int32_t,
            b"b->list_sp < ECS_STRBUF_MAX_LIST_DEPTH\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            468 as int32_t,
            b"max depth for strbuf list stack exceeded\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if (*b).list_sp < 32 as int32_t {
        } else {
            __assert_fail(
                b"b->list_sp < (32)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                468 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_push(ecs_strbuf_t *, const char *, const char *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*b).list_stack[(*b).list_sp as usize].count = 0 as ::core::ffi::c_int as int32_t;
    (*b).list_stack[(*b).list_sp as usize].separator = separator;
    if !list_open.is_null() {
        let mut ch: ::core::ffi::c_char = *list_open.offset(0 as ::core::ffi::c_int as isize);
        if ch as ::core::ffi::c_int != 0 && *list_open.offset(1 as ::core::ffi::c_int as isize) == 0
        {
            ecs_strbuf_appendch(b, ch);
        } else {
            ecs_strbuf_appendstr(b, list_open);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_list_pop(
    mut b: *mut ecs_strbuf_t,
    mut list_close: *const ::core::ffi::c_char,
) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            487 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                487 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_pop(ecs_strbuf_t *, const char *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if list_close.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"list_close != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            488 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !list_close.is_null() {
        } else {
            __assert_fail(
                b"list_close != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                488 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_pop(ecs_strbuf_t *, const char *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*b).list_sp > 0 as int32_t) {
        ecs_assert_log_(
            1 as int32_t,
            b"b->list_sp > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            490 as int32_t,
            b"pop called more often than push for strbuf list\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*b).list_sp > 0 as int32_t {
        } else {
            __assert_fail(
                b"b->list_sp > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                490 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_pop(ecs_strbuf_t *, const char *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*b).list_sp -= 1;
    if !list_close.is_null() {
        let mut ch: ::core::ffi::c_char = *list_close.offset(0 as ::core::ffi::c_int as isize);
        if ch as ::core::ffi::c_int != 0
            && *list_close.offset(1 as ::core::ffi::c_int as isize) == 0
        {
            ecs_strbuf_appendch(b, *list_close.offset(0 as ::core::ffi::c_int as isize));
        } else {
            ecs_strbuf_appendstr(b, list_close);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_list_next(mut b: *mut ecs_strbuf_t) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            507 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                507 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_next(ecs_strbuf_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut list_sp: int32_t = (*b).list_sp;
    if (*b).list_stack[list_sp as usize].count != 0 as int32_t {
        let mut sep: *const ::core::ffi::c_char = (*b).list_stack[list_sp as usize].separator;
        if !sep.is_null() && *sep.offset(1 as ::core::ffi::c_int as isize) == 0 {
            ecs_strbuf_appendch(b, *sep.offset(0 as ::core::ffi::c_int as isize));
        } else {
            ecs_strbuf_appendstr(b, sep);
        }
    }
    (*b).list_stack[list_sp as usize].count += 1;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_list_appendch(
    mut b: *mut ecs_strbuf_t,
    mut ch: ::core::ffi::c_char,
) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            526 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                526 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_appendch(ecs_strbuf_t *, char)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_strbuf_list_next(b);
    flecs_strbuf_appendch(b, ch);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_list_append(
    mut b: *mut ecs_strbuf_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            536 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                536 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_append(ecs_strbuf_t *, const char *, ...)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if fmt.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"fmt != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            537 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !fmt.is_null() {
        } else {
            __assert_fail(
                b"fmt != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                537 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_append(ecs_strbuf_t *, const char *, ...)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_strbuf_list_next(b);
    let mut args_0: ::core::ffi::VaListImpl;
    args_0 = args.clone();
    flecs_strbuf_vappend(b, fmt, args_0.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_list_appendstr(
    mut b: *mut ecs_strbuf_t,
    mut str: *const ::core::ffi::c_char,
) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            551 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                551 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_appendstr(ecs_strbuf_t *, const char *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if str.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"str != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            552 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !str.is_null() {
        } else {
            __assert_fail(
                b"str != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                552 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_appendstr(ecs_strbuf_t *, const char *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_strbuf_list_next(b);
    ecs_strbuf_appendstr(b, str);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_list_appendstrn(
    mut b: *mut ecs_strbuf_t,
    mut str: *const ::core::ffi::c_char,
    mut n: int32_t,
) {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            563 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                563 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_appendstrn(ecs_strbuf_t *, const char *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if str.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"str != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            564 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !str.is_null() {
        } else {
            __assert_fail(
                b"str != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                564 as ::core::ffi::c_uint,
                b"void ecs_strbuf_list_appendstrn(ecs_strbuf_t *, const char *, int32_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_strbuf_list_next(b);
    ecs_strbuf_appendstrn(b, str, n);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strbuf_written(mut b: *const ecs_strbuf_t) -> int32_t {
    if b.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"b != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                as *const ::core::ffi::c_char,
            573 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !b.is_null() {
        } else {
            __assert_fail(
                b"b != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/strbuf.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                573 as ::core::ffi::c_uint,
                b"int32_t ecs_strbuf_written(const ecs_strbuf_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*b).length as int32_t as int32_t;
}

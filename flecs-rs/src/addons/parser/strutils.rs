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
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_parser_error_(
        name: *const ::core::ffi::c_char,
        expr: *const ::core::ffi::c_char,
        column: int64_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
}
pub type size_t = usize;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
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
pub const _ISspace: C2RustUnnamed = 8192;
pub const _ISdigit: C2RustUnnamed = 2048;
pub type C2RustUnnamed = ::core::ffi::c_uint;
pub const _ISalnum: C2RustUnnamed = 8;
pub const _ISpunct: C2RustUnnamed = 4;
pub const _IScntrl: C2RustUnnamed = 2;
pub const _ISblank: C2RustUnnamed = 1;
pub const _ISgraph: C2RustUnnamed = 32768;
pub const _ISprint: C2RustUnnamed = 16384;
pub const _ISxdigit: C2RustUnnamed = 4096;
pub const _ISalpha: C2RustUnnamed = 1024;
pub const _ISlower: C2RustUnnamed = 512;
pub const _ISupper: C2RustUnnamed = 256;
pub const __ASSERT_FUNCTION: [::core::ffi::c_char; 64] = unsafe {
    ::core::mem::transmute::<[u8; 64], [::core::ffi::c_char; 64]>(
        *b"ecs_size_t flecs_stresc(char *, ecs_size_t, char, const char *)\0",
    )
};
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[no_mangle]
pub unsafe extern "C" fn flecs_chresc(
    mut out: *mut ::core::ffi::c_char,
    mut in_0: ::core::ffi::c_char,
    mut delimiter: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut bptr: *mut ::core::ffi::c_char = out;
    match in_0 as ::core::ffi::c_int {
        7 => {
            let fresh0 = bptr;
            bptr = bptr.offset(1);
            *fresh0 = '\\' as i32 as ::core::ffi::c_char;
            *bptr = 'a' as i32 as ::core::ffi::c_char;
        }
        8 => {
            let fresh1 = bptr;
            bptr = bptr.offset(1);
            *fresh1 = '\\' as i32 as ::core::ffi::c_char;
            *bptr = 'b' as i32 as ::core::ffi::c_char;
        }
        12 => {
            let fresh2 = bptr;
            bptr = bptr.offset(1);
            *fresh2 = '\\' as i32 as ::core::ffi::c_char;
            *bptr = 'f' as i32 as ::core::ffi::c_char;
        }
        10 => {
            let fresh3 = bptr;
            bptr = bptr.offset(1);
            *fresh3 = '\\' as i32 as ::core::ffi::c_char;
            *bptr = 'n' as i32 as ::core::ffi::c_char;
        }
        13 => {
            let fresh4 = bptr;
            bptr = bptr.offset(1);
            *fresh4 = '\\' as i32 as ::core::ffi::c_char;
            *bptr = 'r' as i32 as ::core::ffi::c_char;
        }
        9 => {
            let fresh5 = bptr;
            bptr = bptr.offset(1);
            *fresh5 = '\\' as i32 as ::core::ffi::c_char;
            *bptr = 't' as i32 as ::core::ffi::c_char;
        }
        11 => {
            let fresh6 = bptr;
            bptr = bptr.offset(1);
            *fresh6 = '\\' as i32 as ::core::ffi::c_char;
            *bptr = 'v' as i32 as ::core::ffi::c_char;
        }
        92 => {
            let fresh7 = bptr;
            bptr = bptr.offset(1);
            *fresh7 = '\\' as i32 as ::core::ffi::c_char;
            *bptr = '\\' as i32 as ::core::ffi::c_char;
        }
        27 => {
            *bptr = '[' as i32 as ::core::ffi::c_char;
        }
        _ => {
            if in_0 as ::core::ffi::c_int == delimiter as ::core::ffi::c_int {
                let fresh8 = bptr;
                bptr = bptr.offset(1);
                *fresh8 = '\\' as i32 as ::core::ffi::c_char;
                *bptr = delimiter;
            } else {
                *bptr = in_0;
            }
        }
    }
    bptr = bptr.offset(1);
    *bptr = '\0' as i32 as ::core::ffi::c_char;
    return bptr;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_chrparse(
    mut in_0: *const ::core::ffi::c_char,
    mut out: *mut ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut result: *const ::core::ffi::c_char = in_0.offset(1 as ::core::ffi::c_int as isize);
    let mut ch: ::core::ffi::c_char = 0;
    if *in_0.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '\\' as i32 {
        result = result.offset(1);
        match *in_0.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int {
            97 => {
                ch = '\u{7}' as i32 as ::core::ffi::c_char;
            }
            98 => {
                ch = '\u{8}' as i32 as ::core::ffi::c_char;
            }
            102 => {
                ch = '\u{c}' as i32 as ::core::ffi::c_char;
            }
            110 => {
                ch = '\n' as i32 as ::core::ffi::c_char;
            }
            114 => {
                ch = '\r' as i32 as ::core::ffi::c_char;
            }
            116 => {
                ch = '\t' as i32 as ::core::ffi::c_char;
            }
            118 => {
                ch = '\u{b}' as i32 as ::core::ffi::c_char;
            }
            92 => {
                ch = '\\' as i32 as ::core::ffi::c_char;
            }
            34 => {
                ch = '"' as i32 as ::core::ffi::c_char;
            }
            96 => {
                ch = '`' as i32 as ::core::ffi::c_char;
            }
            48 => {
                ch = '\0' as i32 as ::core::ffi::c_char;
            }
            32 => {
                ch = ' ' as i32 as ::core::ffi::c_char;
            }
            36 => {
                ch = '$' as i32 as ::core::ffi::c_char;
            }
            _ => return ::core::ptr::null::<::core::ffi::c_char>(),
        }
    } else {
        ch = *in_0.offset(0 as ::core::ffi::c_int as isize);
    }
    if !out.is_null() {
        *out = ch;
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_stresc(
    mut out: *mut ::core::ffi::c_char,
    mut n: ecs_size_t,
    mut delimiter: ::core::ffi::c_char,
    mut in_0: *const ::core::ffi::c_char,
) -> ecs_size_t {
    let mut ptr: *const ::core::ffi::c_char = in_0;
    let mut ch: ::core::ffi::c_char = 0;
    let mut bptr: *mut ::core::ffi::c_char = out;
    let mut buff: [::core::ffi::c_char; 3] = [0; 3];
    let mut written: ecs_size_t = 0 as ecs_size_t;
    loop {
        let fresh9 = ptr;
        ptr = ptr.offset(1);
        ch = *fresh9;
        if !(ch != 0) {
            break;
        }
        written += flecs_chresc(&raw mut buff as *mut ::core::ffi::c_char, ch, delimiter)
            .offset_from(&raw mut buff as *mut ::core::ffi::c_char)
            as ::core::ffi::c_long as ecs_size_t;
        if !(written <= n) {
            continue;
        }
        if out.is_null() {
            ecs_assert_log_(
                2 as int32_t,
                b"out != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/parser/strutils.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                151 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !out.is_null() {
            } else {
                __assert_fail(
                    b"out != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/parser/strutils.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    151 as ::core::ffi::c_uint,
                    __ASSERT_FUNCTION.as_ptr(),
                );
            }
        };
        let fresh10 = bptr;
        bptr = bptr.offset(1);
        *fresh10 = buff[0 as ::core::ffi::c_int as usize];
        ch = buff[1 as ::core::ffi::c_int as usize];
        if ch != 0 {
            *bptr = ch;
            bptr = bptr.offset(1);
        }
    }
    if !bptr.is_null() {
        while written < n {
            *bptr = '\0' as i32 as ::core::ffi::c_char;
            bptr = bptr.offset(1);
            written += 1;
        }
    }
    return written;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_astresc(
    mut delimiter: ::core::ffi::c_char,
    mut in_0: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    if in_0.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut len: ecs_size_t = flecs_stresc(
        ::core::ptr::null_mut::<::core::ffi::c_char>(),
        0 as ecs_size_t,
        delimiter,
        in_0,
    );
    let mut out: *mut ::core::ffi::c_char = ecs_os_api.malloc_.expect("non-null function pointer")(
        ::core::mem::size_of::<::core::ffi::c_char>() as ecs_size_t * (len + 1 as ecs_size_t),
    ) as *mut ::core::ffi::c_char;
    flecs_stresc(out, len, delimiter, in_0);
    *out.offset(len as isize) = '\0' as i32 as ::core::ffi::c_char;
    return out;
}
unsafe extern "C" fn flecs_parse_is_e(mut e: ::core::ffi::c_char) -> bool {
    return e as ::core::ffi::c_int == 'e' as i32 || e as ::core::ffi::c_int == 'E' as i32;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_parse_digit(
    mut ptr: *const ::core::ffi::c_char,
    mut token: *mut ::core::ffi::c_char,
    mut token_size: int32_t,
) -> *const ::core::ffi::c_char {
    let mut tptr: *mut ::core::ffi::c_char = token;
    let mut ch: ::core::ffi::c_char = *ptr.offset(0 as ::core::ffi::c_int as isize);
    if *(*__ctype_b_loc()).offset(ch as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        == 0
        && ch as ::core::ffi::c_int != '-' as i32
    {
        ecs_parser_error_(
            ::core::ptr::null::<::core::ffi::c_char>(),
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as int64_t,
            b"invalid start of number '%s'\0" as *const u8 as *const ::core::ffi::c_char,
            ptr,
        );
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    *tptr.offset(0 as ::core::ffi::c_int as isize) = ch;
    tptr = tptr.offset(1);
    ptr = ptr.offset(1);
    loop {
        ch = *ptr;
        if !(ch != 0) {
            break;
        }
        if *(*__ctype_b_loc()).offset(ch as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            == 0
            && ch as ::core::ffi::c_int != '.' as i32
            && !flecs_parse_is_e(ch)
        {
            if ch as ::core::ffi::c_int != '-' as i32
                || !flecs_parse_is_e(*ptr.offset(-(1 as ::core::ffi::c_int) as isize))
            {
                break;
            }
        }
        if tptr.offset_from(token) as ::core::ffi::c_long
            >= (token_size - 1 as int32_t) as ::core::ffi::c_long
        {
            ecs_parser_error_(
                ::core::ptr::null::<::core::ffi::c_char>(),
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as int64_t,
                b"number too long\0" as *const u8 as *const ::core::ffi::c_char,
            );
            return ::core::ptr::null::<::core::ffi::c_char>();
        }
        *tptr.offset(0 as ::core::ffi::c_int as isize) = ch;
        tptr = tptr.offset(1);
        ptr = ptr.offset(1);
    }
    *tptr.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
    return ptr;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_parse_ws_eol(
    mut ptr: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    while *(*__ctype_b_loc()).offset(*ptr as ::core::ffi::c_uchar as ::core::ffi::c_int as isize)
        as ::core::ffi::c_int
        & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
        != 0
    {
        ptr = ptr.offset(1);
    }
    return ptr;
}

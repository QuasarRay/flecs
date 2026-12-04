extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    static mut stdout: *mut FILE;
    fn remove(__filename: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fputs(__s: *const ::core::ffi::c_char, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn __assert_fail(
        __assertion: *const ::core::ffi::c_char,
        __file: *const ::core::ffi::c_char,
        __line: ::core::ffi::c_uint,
        __function: *const ::core::ffi::c_char,
    ) -> !;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strerror(__errnum: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abort() -> !;
    fn ecs_strbuf_appendstr(buffer: *mut ecs_strbuf_t, str: *const ::core::ffi::c_char);
    fn ecs_strbuf_appendstrn(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
        n: int32_t,
    );
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn ecs_set_os_api_impl();
    fn time(__timer: *mut time_t) -> time_t;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn mkdir(__path: *const ::core::ffi::c_char, __mode: __mode_t) -> ::core::ffi::c_int;
    fn rmdir(__path: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn backtrace(
        __array: *mut *mut ::core::ffi::c_void,
        __size: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn backtrace_symbols(
        __array: *const *mut ::core::ffi::c_void,
        __size: ::core::ffi::c_int,
    ) -> *mut *mut ::core::ffi::c_char;
}
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __mode_t = ::core::ffi::c_uint;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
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
pub type time_t = __time_t;
pub const EcsOsApiHighResolutionTimer: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 0 as ::core::ffi::c_int;
pub const EcsOsApiLogWithColors: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_int;
pub const EcsOsApiLogWithTimeStamp: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int;
pub const EcsOsApiLogWithTimeDelta: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 3 as ::core::ffi::c_int;
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const ECS_RED: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"\x1B[0;31m\0") };
pub const ECS_YELLOW: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"\x1B[0;33m\0") };
pub const ECS_MAGENTA: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"\x1B[0;35m\0") };
pub const ECS_GREY: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"\x1B[0;37m\0") };
pub const ECS_NORMAL: [::core::ffi::c_char; 8] =
    unsafe { ::core::mem::transmute::<[u8; 8], [::core::ffi::c_char; 8]>(*b"\x1B[0;49m\0") };
pub const EEXIST: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
static mut ecs_os_api_initialized: bool = false_0 != 0;
static mut ecs_os_api_initializing: bool = false_0 != 0;
static mut ecs_os_api_init_count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub static mut ecs_os_api: ecs_os_api_t = ecs_os_api_t {
    init_: None,
    fini_: None,
    malloc_: None,
    realloc_: None,
    calloc_: None,
    free_: None,
    strdup_: None,
    thread_new_: None,
    thread_join_: None,
    thread_self_: None,
    task_new_: None,
    task_join_: None,
    ainc_: None,
    adec_: None,
    lainc_: None,
    ladec_: None,
    mutex_new_: None,
    mutex_free_: None,
    mutex_lock_: None,
    mutex_unlock_: None,
    cond_new_: None,
    cond_free_: None,
    cond_signal_: None,
    cond_broadcast_: None,
    cond_wait_: None,
    sleep_: None,
    now_: None,
    get_time_: None,
    log_: None,
    abort_: None,
    dlopen_: None,
    dlproc_: None,
    dlclose_: None,
    module_to_dl_: None,
    module_to_etc_: None,
    fopen_: None,
    fclose_: None,
    fread_: None,
    fwrite_: None,
    mkdir_: None,
    rmdir_: None,
    remove_: None,
    perf_trace_push_: None,
    perf_trace_pop_: None,
    log_level_: -(1 as int32_t),
    log_indent_: 0,
    log_last_error_: 0,
    log_last_timestamp_: 0,
    flags_: EcsOsApiHighResolutionTimer as ecs_flags32_t | EcsOsApiLogWithColors as ecs_flags32_t,
    log_out_: ::core::ptr::null::<::core::ffi::c_void>() as *mut ::core::ffi::c_void,
};
#[no_mangle]
pub static mut ecs_os_api_malloc_count: int64_t = 0 as int64_t;
#[no_mangle]
pub static mut ecs_os_api_realloc_count: int64_t = 0 as int64_t;
#[no_mangle]
pub static mut ecs_os_api_calloc_count: int64_t = 0 as int64_t;
#[no_mangle]
pub static mut ecs_os_api_free_count: int64_t = 0 as int64_t;
#[no_mangle]
pub unsafe extern "C" fn ecs_os_set_api(mut os_api: *mut ecs_os_api_t) {
    if !ecs_os_api_initialized {
        ecs_os_api = *os_api;
        ecs_os_api_initialized = true_0 != 0;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_get_api() -> ecs_os_api_t {
    return ecs_os_api;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_init() {
    if !ecs_os_api_initialized {
        ecs_os_set_api_defaults();
    }
    let fresh0 = ecs_os_api_init_count;
    ecs_os_api_init_count = ecs_os_api_init_count + 1;
    if fresh0 == 0 {
        if ecs_os_api.init_.is_some() {
            ecs_os_api.init_.expect("non-null function pointer")();
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_fini() {
    ecs_os_api_init_count -= 1;
    if ecs_os_api_init_count == 0 {
        if ecs_os_api.fini_.is_some() {
            ecs_os_api.fini_.expect("non-null function pointer")();
        }
    }
}
pub const ECS_BT_BUF_SIZE: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn flecs_dump_backtrace(mut stream: *mut ::core::ffi::c_void) {
    let mut nptrs: ::core::ffi::c_int = 0;
    let mut buffer: [*mut ::core::ffi::c_void; 100] =
        [::core::ptr::null_mut::<::core::ffi::c_void>(); 100];
    let mut strings: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    nptrs = backtrace(
        &raw mut buffer as *mut *mut ::core::ffi::c_void,
        ECS_BT_BUF_SIZE,
    );
    strings = backtrace_symbols(&raw mut buffer as *mut *mut ::core::ffi::c_void, nptrs);
    if strings.is_null() {
        return;
    }
    let mut j: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    while j < nptrs {
        fprintf(
            stream as *mut FILE,
            b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
            *strings.offset(j as isize),
        );
        j += 1;
    }
    free(strings as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn flecs_log_msg(
    mut level: int32_t,
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut msg: *const ::core::ffi::c_char,
) {
    let mut stream: *mut FILE = ecs_os_api.log_out_ as *mut FILE;
    if stream.is_null() {
        stream = stdout;
    }
    let mut use_colors: bool = ecs_os_api.flags_ & EcsOsApiLogWithColors as ecs_flags32_t != 0;
    let mut timestamp: bool = ecs_os_api.flags_ & EcsOsApiLogWithTimeStamp as ecs_flags32_t != 0;
    let mut deltatime: bool = ecs_os_api.flags_ & EcsOsApiLogWithTimeDelta as ecs_flags32_t != 0;
    let mut now: time_t = 0 as time_t;
    if deltatime {
        now = time(::core::ptr::null_mut::<time_t>());
        let mut delta: int64_t = 0 as int64_t;
        if ecs_os_api.log_last_timestamp_ != 0 {
            delta = now as int64_t - ecs_os_api.log_last_timestamp_;
        }
        ecs_os_api.log_last_timestamp_ = now as int64_t;
        if delta != 0 {
            if delta < 10 as int64_t {
                fputs(b" \0" as *const u8 as *const ::core::ffi::c_char, stream);
            }
            if delta < 100 as int64_t {
                fputs(b" \0" as *const u8 as *const ::core::ffi::c_char, stream);
            }
            let mut time_buf: [::core::ffi::c_char; 20] = [0; 20];
            snprintf(
                &raw mut time_buf as *mut ::core::ffi::c_char,
                20 as ::core::ffi::c_int as size_t,
                b"%u\0" as *const u8 as *const ::core::ffi::c_char,
                delta as uint32_t,
            );
            fputs(b"+\0" as *const u8 as *const ::core::ffi::c_char, stream);
            fputs(&raw mut time_buf as *mut ::core::ffi::c_char, stream);
            fputs(b" \0" as *const u8 as *const ::core::ffi::c_char, stream);
        } else {
            fputs(
                b"     \0" as *const u8 as *const ::core::ffi::c_char,
                stream,
            );
        }
    }
    if timestamp {
        if now == 0 {
            now = time(::core::ptr::null_mut::<time_t>());
        }
        let mut time_buf_0: [::core::ffi::c_char; 20] = [0; 20];
        snprintf(
            &raw mut time_buf_0 as *mut ::core::ffi::c_char,
            20 as ::core::ffi::c_int as size_t,
            b"%u\0" as *const u8 as *const ::core::ffi::c_char,
            now as uint32_t,
        );
        fputs(&raw mut time_buf_0 as *mut ::core::ffi::c_char, stream);
        fputs(b" \0" as *const u8 as *const ::core::ffi::c_char, stream);
    }
    if level >= 4 as int32_t {
        if use_colors {
            fputs(ECS_NORMAL.as_ptr(), stream);
        }
        fputs(b"jrnl\0" as *const u8 as *const ::core::ffi::c_char, stream);
    } else if level >= 0 as int32_t {
        if level == 0 as int32_t {
            if use_colors {
                fputs(ECS_MAGENTA.as_ptr(), stream);
            }
        } else if use_colors {
            fputs(ECS_GREY.as_ptr(), stream);
        }
        fputs(b"info\0" as *const u8 as *const ::core::ffi::c_char, stream);
    } else if level == -(2 as int32_t) {
        if use_colors {
            fputs(ECS_YELLOW.as_ptr(), stream);
        }
        fputs(
            b"warning\0" as *const u8 as *const ::core::ffi::c_char,
            stream,
        );
    } else if level == -(3 as int32_t) {
        if use_colors {
            fputs(ECS_RED.as_ptr(), stream);
        }
        fputs(
            b"error\0" as *const u8 as *const ::core::ffi::c_char,
            stream,
        );
    } else if level == -(4 as int32_t) {
        if use_colors {
            fputs(ECS_RED.as_ptr(), stream);
        }
        fputs(
            b"fatal\0" as *const u8 as *const ::core::ffi::c_char,
            stream,
        );
    }
    if use_colors {
        fputs(ECS_NORMAL.as_ptr(), stream);
    }
    fputs(b": \0" as *const u8 as *const ::core::ffi::c_char, stream);
    if level >= 0 as int32_t {
        if ecs_os_api.log_indent_ != 0 {
            let mut indent: [::core::ffi::c_char; 32] = [0; 32];
            let mut i: ::core::ffi::c_int = 0;
            let mut indent_count: ::core::ffi::c_int = ecs_os_api.log_indent_ as ::core::ffi::c_int;
            if indent_count > 15 as ::core::ffi::c_int {
                indent_count = 15 as ::core::ffi::c_int;
            }
            i = 0 as ::core::ffi::c_int;
            while i < indent_count {
                indent[(i * 2 as ::core::ffi::c_int) as usize] = '|' as i32 as ::core::ffi::c_char;
                indent[(i * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as usize] =
                    ' ' as i32 as ::core::ffi::c_char;
                i += 1;
            }
            if ecs_os_api.log_indent_ != indent_count as int32_t {
                indent[(i * 2 as ::core::ffi::c_int - 2 as ::core::ffi::c_int) as usize] =
                    '+' as i32 as ::core::ffi::c_char;
            }
            indent[(i * 2 as ::core::ffi::c_int) as usize] = '\0' as i32 as ::core::ffi::c_char;
            fputs(&raw mut indent as *mut ::core::ffi::c_char, stream);
        }
    }
    if level < 0 as int32_t {
        if !file.is_null() {
            let mut file_ptr: *const ::core::ffi::c_char = strrchr(file, '/' as i32);
            if file_ptr.is_null() {
                file_ptr = strrchr(file, '\\' as i32);
            }
            if !file_ptr.is_null() {
                file = file_ptr.offset(1 as ::core::ffi::c_int as isize);
            }
            fputs(file, stream);
            fputs(b": \0" as *const u8 as *const ::core::ffi::c_char, stream);
        }
        if line != 0 {
            fprintf(
                stream,
                b"%d: \0" as *const u8 as *const ::core::ffi::c_char,
                line,
            );
        }
    }
    fputs(msg, stream);
    fputs(b"\n\0" as *const u8 as *const ::core::ffi::c_char, stream);
    if level == -(4 as int32_t) {
        flecs_dump_backtrace(stream as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_dbg(
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut msg: *const ::core::ffi::c_char,
) {
    if ecs_os_api.log_.is_some() {
        ecs_os_api.log_.expect("non-null function pointer")(1 as int32_t, file, line, msg);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_trace(
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut msg: *const ::core::ffi::c_char,
) {
    if ecs_os_api.log_.is_some() {
        ecs_os_api.log_.expect("non-null function pointer")(0 as int32_t, file, line, msg);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_warn(
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut msg: *const ::core::ffi::c_char,
) {
    if ecs_os_api.log_.is_some() {
        ecs_os_api.log_.expect("non-null function pointer")(-(2 as int32_t), file, line, msg);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_err(
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut msg: *const ::core::ffi::c_char,
) {
    if ecs_os_api.log_.is_some() {
        ecs_os_api.log_.expect("non-null function pointer")(-(3 as int32_t), file, line, msg);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_fatal(
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut msg: *const ::core::ffi::c_char,
) {
    if ecs_os_api.log_.is_some() {
        ecs_os_api.log_.expect("non-null function pointer")(-(4 as int32_t), file, line, msg);
    }
}
unsafe extern "C" fn ecs_os_gettime(mut time_0: *mut ecs_time_t) {
    if !(ecs_os_has_time() as ::core::ffi::c_int == 1 as ::core::ffi::c_int) {
        ecs_assert_log_(
            9 as int32_t,
            b"ecs_os_has_time() == true\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/os_api.c\0" as *const u8
                as *const ::core::ffi::c_char,
            335 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if ecs_os_has_time() as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
        } else {
            __assert_fail(
                b"ecs_os_has_time() == 1\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/os_api.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                335 as ::core::ffi::c_uint,
                b"void ecs_os_gettime(ecs_time_t *)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut now: uint64_t = ecs_os_api.now_.expect("non-null function pointer")();
    let mut sec: uint64_t = now.wrapping_div(1000000000 as uint64_t);
    '_c2rust_label_0: {
        if sec < 4294967295 as uint64_t {
        } else {
            __assert_fail(
                b"sec < UINT32_MAX\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/os_api.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                340 as ::core::ffi::c_uint,
                b"void ecs_os_gettime(ecs_time_t *)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    '_c2rust_label_1: {
        if now.wrapping_sub(sec.wrapping_mul(1000000000 as uint64_t)) < 4294967295 as uint64_t {
        } else {
            __assert_fail(
                b"(now - sec * 1000000000) < UINT32_MAX\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/os_api.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                341 as ::core::ffi::c_uint,
                b"void ecs_os_gettime(ecs_time_t *)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*time_0).sec = sec as uint32_t;
    (*time_0).nanosec = now.wrapping_sub(sec.wrapping_mul(1000000000 as uint64_t)) as uint32_t;
}
unsafe extern "C" fn ecs_os_api_malloc(mut size: ecs_size_t) -> *mut ::core::ffi::c_void {
    ecs_os_api_malloc_count += 1;
    if !(size > 0 as ecs_size_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"size > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/os_api.c\0" as *const u8
                as *const ::core::ffi::c_char,
            402 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if size > 0 as ecs_size_t {
        } else {
            __assert_fail(
                b"size > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/os_api.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                402 as ::core::ffi::c_uint,
                b"void *ecs_os_api_malloc(ecs_size_t)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return malloc(size as size_t);
}
unsafe extern "C" fn ecs_os_api_calloc(mut size: ecs_size_t) -> *mut ::core::ffi::c_void {
    ecs_os_api_calloc_count += 1;
    if !(size > 0 as ecs_size_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"size > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/os_api.c\0" as *const u8
                as *const ::core::ffi::c_char,
            408 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if size > 0 as ecs_size_t {
        } else {
            __assert_fail(
                b"size > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/os_api.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                408 as ::core::ffi::c_uint,
                b"void *ecs_os_api_calloc(ecs_size_t)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return calloc(1 as size_t, size as size_t);
}
unsafe extern "C" fn ecs_os_api_realloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: ecs_size_t,
) -> *mut ::core::ffi::c_void {
    if !(size > 0 as ecs_size_t) {
        ecs_assert_log_(
            2 as int32_t,
            b"size > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/os_api.c\0" as *const u8
                as *const ::core::ffi::c_char,
            413 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if size > 0 as ecs_size_t {
        } else {
            __assert_fail(
                b"size > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/os_api.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                413 as ::core::ffi::c_uint,
                b"void *ecs_os_api_realloc(void *, ecs_size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !ptr.is_null() {
        ecs_os_api_realloc_count += 1;
    } else {
        ecs_os_api_malloc_count += 1;
    }
    return realloc(ptr, size as size_t);
}
unsafe extern "C" fn ecs_os_api_free(mut ptr: *mut ::core::ffi::c_void) {
    if !ptr.is_null() {
        ecs_os_api_free_count += 1;
    }
    free(ptr);
}
unsafe extern "C" fn ecs_os_api_strdup(
    mut str: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    if !str.is_null() {
        let mut len: ::core::ffi::c_int = strlen(str) as ::core::ffi::c_int;
        let mut result: *mut ::core::ffi::c_char =
            ecs_os_api.malloc_.expect("non-null function pointer")(
                len as ecs_size_t + 1 as ecs_size_t,
            ) as *mut ::core::ffi::c_char;
        if result.is_null() {
            ecs_assert_log_(
                4 as int32_t,
                b"result != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/os_api.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                438 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if !result.is_null() {
            } else {
                __assert_fail(
                    b"result != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/os_api.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    438 as ::core::ffi::c_uint,
                    b"char *ecs_os_api_strdup(const char *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        strcpy(result, str);
        return result;
    } else {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    };
}
unsafe extern "C" fn ecs_os_api_fopen(
    mut file: *const ::core::ffi::c_char,
    mut mode: *const ::core::ffi::c_char,
) -> *mut FILE {
    return fopen(file, mode) as *mut FILE;
}
unsafe extern "C" fn ecs_os_api_fclose(mut file: *mut FILE) {
    fclose(file);
}
unsafe extern "C" fn ecs_os_api_fread(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: size_t,
    mut count: size_t,
    mut file: *mut FILE,
) -> size_t {
    return fread(ptr, size, count, file) as size_t;
}
unsafe extern "C" fn ecs_os_api_fwrite(
    mut ptr: *const ::core::ffi::c_void,
    mut size: size_t,
    mut count: size_t,
    mut file: *mut FILE,
) -> size_t {
    return fwrite(ptr, size, count, file) as size_t;
}
unsafe extern "C" fn ecs_os_api_mkdir(mut path: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = mkdir(path, 0o777 as __mode_t);
    if result != 0 && *__errno_location() == EEXIST {
        return 0 as ::core::ffi::c_int;
    }
    return result;
}
unsafe extern "C" fn ecs_os_api_rmdir(mut path: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return rmdir(path);
}
unsafe extern "C" fn ecs_os_api_remove(mut path: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    return remove(path);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_strdup_(
    mut str: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    if str.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    return ecs_os_api.strdup_.expect("non-null function pointer")(str);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_strset(
    mut str: *mut *mut ::core::ffi::c_char,
    mut value: *const ::core::ffi::c_char,
) {
    let mut old: *mut ::core::ffi::c_char = *str.offset(0 as ::core::ffi::c_int as isize);
    let ref mut fresh1 = *str.offset(0 as ::core::ffi::c_int as isize);
    *fresh1 = ecs_os_strdup_(value);
    ecs_os_api.free_.expect("non-null function pointer")(old as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_perf_trace_push_(
    mut file: *const ::core::ffi::c_char,
    mut line: size_t,
    mut name: *const ::core::ffi::c_char,
) {
    if ecs_os_api.perf_trace_push_.is_some() {
        ecs_os_api
            .perf_trace_push_
            .expect("non-null function pointer")(file, line, name);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_perf_trace_pop_(
    mut file: *const ::core::ffi::c_char,
    mut line: size_t,
    mut name: *const ::core::ffi::c_char,
) {
    if ecs_os_api.perf_trace_pop_.is_some() {
        ecs_os_api
            .perf_trace_pop_
            .expect("non-null function pointer")(file, line, name);
    }
}
unsafe extern "C" fn module_file_base(
    mut module: *const ::core::ffi::c_char,
    mut sep: ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut base: *mut ::core::ffi::c_char = ecs_os_strdup_(module);
    let mut i: ecs_size_t = 0;
    let mut len: ecs_size_t = strlen(base) as ecs_size_t;
    i = 0 as ::core::ffi::c_int as ecs_size_t;
    while i < len {
        if *base.offset(i as isize) as ::core::ffi::c_int == '.' as i32 {
            *base.offset(i as isize) = sep;
        }
        i += 1;
    }
    return base;
}
unsafe extern "C" fn ecs_os_api_module_to_dl(
    mut module: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut lib: ecs_strbuf_t = ECS_STRBUF_INIT;
    let mut file_base: *mut ::core::ffi::c_char =
        module_file_base(module, '_' as i32 as ::core::ffi::c_char);
    ecs_strbuf_appendstrn(
        &raw mut lib,
        b"lib\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize).wrapping_sub(1 as usize)
            as int32_t,
    );
    ecs_strbuf_appendstr(&raw mut lib, file_base);
    ecs_strbuf_appendstrn(
        &raw mut lib,
        b".so\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 4]>() as usize).wrapping_sub(1 as usize)
            as int32_t,
    );
    ecs_os_api.free_.expect("non-null function pointer")(file_base as *mut ::core::ffi::c_void);
    return ecs_strbuf_get(&raw mut lib);
}
unsafe extern "C" fn ecs_os_api_module_to_etc(
    mut module: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut lib: ecs_strbuf_t = ECS_STRBUF_INIT;
    let mut file_base: *mut ::core::ffi::c_char =
        module_file_base(module, '-' as i32 as ::core::ffi::c_char);
    ecs_strbuf_appendstr(&raw mut lib, file_base);
    ecs_strbuf_appendstrn(
        &raw mut lib,
        b"/etc\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 5]>() as usize).wrapping_sub(1 as usize)
            as int32_t,
    );
    ecs_os_api.free_.expect("non-null function pointer")(file_base as *mut ::core::ffi::c_void);
    return ecs_strbuf_get(&raw mut lib);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_set_api_defaults() {
    if ecs_os_api_initialized as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        return;
    }
    if ecs_os_api_initializing as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        return;
    }
    ecs_os_api_initializing = true_0 != 0;
    ecs_os_api.malloc_ =
        Some(ecs_os_api_malloc as unsafe extern "C" fn(ecs_size_t) -> *mut ::core::ffi::c_void)
            as ecs_os_api_malloc_t;
    ecs_os_api.free_ = Some(ecs_os_api_free as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ())
        as ecs_os_api_free_t;
    ecs_os_api.realloc_ = Some(
        ecs_os_api_realloc
            as unsafe extern "C" fn(
                *mut ::core::ffi::c_void,
                ecs_size_t,
            ) -> *mut ::core::ffi::c_void,
    ) as ecs_os_api_realloc_t;
    ecs_os_api.calloc_ =
        Some(ecs_os_api_calloc as unsafe extern "C" fn(ecs_size_t) -> *mut ::core::ffi::c_void)
            as ecs_os_api_calloc_t;
    ecs_os_api.strdup_ = Some(
        ecs_os_api_strdup
            as unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_char,
    ) as ecs_os_api_strdup_t;
    ecs_os_api.fopen_ = Some(
        ecs_os_api_fopen
            as unsafe extern "C" fn(
                *const ::core::ffi::c_char,
                *const ::core::ffi::c_char,
            ) -> *mut FILE,
    ) as ecs_os_api_fopen_t;
    ecs_os_api.fclose_ =
        Some(ecs_os_api_fclose as unsafe extern "C" fn(*mut FILE) -> ()) as ecs_os_api_fclose_t;
    ecs_os_api.fread_ = Some(
        ecs_os_api_fread
            as unsafe extern "C" fn(*mut ::core::ffi::c_void, size_t, size_t, *mut FILE) -> size_t,
    ) as ecs_os_api_fread_t;
    ecs_os_api.fwrite_ = Some(
        ecs_os_api_fwrite
            as unsafe extern "C" fn(
                *const ::core::ffi::c_void,
                size_t,
                size_t,
                *mut FILE,
            ) -> size_t,
    ) as ecs_os_api_fwrite_t;
    ecs_os_api.mkdir_ = Some(
        ecs_os_api_mkdir as unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int,
    ) as ecs_os_api_mkdir_t;
    ecs_os_api.rmdir_ = Some(
        ecs_os_api_rmdir as unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int,
    ) as ecs_os_api_remove_t;
    ecs_os_api.remove_ = Some(
        ecs_os_api_remove as unsafe extern "C" fn(*const ::core::ffi::c_char) -> ::core::ffi::c_int,
    ) as ecs_os_api_remove_t;
    ecs_os_api.get_time_ = Some(ecs_os_gettime as unsafe extern "C" fn(*mut ecs_time_t) -> ())
        as ecs_os_api_get_time_t;
    ecs_os_api.log_ = Some(
        flecs_log_msg
            as unsafe extern "C" fn(
                int32_t,
                *const ::core::ffi::c_char,
                int32_t,
                *const ::core::ffi::c_char,
            ) -> (),
    ) as ecs_os_api_log_t;
    if ecs_os_api.module_to_dl_.is_none() {
        ecs_os_api.module_to_dl_ = Some(
            ecs_os_api_module_to_dl
                as unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_char,
        ) as ecs_os_api_module_to_path_t;
    }
    if ecs_os_api.module_to_etc_.is_none() {
        ecs_os_api.module_to_etc_ = Some(
            ecs_os_api_module_to_etc
                as unsafe extern "C" fn(*const ::core::ffi::c_char) -> *mut ::core::ffi::c_char,
        ) as ecs_os_api_module_to_path_t;
    }
    ecs_os_api.abort_ = ::core::mem::transmute::<
        Option<unsafe extern "C" fn() -> !>,
        ecs_os_api_abort_t,
    >(Some(abort as unsafe extern "C" fn() -> !));
    ecs_set_os_api_impl();
    ecs_os_api_initialized = false_0 != 0;
    ecs_os_api_initializing = false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_has_heap() -> bool {
    return ecs_os_api.malloc_.is_some()
        && ecs_os_api.calloc_.is_some()
        && ecs_os_api.realloc_.is_some()
        && ecs_os_api.free_.is_some();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_has_threading() -> bool {
    return ecs_os_api.mutex_new_.is_some()
        && ecs_os_api.mutex_free_.is_some()
        && ecs_os_api.mutex_lock_.is_some()
        && ecs_os_api.mutex_unlock_.is_some()
        && ecs_os_api.cond_new_.is_some()
        && ecs_os_api.cond_free_.is_some()
        && ecs_os_api.cond_wait_.is_some()
        && ecs_os_api.cond_signal_.is_some()
        && ecs_os_api.cond_broadcast_.is_some()
        && ecs_os_api.thread_new_.is_some()
        && ecs_os_api.thread_join_.is_some()
        && ecs_os_api.thread_self_.is_some();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_has_task_support() -> bool {
    return ecs_os_api.mutex_new_.is_some()
        && ecs_os_api.mutex_free_.is_some()
        && ecs_os_api.mutex_lock_.is_some()
        && ecs_os_api.mutex_unlock_.is_some()
        && ecs_os_api.cond_new_.is_some()
        && ecs_os_api.cond_free_.is_some()
        && ecs_os_api.cond_wait_.is_some()
        && ecs_os_api.cond_signal_.is_some()
        && ecs_os_api.cond_broadcast_.is_some()
        && ecs_os_api.task_new_.is_some()
        && ecs_os_api.task_join_.is_some();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_has_time() -> bool {
    return ecs_os_api.get_time_.is_some()
        && ecs_os_api.sleep_.is_some()
        && ecs_os_api.now_.is_some();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_has_logging() -> bool {
    return ecs_os_api.log_.is_some();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_has_dl() -> bool {
    return ecs_os_api.dlopen_.is_some()
        && ecs_os_api.dlproc_.is_some()
        && ecs_os_api.dlclose_.is_some();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_has_modules() -> bool {
    return ecs_os_api.module_to_dl_.is_some() && ecs_os_api.module_to_etc_.is_some();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_has_dirs() -> bool {
    return ecs_os_api.mkdir_.is_some()
        && ecs_os_api.rmdir_.is_some()
        && ecs_os_api.remove_.is_some();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_os_strerror(
    mut err: ::core::ffi::c_int,
) -> *const ::core::ffi::c_char {
    return strerror(err);
}

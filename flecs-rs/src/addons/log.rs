extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    static mut stderr: *mut FILE;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn __assert_fail(
        __assertion: *const ::core::ffi::c_char,
        __file: *const ::core::ffi::c_char,
        __line: ::core::ffi::c_uint,
        __function: *const ::core::ffi::c_char,
    ) -> !;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn ecs_vec_append(
        allocator: *mut ecs_allocator_t,
        vec: *mut ecs_vec_t,
        size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn ecs_strbuf_append(buffer: *mut ecs_strbuf_t, fmt: *const ::core::ffi::c_char, ...);
    fn ecs_strbuf_vappend(
        buffer: *mut ecs_strbuf_t,
        fmt: *const ::core::ffi::c_char,
        args: ::core::ffi::VaList,
    );
    fn ecs_strbuf_appendstr(buffer: *mut ecs_strbuf_t, str: *const ::core::ffi::c_char);
    fn ecs_strbuf_appendch(buffer: *mut ecs_strbuf_t, ch: ::core::ffi::c_char);
    fn ecs_strbuf_appendstrn(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
        n: int32_t,
    );
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_warn(
        file: *const ::core::ffi::c_char,
        line: int32_t,
        msg: *const ::core::ffi::c_char,
    );
    fn ecs_os_err(file: *const ::core::ffi::c_char, line: int32_t, msg: *const ::core::ffi::c_char);
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn flecs_vasprintf(
        fmt: *const ::core::ffi::c_char,
        args: ::core::ffi::VaList,
    ) -> *mut ::core::ffi::c_char;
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
pub struct flecs_log_collect_frame_t {
    pub errors: *mut ecs_vec_t,
    pub prev_log: ecs_os_api_log_t,
    pub prev_level: ::core::ffi::c_int,
    pub prev_color: bool,
    pub capture_depth: int32_t,
    pub prev: *mut flecs_log_collect_frame_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_log_capture_frame_t {
    pub last_err: *mut ecs_strbuf_t,
    pub append_errors: bool,
    pub last_err_line: int32_t,
    pub last_err_column: int32_t,
    pub parser_err_line: int32_t,
    pub parser_err_column: int32_t,
    pub depth: int32_t,
    pub prev: *mut flecs_log_capture_frame_t,
}
pub const EcsOsApiLogWithColors: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_int;
pub const EcsOsApiLogWithTimeStamp: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int;
pub const EcsOsApiLogWithTimeDelta: ::core::ffi::c_uint =
    (1 as ::core::ffi::c_uint) << 3 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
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
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
static mut flecs_log_last_err: *mut ecs_strbuf_t =
    ::core::ptr::null::<ecs_strbuf_t>() as *mut ecs_strbuf_t;
static mut flecs_log_append_errors: bool = false_0 != 0;
static mut flecs_log_last_err_line: int32_t = 0 as int32_t;
static mut flecs_log_last_err_column: int32_t = 0 as int32_t;
static mut flecs_parser_err_line: int32_t = 0 as int32_t;
static mut flecs_parser_err_column: int32_t = 0 as int32_t;
static mut flecs_log_prev_log: ecs_os_api_log_t = None;
static mut flecs_log_prev_fatal_log: ecs_os_api_log_t = None;
static mut flecs_log_prev_color: bool = false_0 != 0;
static mut flecs_log_prev_level: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut flecs_log_capture_depth: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
static mut flecs_log_stopped_err_line: int32_t = 0 as int32_t;
static mut flecs_log_stopped_err_column: int32_t = 0 as int32_t;
static mut flecs_log_capture_frames: *mut flecs_log_capture_frame_t =
    ::core::ptr::null::<flecs_log_capture_frame_t>() as *mut flecs_log_capture_frame_t;
static mut flecs_log_collect_frames: *mut flecs_log_collect_frame_t =
    ::core::ptr::null::<flecs_log_collect_frame_t>() as *mut flecs_log_collect_frame_t;
static mut flecs_log_uncaptured_active: bool = false_0 != 0;
unsafe extern "C" fn flecs_set_prev_log(mut prev_log: ecs_os_api_log_t, mut try_0: bool) {
    flecs_log_prev_log = if try_0 as ::core::ffi::c_int != 0 {
        None
    } else {
        prev_log
    };
    flecs_log_prev_fatal_log = prev_log;
}
unsafe extern "C" fn flecs_log_capture_log(
    mut level: int32_t,
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut msg: *const ::core::ffi::c_char,
) {
    if level <= -(4 as int32_t) {
        if flecs_log_prev_fatal_log.is_some() {
            ecs_log_enable_colors(true_0 != 0);
            flecs_log_prev_fatal_log.expect("non-null function pointer")(level, file, line, msg);
            ecs_log_enable_colors(false_0 != 0);
            return;
        } else {
            fprintf(
                stderr,
                b"%s:%d: %s\0" as *const u8 as *const ::core::ffi::c_char,
                file,
                line,
                msg,
            );
        }
    }
    if level < 0 as int32_t {
        if flecs_log_prev_log.is_some() {
            ecs_log_enable_colors(true_0 != 0);
            flecs_log_prev_log.expect("non-null function pointer")(level, file, line, msg);
            ecs_log_enable_colors(false_0 != 0);
        }
    }
    if level <= -(3 as int32_t)
        && (flecs_log_last_err.is_null() || flecs_log_append_errors as ::core::ffi::c_int != 0)
    {
        if flecs_log_last_err.is_null() {
            flecs_log_last_err =
                ecs_os_api.calloc_.expect("non-null function pointer")(::core::mem::size_of::<
                    ecs_strbuf_t,
                >()
                    as ecs_size_t) as *mut ecs_strbuf_t;
        } else {
            ecs_strbuf_appendch(flecs_log_last_err, '\n' as i32 as ::core::ffi::c_char);
        }
        ecs_strbuf_appendstr(flecs_log_last_err, msg);
    }
    if flecs_log_last_err_line == 0 && level <= -(3 as int32_t) {
        flecs_log_last_err_line = flecs_parser_err_line;
        flecs_log_last_err_column = flecs_parser_err_column;
    }
}
unsafe extern "C" fn flecs_log_get_captured_log() -> *mut ::core::ffi::c_char {
    if flecs_log_last_err.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut result: *mut ::core::ffi::c_char = ecs_strbuf_get(flecs_log_last_err);
    ecs_os_api.free_.expect("non-null function pointer")(
        flecs_log_last_err as *mut ::core::ffi::c_void,
    );
    flecs_log_last_err = ::core::ptr::null_mut::<ecs_strbuf_t>();
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_log_capture_set_append(mut append: bool) -> bool {
    let mut prev: bool = flecs_log_append_errors;
    flecs_log_append_errors = append;
    return prev;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_log_start_capture(mut try_0: bool) {
    let fresh0 = flecs_log_capture_depth;
    flecs_log_capture_depth = flecs_log_capture_depth + 1;
    if fresh0 != 0 {
        return;
    }
    flecs_log_last_err_line = 0 as ::core::ffi::c_int as int32_t;
    flecs_log_last_err_column = 0 as ::core::ffi::c_int as int32_t;
    flecs_parser_err_line = 0 as ::core::ffi::c_int as int32_t;
    flecs_parser_err_column = 0 as ::core::ffi::c_int as int32_t;
    flecs_log_prev_color = ecs_log_enable_colors(false_0 != 0);
    flecs_log_prev_log = ecs_os_api.log_;
    flecs_log_prev_level = ecs_os_api.log_level_ as ::core::ffi::c_int;
    flecs_set_prev_log(ecs_os_api.log_, try_0);
    ecs_os_api.log_ = Some(
        flecs_log_capture_log
            as unsafe extern "C" fn(
                int32_t,
                *const ::core::ffi::c_char,
                int32_t,
                *const ::core::ffi::c_char,
            ) -> (),
    ) as ecs_os_api_log_t;
    ecs_os_api.log_level_ = -(1 as ::core::ffi::c_int) as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_log_stop_capture() -> *mut ::core::ffi::c_char {
    if !(flecs_log_capture_depth > 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            1 as int32_t,
            b"flecs_log_capture_depth > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                as *const ::core::ffi::c_char,
            141 as int32_t,
            b"log capture not active\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if flecs_log_capture_depth > 0 as ::core::ffi::c_int {
        } else {
            __assert_fail(
                b"flecs_log_capture_depth > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                141 as ::core::ffi::c_uint,
                b"char *ecs_log_stop_capture(void)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    flecs_log_capture_depth -= 1;
    if flecs_log_capture_depth != 0 {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    flecs_log_stopped_err_line = flecs_log_last_err_line;
    flecs_log_stopped_err_column = flecs_log_last_err_column;
    ecs_os_api.log_ = flecs_log_prev_fatal_log;
    ecs_os_api.log_level_ = flecs_log_prev_level as int32_t;
    ecs_log_enable_colors(flecs_log_prev_color);
    return flecs_log_get_captured_log();
}
unsafe extern "C" fn flecs_log_collect_log(
    mut level: int32_t,
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut msg: *const ::core::ffi::c_char,
) {
    let mut frame: *mut flecs_log_collect_frame_t = flecs_log_collect_frames;
    if frame.is_null() {
        return;
    }
    if level <= -(4 as int32_t) && (*frame).prev_log.is_some() {
        (*frame).prev_log.expect("non-null function pointer")(level, file, line, msg);
    }
    if level <= -(3 as int32_t) {
        if flecs_log_capture_depth as int32_t > (*frame).capture_depth
            && !flecs_log_uncaptured_active
        {
            return;
        }
        let ref mut fresh1 = *(ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            (*frame).errors,
            ::core::mem::size_of::<*mut ::core::ffi::c_char>() as ecs_size_t,
        ) as *mut *mut ::core::ffi::c_char)
            .offset(0 as ::core::ffi::c_int as isize);
        *fresh1 = ecs_os_strdup_(msg);
        return;
    }
    if (*frame).prev_log.is_some() && level <= (*frame).prev_level as int32_t {
        (*frame).prev_log.expect("non-null function pointer")(level, file, line, msg);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_log_start_collect_errors(mut errors: *mut ecs_vec_t) {
    if errors.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"errors != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                as *const ::core::ffi::c_char,
            188 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !errors.is_null() {
        } else {
            __assert_fail(
                b"errors != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                188 as ::core::ffi::c_uint,
                b"void ecs_log_start_collect_errors(ecs_vec_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut frame: *mut flecs_log_collect_frame_t =
        ecs_os_api.calloc_.expect("non-null function pointer")(::core::mem::size_of::<
            flecs_log_collect_frame_t,
        >() as ecs_size_t) as *mut flecs_log_collect_frame_t;
    (*frame).errors = errors;
    (*frame).prev_log = ecs_os_api.log_;
    (*frame).prev_level = ecs_os_api.log_level_ as ::core::ffi::c_int;
    (*frame).prev_color = ecs_log_enable_colors(false_0 != 0);
    (*frame).capture_depth = flecs_log_capture_depth as int32_t;
    (*frame).prev = flecs_log_collect_frames as *mut flecs_log_collect_frame_t;
    flecs_log_collect_frames = frame;
    ecs_os_api.log_ = Some(
        flecs_log_collect_log
            as unsafe extern "C" fn(
                int32_t,
                *const ::core::ffi::c_char,
                int32_t,
                *const ::core::ffi::c_char,
            ) -> (),
    ) as ecs_os_api_log_t;
    if ecs_os_api.log_level_ < -(1 as int32_t) {
        ecs_os_api.log_level_ = -(1 as ::core::ffi::c_int) as int32_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_log_stop_collect_errors() {
    let mut frame: *mut flecs_log_collect_frame_t = flecs_log_collect_frames;
    if frame.is_null() {
        ecs_assert_log_(
            1 as int32_t,
            b"frame != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                as *const ::core::ffi::c_char,
            208 as int32_t,
            b"error collection not active\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !frame.is_null() {
        } else {
            __assert_fail(
                b"frame != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                208 as ::core::ffi::c_uint,
                b"void ecs_log_stop_collect_errors(void)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*frame).capture_depth == flecs_log_capture_depth as int32_t) {
        ecs_assert_log_(
            1 as int32_t,
            b"frame->capture_depth == flecs_log_capture_depth\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                as *const ::core::ffi::c_char,
            210 as int32_t,
            b"mismatching log capture calls\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*frame).capture_depth == flecs_log_capture_depth as int32_t {
        } else {
            __assert_fail(
                b"frame->capture_depth == flecs_log_capture_depth\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                210 as ::core::ffi::c_uint,
                b"void ecs_log_stop_collect_errors(void)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_os_api.log_ = (*frame).prev_log;
    ecs_os_api.log_level_ = (*frame).prev_level as int32_t;
    ecs_log_enable_colors((*frame).prev_color);
    flecs_log_collect_frames = (*frame).prev as *mut flecs_log_collect_frame_t;
    ecs_os_api.free_.expect("non-null function pointer")(frame as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_log_capture_push(mut try_0: bool) {
    ecs_log_start_capture(try_0);
    if flecs_log_capture_depth == 1 as ::core::ffi::c_int {
        return;
    }
    let mut frame: *mut flecs_log_capture_frame_t =
        ecs_os_api.malloc_.expect("non-null function pointer")(::core::mem::size_of::<
            flecs_log_capture_frame_t,
        >() as ecs_size_t) as *mut flecs_log_capture_frame_t;
    (*frame).last_err = flecs_log_last_err;
    (*frame).append_errors = flecs_log_append_errors;
    flecs_log_append_errors = false_0 != 0;
    (*frame).last_err_line = flecs_log_last_err_line;
    (*frame).last_err_column = flecs_log_last_err_column;
    (*frame).parser_err_line = flecs_parser_err_line;
    (*frame).parser_err_column = flecs_parser_err_column;
    (*frame).depth = flecs_log_capture_depth as int32_t;
    (*frame).prev = flecs_log_capture_frames as *mut flecs_log_capture_frame_t;
    flecs_log_capture_frames = frame;
    flecs_log_last_err = ::core::ptr::null_mut::<ecs_strbuf_t>();
    flecs_log_last_err_line = 0 as ::core::ffi::c_int as int32_t;
    flecs_log_last_err_column = 0 as ::core::ffi::c_int as int32_t;
    flecs_parser_err_line = 0 as ::core::ffi::c_int as int32_t;
    flecs_parser_err_column = 0 as ::core::ffi::c_int as int32_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_log_capture_pop() -> *mut ::core::ffi::c_char {
    let mut frame: *mut flecs_log_capture_frame_t = flecs_log_capture_frames;
    if frame.is_null() || (*frame).depth != flecs_log_capture_depth as int32_t {
        return ecs_log_stop_capture();
    }
    let mut result: *mut ::core::ffi::c_char = flecs_log_get_captured_log();
    flecs_log_stopped_err_line = flecs_log_last_err_line;
    flecs_log_stopped_err_column = flecs_log_last_err_column;
    flecs_log_last_err = (*frame).last_err;
    flecs_log_append_errors = (*frame).append_errors;
    flecs_log_last_err_line = (*frame).last_err_line;
    flecs_log_last_err_column = (*frame).last_err_column;
    flecs_parser_err_line = (*frame).parser_err_line;
    flecs_parser_err_column = (*frame).parser_err_column;
    flecs_log_capture_frames = (*frame).prev as *mut flecs_log_capture_frame_t;
    ecs_os_api.free_.expect("non-null function pointer")(frame as *mut ::core::ffi::c_void);
    flecs_log_capture_depth -= 1;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_log_uncaptured(
    mut level: int32_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaListImpl;
    args_0 = args.clone();
    let mut prev_active: bool = flecs_log_uncaptured_active;
    flecs_log_uncaptured_active = true_0 != 0;
    if flecs_log_capture_depth == 0 {
        if level <= ecs_os_api.log_level_ {
            ecs_printv_(
                level,
                ::core::ptr::null::<::core::ffi::c_char>(),
                0 as int32_t,
                fmt,
                args_0.as_va_list(),
            );
        }
    } else if flecs_log_prev_fatal_log.is_some() && level <= flecs_log_prev_level as int32_t {
        let mut msg: *mut ::core::ffi::c_char = flecs_vasprintf(fmt, args_0.as_va_list());
        flecs_log_prev_fatal_log.expect("non-null function pointer")(
            level,
            ::core::ptr::null::<::core::ffi::c_char>(),
            0 as int32_t,
            msg,
        );
        ecs_os_api.free_.expect("non-null function pointer")(msg as *mut ::core::ffi::c_void);
    }
    flecs_log_uncaptured_active = prev_active;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_log_get_captured_error_pos(
    mut line: *mut int32_t,
    mut column: *mut int32_t,
) {
    if !line.is_null() {
        *line = flecs_log_stopped_err_line;
    }
    if !column.is_null() {
        *column = flecs_log_stopped_err_column;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_colorize_buf(
    mut msg: *mut ::core::ffi::c_char,
    mut enable_colors: bool,
    mut buf: *mut ecs_strbuf_t,
) {
    if msg.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"msg != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                as *const ::core::ffi::c_char,
            306 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !msg.is_null() {
        } else {
            __assert_fail(
                b"msg != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                306 as ::core::ffi::c_uint,
                b"void flecs_colorize_buf(char *, _Bool, ecs_strbuf_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if buf.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"buf != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                as *const ::core::ffi::c_char,
            307 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !buf.is_null() {
        } else {
            __assert_fail(
                b"buf != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                307 as ::core::ffi::c_uint,
                b"void flecs_colorize_buf(char *, _Bool, ecs_strbuf_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ch: ::core::ffi::c_char = 0;
    let mut prev: ::core::ffi::c_char = '\0' as i32 as ::core::ffi::c_char;
    let mut isNum: bool = false_0 != 0;
    let mut isStr: ::core::ffi::c_char = '\0' as i32 as ::core::ffi::c_char;
    let mut isVar: bool = false_0 != 0;
    let mut overrideColor: bool = false_0 != 0;
    let mut autoColor: bool = true_0 != 0;
    let mut dontAppend: bool = false_0 != 0;
    ptr = msg;
    loop {
        ch = *ptr;
        if !(ch != 0) {
            break;
        }
        dontAppend = false_0 != 0;
        if !overrideColor {
            if isNum as ::core::ffi::c_int != 0
                && *(*__ctype_b_loc()).offset(ch as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    == 0
                && *(*__ctype_b_loc()).offset(ch as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    == 0
                && ch as ::core::ffi::c_int != '.' as i32
                && ch as ::core::ffi::c_int != '%' as i32
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;49m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
                isNum = false_0 != 0;
            }
            if isStr as ::core::ffi::c_int != 0
                && isStr as ::core::ffi::c_int == ch as ::core::ffi::c_int
                && prev as ::core::ffi::c_int != '\\' as i32
            {
                isStr = '\0' as i32 as ::core::ffi::c_char;
            } else if (ch as ::core::ffi::c_int == '\'' as i32
                || ch as ::core::ffi::c_int == '"' as i32)
                && isStr == 0
                && *(*__ctype_b_loc()).offset(prev as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    == 0
                && prev as ::core::ffi::c_int != '\\' as i32
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;36m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
                isStr = ch;
            }
            if (*(*__ctype_b_loc()).offset(ch as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
                || ch as ::core::ffi::c_int == '%' as i32
                    && *(*__ctype_b_loc()).offset(prev as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        != 0
                || ch as ::core::ffi::c_int == '-' as i32
                    && *(*__ctype_b_loc()).offset(*ptr.offset(1 as ::core::ffi::c_int as isize)
                        as ::core::ffi::c_int
                        as isize) as ::core::ffi::c_int
                        & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort
                            as ::core::ffi::c_int
                        != 0)
                && !isNum
                && isStr == 0
                && !isVar
                && *(*__ctype_b_loc()).offset(prev as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    == 0
                && *(*__ctype_b_loc()).offset(prev as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    == 0
                && prev as ::core::ffi::c_int != '_' as i32
                && prev as ::core::ffi::c_int != '.' as i32
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;32m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
                isNum = true_0 != 0;
            }
            if isVar as ::core::ffi::c_int != 0
                && *(*__ctype_b_loc()).offset(ch as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    == 0
                && *(*__ctype_b_loc()).offset(ch as ::core::ffi::c_int as isize)
                    as ::core::ffi::c_int
                    & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    == 0
                && ch as ::core::ffi::c_int != '_' as i32
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;49m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
                isVar = false_0 != 0;
            }
            if isStr == 0
                && !isVar
                && ch as ::core::ffi::c_int == '$' as i32
                && *(*__ctype_b_loc()).offset(
                    *ptr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int as isize
                ) as ::core::ffi::c_int
                    & _ISalpha as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                    != 0
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;36m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
                isVar = true_0 != 0;
            }
        }
        if !isVar
            && isStr == 0
            && !isNum
            && ch as ::core::ffi::c_int == '#' as i32
            && *ptr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '[' as i32
        {
            let mut isColor: bool = true_0 != 0;
            overrideColor = true_0 != 0;
            if strncmp(
                ptr.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
                b"]\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"]\0" as *const u8 as *const ::core::ffi::c_char) as ecs_size_t as size_t,
            ) == 0
            {
                autoColor = false_0 != 0;
            } else if strncmp(
                ptr.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
                b"green]\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"green]\0" as *const u8 as *const ::core::ffi::c_char) as ecs_size_t
                    as size_t,
            ) == 0
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;32m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
            } else if strncmp(
                ptr.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
                b"red]\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"red]\0" as *const u8 as *const ::core::ffi::c_char) as ecs_size_t
                    as size_t,
            ) == 0
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;31m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
            } else if strncmp(
                ptr.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
                b"blue]\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"blue]\0" as *const u8 as *const ::core::ffi::c_char) as ecs_size_t
                    as size_t,
            ) == 0
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;34m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
            } else if strncmp(
                ptr.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
                b"magenta]\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"magenta]\0" as *const u8 as *const ::core::ffi::c_char) as ecs_size_t
                    as size_t,
            ) == 0
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;35m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
            } else if strncmp(
                ptr.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
                b"cyan]\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"cyan]\0" as *const u8 as *const ::core::ffi::c_char) as ecs_size_t
                    as size_t,
            ) == 0
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;36m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
            } else if strncmp(
                ptr.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
                b"yellow]\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"yellow]\0" as *const u8 as *const ::core::ffi::c_char) as ecs_size_t
                    as size_t,
            ) == 0
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;33m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
            } else if strncmp(
                ptr.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
                b"grey]\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"grey]\0" as *const u8 as *const ::core::ffi::c_char) as ecs_size_t
                    as size_t,
            ) == 0
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;37m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
            } else if strncmp(
                ptr.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
                b"white]\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"white]\0" as *const u8 as *const ::core::ffi::c_char) as ecs_size_t
                    as size_t,
            ) == 0
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;49m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
            } else if strncmp(
                ptr.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
                b"bold]\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"bold]\0" as *const u8 as *const ::core::ffi::c_char) as ecs_size_t
                    as size_t,
            ) == 0
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[1;49m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
            } else if strncmp(
                ptr.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
                b"normal]\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"normal]\0" as *const u8 as *const ::core::ffi::c_char) as ecs_size_t
                    as size_t,
            ) == 0
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;49m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
            } else if strncmp(
                ptr.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
                b"reset]\0" as *const u8 as *const ::core::ffi::c_char,
                strlen(b"reset]\0" as *const u8 as *const ::core::ffi::c_char) as ecs_size_t
                    as size_t,
            ) == 0
            {
                overrideColor = false_0 != 0;
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;49m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
            } else {
                isColor = false_0 != 0;
                overrideColor = false_0 != 0;
            }
            if isColor {
                ptr = ptr.offset(2 as ::core::ffi::c_int as isize);
                loop {
                    ch = *ptr;
                    if !(ch as ::core::ffi::c_int != ']' as i32) {
                        break;
                    }
                    ptr = ptr.offset(1);
                }
                dontAppend = true_0 != 0;
            }
            if !autoColor {
                overrideColor = true_0 != 0;
            }
        }
        if ch as ::core::ffi::c_int == '\n' as i32 {
            if isNum as ::core::ffi::c_int != 0
                || isStr as ::core::ffi::c_int != 0
                || isVar as ::core::ffi::c_int != 0
                || overrideColor as ::core::ffi::c_int != 0
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;49m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
                overrideColor = false_0 != 0;
                isNum = false_0 != 0;
                isStr = false_0 as ::core::ffi::c_char;
                isVar = false_0 != 0;
            }
        }
        if !dontAppend {
            ecs_strbuf_appendstrn(buf, ptr, 1 as int32_t);
        }
        if !overrideColor {
            if (ch as ::core::ffi::c_int == '\'' as i32 || ch as ::core::ffi::c_int == '"' as i32)
                && isStr == 0
            {
                if enable_colors {
                    ecs_strbuf_appendstrn(
                        buf,
                        b"\x1B[0;49m\0" as *const u8 as *const ::core::ffi::c_char,
                        (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                            .wrapping_sub(1 as usize) as int32_t,
                    );
                }
            }
        }
        prev = ch;
        ptr = ptr.offset(1);
    }
    if isNum as ::core::ffi::c_int != 0
        || isStr as ::core::ffi::c_int != 0
        || isVar as ::core::ffi::c_int != 0
        || overrideColor as ::core::ffi::c_int != 0
    {
        if enable_colors {
            ecs_strbuf_appendstrn(
                buf,
                b"\x1B[0;49m\0" as *const u8 as *const ::core::ffi::c_char,
                (::core::mem::size_of::<[::core::ffi::c_char; 8]>() as usize)
                    .wrapping_sub(1 as usize) as int32_t,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_printv_(
    mut level: int32_t,
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) {
    let mut msg_buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    let mut msg_nocolor: *mut ::core::ffi::c_char = flecs_vasprintf(fmt, args.as_va_list());
    flecs_colorize_buf(
        msg_nocolor,
        ecs_os_api.flags_ & EcsOsApiLogWithColors as ecs_flags32_t != 0,
        &raw mut msg_buf,
    );
    ecs_os_api.free_.expect("non-null function pointer")(msg_nocolor as *mut ::core::ffi::c_void);
    let mut msg: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut msg_buf);
    if !msg.is_null() {
        ecs_os_api.log_.expect("non-null function pointer")(level, file, line, msg);
        ecs_os_api.free_.expect("non-null function pointer")(msg as *mut ::core::ffi::c_void);
    } else {
        ecs_os_api.log_.expect("non-null function pointer")(
            level,
            file,
            line,
            b"\0" as *const u8 as *const ::core::ffi::c_char,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_print_(
    mut level: int32_t,
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    let mut args_0: ::core::ffi::VaListImpl;
    args_0 = args.clone();
    ecs_printv_(level, file, line, fmt, args_0.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn ecs_logv_(
    mut level: int32_t,
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) {
    if level > ecs_os_api.log_level_ {
        return;
    }
    ecs_printv_(level, file, line, fmt, args.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn ecs_log_(
    mut level: int32_t,
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    if level > ecs_os_api.log_level_ {
        return;
    }
    let mut args_0: ::core::ffi::VaListImpl;
    args_0 = args.clone();
    ecs_printv_(level, file, line, fmt, args_0.as_va_list());
}
#[no_mangle]
pub unsafe extern "C" fn ecs_log_push_(mut level: int32_t) {
    if level <= ecs_os_api.log_level_ {
        ecs_os_api.log_indent_ += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_log_pop_(mut level: int32_t) {
    if level <= ecs_os_api.log_level_ {
        ecs_os_api.log_indent_ -= 1;
        if !(ecs_os_api.log_indent_ >= 0 as int32_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"ecs_os_api.log_indent_ >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                516 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if ecs_os_api.log_indent_ >= 0 as int32_t {
            } else {
                __assert_fail(
                    b"ecs_os_api.log_indent_ >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/addons/log.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    516 as ::core::ffi::c_uint,
                    b"void ecs_log_pop_(int32_t)\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
}
unsafe extern "C" fn flecs_parser_errorv(
    mut name: *const ::core::ffi::c_char,
    mut expr: *const ::core::ffi::c_char,
    mut column_arg: int64_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
    mut is_warning: bool,
) {
    if !expr.is_null() {
        if column_arg > strlen(expr) as ecs_size_t as int64_t {
            column_arg = 0 as int64_t;
        }
    } else if column_arg > 65536 as int64_t {
        column_arg = 0 as int64_t;
    }
    if column_arg < -(1 as ::core::ffi::c_int) as int64_t {
        column_arg = -(1 as ::core::ffi::c_int) as int64_t;
    }
    let mut column: int32_t = flecs_ito_(
        ::core::mem::size_of::<int32_t>() as size_t,
        flecs_signed_int32_t__ != 0,
        column_arg < 0 as int64_t,
        column_arg as uint64_t,
        b"illegal conversion from value ((column_arg)) to type int32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int32_t;
    if ecs_os_api.log_level_ >= -(2 as int32_t) {
        let mut msg_buf: ecs_strbuf_t = ECS_STRBUF_INIT;
        let mut i: int32_t = 0;
        let mut line: int32_t = 1 as int32_t;
        let mut line_start: int32_t = 0 as int32_t;
        if !expr.is_null() {
            i = 0 as ::core::ffi::c_int as int32_t;
            while i < column {
                if *expr.offset(i as isize) as ::core::ffi::c_int == '\n' as i32 {
                    line += 1;
                    line_start = i + 1 as int32_t;
                }
                i += 1;
            }
            ecs_strbuf_append(
                &raw mut msg_buf,
                b"%d: \0" as *const u8 as *const ::core::ffi::c_char,
                line,
            );
        }
        if !is_warning {
            if !expr.is_null() && column != -(1 as int32_t) {
                flecs_parser_err_line = line;
                flecs_parser_err_column = column - line_start + 1 as int32_t;
            } else {
                flecs_parser_err_line = 0 as ::core::ffi::c_int as int32_t;
                flecs_parser_err_column = 0 as ::core::ffi::c_int as int32_t;
            }
        }
        ecs_strbuf_vappend(&raw mut msg_buf, fmt, args.as_va_list());
        if !expr.is_null() {
            ecs_strbuf_appendch(&raw mut msg_buf, '\n' as i32 as ::core::ffi::c_char);
            if column != -(1 as int32_t) {
                let mut ptr: *const ::core::ffi::c_char =
                    expr.offset(column as isize) as *const ::core::ffi::c_char;
                if *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '\n' as i32
                {
                    ptr = ptr.offset(-1);
                }
                while *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    != '\n' as i32
                    && ptr > expr
                {
                    ptr = ptr.offset(-1);
                }
                if *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    == '\n' as i32
                {
                    ptr = ptr.offset(1);
                }
                if !(ptr == expr) {
                    column -= ptr.offset_from(expr) as ::core::ffi::c_long as int32_t;
                    expr = ptr;
                }
            }
            let mut newline_ptr: *mut ::core::ffi::c_char = strchr(expr, '\n' as i32);
            if !newline_ptr.is_null() {
                ecs_strbuf_appendstrn(
                    &raw mut msg_buf,
                    expr,
                    newline_ptr.offset_from(expr) as ::core::ffi::c_long as int32_t,
                );
            } else {
                ecs_strbuf_appendstr(&raw mut msg_buf, expr);
            }
            ecs_strbuf_appendch(&raw mut msg_buf, '\n' as i32 as ::core::ffi::c_char);
            if column != -(1 as int32_t) {
                let mut c: int32_t = 0;
                c = 0 as ::core::ffi::c_int as int32_t;
                while c < column {
                    ecs_strbuf_appendch(&raw mut msg_buf, ' ' as i32 as ::core::ffi::c_char);
                    c += 1;
                }
                ecs_strbuf_appendch(&raw mut msg_buf, '^' as i32 as ::core::ffi::c_char);
            }
        }
        let mut msg: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut msg_buf);
        if is_warning {
            ecs_os_warn(name, 0 as int32_t, msg);
        } else {
            ecs_os_err(name, 0 as int32_t, msg);
        }
        ecs_os_api.free_.expect("non-null function pointer")(msg as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_parser_errorv_(
    mut name: *const ::core::ffi::c_char,
    mut expr: *const ::core::ffi::c_char,
    mut column_arg: int64_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) {
    flecs_parser_errorv(name, expr, column_arg, fmt, args.as_va_list(), false_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_parser_warningv_(
    mut name: *const ::core::ffi::c_char,
    mut expr: *const ::core::ffi::c_char,
    mut column_arg: int64_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ::core::ffi::VaList,
) {
    flecs_parser_errorv(name, expr, column_arg, fmt, args.as_va_list(), true_0 != 0);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_parser_error_(
    mut name: *const ::core::ffi::c_char,
    mut expr: *const ::core::ffi::c_char,
    mut column: int64_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    if ecs_os_api.log_level_ >= -(2 as int32_t) {
        let mut args_0: ::core::ffi::VaListImpl;
        args_0 = args.clone();
        ecs_parser_errorv_(name, expr, column, fmt, args_0.as_va_list());
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_parser_warning_(
    mut name: *const ::core::ffi::c_char,
    mut expr: *const ::core::ffi::c_char,
    mut column: int64_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    if ecs_os_api.log_level_ >= -(2 as int32_t) {
        let mut args_0: ::core::ffi::VaListImpl;
        args_0 = args.clone();
        ecs_parser_warningv_(name, expr, column, fmt, args_0.as_va_list());
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_abort_(
    mut err: int32_t,
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    if !fmt.is_null() {
        let mut args_0: ::core::ffi::VaListImpl;
        args_0 = args.clone();
        let mut msg: *mut ::core::ffi::c_char = flecs_vasprintf(fmt, args_0.as_va_list());
        ecs_log_(
            -(4 as int32_t),
            file,
            line,
            b"#[red]abort()#[reset]: %s (#[blue]%s#[reset])\0" as *const u8
                as *const ::core::ffi::c_char,
            msg,
            ecs_strerror(err),
        );
        ecs_os_api.free_.expect("non-null function pointer")(msg as *mut ::core::ffi::c_void);
    } else {
        ecs_log_(
            -(4 as int32_t),
            file,
            line,
            b"#[red]abort()#[reset]: #[blue]%s#[reset]\0" as *const u8
                as *const ::core::ffi::c_char,
            ecs_strerror(err),
        );
    }
    ecs_os_api.log_last_error_ = err;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_assert_log_(
    mut err: int32_t,
    mut cond_str: *const ::core::ffi::c_char,
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut fmt: *const ::core::ffi::c_char,
    mut args: ...
) {
    if !fmt.is_null() {
        let mut args_0: ::core::ffi::VaListImpl;
        args_0 = args.clone();
        let mut msg: *mut ::core::ffi::c_char = flecs_vasprintf(fmt, args_0.as_va_list());
        ecs_log_(
            -(4 as int32_t),
            file,
            line,
            b"#[red]assert(%s)#[reset]: %s (#[blue]%s#[reset])\0" as *const u8
                as *const ::core::ffi::c_char,
            cond_str,
            msg,
            ecs_strerror(err),
        );
        ecs_os_api.free_.expect("non-null function pointer")(msg as *mut ::core::ffi::c_void);
    } else {
        ecs_log_(
            -(4 as int32_t),
            file,
            line,
            b"#[red]assert(%s)#[reset] (#[blue]%s#[reset])\0" as *const u8
                as *const ::core::ffi::c_char,
            cond_str,
            ecs_strerror(err),
        );
    }
    ecs_os_api.log_last_error_ = err;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_deprecated_(
    mut file: *const ::core::ffi::c_char,
    mut line: int32_t,
    mut msg: *const ::core::ffi::c_char,
) {
    ecs_log_(
        -(3 as int32_t),
        file,
        line,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        msg,
    );
}
#[no_mangle]
pub unsafe extern "C" fn ecs_should_log(mut level: int32_t) -> bool {
    return level <= ecs_os_api.log_level_;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_strerror(mut error_code: int32_t) -> *const ::core::ffi::c_char {
    match error_code {
        2 => {
            return (b"ECS_INVALID_PARAMETER\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        7 => {
            return (b"ECS_INTERNAL_ERROR\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        8 => {
            return (b"ECS_ALREADY_DEFINED\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        23 => {
            return (b"ECS_INVALID_COMPONENT_SIZE\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        24 => {
            return (b"ECS_INVALID_COMPONENT_ALIGNMENT\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        21 => {
            return (b"ECS_NAME_IN_USE\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        4 => {
            return (b"ECS_OUT_OF_MEMORY\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        15 => {
            return (b"ECS_DOUBLE_FREE\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        10 => {
            return (b"ECS_OPERATION_FAILED\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        11 => {
            return (b"ECS_INVALID_CONVERSION\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        28 => {
            return (b"ECS_MODULE_UNDEFINED\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        29 => {
            return (b"ECS_MISSING_SYMBOL\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        30 => {
            return (b"ECS_ALREADY_IN_USE\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        13 => {
            return (b"ECS_CYCLE_DETECTED\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        14 => {
            return (b"ECS_LEAK_DETECTED\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        41 => {
            return (b"ECS_COLUMN_INDEX_OUT_OF_RANGE\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        42 => {
            return (b"ECS_COLUMN_IS_NOT_SHARED\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        43 => {
            return (b"ECS_COLUMN_IS_SHARED\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        45 => {
            return (b"ECS_COLUMN_TYPE_MISMATCH\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        70 => {
            return (b"ECS_INVALID_WHILE_READONLY\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        72 => {
            return (b"ECS_INVALID_FROM_WORKER\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        5 => {
            return (b"ECS_OUT_OF_RANGE\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        9 => {
            return (b"ECS_MISSING_OS_API\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        6 => {
            return (b"ECS_UNSUPPORTED\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        40 => {
            return (b"ECS_ACCESS_VIOLATION\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        25 => {
            return (b"ECS_COMPONENT_NOT_REGISTERED\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        26 => {
            return (b"ECS_INCONSISTENT_COMPONENT_ID\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        20 => {
            return (b"ECS_INCONSISTENT_NAME\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        27 => {
            return (b"ECS_INCONSISTENT_COMPONENT_ACTION\0" as *const u8
                as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        1 => {
            return (b"ECS_INVALID_OPERATION\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        3 => {
            return (b"ECS_CONSTRAINT_VIOLATED\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        71 => {
            return (b"ECS_LOCKED_STORAGE\0" as *const u8 as *const ::core::ffi::c_char)
                .offset(4 as ::core::ffi::c_int as isize)
                as *const ::core::ffi::c_char;
        }
        _ => {}
    }
    return b"unknown error code\0" as *const u8 as *const ::core::ffi::c_char;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_log_get_level() -> ::core::ffi::c_int {
    return ecs_os_api.log_level_ as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_log_set_level(mut level: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut prev: ::core::ffi::c_int = ecs_os_api.log_level_ as ::core::ffi::c_int;
    ecs_os_api.log_level_ = level as int32_t;
    return prev;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_log_enable_colors(mut enabled: bool) -> bool {
    let mut prev: bool = ecs_os_api.flags_ & EcsOsApiLogWithColors as ecs_flags32_t != 0;
    if enabled as ::core::ffi::c_int != 0 {
        ecs_os_api.flags_ = (ecs_os_api.flags_ as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_int)
            as ecs_flags32_t;
    } else {
        ecs_os_api.flags_ = (ecs_os_api.flags_ as ::core::ffi::c_uint
            & !((1 as ::core::ffi::c_uint) << 1 as ::core::ffi::c_int))
            as ecs_flags32_t;
    };
    return prev;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_log_enable_timestamp(mut enabled: bool) -> bool {
    let mut prev: bool = ecs_os_api.flags_ & EcsOsApiLogWithTimeStamp as ecs_flags32_t != 0;
    if enabled as ::core::ffi::c_int != 0 {
        ecs_os_api.flags_ = (ecs_os_api.flags_ as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int)
            as ecs_flags32_t;
    } else {
        ecs_os_api.flags_ = (ecs_os_api.flags_ as ::core::ffi::c_uint
            & !((1 as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int))
            as ecs_flags32_t;
    };
    return prev;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_log_enable_timedelta(mut enabled: bool) -> bool {
    let mut prev: bool = ecs_os_api.flags_ & EcsOsApiLogWithTimeDelta as ecs_flags32_t != 0;
    if enabled as ::core::ffi::c_int != 0 {
        ecs_os_api.flags_ = (ecs_os_api.flags_ as ::core::ffi::c_uint
            | (1 as ::core::ffi::c_uint) << 3 as ::core::ffi::c_int)
            as ecs_flags32_t;
    } else {
        ecs_os_api.flags_ = (ecs_os_api.flags_ as ::core::ffi::c_uint
            & !((1 as ::core::ffi::c_uint) << 3 as ::core::ffi::c_int))
            as ecs_flags32_t;
    };
    return prev;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_log_last_error() -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = ecs_os_api.log_last_error_ as ::core::ffi::c_int;
    ecs_os_api.log_last_error_ = 0 as ::core::ffi::c_int as int32_t;
    return result;
}

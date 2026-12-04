extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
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
    fn ecs_vec_count(vec: *const ecs_vec_t) -> int32_t;
    fn ecs_vec_first(vec: *const ecs_vec_t) -> *mut ::core::ffi::c_void;
    fn ecs_strbuf_append(buffer: *mut ecs_strbuf_t, fmt: *const ::core::ffi::c_char, ...);
    fn ecs_strbuf_appendch(buffer: *mut ecs_strbuf_t, ch: ::core::ffi::c_char);
    fn ecs_strbuf_appendstrn(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
        n: int32_t,
    );
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strdup_(str: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn flecs_asprintf(fmt: *const ::core::ffi::c_char, ...) -> *mut ::core::ffi::c_char;
    fn ecs_log_(
        level: int32_t,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_command_line_t {
    pub ptr: *const ::core::ffi::c_char,
    pub len: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_command_diff_op_t {
    pub kind: flecs_command_diff_kind_t,
    pub old_line: int32_t,
    pub new_line: int32_t,
}
pub type flecs_command_diff_kind_t = ::core::ffi::c_uint;
pub const FlecsDiffAdd: flecs_command_diff_kind_t = 2;
pub const FlecsDiffRemove: flecs_command_diff_kind_t = 1;
pub const FlecsDiffKeep: flecs_command_diff_kind_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_command_hunk_t {
    pub anchor: *mut ::core::ffi::c_char,
    pub old_lines: ecs_vec_t,
    pub new_lines: ecs_vec_t,
}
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
pub const FLECS_COMMAND_DIFF_CONTEXT: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const FLECS_COMMAND_DIFF_MAX_CELLS: ::core::ffi::c_int =
    16 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
unsafe extern "C" fn flecs_command_split(
    mut code: *const ::core::ffi::c_char,
    mut lines: *mut ecs_vec_t,
) {
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        lines,
        ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<flecs_command_line_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if code.is_null() {
        return;
    }
    let mut ptr: *const ::core::ffi::c_char = code;
    while *ptr.offset(0 as ::core::ffi::c_int as isize) != 0 {
        let mut end: *const ::core::ffi::c_char = strchr(ptr, '\n' as i32);
        if end.is_null() {
            end = ptr.offset(strlen(ptr) as ecs_size_t as isize);
        }
        let mut l: *mut flecs_command_line_t = ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            lines,
            ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
        ) as *mut flecs_command_line_t;
        (*l).ptr = ptr;
        (*l).len = flecs_ito_(
            ::core::mem::size_of::<int32_t>() as size_t,
            flecs_signed_int32_t__ != 0,
            (end.offset_from(ptr) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
            end.offset_from(ptr) as ::core::ffi::c_long as uint64_t,
            b"illegal conversion from value (end - ptr) to type int32_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as int32_t;
        if *end.offset(0 as ::core::ffi::c_int as isize) == 0 {
            break;
        }
        ptr = end.offset(1 as ::core::ffi::c_int as isize);
    }
}
unsafe extern "C" fn flecs_command_line_eq(
    mut a: *const flecs_command_line_t,
    mut b: *const flecs_command_line_t,
) -> bool {
    return (*a).len == (*b).len
        && memcmp(
            (*a).ptr as *const ::core::ffi::c_void,
            (*b).ptr as *const ::core::ffi::c_void,
            (*a).len as size_t,
        ) == 0;
}
unsafe extern "C" fn flecs_command_line_eq_trimmed(
    mut a: *const flecs_command_line_t,
    mut b: *const flecs_command_line_t,
) -> bool {
    let mut a_start: *const ::core::ffi::c_char = (*a).ptr;
    let mut a_end: *const ::core::ffi::c_char = (*a).ptr.offset((*a).len as isize);
    let mut b_start: *const ::core::ffi::c_char = (*b).ptr;
    let mut b_end: *const ::core::ffi::c_char = (*b).ptr.offset((*b).len as isize);
    while a_start < a_end
        && *(*__ctype_b_loc()).offset(
            *a_start.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int as isize
        ) as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        a_start = a_start.offset(1);
    }
    while a_end > a_start
        && *(*__ctype_b_loc()).offset(
            *a_end.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int as isize
        ) as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        a_end = a_end.offset(-1);
    }
    while b_start < b_end
        && *(*__ctype_b_loc()).offset(
            *b_start.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int as isize
        ) as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        b_start = b_start.offset(1);
    }
    while b_end > b_start
        && *(*__ctype_b_loc()).offset(
            *b_end.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int as isize
        ) as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        b_end = b_end.offset(-1);
    }
    return a_end.offset_from(a_start) as ::core::ffi::c_long
        == b_end.offset_from(b_start) as ::core::ffi::c_long
        && memcmp(
            a_start as *const ::core::ffi::c_void,
            b_start as *const ::core::ffi::c_void,
            a_end.offset_from(a_start) as ::core::ffi::c_long as ecs_size_t as size_t,
        ) == 0;
}
unsafe extern "C" fn flecs_command_diff_ops(
    mut a: *const flecs_command_line_t,
    mut a_count: int32_t,
    mut b: *const flecs_command_line_t,
    mut b_count: int32_t,
    mut ops: *mut ecs_vec_t,
) {
    let mut prefix: int32_t = 0 as int32_t;
    while prefix < a_count
        && prefix < b_count
        && flecs_command_line_eq(
            a.offset(prefix as isize) as *const flecs_command_line_t,
            b.offset(prefix as isize) as *const flecs_command_line_t,
        ) as ::core::ffi::c_int
            != 0
    {
        prefix += 1;
    }
    let mut suffix: int32_t = 0 as int32_t;
    while suffix < a_count - prefix
        && suffix < b_count - prefix
        && flecs_command_line_eq(
            a.offset((a_count - 1 as int32_t - suffix) as isize) as *const flecs_command_line_t,
            b.offset((b_count - 1 as int32_t - suffix) as isize) as *const flecs_command_line_t,
        ) as ::core::ffi::c_int
            != 0
    {
        suffix += 1;
    }
    let mut i: int32_t = 0;
    let mut j: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < prefix {
        *(ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            ops,
            ::core::mem::size_of::<flecs_command_diff_op_t>() as ecs_size_t,
        ) as *mut flecs_command_diff_op_t)
            .offset(0 as ::core::ffi::c_int as isize) = flecs_command_diff_op_t {
            kind: FlecsDiffKeep,
            old_line: i,
            new_line: i,
        };
        i += 1;
    }
    let mut n: int32_t = a_count - prefix - suffix;
    let mut m: int32_t = b_count - prefix - suffix;
    let mut ma: *const flecs_command_line_t =
        a.offset(prefix as isize) as *const flecs_command_line_t;
    let mut mb: *const flecs_command_line_t =
        b.offset(prefix as isize) as *const flecs_command_line_t;
    if (n + 1 as int32_t) as int64_t * (m + 1 as int32_t) as int64_t
        > FLECS_COMMAND_DIFF_MAX_CELLS as int64_t
    {
        i = 0 as ::core::ffi::c_int as int32_t;
        while i < n {
            *(ecs_vec_append(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                ops,
                ::core::mem::size_of::<flecs_command_diff_op_t>() as ecs_size_t,
            ) as *mut flecs_command_diff_op_t)
                .offset(0 as ::core::ffi::c_int as isize) = flecs_command_diff_op_t {
                kind: FlecsDiffRemove,
                old_line: prefix + i,
                new_line: prefix,
            };
            i += 1;
        }
        j = 0 as ::core::ffi::c_int as int32_t;
        while j < m {
            *(ecs_vec_append(
                ::core::ptr::null_mut::<ecs_allocator_t>(),
                ops,
                ::core::mem::size_of::<flecs_command_diff_op_t>() as ecs_size_t,
            ) as *mut flecs_command_diff_op_t)
                .offset(0 as ::core::ffi::c_int as isize) = flecs_command_diff_op_t {
                kind: FlecsDiffAdd,
                old_line: prefix + n,
                new_line: prefix + j,
            };
            j += 1;
        }
    } else if n != 0 || m != 0 {
        let mut lcs: *mut int32_t = ecs_os_api.calloc_.expect("non-null function pointer")(
            ::core::mem::size_of::<int32_t>() as ecs_size_t
                * ((n as ecs_size_t as ecs_size_t + 1 as ecs_size_t)
                    * (m as ecs_size_t as ecs_size_t + 1 as ecs_size_t)),
        ) as *mut int32_t;
        i = n - 1 as int32_t;
        while i >= 0 as int32_t {
            j = m - 1 as int32_t;
            while j >= 0 as int32_t {
                if flecs_command_line_eq(
                    ma.offset(i as isize) as *const flecs_command_line_t,
                    mb.offset(j as isize) as *const flecs_command_line_t,
                ) {
                    *lcs.offset((i * (m + 1 as int32_t) + j) as isize) = *lcs.offset(
                        ((i + 1 as int32_t) * (m + 1 as int32_t) + j + 1 as int32_t) as isize,
                    ) + 1 as int32_t;
                } else {
                    let mut down: int32_t =
                        *lcs.offset(((i + 1 as int32_t) * (m + 1 as int32_t) + j) as isize);
                    let mut right: int32_t =
                        *lcs.offset((i * (m + 1 as int32_t) + j + 1 as int32_t) as isize);
                    *lcs.offset((i * (m + 1 as int32_t) + j) as isize) =
                        if down > right { down } else { right };
                }
                j -= 1;
            }
            i -= 1;
        }
        i = 0 as ::core::ffi::c_int as int32_t;
        j = 0 as ::core::ffi::c_int as int32_t;
        while i < n || j < m {
            if i < n
                && j < m
                && flecs_command_line_eq(
                    ma.offset(i as isize) as *const flecs_command_line_t,
                    mb.offset(j as isize) as *const flecs_command_line_t,
                ) as ::core::ffi::c_int
                    != 0
            {
                *(ecs_vec_append(
                    ::core::ptr::null_mut::<ecs_allocator_t>(),
                    ops,
                    ::core::mem::size_of::<flecs_command_diff_op_t>() as ecs_size_t,
                ) as *mut flecs_command_diff_op_t)
                    .offset(0 as ::core::ffi::c_int as isize) = flecs_command_diff_op_t {
                    kind: FlecsDiffKeep,
                    old_line: prefix + i,
                    new_line: prefix + j,
                };
                i += 1;
                j += 1;
            } else if i < n
                && (j == m
                    || *lcs.offset(((i + 1 as int32_t) * (m + 1 as int32_t) + j) as isize)
                        >= *lcs.offset((i * (m + 1 as int32_t) + j + 1 as int32_t) as isize))
            {
                *(ecs_vec_append(
                    ::core::ptr::null_mut::<ecs_allocator_t>(),
                    ops,
                    ::core::mem::size_of::<flecs_command_diff_op_t>() as ecs_size_t,
                ) as *mut flecs_command_diff_op_t)
                    .offset(0 as ::core::ffi::c_int as isize) = flecs_command_diff_op_t {
                    kind: FlecsDiffRemove,
                    old_line: prefix + i,
                    new_line: prefix + j,
                };
                i += 1;
            } else {
                *(ecs_vec_append(
                    ::core::ptr::null_mut::<ecs_allocator_t>(),
                    ops,
                    ::core::mem::size_of::<flecs_command_diff_op_t>() as ecs_size_t,
                ) as *mut flecs_command_diff_op_t)
                    .offset(0 as ::core::ffi::c_int as isize) = flecs_command_diff_op_t {
                    kind: FlecsDiffAdd,
                    old_line: prefix + i,
                    new_line: prefix + j,
                };
                j += 1;
            }
        }
        ecs_os_api.free_.expect("non-null function pointer")(lcs as *mut ::core::ffi::c_void);
    }
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < suffix {
        *(ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            ops,
            ::core::mem::size_of::<flecs_command_diff_op_t>() as ecs_size_t,
        ) as *mut flecs_command_diff_op_t)
            .offset(0 as ::core::ffi::c_int as isize) = flecs_command_diff_op_t {
            kind: FlecsDiffKeep,
            old_line: a_count - suffix + i,
            new_line: b_count - suffix + i,
        };
        i += 1;
    }
}
unsafe extern "C" fn flecs_command_diff_line(
    mut buf: *mut ecs_strbuf_t,
    mut prefix: ::core::ffi::c_char,
    mut line: *const flecs_command_line_t,
) {
    ecs_strbuf_appendch(buf, prefix);
    ecs_strbuf_appendstrn(buf, (*line).ptr, (*line).len);
    ecs_strbuf_appendch(buf, '\n' as i32 as ::core::ffi::c_char);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_command_diff(
    mut from: *const ::core::ffi::c_char,
    mut to: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut a: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    let mut b: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    let mut ops: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    flecs_command_split(from, &raw mut a);
    flecs_command_split(to, &raw mut b);
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut ops,
        ::core::mem::size_of::<flecs_command_diff_op_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<flecs_command_diff_op_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut a_lines: *const flecs_command_line_t =
        ecs_vec_first(&raw mut a) as *const flecs_command_line_t;
    let mut b_lines: *const flecs_command_line_t =
        ecs_vec_first(&raw mut b) as *const flecs_command_line_t;
    flecs_command_diff_ops(
        a_lines,
        ecs_vec_count(&raw mut a),
        b_lines,
        ecs_vec_count(&raw mut b),
        &raw mut ops,
    );
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    let mut op: *const flecs_command_diff_op_t =
        ecs_vec_first(&raw mut ops) as *const flecs_command_diff_op_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut ops);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if (*op.offset(i as isize)).kind as ::core::ffi::c_uint
            == FlecsDiffKeep as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            i += 1;
        } else {
            let mut start: int32_t = i - FLECS_COMMAND_DIFF_CONTEXT as int32_t;
            if start < 0 as int32_t {
                start = 0 as ::core::ffi::c_int as int32_t;
            }
            let mut k: int32_t = 0;
            let mut last_change: int32_t = i;
            k = i;
            while k < count {
                if (*op.offset(k as isize)).kind as ::core::ffi::c_uint
                    != FlecsDiffKeep as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    last_change = k;
                } else if k - last_change > 2 as int32_t * FLECS_COMMAND_DIFF_CONTEXT as int32_t {
                    break;
                }
                k += 1;
            }
            let mut end: int32_t =
                last_change + 1 as int32_t + FLECS_COMMAND_DIFF_CONTEXT as int32_t;
            if end > count {
                end = count;
            }
            let mut old_start: int32_t = (*op.offset(start as isize)).old_line;
            let mut old_count: int32_t = 0 as int32_t;
            let mut new_start: int32_t = (*op.offset(start as isize)).new_line;
            let mut new_count: int32_t = 0 as int32_t;
            k = start;
            while k < end {
                old_count = (old_count as ::core::ffi::c_int
                    + ((*op.offset(k as isize)).kind as ::core::ffi::c_uint
                        != FlecsDiffAdd as ::core::ffi::c_int as ::core::ffi::c_uint)
                        as ::core::ffi::c_int) as int32_t;
                new_count = (new_count as ::core::ffi::c_int
                    + ((*op.offset(k as isize)).kind as ::core::ffi::c_uint
                        != FlecsDiffRemove as ::core::ffi::c_int as ::core::ffi::c_uint)
                        as ::core::ffi::c_int) as int32_t;
                k += 1;
            }
            ecs_strbuf_append(
                &raw mut buf,
                b"@@ -%d,%d +%d,%d @@\n\0" as *const u8 as *const ::core::ffi::c_char,
                if old_count != 0 {
                    old_start + 1 as int32_t
                } else {
                    old_start
                },
                old_count,
                if new_count != 0 {
                    new_start + 1 as int32_t
                } else {
                    new_start
                },
                new_count,
            );
            k = start;
            while k < end {
                if (*op.offset(k as isize)).kind as ::core::ffi::c_uint
                    == FlecsDiffKeep as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    flecs_command_diff_line(
                        &raw mut buf,
                        ' ' as i32 as ::core::ffi::c_char,
                        a_lines.offset((*op.offset(k as isize)).old_line as isize)
                            as *const flecs_command_line_t,
                    );
                } else if (*op.offset(k as isize)).kind as ::core::ffi::c_uint
                    == FlecsDiffRemove as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    flecs_command_diff_line(
                        &raw mut buf,
                        '-' as i32 as ::core::ffi::c_char,
                        a_lines.offset((*op.offset(k as isize)).old_line as isize)
                            as *const flecs_command_line_t,
                    );
                } else {
                    flecs_command_diff_line(
                        &raw mut buf,
                        '+' as i32 as ::core::ffi::c_char,
                        b_lines.offset((*op.offset(k as isize)).new_line as isize)
                            as *const flecs_command_line_t,
                    );
                }
                k += 1;
            }
            i = end;
        }
    }
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut ops,
        ::core::mem::size_of::<flecs_command_diff_op_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut a,
        ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut b,
        ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
    );
    let mut result: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut buf);
    if result.is_null() {
        result = ecs_os_strdup_(b"\0" as *const u8 as *const ::core::ffi::c_char);
    }
    return result;
}
unsafe extern "C" fn flecs_command_hunks_fini(mut hunks: *mut ecs_vec_t) {
    let mut h: *mut flecs_command_hunk_t = ecs_vec_first(hunks) as *mut flecs_command_hunk_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(hunks);
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        ecs_os_api.free_.expect("non-null function pointer")(
            (*h.offset(i as isize)).anchor as *mut ::core::ffi::c_void,
        );
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*h.offset(i as isize)).old_lines,
            ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
        );
        ecs_vec_fini(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            &raw mut (*h.offset(i as isize)).new_lines,
            ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
        );
        i += 1;
    }
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        hunks,
        ::core::mem::size_of::<flecs_command_hunk_t>() as ecs_size_t,
    );
}
unsafe extern "C" fn flecs_command_hunk_new(
    mut hunks: *mut ecs_vec_t,
    mut header: *const ::core::ffi::c_char,
    mut header_len: int32_t,
) -> *mut flecs_command_hunk_t {
    let mut h: *mut flecs_command_hunk_t = ecs_vec_append(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        hunks,
        ::core::mem::size_of::<flecs_command_hunk_t>() as ecs_size_t,
    ) as *mut flecs_command_hunk_t;
    memset(
        h as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<flecs_command_hunk_t>() as ecs_size_t as size_t,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*h).old_lines,
        ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<flecs_command_line_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut (*h).new_lines,
        ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<flecs_command_line_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if header.is_null() {
        return h;
    }
    let mut ptr: *const ::core::ffi::c_char = header;
    let mut end: *const ::core::ffi::c_char = header.offset(header_len as isize);
    while ptr < end
        && *(*__ctype_b_loc())
            .offset(*ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        ptr = ptr.offset(1);
    }
    if ptr < end
        && *ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int == '-' as i32
        && *(*__ctype_b_loc())
            .offset(*ptr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISdigit as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        let mut close: *const ::core::ffi::c_char =
            strstr(ptr, b"@@\0" as *const u8 as *const ::core::ffi::c_char);
        if !close.is_null() && close < end {
            ptr = close.offset(2 as ::core::ffi::c_int as isize);
        } else {
            ptr = end;
        }
    }
    while ptr < end
        && *(*__ctype_b_loc())
            .offset(*ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        ptr = ptr.offset(1);
    }
    while end > ptr
        && *(*__ctype_b_loc())
            .offset(*end.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int as isize)
            as ::core::ffi::c_int
            & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
            != 0
    {
        end = end.offset(-1);
    }
    if end.offset_from(ptr) as ::core::ffi::c_long >= 2 as ::core::ffi::c_long
        && *end.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int == '@' as i32
        && *end.offset(-(2 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int == '@' as i32
    {
        end = end.offset(-(2 as ::core::ffi::c_int as isize));
        while end > ptr
            && *(*__ctype_b_loc()).offset(
                *end.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int as isize
            ) as ::core::ffi::c_int
                & _ISspace as ::core::ffi::c_int as ::core::ffi::c_ushort as ::core::ffi::c_int
                != 0
        {
            end = end.offset(-1);
        }
    }
    if end > ptr {
        (*h).anchor = flecs_asprintf(
            b"%.*s\0" as *const u8 as *const ::core::ffi::c_char,
            flecs_ito_(
                ::core::mem::size_of::<int32_t>() as size_t,
                flecs_signed_int32_t__ != 0,
                (end.offset_from(ptr) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
                end.offset_from(ptr) as ::core::ffi::c_long as uint64_t,
                b"illegal conversion from value (end - ptr) to type int32_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as int32_t,
            ptr,
        );
    }
    return h;
}
unsafe extern "C" fn flecs_command_patch_parse(
    mut patch: *const ::core::ffi::c_char,
    mut hunks: *mut ecs_vec_t,
) -> ::core::ffi::c_int {
    let mut lines: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    flecs_command_split(patch, &raw mut lines);
    let mut l: *mut flecs_command_line_t =
        ecs_vec_first(&raw mut lines) as *mut flecs_command_line_t;
    let mut i: int32_t = 0;
    let mut count: int32_t = ecs_vec_count(&raw mut lines);
    let mut hunk: *mut flecs_command_hunk_t = ::core::ptr::null_mut::<flecs_command_hunk_t>();
    let mut has_headers: bool = false_0 != 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        if (*l.offset(i as isize)).len >= 2 as int32_t
            && strncmp(
                (*l.offset(i as isize)).ptr,
                b"@@\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int as size_t,
            ) == 0
        {
            has_headers = true_0 != 0;
            break;
        } else {
            i += 1;
        }
    }
    let mut current_block_26: u64;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        let mut line: *const flecs_command_line_t =
            l.offset(i as isize) as *mut flecs_command_line_t;
        if (*line).len >= 2 as int32_t
            && strncmp(
                (*line).ptr,
                b"@@\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int as size_t,
            ) == 0
        {
            hunk = flecs_command_hunk_new(
                hunks,
                (*line).ptr.offset(2 as ::core::ffi::c_int as isize),
                (*line).len - 2 as int32_t,
            );
        } else {
            if hunk.is_null() {
                if has_headers as ::core::ffi::c_int != 0
                    || (*line).len >= 3 as int32_t
                        && (strncmp(
                            (*line).ptr,
                            b"---\0" as *const u8 as *const ::core::ffi::c_char,
                            3 as ::core::ffi::c_int as size_t,
                        ) == 0
                            || strncmp(
                                (*line).ptr,
                                b"+++\0" as *const u8 as *const ::core::ffi::c_char,
                                3 as ::core::ffi::c_int as size_t,
                            ) == 0)
                {
                    current_block_26 = 10886091980245723256;
                } else {
                    hunk = flecs_command_hunk_new(
                        hunks,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                        0 as int32_t,
                    );
                    current_block_26 = 8236137900636309791;
                }
            } else {
                current_block_26 = 8236137900636309791;
            }
            match current_block_26 {
                10886091980245723256 => {}
                _ => {
                    let mut content: flecs_command_line_t = flecs_command_line_t {
                        ptr: (*line).ptr.offset(1 as ::core::ffi::c_int as isize),
                        len: (*line).len - 1 as int32_t,
                    };
                    let mut prefix: ::core::ffi::c_char = (if (*line).len != 0 {
                        *(*line).ptr.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                    } else {
                        ' ' as i32
                    })
                        as ::core::ffi::c_char;
                    if (*line).len == 0 {
                        content.ptr = (*line).ptr;
                        content.len = 0 as ::core::ffi::c_int as int32_t;
                    }
                    if prefix as ::core::ffi::c_int == ' ' as i32 {
                        *(ecs_vec_append(
                            ::core::ptr::null_mut::<ecs_allocator_t>(),
                            &raw mut (*hunk).old_lines,
                            ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
                        ) as *mut flecs_command_line_t)
                            .offset(0 as ::core::ffi::c_int as isize) = content;
                        *(ecs_vec_append(
                            ::core::ptr::null_mut::<ecs_allocator_t>(),
                            &raw mut (*hunk).new_lines,
                            ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
                        ) as *mut flecs_command_line_t)
                            .offset(0 as ::core::ffi::c_int as isize) = content;
                    } else if prefix as ::core::ffi::c_int == '-' as i32 {
                        *(ecs_vec_append(
                            ::core::ptr::null_mut::<ecs_allocator_t>(),
                            &raw mut (*hunk).old_lines,
                            ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
                        ) as *mut flecs_command_line_t)
                            .offset(0 as ::core::ffi::c_int as isize) = content;
                    } else if prefix as ::core::ffi::c_int == '+' as i32 {
                        *(ecs_vec_append(
                            ::core::ptr::null_mut::<ecs_allocator_t>(),
                            &raw mut (*hunk).new_lines,
                            ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
                        ) as *mut flecs_command_line_t)
                            .offset(0 as ::core::ffi::c_int as isize) = content;
                    } else if prefix as ::core::ffi::c_int == '\\' as i32 {
                    } else {
                        ecs_log_(
                            -(3 as int32_t),
                            b"/home/runner/work/flecs/flecs/src/addons/script/modules/command_diff.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            378 as int32_t,
                            b"invalid line %d in patch, expected ' ', '-' or '+': '%.*s'\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            i + 1 as int32_t,
                            (*line).len,
                            (*line).ptr,
                        );
                        ecs_vec_fini(
                            ::core::ptr::null_mut::<ecs_allocator_t>(),
                            &raw mut lines,
                            ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
                        );
                        return -(1 as ::core::ffi::c_int);
                    }
                }
            }
        }
        i += 1;
    }
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut lines,
        ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
    );
    if ecs_vec_count(hunks) == 0 {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/script/modules/command_diff.c\0" as *const u8
                as *const ::core::ffi::c_char,
            387 as int32_t,
            b"patch has no hunks\0" as *const u8 as *const ::core::ffi::c_char,
        );
        return -(1 as ::core::ffi::c_int);
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn flecs_command_line_contains(
    mut line: *const flecs_command_line_t,
    mut text: *const ::core::ffi::c_char,
) -> bool {
    let mut i: int32_t = 0;
    let mut len: int32_t = strlen(text) as int32_t;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i + len <= (*line).len {
        if memcmp(
            (*line).ptr.offset(i as isize) as *const ::core::ffi::c_char
                as *const ::core::ffi::c_void,
            text as *const ::core::ffi::c_void,
            len as size_t,
        ) == 0
        {
            return true_0 != 0;
        }
        i += 1;
    }
    return false_0 != 0;
}
unsafe extern "C" fn flecs_command_hunk_match_at(
    mut code: *const flecs_command_line_t,
    mut pos: int32_t,
    mut old: *const flecs_command_line_t,
    mut old_count: int32_t,
) -> bool {
    let mut k: int32_t = 0;
    k = 0 as ::core::ffi::c_int as int32_t;
    while k < old_count {
        if !flecs_command_line_eq(
            code.offset((pos + k) as isize) as *const flecs_command_line_t,
            old.offset(k as isize) as *const flecs_command_line_t,
        ) {
            return false_0 != 0;
        }
        k += 1;
    }
    return true_0 != 0;
}
unsafe extern "C" fn flecs_command_hunk_near_match(
    mut hunk_index: int32_t,
    mut code: *const flecs_command_line_t,
    mut code_count: int32_t,
    mut start: int32_t,
    mut old: *const flecs_command_line_t,
    mut old_count: int32_t,
) {
    let mut best: int32_t = -(1 as int32_t);
    let mut best_score: int32_t = 0 as int32_t;
    let mut pos: int32_t = 0;
    pos = start;
    while pos < code_count {
        let mut k: int32_t = 0;
        let mut score: int32_t = 0 as int32_t;
        k = 0 as ::core::ffi::c_int as int32_t;
        while k < old_count && pos + k < code_count {
            if flecs_command_line_eq(
                code.offset((pos + k) as isize) as *const flecs_command_line_t,
                old.offset(k as isize) as *const flecs_command_line_t,
            ) {
                score = (score as ::core::ffi::c_int + 2 as ::core::ffi::c_int) as int32_t;
            } else if flecs_command_line_eq_trimmed(
                code.offset((pos + k) as isize) as *const flecs_command_line_t,
                old.offset(k as isize) as *const flecs_command_line_t,
            ) {
                score = (score as ::core::ffi::c_int + 1 as ::core::ffi::c_int) as int32_t;
            }
            k += 1;
        }
        if score > best_score {
            best_score = score;
            best = pos;
        }
        pos += 1;
    }
    let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
    ecs_strbuf_append(
        &raw mut buf,
        b"hunk %d does not match\0" as *const u8 as *const ::core::ffi::c_char,
        hunk_index + 1 as int32_t,
    );
    if best == -(1 as int32_t) {
        ecs_strbuf_appendstrn(
            &raw mut buf,
            b", no similar lines found\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 25]>() as usize).wrapping_sub(1 as usize)
                as int32_t,
        );
    } else {
        ecs_strbuf_append(
            &raw mut buf,
            b", closest match at line %d:\0" as *const u8 as *const ::core::ffi::c_char,
            best + 1 as int32_t,
        );
        let mut k_0: int32_t = 0;
        k_0 = 0 as ::core::ffi::c_int as int32_t;
        while k_0 < old_count {
            if best + k_0 >= code_count {
                ecs_strbuf_append(
                    &raw mut buf,
                    b"\n  line %d: expected '%.*s', found end of script\0" as *const u8
                        as *const ::core::ffi::c_char,
                    best + k_0 + 1 as int32_t,
                    (*old.offset(k_0 as isize)).len,
                    (*old.offset(k_0 as isize)).ptr,
                );
                break;
            } else {
                let mut actual: *const flecs_command_line_t =
                    code.offset((best + k_0) as isize) as *const flecs_command_line_t;
                if !flecs_command_line_eq(
                    actual,
                    old.offset(k_0 as isize) as *const flecs_command_line_t,
                ) {
                    ecs_strbuf_append(
                        &raw mut buf,
                        b"\n  line %d: expected '%.*s', found '%.*s'\0" as *const u8
                            as *const ::core::ffi::c_char,
                        best + k_0 + 1 as int32_t,
                        (*old.offset(k_0 as isize)).len,
                        (*old.offset(k_0 as isize)).ptr,
                        (*actual).len,
                        (*actual).ptr,
                    );
                }
                k_0 += 1;
            }
        }
    }
    let mut msg: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut buf);
    ecs_log_(
        -(3 as int32_t),
        b"/home/runner/work/flecs/flecs/src/addons/script/modules/command_diff.c\0" as *const u8
            as *const ::core::ffi::c_char,
        473 as int32_t,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        msg,
    );
    ecs_os_api.free_.expect("non-null function pointer")(msg as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn flecs_command_append_lines(
    mut out: *mut ecs_vec_t,
    mut lines: *const flecs_command_line_t,
    mut count: int32_t,
) {
    let mut i: int32_t = 0;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        *(ecs_vec_append(
            ::core::ptr::null_mut::<ecs_allocator_t>(),
            out,
            ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
        ) as *mut flecs_command_line_t)
            .offset(0 as ::core::ffi::c_int as isize) = *lines.offset(i as isize);
        i += 1;
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_command_patch(
    mut code: *const ::core::ffi::c_char,
    mut patch: *const ::core::ffi::c_char,
    mut changed_lines: *mut ecs_vec_t,
) -> *mut ::core::ffi::c_char {
    let mut l: *const flecs_command_line_t = ::core::ptr::null::<flecs_command_line_t>();
    let mut line_count: int32_t = 0;
    let mut h: *mut flecs_command_hunk_t = ::core::ptr::null_mut::<flecs_command_hunk_t>();
    let mut i: int32_t = 0;
    let mut pos: int32_t = 0;
    let mut hunk_count: int32_t = 0;
    let mut current_block: u64;
    let mut result: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut hunks: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    let mut lines: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    let mut out: ecs_vec_t = ecs_vec_t {
        array: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        count: 0,
        size: 0,
    };
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut hunks,
        ::core::mem::size_of::<flecs_command_hunk_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<flecs_command_hunk_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_vec_init_w_dbg_info(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut out,
        ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
        0 as int32_t,
        b"vec<flecs_command_line_t>\0" as *const u8 as *const ::core::ffi::c_char,
    );
    flecs_command_split(code, &raw mut lines);
    if !(flecs_command_patch_parse(patch, &raw mut hunks) != 0) {
        l = ecs_vec_first(&raw mut lines) as *const flecs_command_line_t;
        line_count = ecs_vec_count(&raw mut lines);
        h = ecs_vec_first(&raw mut hunks) as *mut flecs_command_hunk_t;
        i = 0;
        pos = 0 as int32_t;
        hunk_count = ecs_vec_count(&raw mut hunks);
        i = 0 as ::core::ffi::c_int as int32_t;
        loop {
            if !(i < hunk_count) {
                current_block = 14220266465818359136;
                break;
            }
            let mut old: *const flecs_command_line_t =
                ecs_vec_first(&raw mut (*h.offset(i as isize)).old_lines)
                    as *const flecs_command_line_t;
            let mut old_count: int32_t = ecs_vec_count(&raw mut (*h.offset(i as isize)).old_lines);
            let mut new_lines: *const flecs_command_line_t =
                ecs_vec_first(&raw mut (*h.offset(i as isize)).new_lines)
                    as *const flecs_command_line_t;
            let mut new_count: int32_t = ecs_vec_count(&raw mut (*h.offset(i as isize)).new_lines);
            let mut start: int32_t = pos;
            let mut match_0: int32_t = -(1 as int32_t);
            if !(*h.offset(i as isize)).anchor.is_null() {
                let mut a: int32_t = 0;
                a = pos;
                while a < line_count {
                    if flecs_command_line_contains(
                        l.offset(a as isize) as *const flecs_command_line_t,
                        (*h.offset(i as isize)).anchor,
                    ) {
                        break;
                    }
                    a += 1;
                }
                if a == line_count {
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/script/modules/command_diff.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        524 as int32_t,
                        b"anchor '%s' of hunk %d not found\0" as *const u8
                            as *const ::core::ffi::c_char,
                        (*h.offset(i as isize)).anchor,
                        i + 1 as int32_t,
                    );
                    current_block = 11330510517446527367;
                    break;
                } else {
                    start = a;
                }
            }
            if old_count == 0 {
                if !(*h.offset(i as isize)).anchor.is_null() {
                    match_0 = start + 1 as int32_t;
                } else if line_count == 0 {
                    match_0 = 0 as ::core::ffi::c_int as int32_t;
                } else {
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/script/modules/command_diff.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        537 as int32_t,
                        b"hunk %d has no context lines and no anchor\0" as *const u8
                            as *const ::core::ffi::c_char,
                        i + 1 as int32_t,
                    );
                    current_block = 11330510517446527367;
                    break;
                }
            } else {
                let mut m: int32_t = 0;
                let mut matches: int32_t = 0 as int32_t;
                m = start;
                while m + old_count <= line_count {
                    if flecs_command_hunk_match_at(l, m, old, old_count) {
                        if matches == 0 {
                            match_0 = m;
                        }
                        matches += 1;
                    }
                    m += 1;
                }
                if matches == 0 {
                    flecs_command_hunk_near_match(i, l, line_count, start, old, old_count);
                    current_block = 11330510517446527367;
                    break;
                } else if matches > 1 as int32_t {
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/script/modules/command_diff.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        559 as int32_t,
                        b"hunk %d matches %d times, add context lines or an anchor to make it unique\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        i + 1 as int32_t,
                        matches,
                    );
                    current_block = 11330510517446527367;
                    break;
                }
            }
            flecs_command_append_lines(
                &raw mut out,
                l.offset(pos as isize) as *const flecs_command_line_t,
                match_0 - pos,
            );
            let mut first_line: int32_t = ecs_vec_count(&raw mut out) + 1 as int32_t;
            flecs_command_append_lines(&raw mut out, new_lines, new_count);
            if !changed_lines.is_null() {
                let mut k: int32_t = 0;
                let mut last_line: int32_t = ecs_vec_count(&raw mut out);
                if last_line < first_line {
                    last_line = first_line;
                }
                k = first_line;
                while k <= last_line {
                    *(ecs_vec_append(
                        ::core::ptr::null_mut::<ecs_allocator_t>(),
                        changed_lines,
                        ::core::mem::size_of::<int32_t>() as ecs_size_t,
                    ) as *mut int32_t)
                        .offset(0 as ::core::ffi::c_int as isize) = k;
                    k += 1;
                }
            }
            pos = match_0 + old_count;
            i += 1;
        }
        match current_block {
            11330510517446527367 => {}
            _ => {
                flecs_command_append_lines(
                    &raw mut out,
                    l.offset(pos as isize) as *const flecs_command_line_t,
                    line_count - pos,
                );
                let mut buf: ecs_strbuf_t = ECS_STRBUF_INIT;
                let mut o: *const flecs_command_line_t =
                    ecs_vec_first(&raw mut out) as *const flecs_command_line_t;
                let mut k_0: int32_t = 0;
                let mut out_count: int32_t = ecs_vec_count(&raw mut out);
                let mut trailing_newline: bool = !code.is_null()
                    && *code.offset(0 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
                    && *code.offset((strlen(code) as ecs_size_t - 1 as ecs_size_t) as isize)
                        as ::core::ffi::c_int
                        == '\n' as i32;
                k_0 = 0 as ::core::ffi::c_int as int32_t;
                while k_0 < out_count {
                    ecs_strbuf_appendstrn(
                        &raw mut buf,
                        (*o.offset(k_0 as isize)).ptr,
                        (*o.offset(k_0 as isize)).len,
                    );
                    if k_0 != out_count - 1 as int32_t
                        || trailing_newline as ::core::ffi::c_int != 0
                        || line_count == 0
                    {
                        ecs_strbuf_appendch(&raw mut buf, '\n' as i32 as ::core::ffi::c_char);
                    }
                    k_0 += 1;
                }
                result = ecs_strbuf_get(&raw mut buf);
                if result.is_null() {
                    result = ecs_os_strdup_(b"\0" as *const u8 as *const ::core::ffi::c_char);
                }
            }
        }
    }
    flecs_command_hunks_fini(&raw mut hunks);
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut lines,
        ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
    );
    ecs_vec_fini(
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        &raw mut out,
        ::core::mem::size_of::<flecs_command_line_t>() as ecs_size_t,
    );
    return result;
}

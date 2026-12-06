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
    fn abort() -> !;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_set_api(os_api: *mut ecs_os_api_t);
    fn ecs_os_set_api_defaults();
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
    fn nanosleep(
        __requested_time: *const timespec,
        __remaining: *mut timespec,
    ) -> ::core::ffi::c_int;
    fn clock_gettime(__clock_id: clockid_t, __tp: *mut timespec) -> ::core::ffi::c_int;
    fn pthread_create(
        __newthread: *mut pthread_t,
        __attr: *const pthread_attr_t,
        __start_routine: Option<
            unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
        >,
        __arg: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn pthread_join(
        __th: pthread_t,
        __thread_return: *mut *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn pthread_self() -> pthread_t;
    fn pthread_mutex_init(
        __mutex: *mut pthread_mutex_t,
        __mutexattr: *const pthread_mutexattr_t,
    ) -> ::core::ffi::c_int;
    fn pthread_mutex_destroy(__mutex: *mut pthread_mutex_t) -> ::core::ffi::c_int;
    fn pthread_mutex_lock(__mutex: *mut pthread_mutex_t) -> ::core::ffi::c_int;
    fn pthread_mutex_unlock(__mutex: *mut pthread_mutex_t) -> ::core::ffi::c_int;
    fn pthread_cond_init(
        __cond: *mut pthread_cond_t,
        __cond_attr: *const pthread_condattr_t,
    ) -> ::core::ffi::c_int;
    fn pthread_cond_destroy(__cond: *mut pthread_cond_t) -> ::core::ffi::c_int;
    fn pthread_cond_signal(__cond: *mut pthread_cond_t) -> ::core::ffi::c_int;
    fn pthread_cond_broadcast(__cond: *mut pthread_cond_t) -> ::core::ffi::c_int;
    fn pthread_cond_wait(
        __cond: *mut pthread_cond_t,
        __mutex: *mut pthread_mutex_t,
    ) -> ::core::ffi::c_int;
    fn dlopen(
        __file: *const ::core::ffi::c_char,
        __mode: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn dlclose(__handle: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
    fn dlsym(
        __handle: *mut ::core::ffi::c_void,
        __name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
}
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __clockid_t = ::core::ffi::c_int;
pub type __syscall_slong_t = ::core::ffi::c_long;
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
pub type intptr_t = isize;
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
pub struct timespec {
    pub tv_sec: __time_t,
    pub tv_nsec: __syscall_slong_t,
}
pub type clockid_t = __clockid_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed {
    pub obj: *mut ::core::ffi::c_void,
    pub fn_0: ecs_os_proc_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union pthread_mutex_t {
    pub __data: __pthread_mutex_s,
    pub __size: [::core::ffi::c_char; 40],
    pub __align: ::core::ffi::c_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __pthread_mutex_s {
    pub __lock: ::core::ffi::c_int,
    pub __count: ::core::ffi::c_uint,
    pub __owner: ::core::ffi::c_int,
    pub __nusers: ::core::ffi::c_uint,
    pub __kind: ::core::ffi::c_int,
    pub __spins: ::core::ffi::c_short,
    pub __elision: ::core::ffi::c_short,
    pub __list: __pthread_list_t,
}
pub type __pthread_list_t = __pthread_internal_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union pthread_cond_t {
    pub __data: __pthread_cond_s,
    pub __size: [::core::ffi::c_char; 48],
    pub __align: ::core::ffi::c_longlong,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __pthread_cond_s {
    pub __wseq: __atomic_wide_counter,
    pub __g1_start: __atomic_wide_counter,
    pub __g_refs: [::core::ffi::c_uint; 2],
    pub __g_size: [::core::ffi::c_uint; 2],
    pub __g1_orig_size: ::core::ffi::c_uint,
    pub __wrefs: ::core::ffi::c_uint,
    pub __g_signals: [::core::ffi::c_uint; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union __atomic_wide_counter {
    pub __value64: ::core::ffi::c_ulonglong,
    pub __value32: C2RustUnnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_0 {
    pub __low: ::core::ffi::c_uint,
    pub __high: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union pthread_condattr_t {
    pub __size: [::core::ffi::c_char; 4],
    pub __align: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union pthread_mutexattr_t {
    pub __size: [::core::ffi::c_char; 4],
    pub __align: ::core::ffi::c_int,
}
pub type pthread_t = ::core::ffi::c_ulong;
#[derive(Copy, Clone)]
#[repr(C)]
pub union pthread_attr_t {
    pub __size: [::core::ffi::c_char; 56],
    pub __align: ::core::ffi::c_long,
}
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const CLOCK_MONOTONIC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const RTLD_NOW: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
unsafe extern "C" fn posix_thread_new(
    mut callback: ecs_os_thread_callback_t,
    mut arg: *mut ::core::ffi::c_void,
) -> ecs_os_thread_t {
    let mut thread: *mut pthread_t = ecs_os_api.malloc_.expect("non-null function pointer")(
        ::core::mem::size_of::<pthread_t>() as ecs_size_t,
    ) as *mut pthread_t;
    if pthread_create(
        thread,
        ::core::ptr::null::<pthread_attr_t>(),
        callback
            as Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void>,
        arg,
    ) != 0 as ::core::ffi::c_int
    {
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    return thread as uintptr_t as ecs_os_thread_t;
}
unsafe extern "C" fn posix_thread_join(mut thread: ecs_os_thread_t) -> *mut ::core::ffi::c_void {
    let mut arg: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
    let mut thr: *mut pthread_t = thread as uintptr_t as *mut pthread_t;
    pthread_join(*thr, &raw mut arg);
    ecs_os_api.free_.expect("non-null function pointer")(thr as *mut ::core::ffi::c_void);
    return arg;
}
unsafe extern "C" fn posix_thread_self() -> ecs_os_thread_id_t {
    return pthread_self() as ecs_os_thread_id_t;
}
unsafe extern "C" fn posix_ainc(mut count: *mut int32_t) -> int32_t {
    let mut value: ::core::ffi::c_int = 0;
    let fresh6 = count;
    let fresh7 = 1 as ::core::ffi::c_int;
    value = (::core::intrinsics::atomic_xadd_seqcst(fresh6, fresh7) + fresh7) as ::core::ffi::c_int;
    return value as int32_t;
}
unsafe extern "C" fn posix_adec(mut count: *mut int32_t) -> int32_t {
    let mut value: int32_t = 0;
    let fresh4 = count;
    let fresh5 = 1 as ::core::ffi::c_int;
    value = ::core::intrinsics::atomic_xsub_seqcst(fresh4, fresh5) - fresh5;
    return value;
}
unsafe extern "C" fn posix_lainc(mut count: *mut int64_t) -> int64_t {
    let mut value: int64_t = 0;
    let fresh2 = count;
    let fresh3 = 1 as ::core::ffi::c_int as int64_t;
    value = ::core::intrinsics::atomic_xadd_seqcst(fresh2, fresh3) + fresh3;
    return value;
}
unsafe extern "C" fn posix_ladec(mut count: *mut int64_t) -> int64_t {
    let mut value: int64_t = 0;
    let fresh0 = count;
    let fresh1 = 1 as ::core::ffi::c_int as int64_t;
    value = ::core::intrinsics::atomic_xsub_seqcst(fresh0, fresh1) - fresh1;
    return value;
}
unsafe extern "C" fn posix_mutex_new() -> ecs_os_mutex_t {
    let mut mutex: *mut pthread_mutex_t = ecs_os_api.malloc_.expect("non-null function pointer")(
        ::core::mem::size_of::<pthread_mutex_t>() as ecs_size_t,
    ) as *mut pthread_mutex_t;
    if pthread_mutex_init(mutex, ::core::ptr::null::<pthread_mutexattr_t>()) != 0 {
        abort();
    }
    return mutex as uintptr_t as ecs_os_mutex_t;
}
unsafe extern "C" fn posix_mutex_free(mut m: ecs_os_mutex_t) {
    let mut mutex: *mut pthread_mutex_t = m as intptr_t as *mut pthread_mutex_t;
    pthread_mutex_destroy(mutex);
    ecs_os_api.free_.expect("non-null function pointer")(mutex as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn posix_mutex_lock(mut m: ecs_os_mutex_t) {
    let mut mutex: *mut pthread_mutex_t = m as intptr_t as *mut pthread_mutex_t;
    if pthread_mutex_lock(mutex) != 0 {
        abort();
    }
}
unsafe extern "C" fn posix_mutex_unlock(mut m: ecs_os_mutex_t) {
    let mut mutex: *mut pthread_mutex_t = m as intptr_t as *mut pthread_mutex_t;
    if pthread_mutex_unlock(mutex) != 0 {
        abort();
    }
}
unsafe extern "C" fn posix_cond_new() -> ecs_os_cond_t {
    let mut cond: *mut pthread_cond_t = ecs_os_api.malloc_.expect("non-null function pointer")(
        ::core::mem::size_of::<pthread_cond_t>() as ecs_size_t,
    ) as *mut pthread_cond_t;
    if pthread_cond_init(cond, ::core::ptr::null::<pthread_condattr_t>()) != 0 {
        abort();
    }
    return cond as uintptr_t as ecs_os_cond_t;
}
unsafe extern "C" fn posix_cond_free(mut c: ecs_os_cond_t) {
    let mut cond: *mut pthread_cond_t = c as intptr_t as *mut pthread_cond_t;
    if pthread_cond_destroy(cond) != 0 {
        abort();
    }
    ecs_os_api.free_.expect("non-null function pointer")(cond as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn posix_cond_signal(mut c: ecs_os_cond_t) {
    let mut cond: *mut pthread_cond_t = c as intptr_t as *mut pthread_cond_t;
    if pthread_cond_signal(cond) != 0 {
        abort();
    }
}
unsafe extern "C" fn posix_cond_broadcast(mut c: ecs_os_cond_t) {
    let mut cond: *mut pthread_cond_t = c as intptr_t as *mut pthread_cond_t;
    if pthread_cond_broadcast(cond) != 0 {
        abort();
    }
}
unsafe extern "C" fn posix_cond_wait(mut c: ecs_os_cond_t, mut m: ecs_os_mutex_t) {
    let mut cond: *mut pthread_cond_t = c as intptr_t as *mut pthread_cond_t;
    let mut mutex: *mut pthread_mutex_t = m as intptr_t as *mut pthread_mutex_t;
    if pthread_cond_wait(cond, mutex) != 0 {
        abort();
    }
}
static mut posix_time_initialized: bool = false;
static mut posix_time_start: uint64_t = 0;
unsafe extern "C" fn posix_time_setup() {
    if posix_time_initialized {
        return;
    }
    posix_time_initialized = true_0 != 0;
    let mut ts: timespec = timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    clock_gettime(CLOCK_MONOTONIC as clockid_t, &raw mut ts);
    posix_time_start = (ts.tv_sec as uint64_t)
        .wrapping_mul(1000000000 as uint64_t)
        .wrapping_add(ts.tv_nsec as uint64_t);
}
unsafe extern "C" fn posix_sleep(mut sec: int32_t, mut nanosec: int32_t) {
    let mut sleepTime: timespec = timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    if !(sec >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"sec >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/os_api_impl/posix_impl.inl\0" as *const u8
                as *const ::core::ffi::c_char,
            240 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if sec >= 0 as int32_t {
        } else {
            __assert_fail(
                b"sec >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/os_api_impl/posix_impl.inl\0"
                    as *const u8 as *const ::core::ffi::c_char,
                240 as ::core::ffi::c_uint,
                b"void posix_sleep(int32_t, int32_t)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(nanosec >= 0 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"nanosec >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/os_api_impl/posix_impl.inl\0" as *const u8
                as *const ::core::ffi::c_char,
            241 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if nanosec >= 0 as int32_t {
        } else {
            __assert_fail(
                b"nanosec >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/os_api_impl/posix_impl.inl\0"
                    as *const u8 as *const ::core::ffi::c_char,
                241 as ::core::ffi::c_uint,
                b"void posix_sleep(int32_t, int32_t)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    sleepTime.tv_sec = sec as __time_t;
    sleepTime.tv_nsec = nanosec as __syscall_slong_t;
    if nanosleep(&raw mut sleepTime, ::core::ptr::null_mut::<timespec>()) != 0 {
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/os_api_impl/posix_impl.inl\0" as *const u8
                as *const ::core::ffi::c_char,
            246 as int32_t,
            b"nanosleep failed\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn posix_time_now() -> uint64_t {
    if !(posix_time_initialized as ::core::ffi::c_int != 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"posix_time_initialized != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/os_api_impl/posix_impl.inl\0" as *const u8
                as *const ::core::ffi::c_char,
            262 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if posix_time_initialized as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        } else {
            __assert_fail(
                b"posix_time_initialized != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/os_api_impl/posix_impl.inl\0"
                    as *const u8 as *const ::core::ffi::c_char,
                262 as ::core::ffi::c_uint,
                b"uint64_t posix_time_now(void)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut now: uint64_t = 0;
    let mut ts: timespec = timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    clock_gettime(CLOCK_MONOTONIC as clockid_t, &raw mut ts);
    now = (ts.tv_sec as uint64_t)
        .wrapping_mul(1000 as uint64_t)
        .wrapping_mul(1000 as uint64_t)
        .wrapping_mul(1000 as uint64_t)
        .wrapping_add(ts.tv_nsec as uint64_t);
    return now;
}
unsafe extern "C" fn posix_dlopen(mut libname: *const ::core::ffi::c_char) -> ecs_os_dl_t {
    return dlopen(libname, RTLD_NOW) as uintptr_t as ecs_os_dl_t;
}
unsafe extern "C" fn posix_dlproc(
    mut lib: ecs_os_dl_t,
    mut procname: *const ::core::ffi::c_char,
) -> ecs_os_proc_t {
    let mut u: C2RustUnnamed =
        ::core::mem::transmute::<_, C2RustUnnamed>([0u8; ::core::mem::size_of::<C2RustUnnamed>()]);
    u.obj = dlsym(lib as uintptr_t as *mut ::core::ffi::c_void, procname);
    return u.fn_0;
}
unsafe extern "C" fn posix_dlclose(mut lib: ecs_os_dl_t) {
    dlclose(lib as uintptr_t as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_set_os_api_impl() {
    ecs_os_set_api_defaults();
    let mut api: ecs_os_api_t = ecs_os_api;
    api.thread_new_ = Some(
        posix_thread_new
            as unsafe extern "C" fn(
                ecs_os_thread_callback_t,
                *mut ::core::ffi::c_void,
            ) -> ecs_os_thread_t,
    ) as ecs_os_api_thread_new_t;
    api.thread_join_ = Some(
        posix_thread_join as unsafe extern "C" fn(ecs_os_thread_t) -> *mut ::core::ffi::c_void,
    ) as ecs_os_api_thread_join_t;
    api.thread_self_ = Some(posix_thread_self as unsafe extern "C" fn() -> ecs_os_thread_id_t)
        as ecs_os_api_thread_self_t;
    api.task_new_ = Some(
        posix_thread_new
            as unsafe extern "C" fn(
                ecs_os_thread_callback_t,
                *mut ::core::ffi::c_void,
            ) -> ecs_os_thread_t,
    ) as ecs_os_api_thread_new_t;
    api.task_join_ = Some(
        posix_thread_join as unsafe extern "C" fn(ecs_os_thread_t) -> *mut ::core::ffi::c_void,
    ) as ecs_os_api_thread_join_t;
    api.ainc_ =
        Some(posix_ainc as unsafe extern "C" fn(*mut int32_t) -> int32_t) as ecs_os_api_ainc_t;
    api.adec_ =
        Some(posix_adec as unsafe extern "C" fn(*mut int32_t) -> int32_t) as ecs_os_api_ainc_t;
    api.lainc_ =
        Some(posix_lainc as unsafe extern "C" fn(*mut int64_t) -> int64_t) as ecs_os_api_lainc_t;
    api.ladec_ =
        Some(posix_ladec as unsafe extern "C" fn(*mut int64_t) -> int64_t) as ecs_os_api_lainc_t;
    api.mutex_new_ =
        Some(posix_mutex_new as unsafe extern "C" fn() -> ecs_os_mutex_t) as ecs_os_api_mutex_new_t;
    api.mutex_free_ = Some(posix_mutex_free as unsafe extern "C" fn(ecs_os_mutex_t) -> ())
        as ecs_os_api_mutex_free_t;
    api.mutex_lock_ = Some(posix_mutex_lock as unsafe extern "C" fn(ecs_os_mutex_t) -> ())
        as ecs_os_api_mutex_lock_t;
    api.mutex_unlock_ = Some(posix_mutex_unlock as unsafe extern "C" fn(ecs_os_mutex_t) -> ())
        as ecs_os_api_mutex_lock_t;
    api.cond_new_ =
        Some(posix_cond_new as unsafe extern "C" fn() -> ecs_os_cond_t) as ecs_os_api_cond_new_t;
    api.cond_free_ = Some(posix_cond_free as unsafe extern "C" fn(ecs_os_cond_t) -> ())
        as ecs_os_api_cond_free_t;
    api.cond_signal_ = Some(posix_cond_signal as unsafe extern "C" fn(ecs_os_cond_t) -> ())
        as ecs_os_api_cond_signal_t;
    api.cond_broadcast_ = Some(posix_cond_broadcast as unsafe extern "C" fn(ecs_os_cond_t) -> ())
        as ecs_os_api_cond_broadcast_t;
    api.cond_wait_ =
        Some(posix_cond_wait as unsafe extern "C" fn(ecs_os_cond_t, ecs_os_mutex_t) -> ())
            as ecs_os_api_cond_wait_t;
    api.sleep_ =
        Some(posix_sleep as unsafe extern "C" fn(int32_t, int32_t) -> ()) as ecs_os_api_sleep_t;
    api.now_ = Some(posix_time_now as unsafe extern "C" fn() -> uint64_t) as ecs_os_api_now_t;
    api.dlopen_ =
        Some(posix_dlopen as unsafe extern "C" fn(*const ::core::ffi::c_char) -> ecs_os_dl_t)
            as ecs_os_api_dlopen_t;
    api.dlproc_ = Some(
        posix_dlproc
            as unsafe extern "C" fn(ecs_os_dl_t, *const ::core::ffi::c_char) -> ecs_os_proc_t,
    ) as ecs_os_api_dlproc_t;
    api.dlclose_ =
        Some(posix_dlclose as unsafe extern "C" fn(ecs_os_dl_t) -> ()) as ecs_os_api_dlclose_t;
    posix_time_setup();
    ecs_os_set_api(&raw mut api);
}

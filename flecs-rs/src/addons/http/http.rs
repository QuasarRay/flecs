use ::c2rust_bitfields;
use ::libc;
extern "C" {
    pub type _IO_wide_data;
    pub type _IO_codecvt;
    pub type _IO_marker;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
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
    fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strchr(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strtoll(
        __nptr: *const ::core::ffi::c_char,
        __endptr: *mut *mut ::core::ffi::c_char,
        __base: ::core::ffi::c_int,
    ) -> ::core::ffi::c_longlong;
    fn flecs_sparse_init(
        result: *mut ecs_sparse_t,
        allocator: *mut ecs_allocator_t,
        page_allocator: *mut ecs_block_allocator_t,
        size: ecs_size_t,
    );
    fn flecs_sparse_fini(sparse: *mut ecs_sparse_t);
    fn flecs_sparse_add(
        sparse: *mut ecs_sparse_t,
        elem_size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_last_id(sparse: *const ecs_sparse_t) -> uint64_t;
    fn flecs_sparse_new_id(sparse: *mut ecs_sparse_t) -> uint64_t;
    fn flecs_sparse_remove(sparse: *mut ecs_sparse_t, size: ecs_size_t, id: uint64_t) -> bool;
    fn flecs_sparse_get_dense(
        sparse: *const ecs_sparse_t,
        elem_size: ecs_size_t,
        index: int32_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_sparse_count(sparse: *const ecs_sparse_t) -> int32_t;
    fn ecs_map_iter(map: *const ecs_map_t) -> ecs_map_iter_t;
    fn ecs_map_next(iter: *mut ecs_map_iter_t) -> bool;
    fn ecs_strbuf_append(buffer: *mut ecs_strbuf_t, fmt: *const ::core::ffi::c_char, ...);
    fn ecs_strbuf_appendstr(buffer: *mut ecs_strbuf_t, str: *const ::core::ffi::c_char);
    fn ecs_strbuf_appendch(buffer: *mut ecs_strbuf_t, ch: ::core::ffi::c_char);
    fn ecs_strbuf_appendint(buffer: *mut ecs_strbuf_t, v: int64_t);
    fn ecs_strbuf_mergebuff(dst_buffer: *mut ecs_strbuf_t, src_buffer: *mut ecs_strbuf_t);
    fn ecs_strbuf_appendstrn(
        buffer: *mut ecs_strbuf_t,
        str: *const ::core::ffi::c_char,
        n: int32_t,
    );
    fn ecs_strbuf_get(buffer: *mut ecs_strbuf_t) -> *mut ::core::ffi::c_char;
    fn ecs_strbuf_reset(buffer: *mut ecs_strbuf_t);
    fn ecs_strbuf_written(buffer: *const ecs_strbuf_t) -> int32_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn ecs_os_strerror(err: ::core::ffi::c_int) -> *const ::core::ffi::c_char;
    fn ecs_time_measure(start: *mut ecs_time_t) -> ::core::ffi::c_double;
    fn ecs_os_memdup(src: *const ::core::ffi::c_void, size: ecs_size_t)
        -> *mut ::core::ffi::c_void;
    fn ecs_os_has_threading() -> bool;
    fn flecs_hashmap_init_(
        hm: *mut ecs_hashmap_t,
        key_size: ecs_size_t,
        value_size: ecs_size_t,
        hash: ecs_hash_value_action_t,
        compare: ecs_compare_action_t,
        allocator: *mut ecs_allocator_t,
    );
    fn flecs_hashmap_fini(map: *mut ecs_hashmap_t);
    fn flecs_hashmap_get_(
        map: *const ecs_hashmap_t,
        key_size: ecs_size_t,
        key: *const ::core::ffi::c_void,
        value_size: ecs_size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_hashmap_ensure_(
        map: *mut ecs_hashmap_t,
        key_size: ecs_size_t,
        key: *const ::core::ffi::c_void,
        value_size: ecs_size_t,
    ) -> flecs_hashmap_result_t;
    fn flecs_hm_bucket_remove(
        map: *mut ecs_hashmap_t,
        bucket: *mut ecs_hm_bucket_t,
        hash: uint64_t,
    );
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
    fn flecs_ito_(
        dst_size: size_t,
        dst_signed: bool,
        lt_zero: bool,
        value: uint64_t,
        err: *const ::core::ffi::c_char,
    ) -> uint64_t;
    fn flecs_hash(data: *const ::core::ffi::c_void, length: ecs_size_t) -> uint64_t;
    fn __errno_location() -> *mut ::core::ffi::c_int;
    fn close(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn socket(
        __domain: ::core::ffi::c_int,
        __type: ::core::ffi::c_int,
        __protocol: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn bind(
        __fd: ::core::ffi::c_int,
        __addr: *const sockaddr,
        __len: socklen_t,
    ) -> ::core::ffi::c_int;
    fn send(
        __fd: ::core::ffi::c_int,
        __buf: *const ::core::ffi::c_void,
        __n: size_t,
        __flags: ::core::ffi::c_int,
    ) -> ssize_t;
    fn recv(
        __fd: ::core::ffi::c_int,
        __buf: *mut ::core::ffi::c_void,
        __n: size_t,
        __flags: ::core::ffi::c_int,
    ) -> ssize_t;
    fn setsockopt(
        __fd: ::core::ffi::c_int,
        __level: ::core::ffi::c_int,
        __optname: ::core::ffi::c_int,
        __optval: *const ::core::ffi::c_void,
        __optlen: socklen_t,
    ) -> ::core::ffi::c_int;
    fn listen(__fd: ::core::ffi::c_int, __n: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn accept(
        __fd: ::core::ffi::c_int,
        __addr: *mut sockaddr,
        __addr_len: *mut socklen_t,
    ) -> ::core::ffi::c_int;
    fn shutdown(__fd: ::core::ffi::c_int, __how: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn htonl(__hostlong: uint32_t) -> uint32_t;
    fn htons(__hostshort: uint16_t) -> uint16_t;
    fn inet_pton(
        __af: ::core::ffi::c_int,
        __cp: *const ::core::ffi::c_char,
        __buf: *mut ::core::ffi::c_void,
    ) -> ::core::ffi::c_int;
    fn getnameinfo(
        __sa: *const sockaddr,
        __salen: socklen_t,
        __host: *mut ::core::ffi::c_char,
        __hostlen: socklen_t,
        __serv: *mut ::core::ffi::c_char,
        __servlen: socklen_t,
        __flags: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn signal(__sig: ::core::ffi::c_int, __handler: __sighandler_t) -> __sighandler_t;
    fn fcntl(__fd: ::core::ffi::c_int, __cmd: ::core::ffi::c_int, ...) -> ::core::ffi::c_int;
}
pub type __uint16_t = u16;
pub type __int32_t = i32;
pub type __uint32_t = u32;
pub type __int64_t = i64;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
pub type __ssize_t = ::core::ffi::c_long;
pub type __socklen_t = ::core::ffi::c_uint;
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
pub type ssize_t = __ssize_t;
pub type int32_t = __int32_t;
pub type int64_t = __int64_t;
pub type uint16_t = __uint16_t;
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
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct ecs_map_t {
    pub buckets: *mut ecs_bucket_t,
    pub bucket_count: int32_t,
    #[bitfield(name = "count", ty = "::core::ffi::c_uint", bits = "0..=25")]
    #[bitfield(name = "bucket_shift", ty = "::core::ffi::c_uint", bits = "26..=31")]
    pub count_bucket_shift: [u8; 4],
    pub allocator: *mut ecs_allocator_t,
    pub change_count: int32_t,
    pub last_iterated: ecs_map_key_t,
}
pub type ecs_map_key_t = ecs_map_data_t;
pub type ecs_map_data_t = uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_bucket_t {
    pub first: *mut ecs_bucket_entry_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_bucket_entry_t {
    pub key: ecs_map_key_t,
    pub value: ecs_map_val_t,
    pub next: *mut ecs_bucket_entry_t,
}
pub type ecs_map_val_t = ecs_map_data_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_hashmap_t {
    pub hash: ecs_hash_value_action_t,
    pub compare: ecs_compare_action_t,
    pub key_size: ecs_size_t,
    pub value_size: ecs_size_t,
    pub value_offset: ecs_size_t,
    pub bucket_size: ecs_size_t,
    pub impl_0: ecs_map_t,
}
pub type ecs_compare_action_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
pub type ecs_hash_value_action_t =
    Option<unsafe extern "C" fn(*const ::core::ffi::c_void) -> uint64_t>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_map_iter_t {
    pub map: *const ecs_map_t,
    pub bucket: *mut ecs_bucket_t,
    pub entry: *mut ecs_bucket_entry_t,
    pub res: *mut ecs_map_data_t,
    pub change_count: int32_t,
}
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
pub struct ecs_hm_bucket_t {
    pub next: *mut ecs_hm_bucket_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct flecs_hashmap_result_t {
    pub key: *mut ::core::ffi::c_void,
    pub value: *mut ::core::ffi::c_void,
    pub hash: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_server_t {
    pub should_run: bool,
    pub running: bool,
    pub sock: ecs_http_socket_t,
    pub lock: ecs_os_mutex_t,
    pub thread: ecs_os_thread_t,
    pub callback: ecs_http_reply_action_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub cache_timeout: ::core::ffi::c_double,
    pub cache_purge_timeout: ::core::ffi::c_double,
    pub connections: ecs_sparse_t,
    pub initialized: bool,
    pub port: uint16_t,
    pub ipaddr: *const ::core::ffi::c_char,
    pub dequeue_timeout: ::core::ffi::c_double,
    pub stats_timeout: ::core::ffi::c_double,
    pub request_time: ::core::ffi::c_double,
    pub request_time_total: ::core::ffi::c_double,
    pub requests_processed: int32_t,
    pub requests_processed_total: int32_t,
    pub dequeue_count: int32_t,
    pub send_queue: ecs_http_send_queue_t,
    pub request_cache: ecs_hashmap_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_send_queue_t {
    pub requests: [ecs_http_send_request_t; 256],
    pub head: int32_t,
    pub tail: int32_t,
    pub thread: ecs_os_thread_t,
    pub wait_ms: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_send_request_t {
    pub sock: ecs_http_socket_t,
    pub headers: *mut ::core::ffi::c_char,
    pub header_length: int32_t,
    pub content: *mut ::core::ffi::c_char,
    pub content_length: int32_t,
}
pub type ecs_http_socket_t = ::core::ffi::c_int;
pub type ecs_http_reply_action_t = Option<
    unsafe extern "C" fn(
        *const ecs_http_request_t,
        *mut ecs_http_reply_t,
        *mut ::core::ffi::c_void,
    ) -> bool,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_reply_t {
    pub code: ::core::ffi::c_int,
    pub body: ecs_strbuf_t,
    pub status: *const ::core::ffi::c_char,
    pub content_type: *const ::core::ffi::c_char,
    pub headers: ecs_strbuf_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_request_t {
    pub id: uint64_t,
    pub method: ecs_http_method_t,
    pub path: *mut ::core::ffi::c_char,
    pub body: *mut ::core::ffi::c_char,
    pub headers: [ecs_http_key_value_t; 32],
    pub params: [ecs_http_key_value_t; 32],
    pub header_count: int32_t,
    pub param_count: int32_t,
    pub conn: *mut ecs_http_connection_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_connection_t {
    pub id: uint64_t,
    pub server: *mut ecs_http_server_t,
    pub host: [::core::ffi::c_char; 128],
    pub port: [::core::ffi::c_char; 16],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_key_value_t {
    pub key: *const ::core::ffi::c_char,
    pub value: *const ::core::ffi::c_char,
}
pub type ecs_http_method_t = ::core::ffi::c_uint;
pub const EcsHttpMethodUnsupported: ecs_http_method_t = 5;
pub const EcsHttpOptions: ecs_http_method_t = 4;
pub const EcsHttpDelete: ecs_http_method_t = 3;
pub const EcsHttpPut: ecs_http_method_t = 2;
pub const EcsHttpPost: ecs_http_method_t = 1;
pub const EcsHttpGet: ecs_http_method_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_server_desc_t {
    pub callback: ecs_http_reply_action_t,
    pub ctx: *mut ::core::ffi::c_void,
    pub port: uint16_t,
    pub ipaddr: *const ::core::ffi::c_char,
    pub send_queue_wait_ms: int32_t,
    pub cache_timeout: ::core::ffi::c_double,
    pub cache_purge_timeout: ::core::ffi::c_double,
}
pub type __sighandler_t = Option<unsafe extern "C" fn(::core::ffi::c_int) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_request_key_t {
    pub array: *const ::core::ffi::c_char,
    pub count: ecs_size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_request_entry_t {
    pub content: *mut ::core::ffi::c_char,
    pub content_length: int32_t,
    pub code: ::core::ffi::c_int,
    pub time: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_connection_impl_t {
    pub pub_0: ecs_http_connection_t,
    pub sock: ecs_http_socket_t,
    pub request: ecs_http_request_impl_t,
    pub dequeue_timeout: ::core::ffi::c_double,
    pub dequeue_retries: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_request_impl_t {
    pub pub_0: ecs_http_request_t,
    pub res: *mut ::core::ffi::c_char,
    pub req_len: int32_t,
}
pub const SHUT_RDWR: C2RustUnnamed_1 = 2;
pub const MSG_NOSIGNAL: C2RustUnnamed_0 = 16384;
pub type in_port_t = uint16_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in {
    pub sin_family: sa_family_t,
    pub sin_port: in_port_t,
    pub sin_addr: in_addr,
    pub sin_zero: [::core::ffi::c_uchar; 8],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in_addr {
    pub s_addr: in_addr_t,
}
pub type in_addr_t = uint32_t;
pub type sa_family_t = ::core::ffi::c_ushort;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr {
    pub sa_family: sa_family_t,
    pub sa_data: [::core::ffi::c_char; 14],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_storage {
    pub ss_family: sa_family_t,
    pub __ss_padding: [::core::ffi::c_char; 118],
    pub __ss_align: ::core::ffi::c_ulong,
}
pub type socklen_t = __socklen_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct http_conn_res_t {
    pub conn: *mut ecs_http_connection_impl_t,
    pub id: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_http_fragment_t {
    pub buf: ecs_strbuf_t,
    pub method: ecs_http_method_t,
    pub body_offset: int32_t,
    pub line_offset: int32_t,
    pub scan: int32_t,
    pub content_length: int32_t,
    pub invalid: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed {
    pub name: *const ::core::ffi::c_char,
    pub kind: ecs_http_method_t,
}
pub const IPPROTO_IPV6: C2RustUnnamed_2 = 41;
pub const IPPROTO_TCP: C2RustUnnamed_2 = 6;
pub const SOCK_STREAM: __socket_type = 1;
pub type __socket_type = ::core::ffi::c_uint;
pub const SOCK_NONBLOCK: __socket_type = 2048;
pub const SOCK_CLOEXEC: __socket_type = 524288;
pub const SOCK_PACKET: __socket_type = 10;
pub const SOCK_DCCP: __socket_type = 6;
pub const SOCK_SEQPACKET: __socket_type = 5;
pub const SOCK_RDM: __socket_type = 4;
pub const SOCK_RAW: __socket_type = 3;
pub const SOCK_DGRAM: __socket_type = 2;
pub type C2RustUnnamed_0 = ::core::ffi::c_uint;
pub const MSG_CMSG_CLOEXEC: C2RustUnnamed_0 = 1073741824;
pub const MSG_FASTOPEN: C2RustUnnamed_0 = 536870912;
pub const MSG_ZEROCOPY: C2RustUnnamed_0 = 67108864;
pub const MSG_BATCH: C2RustUnnamed_0 = 262144;
pub const MSG_WAITFORONE: C2RustUnnamed_0 = 65536;
pub const MSG_MORE: C2RustUnnamed_0 = 32768;
pub const MSG_ERRQUEUE: C2RustUnnamed_0 = 8192;
pub const MSG_RST: C2RustUnnamed_0 = 4096;
pub const MSG_CONFIRM: C2RustUnnamed_0 = 2048;
pub const MSG_SYN: C2RustUnnamed_0 = 1024;
pub const MSG_FIN: C2RustUnnamed_0 = 512;
pub const MSG_WAITALL: C2RustUnnamed_0 = 256;
pub const MSG_EOR: C2RustUnnamed_0 = 128;
pub const MSG_DONTWAIT: C2RustUnnamed_0 = 64;
pub const MSG_TRUNC: C2RustUnnamed_0 = 32;
pub const MSG_PROXY: C2RustUnnamed_0 = 16;
pub const MSG_CTRUNC: C2RustUnnamed_0 = 8;
pub const MSG_DONTROUTE: C2RustUnnamed_0 = 4;
pub const MSG_PEEK: C2RustUnnamed_0 = 2;
pub const MSG_OOB: C2RustUnnamed_0 = 1;
pub type C2RustUnnamed_1 = ::core::ffi::c_uint;
pub const SHUT_WR: C2RustUnnamed_1 = 1;
pub const SHUT_RD: C2RustUnnamed_1 = 0;
pub type C2RustUnnamed_2 = ::core::ffi::c_uint;
pub const IPPROTO_MAX: C2RustUnnamed_2 = 263;
pub const IPPROTO_MPTCP: C2RustUnnamed_2 = 262;
pub const IPPROTO_RAW: C2RustUnnamed_2 = 255;
pub const IPPROTO_ETHERNET: C2RustUnnamed_2 = 143;
pub const IPPROTO_MPLS: C2RustUnnamed_2 = 137;
pub const IPPROTO_UDPLITE: C2RustUnnamed_2 = 136;
pub const IPPROTO_SCTP: C2RustUnnamed_2 = 132;
pub const IPPROTO_L2TP: C2RustUnnamed_2 = 115;
pub const IPPROTO_COMP: C2RustUnnamed_2 = 108;
pub const IPPROTO_PIM: C2RustUnnamed_2 = 103;
pub const IPPROTO_ENCAP: C2RustUnnamed_2 = 98;
pub const IPPROTO_BEETPH: C2RustUnnamed_2 = 94;
pub const IPPROTO_MTP: C2RustUnnamed_2 = 92;
pub const IPPROTO_AH: C2RustUnnamed_2 = 51;
pub const IPPROTO_ESP: C2RustUnnamed_2 = 50;
pub const IPPROTO_GRE: C2RustUnnamed_2 = 47;
pub const IPPROTO_RSVP: C2RustUnnamed_2 = 46;
pub const IPPROTO_DCCP: C2RustUnnamed_2 = 33;
pub const IPPROTO_TP: C2RustUnnamed_2 = 29;
pub const IPPROTO_IDP: C2RustUnnamed_2 = 22;
pub const IPPROTO_UDP: C2RustUnnamed_2 = 17;
pub const IPPROTO_PUP: C2RustUnnamed_2 = 12;
pub const IPPROTO_EGP: C2RustUnnamed_2 = 8;
pub const IPPROTO_IPIP: C2RustUnnamed_2 = 4;
pub const IPPROTO_IGMP: C2RustUnnamed_2 = 2;
pub const IPPROTO_ICMP: C2RustUnnamed_2 = 1;
pub const IPPROTO_IP: C2RustUnnamed_2 = 0;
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
pub const ECS_HTTP_HEADER_COUNT_MAX: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const ECS_HTTP_QUERY_PARAM_COUNT_MAX: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
pub const ECS_HTTP_REPLY_INIT: ecs_http_reply_t = ecs_http_reply_t {
    code: 200 as ::core::ffi::c_int,
    body: ECS_STRBUF_INIT,
    status: b"OK\0" as *const u8 as *const ::core::ffi::c_char,
    content_type: b"application/json\0" as *const u8 as *const ::core::ffi::c_char,
    headers: ECS_STRBUF_INIT,
};
pub const flecs_signed_size_t__: ::core::ffi::c_int = false_0;
pub const flecs_signed_int32_t__: ::core::ffi::c_int = true_0;
pub const flecs_signed_uint32_t__: ::core::ffi::c_int = false_0;
pub const EBADF: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const EADDRINUSE: ::core::ffi::c_int = 98 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const PF_INET: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const PF_INET6: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const AF_INET: ::core::ffi::c_int = PF_INET;
pub const AF_INET6: ::core::ffi::c_int = PF_INET6;
pub const SOMAXCONN: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const SOL_SOCKET: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const SO_KEEPALIVE: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const SO_REUSEADDR: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SO_RCVTIMEO: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const IPV6_V6ONLY: ::core::ffi::c_int = 26 as ::core::ffi::c_int;
pub const INADDR_ANY: in_addr_t = 0 as ::core::ffi::c_int as in_addr_t;
pub const NI_NUMERICHOST: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const NI_NUMERICSERV: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const SIGPIPE: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const O_NONBLOCK: ::core::ffi::c_int = 0o4000 as ::core::ffi::c_int;
pub const F_GETFL: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const F_SETFL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ECS_HTTP_CONNECTION_PURGE_TIMEOUT: ::core::ffi::c_double = 1.0f64;
pub const ECS_HTTP_CONNECTION_PURGE_RETRY_COUNT: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const ECS_HTTP_REQUEST_RECV_RETRY: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const ECS_HTTP_MIN_DEQUEUE_INTERVAL: ::core::ffi::c_int = 50 as ::core::ffi::c_int;
pub const ECS_HTTP_MIN_STATS_INTERVAL: ::core::ffi::c_int =
    10 as ::core::ffi::c_int * 1000 as ::core::ffi::c_int;
pub const ECS_HTTP_SEND_RECV_BUFFER_SIZE: ::core::ffi::c_int =
    64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ECS_HTTP_REQUEST_LEN_MAX: ::core::ffi::c_int =
    10 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int;
pub const ECS_HTTP_SEND_QUEUE_MAX: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
#[no_mangle]
pub static mut ecs_http_request_received_count: int64_t = 0 as int64_t;
#[no_mangle]
pub static mut ecs_http_request_invalid_count: int64_t = 0 as int64_t;
#[no_mangle]
pub static mut ecs_http_request_handled_ok_count: int64_t = 0 as int64_t;
#[no_mangle]
pub static mut ecs_http_request_handled_error_count: int64_t = 0 as int64_t;
#[no_mangle]
pub static mut ecs_http_request_not_handled_count: int64_t = 0 as int64_t;
#[no_mangle]
pub static mut ecs_http_request_preflight_count: int64_t = 0 as int64_t;
#[no_mangle]
pub static mut ecs_http_send_ok_count: int64_t = 0 as int64_t;
#[no_mangle]
pub static mut ecs_http_send_error_count: int64_t = 0 as int64_t;
#[no_mangle]
pub static mut ecs_http_busy_count: int64_t = 0 as int64_t;
unsafe extern "C" fn http_send(
    mut sock: ecs_http_socket_t,
    mut buf: *const ::core::ffi::c_void,
    mut size: ecs_size_t,
    mut flags: ::core::ffi::c_int,
) -> ecs_size_t {
    if !(size >= 0 as ecs_size_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"size >= 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            61 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if size >= 0 as ecs_size_t {
        } else {
            __assert_fail(
                b"size >= 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                61 as ::core::ffi::c_uint,
                b"ecs_size_t http_send(ecs_http_socket_t, const void *, ecs_size_t, int)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut send_bytes: ssize_t = send(
        sock as ::core::ffi::c_int as ::core::ffi::c_int,
        buf,
        flecs_ito_(
            ::core::mem::size_of::<size_t>() as size_t,
            flecs_signed_size_t__ != 0,
            size < 0 as ecs_size_t,
            size as uint64_t,
            b"illegal conversion from value ((size)) to type size_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as size_t,
        flags | MSG_NOSIGNAL as ::core::ffi::c_int,
    );
    return flecs_ito_(
        ::core::mem::size_of::<int32_t>() as size_t,
        flecs_signed_int32_t__ != 0,
        send_bytes < 0 as ssize_t,
        send_bytes as uint64_t,
        b"illegal conversion from value ((send_bytes)) to type int32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as ecs_size_t;
}
unsafe extern "C" fn http_recv(
    mut sock: ecs_http_socket_t,
    mut buf: *mut ::core::ffi::c_void,
    mut size: ecs_size_t,
    mut flags: ::core::ffi::c_int,
) -> ecs_size_t {
    let mut ret: ecs_size_t = 0;
    let mut recv_bytes: ssize_t = recv(
        sock as ::core::ffi::c_int as ::core::ffi::c_int,
        buf,
        flecs_ito_(
            ::core::mem::size_of::<size_t>() as size_t,
            flecs_signed_size_t__ != 0,
            size < 0 as ecs_size_t,
            size as uint64_t,
            b"illegal conversion from value ((size)) to type size_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as size_t,
        flags,
    );
    ret = flecs_ito_(
        ::core::mem::size_of::<int32_t>() as size_t,
        flecs_signed_int32_t__ != 0,
        recv_bytes < 0 as ssize_t,
        recv_bytes as uint64_t,
        b"illegal conversion from value ((recv_bytes)) to type int32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int32_t as ecs_size_t;
    if ret == -(1 as ecs_size_t) {
        ecs_log_(
            1 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            87 as int32_t,
            b"recv failed: %s (sock = %d)\0" as *const u8 as *const ::core::ffi::c_char,
            ecs_os_strerror(*__errno_location()),
            sock,
        );
    } else if ret == 0 as ecs_size_t {
        ecs_log_(
            1 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            89 as int32_t,
            b"recv: received 0 bytes (sock = %d)\0" as *const u8 as *const ::core::ffi::c_char,
            sock,
        );
    }
    return ret;
}
unsafe extern "C" fn http_sock_set_timeout(mut sock: ecs_http_socket_t, mut timeout_ms: int32_t) {
    let mut r: ::core::ffi::c_int = 0;
    let mut tv: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    tv.tv_sec = (timeout_ms / 1000 as int32_t) as __time_t;
    tv.tv_usec = (timeout_ms % 1000 as int32_t * 1000 as int32_t) as __suseconds_t;
    r = setsockopt(
        sock as ::core::ffi::c_int as ::core::ffi::c_int,
        SOL_SOCKET,
        SO_RCVTIMEO,
        &raw mut tv as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        ::core::mem::size_of::<timeval>() as socklen_t,
    );
    if r != 0 {
        ecs_log_(
            -(2 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            111 as int32_t,
            b"http: failed to set socket timeout: %s\0" as *const u8 as *const ::core::ffi::c_char,
            ecs_os_strerror(*__errno_location()),
        );
    }
}
unsafe extern "C" fn http_sock_keep_alive(mut sock: ecs_http_socket_t) {
    let mut v: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    if setsockopt(
        sock as ::core::ffi::c_int as ::core::ffi::c_int,
        SOL_SOCKET,
        SO_KEEPALIVE,
        &raw mut v as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as socklen_t,
    ) != 0
    {
        ecs_log_(
            -(2 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            121 as int32_t,
            b"http: failed to set socket KEEPALIVE: %s\0" as *const u8
                as *const ::core::ffi::c_char,
            ecs_os_strerror(*__errno_location()),
        );
    }
}
unsafe extern "C" fn http_sock_nonblock(mut sock: ecs_http_socket_t, mut enable: bool) {
    let mut flags: ::core::ffi::c_int = 0;
    flags = fcntl(
        sock as ::core::ffi::c_int as ::core::ffi::c_int,
        F_GETFL,
        0 as ::core::ffi::c_int,
    );
    if flags == -(1 as ::core::ffi::c_int) {
        ecs_log_(
            -(2 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            133 as int32_t,
            b"http: failed to set socket NONBLOCK: %s\0" as *const u8 as *const ::core::ffi::c_char,
            ecs_os_strerror(*__errno_location()),
        );
        return;
    }
    if enable {
        flags = fcntl(
            sock as ::core::ffi::c_int as ::core::ffi::c_int,
            F_SETFL,
            flags | O_NONBLOCK,
        );
    } else {
        flags = fcntl(
            sock as ::core::ffi::c_int as ::core::ffi::c_int,
            F_SETFL,
            flags & !O_NONBLOCK,
        );
    }
    if flags == -(1 as ::core::ffi::c_int) {
        ecs_log_(
            -(2 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            145 as int32_t,
            b"http: failed to set socket NONBLOCK: %s\0" as *const u8 as *const ::core::ffi::c_char,
            ecs_os_strerror(*__errno_location()),
        );
        return;
    }
}
unsafe extern "C" fn http_getnameinfo(
    mut addr: *const sockaddr,
    mut addr_len: ecs_size_t,
    mut host: *mut ::core::ffi::c_char,
    mut host_len: ecs_size_t,
    mut port: *mut ::core::ffi::c_char,
    mut port_len: ecs_size_t,
    mut flags: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if !(addr_len > 0 as ecs_size_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"addr_len > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            160 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if addr_len > 0 as ecs_size_t {
        } else {
            __assert_fail(
                b"addr_len > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                160 as ::core::ffi::c_uint,
                b"int http_getnameinfo(const struct sockaddr *, ecs_size_t, char *, ecs_size_t, char *, ecs_size_t, int)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(host_len > 0 as ecs_size_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"host_len > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            161 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if host_len > 0 as ecs_size_t {
        } else {
            __assert_fail(
                b"host_len > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                161 as ::core::ffi::c_uint,
                b"int http_getnameinfo(const struct sockaddr *, ecs_size_t, char *, ecs_size_t, char *, ecs_size_t, int)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(port_len > 0 as ecs_size_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"port_len > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            162 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if port_len > 0 as ecs_size_t {
        } else {
            __assert_fail(
                b"port_len > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                162 as ::core::ffi::c_uint,
                b"int http_getnameinfo(const struct sockaddr *, ecs_size_t, char *, ecs_size_t, char *, ecs_size_t, int)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return getnameinfo(
        addr,
        flecs_ito_(
            ::core::mem::size_of::<uint32_t>() as size_t,
            flecs_signed_uint32_t__ != 0,
            addr_len < 0 as ecs_size_t,
            addr_len as uint64_t,
            b"illegal conversion from value (addr_len) to type uint32_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as socklen_t,
        host,
        flecs_ito_(
            ::core::mem::size_of::<uint32_t>() as size_t,
            flecs_signed_uint32_t__ != 0,
            host_len < 0 as ecs_size_t,
            host_len as uint64_t,
            b"illegal conversion from value (host_len) to type uint32_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as socklen_t,
        port,
        flecs_ito_(
            ::core::mem::size_of::<uint32_t>() as size_t,
            flecs_signed_uint32_t__ != 0,
            port_len < 0 as ecs_size_t,
            port_len as uint64_t,
            b"illegal conversion from value (port_len) to type uint32_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as socklen_t,
        flags,
    );
}
unsafe extern "C" fn http_bind(
    mut sock: ecs_http_socket_t,
    mut addr: *const sockaddr,
    mut addr_len: ecs_size_t,
) -> ::core::ffi::c_int {
    if !(addr_len > 0 as ecs_size_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"addr_len > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            179 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if addr_len > 0 as ecs_size_t {
        } else {
            __assert_fail(
                b"addr_len > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                179 as ::core::ffi::c_uint,
                b"int http_bind(ecs_http_socket_t, const struct sockaddr *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return bind(
        sock as ::core::ffi::c_int as ::core::ffi::c_int,
        addr,
        flecs_ito_(
            ::core::mem::size_of::<uint32_t>() as size_t,
            flecs_signed_uint32_t__ != 0,
            addr_len < 0 as ecs_size_t,
            addr_len as uint64_t,
            b"illegal conversion from value (addr_len) to type uint32_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as socklen_t,
    );
}
unsafe extern "C" fn http_socket_is_valid(mut sock: ecs_http_socket_t) -> bool {
    return sock >= 0 as ::core::ffi::c_int;
}
pub const HTTP_SOCKET_INVALID: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
unsafe extern "C" fn http_close(mut sock: *mut ecs_http_socket_t) {
    if sock.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"sock != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            206 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !sock.is_null() {
        } else {
            __assert_fail(
                b"sock != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                206 as ::core::ffi::c_uint,
                b"void http_close(ecs_http_socket_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_log_(
        2 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
            as *const ::core::ffi::c_char,
        211 as int32_t,
        b"http: closing socket %u\0" as *const u8 as *const ::core::ffi::c_char,
        *sock,
    );
    shutdown(
        *sock as ::core::ffi::c_int as ::core::ffi::c_int,
        SHUT_RDWR as ::core::ffi::c_int,
    );
    close(*sock as ::core::ffi::c_int as ::core::ffi::c_int);
    *sock = HTTP_SOCKET_INVALID as ecs_http_socket_t;
}
unsafe extern "C" fn http_accept(
    mut sock: ecs_http_socket_t,
    mut addr: *mut sockaddr,
    mut addr_len: *mut ecs_size_t,
) -> ecs_http_socket_t {
    let mut len: socklen_t = *addr_len.offset(0 as ::core::ffi::c_int as isize) as socklen_t;
    let mut result: ecs_http_socket_t = accept(
        sock as ::core::ffi::c_int as ::core::ffi::c_int,
        addr,
        &raw mut len,
    ) as ecs_http_socket_t;
    *addr_len.offset(0 as ::core::ffi::c_int as isize) = len as ecs_size_t;
    return result;
}
unsafe extern "C" fn http_reply_fini(mut reply: *mut ecs_http_reply_t) {
    if reply.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"reply != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            230 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !reply.is_null() {
        } else {
            __assert_fail(
                b"reply != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                230 as ::core::ffi::c_uint,
                b"void http_reply_fini(ecs_http_reply_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_os_api.free_.expect("non-null function pointer")(
        (*reply).body.content as *mut ::core::ffi::c_void,
    );
}
unsafe extern "C" fn http_connection_free(mut conn: *mut ecs_http_connection_impl_t) {
    if conn.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"conn != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            235 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !conn.is_null() {
        } else {
            __assert_fail(
                b"conn != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                235 as ::core::ffi::c_uint,
                b"void http_connection_free(ecs_http_connection_impl_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*conn).pub_0.id != 0 as uint64_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"conn->pub.id != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            236 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*conn).pub_0.id != 0 as uint64_t {
        } else {
            __assert_fail(
                b"conn->pub.id != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                236 as ::core::ffi::c_uint,
                b"void http_connection_free(ecs_http_connection_impl_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut conn_id: uint64_t = (*conn).pub_0.id;
    if http_socket_is_valid((*conn).sock) {
        http_close(&raw mut (*conn).sock);
    }
    ecs_os_api.free_.expect("non-null function pointer")(
        (*conn).request.res as *mut ::core::ffi::c_void,
    );
    flecs_sparse_remove(
        &raw mut (*(*conn).pub_0.server).connections,
        ::core::mem::size_of::<ecs_http_connection_impl_t>() as ecs_size_t,
        conn_id,
    );
}
unsafe extern "C" fn http_hex_2_int(
    mut a: ::core::ffi::c_char,
    mut b: ::core::ffi::c_char,
) -> ::core::ffi::c_char {
    a = (if a as ::core::ffi::c_int <= '9' as i32 {
        (a as ::core::ffi::c_int - '0' as i32) as ::core::ffi::c_char as ::core::ffi::c_int
    } else {
        ((a as ::core::ffi::c_int & 0x7 as ::core::ffi::c_int) + 9 as ::core::ffi::c_int)
            as ::core::ffi::c_char as ::core::ffi::c_int
    }) as ::core::ffi::c_char;
    b = (if b as ::core::ffi::c_int <= '9' as i32 {
        (b as ::core::ffi::c_int - '0' as i32) as ::core::ffi::c_char as ::core::ffi::c_int
    } else {
        ((b as ::core::ffi::c_int & 0x7 as ::core::ffi::c_int) + 9 as ::core::ffi::c_int)
            as ::core::ffi::c_char as ::core::ffi::c_int
    }) as ::core::ffi::c_char;
    if (a as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
        return 0 as ::core::ffi::c_char;
    }
    return (((a as ::core::ffi::c_int) << 4 as ::core::ffi::c_int) + b as ::core::ffi::c_int)
        as ::core::ffi::c_char;
}
unsafe extern "C" fn http_decode_url_str(mut str: *mut ::core::ffi::c_char) {
    let mut ch: ::core::ffi::c_char = 0;
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut dst: *mut ::core::ffi::c_char = str;
    ptr = str;
    loop {
        ch = *ptr;
        if !(ch != 0) {
            break;
        }
        if ch as ::core::ffi::c_int == '%' as i32
            && *ptr.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int != 0
        {
            *dst.offset(0 as ::core::ffi::c_int as isize) = http_hex_2_int(
                *ptr.offset(1 as ::core::ffi::c_int as isize),
                *ptr.offset(2 as ::core::ffi::c_int as isize),
            );
            dst = dst.offset(1);
            if *ptr.offset(2 as ::core::ffi::c_int as isize) == 0 {
                break;
            }
            ptr = ptr.offset(2 as ::core::ffi::c_int as isize);
        } else if ch as ::core::ffi::c_int == '+' as i32 {
            *dst.offset(0 as ::core::ffi::c_int as isize) = ' ' as i32 as ::core::ffi::c_char;
            dst = dst.offset(1);
        } else {
            *dst.offset(0 as ::core::ffi::c_int as isize) =
                *ptr.offset(0 as ::core::ffi::c_int as isize);
            dst = dst.offset(1);
        }
        ptr = ptr.offset(1);
    }
    *dst.offset(0 as ::core::ffi::c_int as isize) = '\0' as i32 as ::core::ffi::c_char;
}
unsafe extern "C" fn http_parse_method(
    mut method: *const ::core::ffi::c_char,
    mut length: int32_t,
) -> ecs_http_method_t {
    static mut methods: [C2RustUnnamed; 5] = [
        C2RustUnnamed {
            name: b"GET\0" as *const u8 as *const ::core::ffi::c_char,
            kind: EcsHttpGet,
        },
        C2RustUnnamed {
            name: b"POST\0" as *const u8 as *const ::core::ffi::c_char,
            kind: EcsHttpPost,
        },
        C2RustUnnamed {
            name: b"PUT\0" as *const u8 as *const ::core::ffi::c_char,
            kind: EcsHttpPut,
        },
        C2RustUnnamed {
            name: b"DELETE\0" as *const u8 as *const ::core::ffi::c_char,
            kind: EcsHttpDelete,
        },
        C2RustUnnamed {
            name: b"OPTIONS\0" as *const u8 as *const ::core::ffi::c_char,
            kind: EcsHttpOptions,
        },
    ];
    let mut i: int32_t = 0 as int32_t;
    while i < 5 as int32_t {
        if strlen(methods[i as usize].name) as ecs_size_t == length
            && memcmp(
                method as *const ::core::ffi::c_void,
                methods[i as usize].name as *const ::core::ffi::c_void,
                length as size_t,
            ) == 0
        {
            return methods[i as usize].kind;
        }
        i += 1;
    }
    return EcsHttpMethodUnsupported;
}
unsafe extern "C" fn http_request_key_hash(mut ptr: *const ::core::ffi::c_void) -> uint64_t {
    let mut key: *const ecs_http_request_key_t = ptr as *const ecs_http_request_key_t;
    let mut array: *const ::core::ffi::c_char = (*key).array;
    let mut count: int32_t = (*key).count as int32_t as int32_t;
    return flecs_hash(
        array as *const ::core::ffi::c_void,
        count as ecs_size_t as ecs_size_t
            * ::core::mem::size_of::<::core::ffi::c_char>() as ecs_size_t,
    );
}
unsafe extern "C" fn http_request_key_compare(
    mut ptr_1: *const ::core::ffi::c_void,
    mut ptr_2: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut type_1: *const ecs_http_request_key_t = ptr_1 as *const ecs_http_request_key_t;
    let mut type_2: *const ecs_http_request_key_t = ptr_2 as *const ecs_http_request_key_t;
    let mut count_1: int32_t = (*type_1).count as int32_t as int32_t;
    let mut count_2: int32_t = (*type_2).count as int32_t as int32_t;
    if count_1 != count_2 {
        return (count_1 > count_2) as ::core::ffi::c_int
            - (count_1 < count_2) as ::core::ffi::c_int;
    }
    return memcmp(
        (*type_1).array as *const ::core::ffi::c_void,
        (*type_2).array as *const ::core::ffi::c_void,
        count_1 as size_t,
    );
}
unsafe extern "C" fn http_find_request_entry(
    mut srv: *mut ecs_http_server_t,
    mut array: *const ::core::ffi::c_char,
    mut count: int32_t,
) -> *mut ecs_http_request_entry_t {
    let mut key: ecs_http_request_key_t = ecs_http_request_key_t {
        array: ::core::ptr::null::<::core::ffi::c_char>(),
        count: 0,
    };
    key.array = array;
    key.count = count as ecs_size_t;
    let mut t: ecs_time_t = ecs_time_t {
        sec: 0 as uint32_t,
        nanosec: 0 as uint32_t,
    };
    let mut entry: *mut ecs_http_request_entry_t = flecs_hashmap_get_(
        &raw mut (*srv).request_cache,
        ::core::mem::size_of::<ecs_http_request_key_t>() as ecs_size_t,
        &raw mut key as *const ::core::ffi::c_void,
        ::core::mem::size_of::<ecs_http_request_entry_t>() as ecs_size_t,
    ) as *mut ecs_http_request_entry_t;
    if !entry.is_null() {
        let mut tf: ::core::ffi::c_double = ecs_time_measure(&raw mut t);
        if tf - (*entry).time < (*srv).cache_timeout {
            return entry;
        }
    }
    return ::core::ptr::null_mut::<ecs_http_request_entry_t>();
}
unsafe extern "C" fn http_insert_request_entry(
    mut srv: *mut ecs_http_server_t,
    mut req: *mut ecs_http_request_impl_t,
    mut reply: *mut ecs_http_reply_t,
) {
    let mut content_length: int32_t = ecs_strbuf_written(&raw mut (*reply).body);
    if content_length == 0 {
        return;
    }
    let mut key: ecs_http_request_key_t = ecs_http_request_key_t {
        array: ::core::ptr::null::<::core::ffi::c_char>(),
        count: 0,
    };
    key.array = (*req).res;
    key.count = (*req).req_len as ecs_size_t;
    let mut entry: *mut ecs_http_request_entry_t = flecs_hashmap_get_(
        &raw mut (*srv).request_cache,
        ::core::mem::size_of::<ecs_http_request_key_t>() as ecs_size_t,
        &raw mut key as *const ::core::ffi::c_void,
        ::core::mem::size_of::<ecs_http_request_entry_t>() as ecs_size_t,
    ) as *mut ecs_http_request_entry_t;
    if entry.is_null() {
        let mut elem: flecs_hashmap_result_t = flecs_hashmap_ensure_(
            &raw mut (*srv).request_cache,
            ::core::mem::size_of::<ecs_http_request_key_t>() as ecs_size_t,
            &raw mut key as *const ::core::ffi::c_void,
            ::core::mem::size_of::<ecs_http_request_entry_t>() as ecs_size_t,
        );
        let mut elem_key: *mut ecs_http_request_key_t = elem.key as *mut ecs_http_request_key_t;
        (*elem_key).array = ecs_os_memdup(
            key.array as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_char>() as ecs_size_t * key.count,
        ) as *const ::core::ffi::c_char;
        entry = elem.value as *mut ecs_http_request_entry_t;
    } else {
        ecs_os_api.free_.expect("non-null function pointer")(
            (*entry).content as *mut ::core::ffi::c_void,
        );
    }
    let mut t: ecs_time_t = ecs_time_t {
        sec: 0 as uint32_t,
        nanosec: 0 as uint32_t,
    };
    (*entry).time = ecs_time_measure(&raw mut t);
    (*entry).content_length = ecs_strbuf_written(&raw mut (*reply).body);
    (*entry).content = ecs_strbuf_get(&raw mut (*reply).body);
    (*entry).code = (*reply).code;
    ecs_strbuf_appendstrn(
        &raw mut (*reply).body,
        (*entry).content,
        (*entry).content_length,
    );
}
unsafe extern "C" fn http_decode_request(
    mut req: *mut ecs_http_request_impl_t,
    mut frag: *mut ecs_http_fragment_t,
) -> *mut ::core::ffi::c_char {
    memset(
        req as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_http_request_impl_t>() as ecs_size_t as size_t,
    );
    let mut res: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut (*frag).buf);
    if res.is_null() || (*frag).invalid as ::core::ffi::c_int != 0 {
        ecs_os_api.free_.expect("non-null function pointer")(res as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    let mut target: *mut ::core::ffi::c_char =
        strchr(res, ' ' as i32).offset(1 as ::core::ffi::c_int as isize);
    let mut end: *mut ::core::ffi::c_char = strchr(target, ' ' as i32);
    let mut line: *mut ::core::ffi::c_char =
        strstr(end, b"\r\n\0" as *const u8 as *const ::core::ffi::c_char)
            .offset(2 as ::core::ffi::c_int as isize);
    *end = '\0' as i32 as ::core::ffi::c_char;
    (*req).pub_0.method = (*frag).method;
    (*req).pub_0.path = target.offset(1 as ::core::ffi::c_int as isize);
    (*req).res = res;
    (*req).req_len = flecs_ito_(
        ::core::mem::size_of::<int32_t>() as size_t,
        flecs_signed_int32_t__ != 0,
        (end.offset_from(res) as ::core::ffi::c_long + 1 as ::core::ffi::c_long)
            < 0 as ::core::ffi::c_long,
        (end.offset_from(res) as ::core::ffi::c_long + 1 as ::core::ffi::c_long) as uint64_t,
        b"illegal conversion from value (end - res + 1) to type int32_t\0" as *const u8
            as *const ::core::ffi::c_char,
    ) as int32_t;
    let mut key: *mut ::core::ffi::c_char = target;
    let mut p: *mut ::core::ffi::c_char = target;
    while p != end {
        let mut c: ::core::ffi::c_char = *p;
        if !(c as ::core::ffi::c_int != '?' as i32
            && c as ::core::ffi::c_int != '&' as i32
            && c as ::core::ffi::c_int != '=' as i32)
        {
            let mut count: int32_t = (*req).pub_0.param_count;
            if count < ECS_HTTP_QUERY_PARAM_COUNT_MAX as int32_t {
                *p = '\0' as i32 as ::core::ffi::c_char;
                if c as ::core::ffi::c_int == '=' as i32 {
                    (*req).pub_0.params[count as usize].key = key;
                    (*req).pub_0.params[count as usize].value =
                        p.offset(1 as ::core::ffi::c_int as isize);
                    (*req).pub_0.param_count += 1;
                    key = target;
                } else {
                    key = p.offset(1 as ::core::ffi::c_int as isize);
                }
            } else if c as ::core::ffi::c_int == '&' as i32 {
                *p = '\0' as i32 as ::core::ffi::c_char;
            }
        }
        p = p.offset(1);
    }
    http_decode_url_str((*req).pub_0.path);
    let mut i: int32_t = 0 as int32_t;
    while i < (*req).pub_0.param_count {
        http_decode_url_str(
            (*req).pub_0.params[i as usize].value as uintptr_t as *mut ::core::ffi::c_char,
        );
        i += 1;
    }
    while line
        < res
            .offset((*frag).body_offset as isize)
            .offset(-(2 as ::core::ffi::c_int as isize))
    {
        let mut next: *mut ::core::ffi::c_char =
            strstr(line, b"\r\n\0" as *const u8 as *const ::core::ffi::c_char);
        *next = '\0' as i32 as ::core::ffi::c_char;
        let mut value: *mut ::core::ffi::c_char = strchr(line, ':' as i32);
        if !value.is_null() && (*req).pub_0.header_count < ECS_HTTP_HEADER_COUNT_MAX as int32_t {
            let fresh2 = value;
            value = value.offset(1);
            *fresh2 = '\0' as i32 as ::core::ffi::c_char;
            if *value as ::core::ffi::c_int == ' ' as i32 {
                value = value.offset(1);
            }
            if *value != 0 {
                let fresh3 = (*req).pub_0.header_count;
                (*req).pub_0.header_count = (*req).pub_0.header_count + 1;
                let mut h: int32_t = fresh3;
                (*req).pub_0.headers[h as usize].key = line;
                (*req).pub_0.headers[h as usize].value = value;
            }
        }
        line = next.offset(2 as ::core::ffi::c_int as isize);
    }
    if (*frag).content_length != 0 {
        (*req).pub_0.body = res.offset((*frag).body_offset as isize);
        *(*req).pub_0.body.offset((*frag).content_length as isize) =
            '\0' as i32 as ::core::ffi::c_char;
    }
    return res;
}
unsafe extern "C" fn http_enqueue_request(
    mut conn: *mut ecs_http_connection_impl_t,
    mut conn_id: uint64_t,
    mut frag: *mut ecs_http_fragment_t,
) -> *mut ecs_http_request_entry_t {
    let mut srv: *mut ecs_http_server_t = (*conn).pub_0.server;
    ecs_os_api.mutex_lock_.expect("non-null function pointer")((*srv).lock);
    let mut is_alive: bool = (*conn).pub_0.id == conn_id;
    if !is_alive || (*frag).invalid as ::core::ffi::c_int != 0 {
        ecs_strbuf_reset(&raw mut (*frag).buf);
    } else {
        let mut req: ecs_http_request_impl_t = ecs_http_request_impl_t {
            pub_0: ecs_http_request_t {
                id: 0,
                method: EcsHttpGet,
                path: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                body: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                headers: [ecs_http_key_value_t {
                    key: ::core::ptr::null::<::core::ffi::c_char>(),
                    value: ::core::ptr::null::<::core::ffi::c_char>(),
                }; 32],
                params: [ecs_http_key_value_t {
                    key: ::core::ptr::null::<::core::ffi::c_char>(),
                    value: ::core::ptr::null::<::core::ffi::c_char>(),
                }; 32],
                header_count: 0,
                param_count: 0,
                conn: ::core::ptr::null_mut::<ecs_http_connection_t>(),
            },
            res: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            req_len: 0,
        };
        let mut res: *mut ::core::ffi::c_char = http_decode_request(&raw mut req, frag);
        if !res.is_null() {
            req.pub_0.conn = conn as *mut ecs_http_connection_t;
            if req.pub_0.method as ::core::ffi::c_uint
                == EcsHttpGet as ::core::ffi::c_int as ::core::ffi::c_uint
            {
                let mut entry: *mut ecs_http_request_entry_t =
                    http_find_request_entry(srv, res, req.req_len);
                if !entry.is_null() {
                    ecs_os_api.free_.expect("non-null function pointer")(
                        res as *mut ::core::ffi::c_void,
                    );
                    return entry;
                }
            }
            req.pub_0.id = (*conn).pub_0.id;
            (*conn).request = req;
            ecs_http_request_received_count += 1;
        }
    }
    ecs_os_api.mutex_unlock_.expect("non-null function pointer")((*srv).lock);
    return ::core::ptr::null_mut::<ecs_http_request_entry_t>();
}
unsafe extern "C" fn http_parse_request(
    mut frag: *mut ecs_http_fragment_t,
    mut req_frag: *const ::core::ffi::c_char,
    mut req_frag_len: ecs_size_t,
) -> bool {
    if req_frag_len < 0 as ecs_size_t
        || req_frag_len
            > ECS_HTTP_REQUEST_LEN_MAX as int32_t - ecs_strbuf_written(&raw mut (*frag).buf)
    {
        (*frag).invalid = true_0 != 0;
        return false_0 != 0;
    }
    ecs_strbuf_appendstrn(
        &raw mut (*frag).buf,
        req_frag,
        req_frag_len as int32_t as int32_t,
    );
    let mut buf: *mut ::core::ffi::c_char = (*frag).buf.content;
    let mut length: int32_t = ecs_strbuf_written(&raw mut (*frag).buf);
    while (*frag).body_offset == 0 && (*frag).scan < length {
        let mut nl: *mut ::core::ffi::c_char = memchr(
            buf.offset((*frag).scan as isize) as *const ::core::ffi::c_void,
            '\n' as i32,
            flecs_ito_(
                ::core::mem::size_of::<size_t>() as size_t,
                flecs_signed_size_t__ != 0,
                length - (*frag).scan < 0 as int32_t,
                (length - (*frag).scan) as uint64_t,
                b"illegal conversion from value (length - frag->scan) to type size_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as size_t,
        ) as *mut ::core::ffi::c_char;
        if nl.is_null() {
            (*frag).scan = length;
            break;
        } else {
            let mut end: int32_t = flecs_ito_(
                ::core::mem::size_of::<int32_t>() as size_t,
                flecs_signed_int32_t__ != 0,
                (nl.offset_from(buf) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
                nl.offset_from(buf) as ::core::ffi::c_long as uint64_t,
                b"illegal conversion from value (nl - buf) to type int32_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as int32_t;
            (*frag).scan = end + 1 as int32_t;
            if end == (*frag).line_offset
                || *nl.offset(-(1 as ::core::ffi::c_int) as isize) as ::core::ffi::c_int
                    != '\r' as i32
            {
                (*frag).invalid = true_0 != 0;
                return false_0 != 0;
            }
            let mut line: *mut ::core::ffi::c_char = buf.offset((*frag).line_offset as isize);
            let mut line_length: int32_t = end - (*frag).line_offset - 1 as int32_t;
            if !memchr(
                line as *const ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                flecs_ito_(
                    ::core::mem::size_of::<size_t>() as size_t,
                    flecs_signed_size_t__ != 0,
                    line_length < 0 as int32_t,
                    line_length as uint64_t,
                    b"illegal conversion from value (line_length) to type size_t\0" as *const u8
                        as *const ::core::ffi::c_char,
                ) as size_t,
            )
            .is_null()
            {
                (*frag).invalid = true_0 != 0;
                return false_0 != 0;
            }
            if (*frag).line_offset == 0 {
                let mut space: *mut ::core::ffi::c_char = memchr(
                    line as *const ::core::ffi::c_void,
                    ' ' as i32,
                    flecs_ito_(
                        ::core::mem::size_of::<size_t>() as size_t,
                        flecs_signed_size_t__ != 0,
                        line_length < 0 as int32_t,
                        line_length as uint64_t,
                        b"illegal conversion from value (line_length) to type size_t\0" as *const u8
                            as *const ::core::ffi::c_char,
                    ) as size_t,
                )
                    as *mut ::core::ffi::c_char;
                if space.is_null()
                    || *space.offset(1 as ::core::ffi::c_int as isize) as ::core::ffi::c_int
                        == ' ' as i32
                    || memchr(
                        space.offset(1 as ::core::ffi::c_int as isize)
                            as *const ::core::ffi::c_void,
                        ' ' as i32,
                        flecs_ito_(
                            ::core::mem::size_of::<size_t>() as size_t,
                            flecs_signed_size_t__ != 0,
                            (nl.offset_from(space) as ::core::ffi::c_long
                                - 2 as ::core::ffi::c_long)
                                < 0 as ::core::ffi::c_long,
                            (nl.offset_from(space) as ::core::ffi::c_long
                                - 2 as ::core::ffi::c_long) as uint64_t,
                            b"illegal conversion from value (nl - space - 2) to type size_t\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        ) as size_t,
                    )
                    .is_null()
                {
                    (*frag).invalid = true_0 != 0;
                    return false_0 != 0;
                }
                (*frag).method = http_parse_method(
                    line,
                    flecs_ito_(
                        ::core::mem::size_of::<int32_t>() as size_t,
                        flecs_signed_int32_t__ != 0,
                        (space.offset_from(line) as ::core::ffi::c_long) < 0 as ::core::ffi::c_long,
                        space.offset_from(line) as ::core::ffi::c_long as uint64_t,
                        b"illegal conversion from value (space - line) to type int32_t\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    ) as int32_t,
                );
                (*frag).invalid = (*frag).method as ::core::ffi::c_uint
                    == EcsHttpMethodUnsupported as ::core::ffi::c_int as ::core::ffi::c_uint;
            } else if line_length == 0 {
                (*frag).body_offset = end + 1 as int32_t;
            } else if line_length >= 15 as int32_t
                && memcmp(
                    line as *const ::core::ffi::c_void,
                    b"Content-Length:\0" as *const u8 as *const ::core::ffi::c_char
                        as *const ::core::ffi::c_void,
                    15 as ::core::ffi::c_int as size_t,
                ) == 0
            {
                let mut saved: ::core::ffi::c_char =
                    *nl.offset(-(1 as ::core::ffi::c_int) as isize);
                *nl.offset(-(1 as ::core::ffi::c_int) as isize) =
                    '\0' as i32 as ::core::ffi::c_char;
                let mut content_length: int64_t = strtoll(
                    line.offset(15 as ::core::ffi::c_int as isize),
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                    10 as ::core::ffi::c_int,
                ) as int64_t;
                *nl.offset(-(1 as ::core::ffi::c_int) as isize) = saved;
                if content_length < 0 as int64_t
                    || content_length > ECS_HTTP_REQUEST_LEN_MAX as int64_t
                {
                    (*frag).invalid = true_0 != 0;
                    return false_0 != 0;
                }
                (*frag).content_length = flecs_ito_(
                    ::core::mem::size_of::<int32_t>() as size_t,
                    flecs_signed_int32_t__ != 0,
                    content_length < 0 as int64_t,
                    content_length as uint64_t,
                    b"illegal conversion from value (content_length) to type int32_t\0" as *const u8
                        as *const ::core::ffi::c_char,
                ) as int32_t;
            }
            (*frag).line_offset = end + 1 as int32_t;
        }
    }
    return (*frag).body_offset != 0 && length - (*frag).body_offset >= (*frag).content_length;
}
unsafe extern "C" fn http_send_queue_post(
    mut srv: *mut ecs_http_server_t,
) -> *mut ecs_http_send_request_t {
    let mut sq: *mut ecs_http_send_queue_t = &raw mut (*srv).send_queue;
    let mut next: int32_t = ((*sq).head + 1 as int32_t) % ECS_HTTP_SEND_QUEUE_MAX as int32_t;
    if next == (*sq).tail {
        return ::core::ptr::null_mut::<ecs_http_send_request_t>();
    }
    if !(*srv).should_run {
        return ::core::ptr::null_mut::<ecs_http_send_request_t>();
    }
    let mut result: *mut ecs_http_send_request_t =
        (&raw mut (*sq).requests as *mut ecs_http_send_request_t).offset((*sq).head as isize)
            as *mut ecs_http_send_request_t;
    (*sq).head = next;
    return result;
}
unsafe extern "C" fn http_send_queue_get(
    mut srv: *mut ecs_http_server_t,
) -> *mut ecs_http_send_request_t {
    ecs_os_api.mutex_lock_.expect("non-null function pointer")((*srv).lock);
    let mut sq: *mut ecs_http_send_queue_t = &raw mut (*srv).send_queue;
    if (*sq).tail == (*sq).head {
        return ::core::ptr::null_mut::<ecs_http_send_request_t>();
    }
    let mut next: int32_t = ((*sq).tail + 1 as int32_t) % ECS_HTTP_SEND_QUEUE_MAX as int32_t;
    let mut result: *mut ecs_http_send_request_t =
        (&raw mut (*sq).requests as *mut ecs_http_send_request_t).offset((*sq).tail as isize)
            as *mut ecs_http_send_request_t;
    (*sq).tail = next;
    return result;
}
unsafe extern "C" fn http_server_send_queue(
    mut arg: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut srv: *mut ecs_http_server_t = arg as *mut ecs_http_server_t;
    let mut wait_ms: int32_t = (*srv).send_queue.wait_ms;
    while (*srv).should_run as ::core::ffi::c_int != 0
        || (*srv).send_queue.head != (*srv).send_queue.tail
    {
        let mut r: *mut ecs_http_send_request_t = http_send_queue_get(srv);
        if r.is_null() {
            ecs_os_api.mutex_unlock_.expect("non-null function pointer")((*srv).lock);
            if (*srv).should_run {
                ecs_os_api.sleep_.expect("non-null function pointer")(
                    0 as int32_t,
                    wait_ms * 1000 as int32_t * 1000 as int32_t,
                );
            }
        } else {
            let mut sock: ecs_http_socket_t = (*r).sock;
            let mut headers: *mut ::core::ffi::c_char = (*r).headers;
            let mut headers_length: int32_t = (*r).header_length;
            let mut content: *mut ::core::ffi::c_char = (*r).content;
            let mut content_length: int32_t = (*r).content_length;
            ecs_os_api.mutex_unlock_.expect("non-null function pointer")((*srv).lock);
            if http_socket_is_valid(sock) {
                let mut error: bool = false_0 != 0;
                http_sock_nonblock(sock, false_0 != 0);
                let mut written: ecs_size_t = http_send(
                    sock,
                    headers as *const ::core::ffi::c_void,
                    headers_length as ecs_size_t as ecs_size_t,
                    0 as ::core::ffi::c_int,
                );
                if written != headers_length {
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        639 as int32_t,
                        b"http: failed to write HTTP response headers: %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        ecs_os_strerror(*__errno_location()),
                    );
                    ecs_http_send_error_count += 1;
                    error = true_0 != 0;
                } else if content_length >= 0 as int32_t {
                    written = http_send(
                        sock,
                        content as *const ::core::ffi::c_void,
                        content_length as ecs_size_t as ecs_size_t,
                        0 as ::core::ffi::c_int,
                    );
                    if written != content_length {
                        ecs_log_(
                            -(3 as int32_t),
                            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            647 as int32_t,
                            b"http: failed to write HTTP response body: %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            ecs_os_strerror(*__errno_location()),
                        );
                        ecs_http_send_error_count += 1;
                        error = true_0 != 0;
                    }
                }
                if !error {
                    ecs_http_send_ok_count += 1;
                }
                http_close(&raw mut sock);
            } else {
                ecs_log_(
                    -(3 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    659 as int32_t,
                    b"http: invalid socket\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            ecs_os_api.free_.expect("non-null function pointer")(
                content as *mut ::core::ffi::c_void,
            );
            ecs_os_api.free_.expect("non-null function pointer")(
                headers as *mut ::core::ffi::c_void,
            );
        }
    }
    return NULL;
}
unsafe extern "C" fn http_append_send_headers(
    mut hdrs: *mut ecs_strbuf_t,
    mut code: ::core::ffi::c_int,
    mut status: *const ::core::ffi::c_char,
    mut content_type: *const ::core::ffi::c_char,
    mut extra_headers: *mut ecs_strbuf_t,
    mut content_len: ecs_size_t,
    mut preflight: bool,
) {
    ecs_strbuf_appendstrn(
        hdrs,
        b"HTTP/1.1 \0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 10]>() as usize).wrapping_sub(1 as usize)
            as int32_t,
    );
    ecs_strbuf_appendint(hdrs, code as int64_t);
    ecs_strbuf_appendch(hdrs, ' ' as i32 as ::core::ffi::c_char);
    ecs_strbuf_appendstr(hdrs, status);
    ecs_strbuf_appendstrn(
        hdrs,
        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize).wrapping_sub(1 as usize)
            as int32_t,
    );
    if !content_type.is_null() {
        ecs_strbuf_appendstrn(
            hdrs,
            b"Content-Type: \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 15]>() as usize).wrapping_sub(1 as usize)
                as int32_t,
        );
        ecs_strbuf_appendstr(hdrs, content_type);
        ecs_strbuf_appendstrn(
            hdrs,
            b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize).wrapping_sub(1 as usize)
                as int32_t,
        );
    }
    if content_len >= 0 as ecs_size_t {
        ecs_strbuf_appendstrn(
            hdrs,
            b"Content-Length: \0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 17]>() as usize).wrapping_sub(1 as usize)
                as int32_t,
        );
        ecs_strbuf_append(
            hdrs,
            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
            content_len,
        );
        ecs_strbuf_appendstrn(
            hdrs,
            b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize).wrapping_sub(1 as usize)
                as int32_t,
        );
    }
    ecs_strbuf_appendstrn(
        hdrs,
        b"Access-Control-Allow-Origin: *\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 33]>() as usize).wrapping_sub(1 as usize)
            as int32_t,
    );
    if preflight {
        ecs_strbuf_appendstrn(
            hdrs,
            b"Access-Control-Allow-Private-Network: true\r\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 45]>() as usize).wrapping_sub(1 as usize)
                as int32_t,
        );
        ecs_strbuf_appendstrn(
            hdrs,
            b"Access-Control-Allow-Methods: GET, PUT, DELETE, OPTIONS\r\n\0" as *const u8
                as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 58]>() as usize).wrapping_sub(1 as usize)
                as int32_t,
        );
        ecs_strbuf_appendstrn(
            hdrs,
            b"Access-Control-Max-Age: 600\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            (::core::mem::size_of::<[::core::ffi::c_char; 30]>() as usize).wrapping_sub(1 as usize)
                as int32_t,
        );
    }
    ecs_strbuf_mergebuff(hdrs, extra_headers);
    ecs_strbuf_appendstrn(
        hdrs,
        b"\r\n\0" as *const u8 as *const ::core::ffi::c_char,
        (::core::mem::size_of::<[::core::ffi::c_char; 3]>() as usize).wrapping_sub(1 as usize)
            as int32_t,
    );
}
unsafe extern "C" fn http_send_reply(
    mut conn: *mut ecs_http_connection_impl_t,
    mut reply: *mut ecs_http_reply_t,
    mut preflight: bool,
) {
    let mut hdrs: ecs_strbuf_t = ECS_STRBUF_INIT;
    let mut content_length: int32_t = (*reply).body.length as int32_t as int32_t;
    let mut content: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut (*reply).body);
    let mut req: *mut ecs_http_send_request_t = ::core::ptr::null_mut::<ecs_http_send_request_t>();
    if !preflight {
        req = http_send_queue_post((*conn).pub_0.server);
        if req.is_null() {
            (*reply).code = 503 as ::core::ffi::c_int;
            ecs_http_busy_count += 1;
        }
    }
    http_append_send_headers(
        &raw mut hdrs,
        (*reply).code,
        (*reply).status,
        (*reply).content_type,
        &raw mut (*reply).headers,
        content_length as ecs_size_t as ecs_size_t,
        preflight,
    );
    let mut headers_length: ecs_size_t = ecs_strbuf_written(&raw mut hdrs) as ecs_size_t;
    let mut headers: *mut ::core::ffi::c_char = ecs_strbuf_get(&raw mut hdrs);
    if req.is_null() {
        let mut written: ecs_size_t = http_send(
            (*conn).sock,
            headers as *const ::core::ffi::c_void,
            headers_length,
            0 as ::core::ffi::c_int,
        );
        if written != headers_length {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                738 as int32_t,
                b"http: failed to send reply to '%s:%s': %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut (*conn).pub_0.host as *mut ::core::ffi::c_char,
                &raw mut (*conn).pub_0.port as *mut ::core::ffi::c_char,
                ecs_os_strerror(*__errno_location()),
            );
            ecs_http_send_error_count += 1;
        }
        ecs_os_api.free_.expect("non-null function pointer")(content as *mut ::core::ffi::c_void);
        ecs_os_api.free_.expect("non-null function pointer")(headers as *mut ::core::ffi::c_void);
        http_close(&raw mut (*conn).sock);
        return;
    }
    (*req).sock = (*conn).sock;
    (*req).headers = headers;
    (*req).header_length = headers_length as int32_t;
    (*req).content = content;
    (*req).content_length = content_length;
    (*reply).body.content = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*conn).sock = HTTP_SOCKET_INVALID as ecs_http_socket_t;
}
unsafe extern "C" fn http_recv_connection(
    mut srv: *mut ecs_http_server_t,
    mut conn: *mut ecs_http_connection_impl_t,
    mut conn_id: uint64_t,
    mut sock: ecs_http_socket_t,
) {
    let mut current_block: u64;
    let mut bytes_read: ecs_size_t = 0;
    let mut recv_buf: *mut ::core::ffi::c_char =
        ecs_os_api.malloc_.expect("non-null function pointer")(
            64 as ecs_size_t * 1024 as ecs_size_t,
        ) as *mut ::core::ffi::c_char;
    let mut frag: ecs_http_fragment_t = ecs_http_fragment_t {
        buf: ecs_strbuf_t {
            content: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            length: 0,
            size: 0,
            list_stack: [ecs_strbuf_list_elem {
                count: 0,
                separator: ::core::ptr::null::<::core::ffi::c_char>(),
            }; 32],
            list_sp: 0,
            small_string: [0; 512],
        },
        method: EcsHttpGet,
        body_offset: 0,
        line_offset: 0,
        scan: 0,
        content_length: 0,
        invalid: false,
    };
    let mut retries: int32_t = 0 as int32_t;
    ecs_os_api.sleep_.expect("non-null function pointer")(
        0 as int32_t,
        10 as int32_t * 1000 as int32_t * 1000 as int32_t,
    );
    loop {
        bytes_read = http_recv(
            sock,
            recv_buf as *mut ::core::ffi::c_void,
            ECS_HTTP_SEND_RECV_BUFFER_SIZE as ecs_size_t,
            0 as ::core::ffi::c_int,
        );
        if bytes_read > 0 as ecs_size_t {
            let mut is_alive: bool = (*conn).pub_0.id == conn_id;
            if !is_alive {
                current_block = 3702795109239546200;
                break;
            }
            if http_parse_request(&raw mut frag, recv_buf, bytes_read) {
                if frag.method as ::core::ffi::c_uint
                    == EcsHttpOptions as ::core::ffi::c_int as ::core::ffi::c_uint
                {
                    let mut reply: ecs_http_reply_t = ecs_http_reply_t {
                        code: 0,
                        body: ecs_strbuf_t {
                            content: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            length: 0,
                            size: 0,
                            list_stack: [ecs_strbuf_list_elem {
                                count: 0,
                                separator: ::core::ptr::null::<::core::ffi::c_char>(),
                            }; 32],
                            list_sp: 0,
                            small_string: [0; 512],
                        },
                        status: ::core::ptr::null::<::core::ffi::c_char>(),
                        content_type: ::core::ptr::null::<::core::ffi::c_char>(),
                        headers: ecs_strbuf_t {
                            content: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            length: 0,
                            size: 0,
                            list_stack: [ecs_strbuf_list_elem {
                                count: 0,
                                separator: ::core::ptr::null::<::core::ffi::c_char>(),
                            }; 32],
                            list_sp: 0,
                            small_string: [0; 512],
                        },
                    };
                    reply.body = ECS_STRBUF_INIT;
                    reply.code = 200 as ::core::ffi::c_int;
                    reply.content_type = ::core::ptr::null::<::core::ffi::c_char>();
                    reply.headers = ECS_STRBUF_INIT;
                    reply.status = b"OK\0" as *const u8 as *const ::core::ffi::c_char;
                    http_send_reply(conn, &raw mut reply, true_0 != 0);
                    ecs_http_request_preflight_count += 1;
                } else {
                    let mut entry: *mut ecs_http_request_entry_t =
                        http_enqueue_request(conn, conn_id, &raw mut frag);
                    if !entry.is_null() {
                        let mut reply_0: ecs_http_reply_t = ecs_http_reply_t {
                            code: 0,
                            body: ecs_strbuf_t {
                                content: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                length: 0,
                                size: 0,
                                list_stack: [ecs_strbuf_list_elem {
                                    count: 0,
                                    separator: ::core::ptr::null::<::core::ffi::c_char>(),
                                }; 32],
                                list_sp: 0,
                                small_string: [0; 512],
                            },
                            status: ::core::ptr::null::<::core::ffi::c_char>(),
                            content_type: ::core::ptr::null::<::core::ffi::c_char>(),
                            headers: ecs_strbuf_t {
                                content: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                length: 0,
                                size: 0,
                                list_stack: [ecs_strbuf_list_elem {
                                    count: 0,
                                    separator: ::core::ptr::null::<::core::ffi::c_char>(),
                                }; 32],
                                list_sp: 0,
                                small_string: [0; 512],
                            },
                        };
                        reply_0.body = ECS_STRBUF_INIT;
                        reply_0.code = (*entry).code;
                        reply_0.content_type =
                            b"application/json\0" as *const u8 as *const ::core::ffi::c_char;
                        reply_0.headers = ECS_STRBUF_INIT;
                        reply_0.status = b"OK\0" as *const u8 as *const ::core::ffi::c_char;
                        ecs_strbuf_appendstrn(
                            &raw mut reply_0.body,
                            (*entry).content,
                            (*entry).content_length,
                        );
                        http_send_reply(conn, &raw mut reply_0, false_0 != 0);
                        http_connection_free(conn);
                        ecs_os_api.mutex_unlock_.expect("non-null function pointer")((*srv).lock);
                    }
                }
            } else {
                ecs_http_request_invalid_count += 1;
            }
        }
        ecs_os_api.sleep_.expect("non-null function pointer")(
            0 as int32_t,
            10 as int32_t * 1000 as int32_t * 1000 as int32_t,
        );
        if !(bytes_read == -(1 as ecs_size_t) && {
            retries += 1;
            retries < ECS_HTTP_REQUEST_RECV_RETRY as int32_t
        }) {
            current_block = 2232869372362427478;
            break;
        }
    }
    match current_block {
        2232869372362427478 => {
            if bytes_read == ECS_HTTP_SEND_RECV_BUFFER_SIZE as ecs_size_t {
                ecs_log_(
                    -(2 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    822 as int32_t,
                    b"request exceeded receive buffer size (%d)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    64 as ::core::ffi::c_int * 1024 as ::core::ffi::c_int,
                );
            }
            if retries == ECS_HTTP_REQUEST_RECV_RETRY as int32_t {
                ecs_os_api.mutex_lock_.expect("non-null function pointer")((*srv).lock);
                let mut still_owns_sock: bool = (*conn).pub_0.id == conn_id;
                if still_owns_sock {
                    (*conn).sock = HTTP_SOCKET_INVALID as ecs_http_socket_t;
                }
                ecs_os_api.mutex_unlock_.expect("non-null function pointer")((*srv).lock);
                if still_owns_sock {
                    http_close(&raw mut sock);
                } else {
                    sock = HTTP_SOCKET_INVALID as ecs_http_socket_t;
                }
            }
        }
        _ => {}
    }
    ecs_os_api.free_.expect("non-null function pointer")(recv_buf as *mut ::core::ffi::c_void);
    ecs_strbuf_reset(&raw mut frag.buf);
}
unsafe extern "C" fn http_init_connection(
    mut srv: *mut ecs_http_server_t,
    mut sock_conn: ecs_http_socket_t,
    mut remote_addr: *mut sockaddr_storage,
    mut remote_addr_len: ecs_size_t,
) -> http_conn_res_t {
    http_sock_set_timeout(sock_conn, 100 as int32_t);
    http_sock_keep_alive(sock_conn);
    http_sock_nonblock(sock_conn, true_0 != 0);
    ecs_os_api.mutex_lock_.expect("non-null function pointer")((*srv).lock);
    let mut conn: *mut ecs_http_connection_impl_t = flecs_sparse_add(
        &raw mut (*srv).connections,
        ::core::mem::size_of::<ecs_http_connection_impl_t>() as ecs_size_t,
    ) as *mut ecs_http_connection_impl_t;
    (*conn).pub_0.id = flecs_sparse_last_id(&raw mut (*srv).connections);
    let mut conn_id: uint64_t = (*conn).pub_0.id;
    (*conn).pub_0.server = srv;
    (*conn).sock = sock_conn;
    ecs_os_api.mutex_unlock_.expect("non-null function pointer")((*srv).lock);
    let mut remote_host: *mut ::core::ffi::c_char =
        &raw mut (*conn).pub_0.host as *mut ::core::ffi::c_char;
    let mut remote_port: *mut ::core::ffi::c_char =
        &raw mut (*conn).pub_0.port as *mut ::core::ffi::c_char;
    if http_getnameinfo(
        remote_addr as *mut sockaddr,
        remote_addr_len,
        remote_host,
        ::core::mem::size_of::<[::core::ffi::c_char; 128]>() as ecs_size_t,
        remote_port,
        ::core::mem::size_of::<[::core::ffi::c_char; 16]>() as ecs_size_t,
        NI_NUMERICHOST | NI_NUMERICSERV,
    ) != 0
    {
        strcpy(
            remote_host,
            b"unknown\0" as *const u8 as *const ::core::ffi::c_char,
        );
        strcpy(
            remote_port,
            b"unknown\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    ecs_log_(
        2 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
            as *const ::core::ffi::c_char,
        883 as int32_t,
        b"http: connection established from '%s:%s' (socket %u)\0" as *const u8
            as *const ::core::ffi::c_char,
        remote_host,
        remote_port,
        sock_conn,
    );
    return http_conn_res_t {
        conn: conn,
        id: conn_id,
    };
}
unsafe extern "C" fn http_accept_connections(
    mut srv: *mut ecs_http_server_t,
    mut addr: *const sockaddr,
    mut addr_len: ecs_size_t,
) -> ::core::ffi::c_int {
    let mut remote_addr: sockaddr_storage = sockaddr_storage {
        ss_family: 0,
        __ss_padding: [0; 118],
        __ss_align: 0,
    };
    let mut remote_addr_len: ecs_size_t = 0;
    let mut current_block: u64;
    let mut addr_host: [::core::ffi::c_char; 256] = [0; 256];
    let mut addr_port: [::core::ffi::c_char; 20] = [0; 20];
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut sock: ecs_http_socket_t = HTTP_SOCKET_INVALID as ecs_http_socket_t;
    if !((*srv).sock == -(1 as ::core::ffi::c_int)) {
        ecs_assert_log_(
            7 as int32_t,
            b"srv->sock == HTTP_SOCKET_INVALID\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            916 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*srv).sock == -(1 as ::core::ffi::c_int) {
        } else {
            __assert_fail(
                b"srv->sock == (-1)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                916 as ::core::ffi::c_uint,
                b"int http_accept_connections(ecs_http_server_t *, const struct sockaddr *, ecs_size_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if http_getnameinfo(
        addr,
        addr_len,
        &raw mut addr_host as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 256]>() as ecs_size_t,
        &raw mut addr_port as *mut ::core::ffi::c_char,
        ::core::mem::size_of::<[::core::ffi::c_char; 20]>() as ecs_size_t,
        NI_NUMERICHOST | NI_NUMERICSERV,
    ) != 0
    {
        strcpy(
            &raw mut addr_host as *mut ::core::ffi::c_char,
            b"unknown\0" as *const u8 as *const ::core::ffi::c_char,
        );
        strcpy(
            &raw mut addr_port as *mut ::core::ffi::c_char,
            b"unknown\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    ecs_os_api.mutex_lock_.expect("non-null function pointer")((*srv).lock);
    if (*srv).should_run {
        ecs_log_(
            2 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            928 as int32_t,
            b"http: initializing connection socket\0" as *const u8 as *const ::core::ffi::c_char,
        );
        sock = socket(
            (*addr).sa_family as ::core::ffi::c_int,
            SOCK_STREAM as ::core::ffi::c_int,
            IPPROTO_TCP as ::core::ffi::c_int,
        ) as ecs_http_socket_t;
        if !http_socket_is_valid(sock) {
            ecs_log_(
                -(3 as int32_t),
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                933 as int32_t,
                b"http: unable to create new connection socket: %s\0" as *const u8
                    as *const ::core::ffi::c_char,
                ecs_os_strerror(*__errno_location()),
            );
            ecs_os_api.mutex_unlock_.expect("non-null function pointer")((*srv).lock);
            current_block = 15584372334724748778;
        } else {
            let mut reuse: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
            let mut result: ::core::ffi::c_int = 0;
            result = setsockopt(
                sock as ::core::ffi::c_int as ::core::ffi::c_int,
                SOL_SOCKET,
                SO_REUSEADDR,
                &raw mut reuse as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as ecs_size_t as socklen_t,
            );
            if result != 0 {
                ecs_log_(
                    -(2 as int32_t),
                    b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    942 as int32_t,
                    b"http: failed to setsockopt: %s\0" as *const u8 as *const ::core::ffi::c_char,
                    ecs_os_strerror(*__errno_location()),
                );
            }
            if (*addr).sa_family as ::core::ffi::c_int == AF_INET6 {
                let mut ipv6only: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                if setsockopt(
                    sock as ::core::ffi::c_int as ::core::ffi::c_int,
                    IPPROTO_IPV6 as ::core::ffi::c_int,
                    IPV6_V6ONLY,
                    &raw mut ipv6only as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as ecs_size_t as socklen_t,
                ) != 0
                {
                    ecs_log_(
                        -(2 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        951 as int32_t,
                        b"http: failed to setsockopt: %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        ecs_os_strerror(*__errno_location()),
                    );
                }
            }
            result = http_bind(sock, addr, addr_len);
            if result != 0 {
                if *__errno_location() == EADDRINUSE {
                    ret = 1 as ::core::ffi::c_int;
                    ecs_log_(
                        -(2 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        960 as int32_t,
                        b"http: address '%s:%s' in use, retrying with port %u\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut addr_host as *mut ::core::ffi::c_char,
                        &raw mut addr_port as *mut ::core::ffi::c_char,
                        (*srv).port as ::core::ffi::c_int + 1 as ::core::ffi::c_int,
                    );
                } else {
                    ecs_log_(
                        -(3 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        963 as int32_t,
                        b"http: failed to bind to '%s:%s': %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut addr_host as *mut ::core::ffi::c_char,
                        &raw mut addr_port as *mut ::core::ffi::c_char,
                        ecs_os_strerror(*__errno_location()),
                    );
                }
                ecs_os_api.mutex_unlock_.expect("non-null function pointer")((*srv).lock);
                current_block = 15584372334724748778;
            } else {
                http_sock_set_timeout(sock, 1000 as int32_t);
                (*srv).sock = sock;
                result = listen(
                    (*srv).sock as ::core::ffi::c_int as ::core::ffi::c_int,
                    SOMAXCONN,
                );
                if result != 0 {
                    ecs_log_(
                        -(2 as int32_t),
                        b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                            as *const ::core::ffi::c_char,
                        977 as int32_t,
                        b"http: could not listen for SOMAXCONN (%d) connections: %s\0" as *const u8
                            as *const ::core::ffi::c_char,
                        4096 as ::core::ffi::c_int,
                        ecs_os_strerror(*__errno_location()),
                    );
                }
                ecs_log_(
                    0 as int32_t,
                    b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    981 as int32_t,
                    b"http: listening for incoming connections on '%s:%s'\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut addr_host as *mut ::core::ffi::c_char,
                    &raw mut addr_port as *mut ::core::ffi::c_char,
                );
                current_block = 6450636197030046351;
            }
        }
    } else {
        ecs_log_(
            2 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            983 as int32_t,
            b"http: server shut down while initializing\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        current_block = 6450636197030046351;
    }
    match current_block {
        6450636197030046351 => {
            ecs_os_api.mutex_unlock_.expect("non-null function pointer")((*srv).lock);
            remote_addr = sockaddr_storage {
                ss_family: 0,
                __ss_padding: [0; 118],
                __ss_align: 0,
            };
            remote_addr_len = 0 as ecs_size_t;
            while (*srv).should_run {
                remote_addr_len = ::core::mem::size_of::<sockaddr_storage>() as ecs_size_t;
                let mut sock_conn: ecs_http_socket_t = http_accept(
                    (*srv).sock,
                    &raw mut remote_addr as *mut sockaddr,
                    &raw mut remote_addr_len,
                );
                if !http_socket_is_valid(sock_conn) {
                    if (*srv).should_run {
                        ecs_log_(
                            1 as int32_t,
                            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                                as *const ::core::ffi::c_char,
                            999 as int32_t,
                            b"http: connection attempt failed: %s\0" as *const u8
                                as *const ::core::ffi::c_char,
                            ecs_os_strerror(*__errno_location()),
                        );
                    }
                } else {
                    let mut conn: http_conn_res_t =
                        http_init_connection(srv, sock_conn, &raw mut remote_addr, remote_addr_len);
                    http_recv_connection(srv, conn.conn, conn.id, sock_conn);
                }
            }
        }
        _ => {}
    }
    ecs_os_api.mutex_lock_.expect("non-null function pointer")((*srv).lock);
    if http_socket_is_valid(sock) as ::core::ffi::c_int != 0 && *__errno_location() != EBADF {
        http_close(&raw mut sock);
        (*srv).sock = sock;
    }
    ecs_os_api.mutex_unlock_.expect("non-null function pointer")((*srv).lock);
    ecs_log_(
        0 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
            as *const ::core::ffi::c_char,
        1019 as int32_t,
        b"http: no longer accepting connections on '%s:%s'\0" as *const u8
            as *const ::core::ffi::c_char,
        &raw mut addr_host as *mut ::core::ffi::c_char,
        &raw mut addr_port as *mut ::core::ffi::c_char,
    );
    return ret;
}
unsafe extern "C" fn http_server_thread(
    mut arg: *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    let mut srv: *mut ecs_http_server_t = arg as *mut ecs_http_server_t;
    let mut addr: sockaddr_in = sockaddr_in {
        sin_family: 0,
        sin_port: 0,
        sin_addr: in_addr { s_addr: 0 },
        sin_zero: [0; 8],
    };
    memset(
        &raw mut addr as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<sockaddr_in>() as ecs_size_t as size_t,
    );
    addr.sin_family = AF_INET as sa_family_t;
    let mut retries: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    loop {
        addr.sin_port = htons((*srv).port) as in_port_t;
        if (*srv).ipaddr.is_null() {
            addr.sin_addr.s_addr = htonl(INADDR_ANY as uint32_t) as in_addr_t;
        } else {
            inet_pton(
                AF_INET,
                (*srv).ipaddr,
                &raw mut addr.sin_addr as *mut ::core::ffi::c_void,
            );
        }
        if !(http_accept_connections(
            srv,
            &raw mut addr as *mut sockaddr,
            ::core::mem::size_of::<sockaddr_in>() as ecs_size_t,
        ) == 1 as ::core::ffi::c_int)
        {
            break;
        }
        (*srv).port = (*srv).port.wrapping_add(1);
        retries += 1;
        if retries < 10 as ::core::ffi::c_int {
            continue;
        }
        ecs_log_(
            -(3 as int32_t),
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1048 as int32_t,
            b"http: failed to connect (retried 10 times)\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        break;
    }
    return NULL;
}
unsafe extern "C" fn http_do_request(
    mut srv: *mut ecs_http_server_t,
    mut reply: *mut ecs_http_reply_t,
    mut req: *const ecs_http_request_impl_t,
) {
    if srv.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"srv != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1060 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !srv.is_null() {
        } else {
            __assert_fail(
                b"srv != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1060 as ::core::ffi::c_uint,
                b"void http_do_request(ecs_http_server_t *, ecs_http_reply_t *, const ecs_http_request_impl_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*srv).callback.is_none() {
        ecs_assert_log_(
            1 as int32_t,
            b"srv->callback != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1062 as int32_t,
            b"missing request handler for server\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*srv).callback.is_some() {
        } else {
            __assert_fail(
                b"srv->callback != ((void*)0)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1062 as ::core::ffi::c_uint,
                b"void http_do_request(ecs_http_server_t *, ecs_http_reply_t *, const ecs_http_request_impl_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*srv).callback.expect("non-null function pointer")(
        req as uintptr_t as *mut ecs_http_request_t,
        reply,
        (*srv).ctx,
    ) as ::core::ffi::c_int
        == false_0
    {
        (*reply).status = b"Resource not found\0" as *const u8 as *const ::core::ffi::c_char;
        ecs_http_request_not_handled_count += 1;
    } else if (*reply).code >= 400 as ::core::ffi::c_int {
        ecs_http_request_handled_error_count += 1;
    } else {
        ecs_http_request_handled_ok_count += 1;
    };
}
unsafe extern "C" fn http_handle_request(
    mut srv: *mut ecs_http_server_t,
    mut req: *mut ecs_http_request_impl_t,
) {
    let mut reply: ecs_http_reply_t = ECS_HTTP_REPLY_INIT;
    let mut conn: *mut ecs_http_connection_impl_t =
        (*req).pub_0.conn as *mut ecs_http_connection_impl_t;
    if (*req).pub_0.method as ::core::ffi::c_uint
        != EcsHttpOptions as ::core::ffi::c_int as ::core::ffi::c_uint
    {
        if (*srv).callback.expect("non-null function pointer")(
            req as *mut ecs_http_request_t,
            &raw mut reply,
            (*srv).ctx,
        ) as ::core::ffi::c_int
            == false_0
        {
            reply.code = 404 as ::core::ffi::c_int;
            reply.status = b"Resource not found\0" as *const u8 as *const ::core::ffi::c_char;
            ecs_http_request_not_handled_count += 1;
        } else if reply.code >= 400 as ::core::ffi::c_int {
            ecs_http_request_handled_error_count += 1;
        } else {
            ecs_http_request_handled_ok_count += 1;
        }
        if (*req).pub_0.method as ::core::ffi::c_uint
            == EcsHttpGet as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            http_insert_request_entry(srv, req, &raw mut reply);
        }
        http_send_reply(conn, &raw mut reply, false_0 != 0);
        ecs_log_(
            2 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1107 as int32_t,
            b"http: reply sent to '%s:%s'\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut (*conn).pub_0.host as *mut ::core::ffi::c_char,
            &raw mut (*conn).pub_0.port as *mut ::core::ffi::c_char,
        );
    }
    http_reply_fini(&raw mut reply);
    http_connection_free(conn);
}
unsafe extern "C" fn http_purge_request_cache(mut srv: *mut ecs_http_server_t, mut fini: bool) {
    let mut t: ecs_time_t = ecs_time_t {
        sec: 0 as uint32_t,
        nanosec: 0 as uint32_t,
    };
    let mut time: ::core::ffi::c_double = ecs_time_measure(&raw mut t);
    let mut it: ecs_map_iter_t = ecs_map_iter(&raw mut (*srv).request_cache.impl_0);
    while ecs_map_next(&raw mut it) {
        let mut bucket: *mut ecs_hm_bucket_t = *it.res.offset(1 as ::core::ffi::c_int as isize)
            as uintptr_t as *mut ::core::ffi::c_void
            as *mut ecs_hm_bucket_t;
        while !bucket.is_null() {
            let mut next: *mut ecs_hm_bucket_t = (*bucket).next as *mut ecs_hm_bucket_t;
            let mut entry: *mut ecs_http_request_entry_t =
                (bucket as uintptr_t).wrapping_add((*srv).request_cache.value_offset as uintptr_t)
                    as *mut ::core::ffi::c_void as *mut ecs_http_request_entry_t;
            if fini as ::core::ffi::c_int != 0 || time - (*entry).time > (*srv).cache_purge_timeout
            {
                let mut key: *mut ecs_http_request_key_t = (bucket as uintptr_t)
                    .wrapping_add(16 as ::core::ffi::c_int as uintptr_t)
                    as *mut ::core::ffi::c_void
                    as *mut ecs_http_request_key_t;
                ecs_os_api.free_.expect("non-null function pointer")(
                    (*key).array as uintptr_t as *mut ::core::ffi::c_char
                        as *mut ::core::ffi::c_void,
                );
                ecs_os_api.free_.expect("non-null function pointer")(
                    (*entry).content as *mut ::core::ffi::c_void,
                );
                flecs_hm_bucket_remove(
                    &raw mut (*srv).request_cache,
                    bucket,
                    *it.res.offset(0 as ::core::ffi::c_int as isize) as uint64_t as uint64_t,
                );
            }
            bucket = next;
        }
    }
    if fini {
        flecs_hashmap_fini(&raw mut (*srv).request_cache);
    }
}
unsafe extern "C" fn http_dequeue_requests(
    mut srv: *mut ecs_http_server_t,
    mut delta_time: ::core::ffi::c_double,
) -> int32_t {
    ecs_os_api.mutex_lock_.expect("non-null function pointer")((*srv).lock);
    let mut request_count: int32_t = 0 as int32_t;
    let mut count: int32_t = flecs_sparse_count(&raw mut (*srv).connections);
    let mut i: int32_t = count - 1 as int32_t;
    while i >= 1 as int32_t {
        let mut conn: *mut ecs_http_connection_impl_t = flecs_sparse_get_dense(
            &raw mut (*srv).connections,
            ::core::mem::size_of::<ecs_http_connection_impl_t>() as ecs_size_t,
            i,
        )
            as *mut ecs_http_connection_impl_t;
        if !(*conn).request.res.is_null() {
            http_handle_request(srv, &raw mut (*conn).request);
            request_count += 1;
        } else {
            (*conn).dequeue_timeout += delta_time;
            (*conn).dequeue_retries += 1;
            if (*conn).dequeue_timeout > ECS_HTTP_CONNECTION_PURGE_TIMEOUT
                && (*conn).dequeue_retries > ECS_HTTP_CONNECTION_PURGE_RETRY_COUNT as int32_t
            {
                ecs_log_(
                    1 as int32_t,
                    b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    1171 as int32_t,
                    b"http: purging connection '%s:%s' (sock = %d)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    &raw mut (*conn).pub_0.host as *mut ::core::ffi::c_char,
                    &raw mut (*conn).pub_0.port as *mut ::core::ffi::c_char,
                    (*conn).sock,
                );
                http_connection_free(conn);
            }
        }
        i -= 1;
    }
    http_purge_request_cache(srv, false_0 != 0);
    ecs_os_api.mutex_unlock_.expect("non-null function pointer")((*srv).lock);
    return request_count;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_http_get_header(
    mut req: *const ecs_http_request_t,
    mut name: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut i: ecs_size_t = 0 as ecs_size_t;
    while i < (*req).header_count {
        if strcmp((*req).headers[i as usize].key, name) == 0 {
            return (*req).headers[i as usize].value;
        }
        i += 1;
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_http_get_param(
    mut req: *const ecs_http_request_t,
    mut name: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    let mut i: ecs_size_t = 0 as ecs_size_t;
    while i < (*req).param_count {
        if strcmp((*req).params[i as usize].key, name) == 0 {
            return (*req).params[i as usize].value;
        }
        i += 1;
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[no_mangle]
pub unsafe extern "C" fn ecs_http_server_init(
    mut desc: *const ecs_http_server_desc_t,
) -> *mut ecs_http_server_t {
    let mut srv: *mut ecs_http_server_t =
        ecs_os_api.calloc_.expect("non-null function pointer")(::core::mem::size_of::<
            ecs_http_server_t,
        >() as ecs_size_t) as *mut ecs_http_server_t;
    if ecs_os_has_threading() {
        (*srv).lock = ecs_os_api.mutex_new_.expect("non-null function pointer")();
    }
    (*srv).sock = HTTP_SOCKET_INVALID as ecs_http_socket_t;
    (*srv).should_run = false_0 != 0;
    (*srv).initialized = true_0 != 0;
    (*srv).cache_timeout = (*desc).cache_timeout;
    (*srv).cache_purge_timeout = (*desc).cache_purge_timeout;
    let mut fresh0: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
    if !(memcmp(
        &raw mut (*srv).cache_timeout as *const ::core::ffi::c_void,
        &raw mut fresh0 as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
    ) == 0 as ::core::ffi::c_int)
        && {
            let mut fresh1: uint64_t = 0 as ::core::ffi::c_int as uint64_t;
            memcmp(
                &raw mut (*srv).cache_purge_timeout as *const ::core::ffi::c_void,
                &raw mut fresh1 as *const ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
            ) == 0 as ::core::ffi::c_int
        }
    {
        (*srv).cache_purge_timeout =
            (*srv).cache_timeout * 10 as ::core::ffi::c_int as ::core::ffi::c_double;
    }
    (*srv).callback = (*desc).callback;
    (*srv).ctx = (*desc).ctx;
    (*srv).port = (*desc).port;
    (*srv).ipaddr = (*desc).ipaddr;
    (*srv).send_queue.wait_ms = (*desc).send_queue_wait_ms;
    if (*srv).send_queue.wait_ms == 0 {
        (*srv).send_queue.wait_ms = 1 as ::core::ffi::c_int as int32_t;
    }
    flecs_sparse_init(
        &raw mut (*srv).connections,
        ::core::ptr::null_mut::<ecs_allocator_t>(),
        ::core::ptr::null_mut::<ecs_block_allocator_t>(),
        ::core::mem::size_of::<ecs_http_connection_impl_t>() as ecs_size_t,
    );
    flecs_sparse_new_id(&raw mut (*srv).connections);
    flecs_hashmap_init_(
        &raw mut (*srv).request_cache,
        ::core::mem::size_of::<ecs_http_request_key_t>() as ecs_size_t,
        ::core::mem::size_of::<ecs_http_request_entry_t>() as ecs_size_t,
        Some(http_request_key_hash as unsafe extern "C" fn(*const ::core::ffi::c_void) -> uint64_t),
        Some(
            http_request_key_compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        ::core::ptr::null_mut::<ecs_allocator_t>(),
    );
    signal(
        SIGPIPE,
        ::core::mem::transmute::<::libc::intptr_t, __sighandler_t>(
            1 as ::core::ffi::c_int as ::libc::intptr_t,
        ),
    );
    return srv;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_http_server_fini(mut srv: *mut ecs_http_server_t) {
    if (*srv).should_run {
        ecs_http_server_stop(srv);
    }
    if ecs_os_has_threading() {
        ecs_os_api.mutex_free_.expect("non-null function pointer")((*srv).lock);
    }
    http_purge_request_cache(srv, true_0 != 0);
    flecs_sparse_fini(&raw mut (*srv).connections);
    ecs_os_api.free_.expect("non-null function pointer")(srv as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_http_server_start(
    mut srv: *mut ecs_http_server_t,
) -> ::core::ffi::c_int {
    if srv.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"srv != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1277 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !srv.is_null() {
        } else {
            __assert_fail(
                b"srv != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1277 as ::core::ffi::c_uint,
                b"int ecs_http_server_start(ecs_http_server_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*srv).initialized {
        ecs_assert_log_(
            2 as int32_t,
            b"srv->initialized\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1278 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*srv).initialized {
        } else {
            __assert_fail(
                b"srv->initialized\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1278 as ::core::ffi::c_uint,
                b"int ecs_http_server_start(ecs_http_server_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*srv).should_run {
        ecs_assert_log_(
            2 as int32_t,
            b"!srv->should_run\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1279 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !(*srv).should_run {
        } else {
            __assert_fail(
                b"!srv->should_run\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1279 as ::core::ffi::c_uint,
                b"int ecs_http_server_start(ecs_http_server_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if (*srv).thread != 0 {
        ecs_assert_log_(
            2 as int32_t,
            b"!srv->thread\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1280 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*srv).thread == 0 {
        } else {
            __assert_fail(
                b"!srv->thread\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1280 as ::core::ffi::c_uint,
                b"int ecs_http_server_start(ecs_http_server_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_os_has_threading() {
        ecs_assert_log_(
            6 as int32_t,
            b"ecs_os_has_threading()\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1282 as int32_t,
            b"missing OS API implementation\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if ecs_os_has_threading() {
        } else {
            __assert_fail(
                b"ecs_os_has_threading()\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1282 as ::core::ffi::c_uint,
                b"int ecs_http_server_start(ecs_http_server_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*srv).should_run = true_0 != 0;
    ecs_log_(
        1 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
            as *const ::core::ffi::c_char,
        1286 as int32_t,
        b"http: starting server thread\0" as *const u8 as *const ::core::ffi::c_char,
    );
    (*srv).thread = ecs_os_api.thread_new_.expect("non-null function pointer")(
        Some(
            http_server_thread
                as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
        ),
        srv as *mut ::core::ffi::c_void,
    );
    if !((*srv).thread == 0) {
        (*srv).send_queue.thread = ecs_os_api.thread_new_.expect("non-null function pointer")(
            Some(
                http_server_send_queue
                    as unsafe extern "C" fn(*mut ::core::ffi::c_void) -> *mut ::core::ffi::c_void,
            ),
            srv as *mut ::core::ffi::c_void,
        );
        if !((*srv).send_queue.thread == 0) {
            return 0 as ::core::ffi::c_int;
        }
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_http_server_stop(mut srv: *mut ecs_http_server_t) {
    if srv.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"srv != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1306 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !srv.is_null() {
        } else {
            __assert_fail(
                b"srv != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1306 as ::core::ffi::c_uint,
                b"void ecs_http_server_stop(ecs_http_server_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*srv).initialized {
        ecs_assert_log_(
            1 as int32_t,
            b"srv->initialized\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1308 as int32_t,
            b"cannot stop HTTP server: not initialized\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*srv).initialized {
        } else {
            __assert_fail(
                b"srv->initialized\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1308 as ::core::ffi::c_uint,
                b"void ecs_http_server_stop(ecs_http_server_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*srv).should_run {
        ecs_assert_log_(
            2 as int32_t,
            b"srv->should_run\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1310 as int32_t,
            b"cannot stop HTTP server: already stopped/stopping\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*srv).should_run {
        } else {
            __assert_fail(
                b"srv->should_run\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1310 as ::core::ffi::c_uint,
                b"void ecs_http_server_stop(ecs_http_server_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !ecs_os_has_threading() {
        ecs_assert_log_(
            6 as int32_t,
            b"ecs_os_has_threading()\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1312 as int32_t,
            b"missing OS API implementation\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if ecs_os_has_threading() {
        } else {
            __assert_fail(
                b"ecs_os_has_threading()\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1312 as ::core::ffi::c_uint,
                b"void ecs_http_server_stop(ecs_http_server_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    ecs_log_(
        1 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
            as *const ::core::ffi::c_char,
        1315 as int32_t,
        b"http: shutting down server thread\0" as *const u8 as *const ::core::ffi::c_char,
    );
    ecs_os_api.mutex_lock_.expect("non-null function pointer")((*srv).lock);
    (*srv).should_run = false_0 != 0;
    if http_socket_is_valid((*srv).sock) {
        http_close(&raw mut (*srv).sock);
    }
    ecs_os_api.mutex_unlock_.expect("non-null function pointer")((*srv).lock);
    ecs_os_api.thread_join_.expect("non-null function pointer")((*srv).thread);
    ecs_os_api.thread_join_.expect("non-null function pointer")((*srv).send_queue.thread);
    ecs_log_(
        0 as int32_t,
        b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
            as *const ::core::ffi::c_char,
        1327 as int32_t,
        b"http: server threads shut down\0" as *const u8 as *const ::core::ffi::c_char,
    );
    let mut i: int32_t = 0;
    let mut count: int32_t = flecs_sparse_count(&raw mut (*srv).connections);
    i = count - 1 as int32_t;
    while i >= 1 as int32_t {
        http_connection_free(flecs_sparse_get_dense(
            &raw mut (*srv).connections,
            ::core::mem::size_of::<ecs_http_connection_impl_t>() as ecs_size_t,
            i,
        ) as *mut ecs_http_connection_impl_t);
        i -= 1;
    }
    if !(flecs_sparse_count(&raw mut (*srv).connections) == 1 as int32_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"flecs_sparse_count(&srv->connections) == 1\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1336 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_3: {
        if flecs_sparse_count(&raw mut (*srv).connections) == 1 as int32_t {
        } else {
            __assert_fail(
                b"flecs_sparse_count(&srv->connections) == 1\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1336 as ::core::ffi::c_uint,
                b"void ecs_http_server_stop(ecs_http_server_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*srv).thread = 0 as ecs_os_thread_t;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_http_server_dequeue(
    mut srv: *mut ecs_http_server_t,
    mut delta_time: ::core::ffi::c_float,
) {
    if srv.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"srv != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1347 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !srv.is_null() {
        } else {
            __assert_fail(
                b"srv != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1347 as ::core::ffi::c_uint,
                b"void ecs_http_server_dequeue(ecs_http_server_t *, float)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*srv).initialized {
        ecs_assert_log_(
            2 as int32_t,
            b"srv->initialized\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1348 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*srv).initialized {
        } else {
            __assert_fail(
                b"srv->initialized\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1348 as ::core::ffi::c_uint,
                b"void ecs_http_server_dequeue(ecs_http_server_t *, float)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !(*srv).should_run {
        ecs_assert_log_(
            2 as int32_t,
            b"srv->should_run\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1349 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*srv).should_run {
        } else {
            __assert_fail(
                b"srv->should_run\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1349 as ::core::ffi::c_uint,
                b"void ecs_http_server_dequeue(ecs_http_server_t *, float)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*srv).dequeue_timeout += delta_time as ::core::ffi::c_double;
    (*srv).stats_timeout += delta_time as ::core::ffi::c_double;
    if 1000 as ::core::ffi::c_int as ::core::ffi::c_double * (*srv).dequeue_timeout
        > ECS_HTTP_MIN_DEQUEUE_INTERVAL as ::core::ffi::c_double
    {
        let mut elapsed: ::core::ffi::c_double = (*srv).dequeue_timeout;
        (*srv).dequeue_timeout = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
        let mut t: ecs_time_t = ecs_time_t {
            sec: 0 as uint32_t,
            nanosec: 0,
        };
        ecs_time_measure(&raw mut t);
        let mut request_count: int32_t = http_dequeue_requests(srv, elapsed);
        (*srv).requests_processed += request_count;
        (*srv).requests_processed_total += request_count;
        let mut time_spent: ::core::ffi::c_double = ecs_time_measure(&raw mut t);
        (*srv).request_time += time_spent;
        (*srv).request_time_total += time_spent;
        (*srv).dequeue_count += 1;
    }
    if 1000 as ::core::ffi::c_int as ::core::ffi::c_double * (*srv).stats_timeout
        > ECS_HTTP_MIN_STATS_INTERVAL as ::core::ffi::c_double
    {
        (*srv).stats_timeout = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
        ecs_log_(
            1 as int32_t,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1373 as int32_t,
            b"http: processed %d requests in %.3fs (avg %.3fs / dequeue)\0" as *const u8
                as *const ::core::ffi::c_char,
            (*srv).requests_processed,
            (*srv).request_time,
            (*srv).request_time / (*srv).dequeue_count as ::core::ffi::c_double,
        );
        (*srv).requests_processed = 0 as ::core::ffi::c_int as int32_t;
        (*srv).request_time = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
        (*srv).dequeue_count = 0 as ::core::ffi::c_int as int32_t;
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_http_server_http_request(
    mut srv: *mut ecs_http_server_t,
    mut req: *const ::core::ffi::c_char,
    mut len: ecs_size_t,
    mut reply_out: *mut ecs_http_reply_t,
) -> ::core::ffi::c_int {
    if len == 0 {
        len = strlen(req) as ecs_size_t;
    }
    let mut frag: ecs_http_fragment_t = ecs_http_fragment_t {
        buf: ecs_strbuf_t {
            content: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            length: 0,
            size: 0,
            list_stack: [ecs_strbuf_list_elem {
                count: 0,
                separator: ::core::ptr::null::<::core::ffi::c_char>(),
            }; 32],
            list_sp: 0,
            small_string: [0; 512],
        },
        method: EcsHttpGet,
        body_offset: 0,
        line_offset: 0,
        scan: 0,
        content_length: 0,
        invalid: false,
    };
    if !http_parse_request(&raw mut frag, req, len) {
        ecs_strbuf_reset(&raw mut frag.buf);
        (*reply_out).code = 400 as ::core::ffi::c_int;
        return -(1 as ::core::ffi::c_int);
    }
    let mut request: ecs_http_request_impl_t = ecs_http_request_impl_t {
        pub_0: ecs_http_request_t {
            id: 0,
            method: EcsHttpGet,
            path: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            body: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            headers: [ecs_http_key_value_t {
                key: ::core::ptr::null::<::core::ffi::c_char>(),
                value: ::core::ptr::null::<::core::ffi::c_char>(),
            }; 32],
            params: [ecs_http_key_value_t {
                key: ::core::ptr::null::<::core::ffi::c_char>(),
                value: ::core::ptr::null::<::core::ffi::c_char>(),
            }; 32],
            header_count: 0,
            param_count: 0,
            conn: ::core::ptr::null_mut::<ecs_http_connection_t>(),
        },
        res: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        req_len: 0,
    };
    let mut res: *mut ::core::ffi::c_char = http_decode_request(&raw mut request, &raw mut frag);
    if res.is_null() {
        (*reply_out).code = 400 as ::core::ffi::c_int;
        return -(1 as ::core::ffi::c_int);
    }
    let mut entry: *mut ecs_http_request_entry_t =
        http_find_request_entry(srv, request.res, request.req_len);
    if !entry.is_null() {
        (*reply_out).body = ECS_STRBUF_INIT;
        (*reply_out).code = (*entry).code;
        (*reply_out).content_type =
            b"application/json\0" as *const u8 as *const ::core::ffi::c_char;
        (*reply_out).headers = ECS_STRBUF_INIT;
        (*reply_out).status = b"OK\0" as *const u8 as *const ::core::ffi::c_char;
        ecs_strbuf_appendstrn(
            &raw mut (*reply_out).body,
            (*entry).content,
            (*entry).content_length,
        );
    } else {
        http_do_request(srv, reply_out, &raw mut request);
        if request.pub_0.method as ::core::ffi::c_uint
            == EcsHttpGet as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            http_insert_request_entry(srv, &raw mut request, reply_out);
        }
    }
    ecs_os_api.free_.expect("non-null function pointer")(res as *mut ::core::ffi::c_void);
    http_purge_request_cache(srv, false_0 != 0);
    return if (*reply_out).code >= 400 as ::core::ffi::c_int {
        -(1 as ::core::ffi::c_int)
    } else {
        0 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_http_server_request(
    mut srv: *mut ecs_http_server_t,
    mut method: *const ::core::ffi::c_char,
    mut req: *const ::core::ffi::c_char,
    mut body: *const ::core::ffi::c_char,
    mut reply_out: *mut ecs_http_reply_t,
) -> ::core::ffi::c_int {
    if srv.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"srv != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1439 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !srv.is_null() {
        } else {
            __assert_fail(
                b"srv != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1439 as ::core::ffi::c_uint,
                b"int ecs_http_server_request(ecs_http_server_t *, const char *, const char *, const char *, ecs_http_reply_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if method.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"method != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1440 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !method.is_null() {
        } else {
            __assert_fail(
                b"method != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1440 as ::core::ffi::c_uint,
                b"int ecs_http_server_request(ecs_http_server_t *, const char *, const char *, const char *, ecs_http_reply_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if req.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"req != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1441 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if !req.is_null() {
        } else {
            __assert_fail(
                b"req != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1441 as ::core::ffi::c_uint,
                b"int ecs_http_server_request(ecs_http_server_t *, const char *, const char *, const char *, ecs_http_reply_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if reply_out.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"reply_out != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                as *const ::core::ffi::c_char,
            1442 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !reply_out.is_null() {
        } else {
            __assert_fail(
                b"reply_out != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/addons/http/http.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                1442 as ::core::ffi::c_uint,
                b"int ecs_http_server_request(ecs_http_server_t *, const char *, const char *, const char *, ecs_http_reply_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut http_ver: *const ::core::ffi::c_char =
        b" HTTP/1.1\r\n\0" as *const u8 as *const ::core::ffi::c_char;
    let mut method_len: int32_t = strlen(method) as int32_t;
    let mut req_len: int32_t = strlen(req) as int32_t;
    let mut body_len: int32_t = if !body.is_null() {
        strlen(body) as int32_t
    } else {
        0 as int32_t
    };
    let mut http_ver_len: int32_t = strlen(http_ver) as int32_t;
    let mut reqbuf: [::core::ffi::c_char; 1024] = [0; 1024];
    let mut reqstr: *mut ::core::ffi::c_char = &raw mut reqbuf as *mut ::core::ffi::c_char;
    let mut content_length: [::core::ffi::c_char; 32] = [
        0 as ::core::ffi::c_int as ::core::ffi::c_char,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    if body_len != 0 {
        snprintf(
            &raw mut content_length as *mut ::core::ffi::c_char,
            32 as ::core::ffi::c_int as size_t,
            b"Content-Length: %d\r\n\r\n\0" as *const u8 as *const ::core::ffi::c_char,
            body_len,
        );
    }
    let mut content_length_len: int32_t =
        strlen(&raw mut content_length as *mut ::core::ffi::c_char) as int32_t;
    let mut len: int32_t = method_len + req_len + content_length_len + body_len + http_ver_len;
    len = (len as ::core::ffi::c_int + 3 as ::core::ffi::c_int) as int32_t;
    if len >= 1024 as int32_t {
        reqstr =
            ecs_os_api.malloc_.expect("non-null function pointer")(len as ecs_size_t as ecs_size_t)
                as *mut ::core::ffi::c_char;
    }
    let mut ptr: *mut ::core::ffi::c_char = reqstr;
    memcpy(
        ptr as *mut ::core::ffi::c_void,
        method as *const ::core::ffi::c_void,
        method_len as size_t,
    );
    ptr = ptr.offset(method_len as isize);
    *ptr.offset(0 as ::core::ffi::c_int as isize) = ' ' as i32 as ::core::ffi::c_char;
    ptr = ptr.offset(1);
    memcpy(
        ptr as *mut ::core::ffi::c_void,
        req as *const ::core::ffi::c_void,
        req_len as size_t,
    );
    ptr = ptr.offset(req_len as isize);
    memcpy(
        ptr as *mut ::core::ffi::c_void,
        http_ver as *const ::core::ffi::c_void,
        http_ver_len as size_t,
    );
    ptr = ptr.offset(http_ver_len as isize);
    if !body.is_null() {
        memcpy(
            ptr as *mut ::core::ffi::c_void,
            &raw mut content_length as *mut ::core::ffi::c_char as *const ::core::ffi::c_void,
            content_length_len as size_t,
        );
        ptr = ptr.offset(content_length_len as isize);
        memcpy(
            ptr as *mut ::core::ffi::c_void,
            body as *const ::core::ffi::c_void,
            body_len as size_t,
        );
        ptr = ptr.offset(body_len as isize);
    }
    *ptr.offset(0 as ::core::ffi::c_int as isize) = '\r' as i32 as ::core::ffi::c_char;
    *ptr.offset(1 as ::core::ffi::c_int as isize) = '\n' as i32 as ::core::ffi::c_char;
    let mut result: ::core::ffi::c_int =
        ecs_http_server_http_request(srv, reqstr, len as ecs_size_t as ecs_size_t, reply_out);
    if &raw mut reqbuf as *mut ::core::ffi::c_char != reqstr {
        ecs_os_api.free_.expect("non-null function pointer")(reqstr as *mut ::core::ffi::c_void);
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_http_server_ctx(
    mut srv: *mut ecs_http_server_t,
) -> *mut ::core::ffi::c_void {
    return (*srv).ctx;
}

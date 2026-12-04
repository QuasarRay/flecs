use ::c2rust_bitfields;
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
    fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn flecs_balloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bfree_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        memory: *mut ::core::ffi::c_void,
        type_name: *const ::core::ffi::c_char,
    );
    fn flecs_allocator_get(a: *mut ecs_allocator_t, size: ecs_size_t)
        -> *mut ecs_block_allocator_t;
    static mut ecs_os_api: ecs_os_api_t;
    fn flecs_hashmap_init_(
        hm: *mut ecs_hashmap_t,
        key_size: ecs_size_t,
        value_size: ecs_size_t,
        hash: ecs_hash_value_action_t,
        compare: ecs_compare_action_t,
        allocator: *mut ecs_allocator_t,
    );
    fn flecs_hashmap_fini(map: *mut ecs_hashmap_t);
    fn flecs_hashmap_ensure_(
        map: *mut ecs_hashmap_t,
        key_size: ecs_size_t,
        key: *const ::core::ffi::c_void,
        value_size: ecs_size_t,
    ) -> flecs_hashmap_result_t;
    fn flecs_hashmap_get_bucket(map: *const ecs_hashmap_t, hash: uint64_t) -> *mut ecs_hm_bucket_t;
    fn flecs_hm_bucket_remove(
        map: *mut ecs_hashmap_t,
        bucket: *mut ecs_hm_bucket_t,
        hash: uint64_t,
    );
    fn flecs_hashmap_copy(dst: *mut ecs_hashmap_t, src: *const ecs_hashmap_t);
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_hash(data: *const ::core::ffi::c_void, length: ecs_size_t) -> uint64_t;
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
pub struct ecs_hashed_string_t {
    pub value: *mut ::core::ffi::c_char,
    pub length: ecs_size_t,
    pub hash: uint64_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn flecs_name_index_hash(mut ptr: *const ::core::ffi::c_void) -> uint64_t {
    let mut str: *const ecs_hashed_string_t = ptr as *const ecs_hashed_string_t;
    if !((*str).hash != 0 as uint64_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"str->hash != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            12 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*str).hash != 0 as uint64_t {
        } else {
            __assert_fail(
                b"str->hash != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                12 as ::core::ffi::c_uint,
                b"uint64_t flecs_name_index_hash(const void *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return (*str).hash;
}
unsafe extern "C" fn flecs_name_index_compare(
    mut ptr1: *const ::core::ffi::c_void,
    mut ptr2: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut str1: *const ecs_hashed_string_t = ptr1 as *const ecs_hashed_string_t;
    let mut str2: *const ecs_hashed_string_t = ptr2 as *const ecs_hashed_string_t;
    let mut len1: ecs_size_t = (*str1).length;
    let mut len2: ecs_size_t = (*str2).length;
    if len1 != len2 {
        return (len1 > len2) as ::core::ffi::c_int - (len1 < len2) as ::core::ffi::c_int;
    }
    return memcmp(
        (*str1).value as *const ::core::ffi::c_void,
        (*str2).value as *const ::core::ffi::c_void,
        len1 as size_t,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_index_init(
    mut hm: *mut ecs_hashmap_t,
    mut allocator: *mut ecs_allocator_t,
) {
    flecs_hashmap_init_(
        hm,
        ::core::mem::size_of::<ecs_hashed_string_t>() as ecs_size_t,
        ::core::mem::size_of::<uint64_t>() as ecs_size_t,
        Some(flecs_name_index_hash as unsafe extern "C" fn(*const ::core::ffi::c_void) -> uint64_t),
        Some(
            flecs_name_index_compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
        allocator,
    );
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_index_init_if(
    mut hm: *mut ecs_hashmap_t,
    mut allocator: *mut ecs_allocator_t,
) {
    if (*hm).compare.is_none() {
        flecs_name_index_init(hm, allocator);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_index_is_init(mut hm: *const ecs_hashmap_t) -> bool {
    return (*hm).compare.is_some();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_index_new(
    mut allocator: *mut ecs_allocator_t,
) -> *mut ecs_hashmap_t {
    let mut result: *mut ecs_hashmap_t = flecs_balloc_w_dbg_info(
        flecs_allocator_get(
            allocator,
            ::core::mem::size_of::<ecs_hashmap_t>() as ecs_size_t,
        ),
        b"ecs_hashmap_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_hashmap_t;
    flecs_name_index_init(result, allocator);
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_index_fini(mut map: *mut ecs_hashmap_t) {
    flecs_hashmap_fini(map);
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_index_free(mut map: *mut ecs_hashmap_t) {
    if !map.is_null() {
        let mut a: *mut ecs_allocator_t = (*map).impl_0.allocator as *mut ecs_allocator_t;
        flecs_name_index_fini(map);
        flecs_bfree_w_dbg_info(
            if !map.is_null() {
                flecs_allocator_get(a, ::core::mem::size_of::<ecs_hashmap_t>() as ecs_size_t)
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            map as *mut ::core::ffi::c_void,
            b"ecs_hashmap_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_index_copy(mut map: *mut ecs_hashmap_t) -> *mut ecs_hashmap_t {
    let mut result: *mut ecs_hashmap_t = flecs_balloc_w_dbg_info(
        flecs_allocator_get(
            (*map).impl_0.allocator as *mut ecs_allocator_t,
            ::core::mem::size_of::<ecs_hashmap_t>() as ecs_size_t,
        ),
        b"ecs_hashmap_t\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut ecs_hashmap_t;
    flecs_hashmap_copy(result, map);
    return result;
}
unsafe extern "C" fn flecs_get_hashed_string(
    mut name: *const ::core::ffi::c_char,
    mut length: ecs_size_t,
    mut hash: uint64_t,
) -> ecs_hashed_string_t {
    if length == 0 {
        length = strlen(name) as ecs_size_t;
    } else {
        if !(length == strlen(name) as ecs_size_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"length == ecs_os_strlen(name)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                97 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if length == strlen(name) as ecs_size_t {
            } else {
                __assert_fail(
                    b"length == (ecs_size_t)strlen(name)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    97 as ::core::ffi::c_uint,
                    b"ecs_hashed_string_t flecs_get_hashed_string(const char *, ecs_size_t, uint64_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    if hash == 0 {
        hash = flecs_hash(name as *const ::core::ffi::c_void, length);
    } else {
        if !(hash == flecs_hash(name as *const ::core::ffi::c_void, length)) {
            ecs_assert_log_(
                7 as int32_t,
                b"hash == flecs_hash(name, length)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                103 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if hash == flecs_hash(name as *const ::core::ffi::c_void, length) {
            } else {
                __assert_fail(
                    b"hash == flecs_hash(name, length)\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    103 as ::core::ffi::c_uint,
                    b"ecs_hashed_string_t flecs_get_hashed_string(const char *, ecs_size_t, uint64_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
    return ecs_hashed_string_t {
        value: name as uintptr_t as *mut ::core::ffi::c_char,
        length: length,
        hash: hash,
    };
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_index_find_ptr(
    mut map: *const ecs_hashmap_t,
    mut name: *const ::core::ffi::c_char,
    mut length: ecs_size_t,
    mut hash: uint64_t,
) -> *const uint64_t {
    if if !(&raw const (*map).impl_0).is_null() {
        (*map).impl_0.count() as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    } == 0
    {
        return ::core::ptr::null::<uint64_t>();
    }
    if length == 0 {
        length = strlen(name) as ecs_size_t;
    }
    if hash == 0 {
        hash = flecs_hash(name as *const ::core::ffi::c_void, length);
    }
    let mut hs: ecs_hashed_string_t = ecs_hashed_string_t {
        value: name as uintptr_t as *mut ::core::ffi::c_char,
        length: length,
        hash: hash,
    };
    let mut b: *mut ecs_hm_bucket_t = flecs_hashmap_get_bucket(map, hs.hash);
    if b.is_null() {
        return ::core::ptr::null::<uint64_t>();
    }
    while !b.is_null() {
        let mut key: *mut ecs_hashed_string_t =
            (b as uintptr_t).wrapping_add(16 as ::core::ffi::c_int as uintptr_t)
                as *mut ::core::ffi::c_void as *mut ecs_hashed_string_t;
        if !((*key).hash == hs.hash) {
            ecs_assert_log_(
                7 as int32_t,
                b"key->hash == hs.hash\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                144 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*key).hash == hs.hash {
            } else {
                __assert_fail(
                    b"key->hash == hs.hash\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    144 as ::core::ffi::c_uint,
                    b"const uint64_t *flecs_name_index_find_ptr(const ecs_hashmap_t *, const char *, ecs_size_t, uint64_t)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
        if !(hs.length != (*key).length) {
            if memcmp(
                name as *const ::core::ffi::c_void,
                (*key).value as *const ::core::ffi::c_void,
                hs.length as size_t,
            ) == 0
            {
                let mut e: *mut uint64_t =
                    (b as uintptr_t).wrapping_add((*map).value_offset as uintptr_t)
                        as *mut ::core::ffi::c_void as *mut uint64_t;
                if e.is_null() {
                    ecs_assert_log_(
                        7 as int32_t,
                        b"e != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        152 as int32_t,
                        ::core::ptr::null::<::core::ffi::c_char>(),
                    );
                    ecs_os_api.abort_.expect("non-null function pointer")();
                }
                '_c2rust_label_0: {
                    if !e.is_null() {
                    } else {
                        __assert_fail(
                            b"e != ((void*)0)\0" as *const u8
                                as *const ::core::ffi::c_char,
                            b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            152 as ::core::ffi::c_uint,
                            b"const uint64_t *flecs_name_index_find_ptr(const ecs_hashmap_t *, const char *, ecs_size_t, uint64_t)\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                };
                return e;
            }
        }
        b = (*b).next as *mut ecs_hm_bucket_t;
    }
    return ::core::ptr::null::<uint64_t>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_index_find(
    mut map: *const ecs_hashmap_t,
    mut name: *const ::core::ffi::c_char,
    mut length: ecs_size_t,
    mut hash: uint64_t,
) -> uint64_t {
    let mut id: *const uint64_t = flecs_name_index_find_ptr(map, name, length, hash);
    if !id.is_null() {
        return *id.offset(0 as ::core::ffi::c_int as isize);
    }
    return 0 as uint64_t;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_index_remove(
    mut map: *mut ecs_hashmap_t,
    mut e: uint64_t,
    mut hash: uint64_t,
) {
    let mut b: *mut ecs_hm_bucket_t = flecs_hashmap_get_bucket(map, hash);
    if b.is_null() {
        return;
    }
    while !b.is_null() {
        if *((b as uintptr_t).wrapping_add((*map).value_offset as uintptr_t)
            as *mut ::core::ffi::c_void as *mut uint64_t)
            == e
        {
            flecs_hm_bucket_remove(map, b, hash);
            break;
        } else {
            b = (*b).next as *mut ecs_hm_bucket_t;
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_index_update_name(
    mut map: *mut ecs_hashmap_t,
    mut e: uint64_t,
    mut hash: uint64_t,
    mut name: *const ::core::ffi::c_char,
) -> bool {
    let mut b: *mut ecs_hm_bucket_t = flecs_hashmap_get_bucket(map, hash);
    if b.is_null() {
        return false_0 != 0;
    }
    while !b.is_null() {
        if *((b as uintptr_t).wrapping_add((*map).value_offset as uintptr_t)
            as *mut ::core::ffi::c_void as *mut uint64_t)
            == e
        {
            let mut key: *mut ecs_hashed_string_t =
                (b as uintptr_t).wrapping_add(16 as ::core::ffi::c_int as uintptr_t)
                    as *mut ::core::ffi::c_void as *mut ecs_hashed_string_t;
            (*key).value = name as uintptr_t as *mut ::core::ffi::c_char;
            if !(strlen(name) as ecs_size_t == (*key).length) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"ecs_os_strlen(name) == key->length\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    208 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label: {
                if strlen(name) as ecs_size_t == (*key).length {
                } else {
                    __assert_fail(
                        b"(ecs_size_t)strlen(name) == key->length\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        208 as ::core::ffi::c_uint,
                        b"_Bool flecs_name_index_update_name(ecs_hashmap_t *, uint64_t, uint64_t, const char *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            if !(flecs_hash(name as *const ::core::ffi::c_void, (*key).length) == (*key).hash) {
                ecs_assert_log_(
                    7 as int32_t,
                    b"flecs_hash(name, key->length) == key->hash\0" as *const u8
                        as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    210 as int32_t,
                    ::core::ptr::null::<::core::ffi::c_char>(),
                );
                ecs_os_api.abort_.expect("non-null function pointer")();
            }
            '_c2rust_label_0: {
                if flecs_hash(name as *const ::core::ffi::c_void, (*key).length) == (*key).hash {
                } else {
                    __assert_fail(
                        b"flecs_hash(name, key->length) == key->hash\0" as *const u8
                            as *const ::core::ffi::c_char,
                        b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        210 as ::core::ffi::c_uint,
                        b"_Bool flecs_name_index_update_name(ecs_hashmap_t *, uint64_t, uint64_t, const char *)\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            };
            return true_0 != 0;
        }
        b = (*b).next as *mut ecs_hm_bucket_t;
    }
    return false_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_name_index_ensure(
    mut map: *mut ecs_hashmap_t,
    mut id: uint64_t,
    mut name: *const ::core::ffi::c_char,
    mut length: ecs_size_t,
    mut hash: uint64_t,
) {
    if name.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"name != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0" as *const u8
                as *const ::core::ffi::c_char,
            225 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !name.is_null() {
        } else {
            __assert_fail(
                b"name != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/name_index.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                225 as ::core::ffi::c_uint,
                b"void flecs_name_index_ensure(ecs_hashmap_t *, uint64_t, const char *, ecs_size_t, uint64_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut key: ecs_hashed_string_t = flecs_get_hashed_string(name, length, hash);
    let mut hmr: flecs_hashmap_result_t = flecs_hashmap_ensure_(
        map,
        ::core::mem::size_of::<ecs_hashed_string_t>() as ecs_size_t,
        &raw mut key as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint64_t>() as ecs_size_t,
    );
    *(hmr.value as *mut uint64_t) = id;
    let ref mut fresh0 = (*(hmr.key as *mut ecs_hashed_string_t)).value;
    *fresh0 = name as uintptr_t as *mut ::core::ffi::c_char;
}

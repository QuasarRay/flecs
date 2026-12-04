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
    fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_balloc_w_dbg_info(
        allocator: *mut ecs_block_allocator_t,
        type_name: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_void;
    fn flecs_bcalloc_w_dbg_info(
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
    fn ecs_assert_log_(
        error_code: int32_t,
        condition_str: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: int32_t,
        fmt: *const ::core::ffi::c_char,
        ...
    );
    fn flecs_next_pow_of_2(n: int32_t) -> int32_t;
}
pub type __uint8_t = u8;
pub type __uint16_t = u16;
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
pub type uint8_t = __uint8_t;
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
pub struct ecs_map_iter_t {
    pub map: *const ecs_map_t,
    pub bucket: *mut ecs_bucket_t,
    pub entry: *mut ecs_bucket_entry_t,
    pub res: *mut ecs_map_data_t,
    pub change_count: int32_t,
}
pub type ecs_os_api_free_t = Option<unsafe extern "C" fn(*mut ::core::ffi::c_void) -> ()>;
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
pub type ecs_os_api_abort_t = Option<unsafe extern "C" fn() -> ()>;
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
pub type ecs_os_api_calloc_t = Option<unsafe extern "C" fn(ecs_size_t) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_realloc_t =
    Option<unsafe extern "C" fn(*mut ::core::ffi::c_void, ecs_size_t) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_malloc_t = Option<unsafe extern "C" fn(ecs_size_t) -> *mut ::core::ffi::c_void>;
pub type ecs_os_api_fini_t = Option<unsafe extern "C" fn() -> ()>;
pub type ecs_os_api_init_t = Option<unsafe extern "C" fn() -> ()>;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const ECS_LOAD_FACTOR: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
unsafe extern "C" fn flecs_log2(mut v: uint32_t) -> uint8_t {
    static mut log2table: [uint8_t; 32] = [
        0 as ::core::ffi::c_int as uint8_t,
        9 as ::core::ffi::c_int as uint8_t,
        1 as ::core::ffi::c_int as uint8_t,
        10 as ::core::ffi::c_int as uint8_t,
        13 as ::core::ffi::c_int as uint8_t,
        21 as ::core::ffi::c_int as uint8_t,
        2 as ::core::ffi::c_int as uint8_t,
        29 as ::core::ffi::c_int as uint8_t,
        11 as ::core::ffi::c_int as uint8_t,
        14 as ::core::ffi::c_int as uint8_t,
        16 as ::core::ffi::c_int as uint8_t,
        18 as ::core::ffi::c_int as uint8_t,
        22 as ::core::ffi::c_int as uint8_t,
        25 as ::core::ffi::c_int as uint8_t,
        3 as ::core::ffi::c_int as uint8_t,
        30 as ::core::ffi::c_int as uint8_t,
        8 as ::core::ffi::c_int as uint8_t,
        12 as ::core::ffi::c_int as uint8_t,
        20 as ::core::ffi::c_int as uint8_t,
        28 as ::core::ffi::c_int as uint8_t,
        15 as ::core::ffi::c_int as uint8_t,
        17 as ::core::ffi::c_int as uint8_t,
        24 as ::core::ffi::c_int as uint8_t,
        7 as ::core::ffi::c_int as uint8_t,
        19 as ::core::ffi::c_int as uint8_t,
        27 as ::core::ffi::c_int as uint8_t,
        23 as ::core::ffi::c_int as uint8_t,
        6 as ::core::ffi::c_int as uint8_t,
        26 as ::core::ffi::c_int as uint8_t,
        5 as ::core::ffi::c_int as uint8_t,
        4 as ::core::ffi::c_int as uint8_t,
        31 as ::core::ffi::c_int as uint8_t,
    ];
    v |= v >> 1 as ::core::ffi::c_int;
    v |= v >> 2 as ::core::ffi::c_int;
    v |= v >> 4 as ::core::ffi::c_int;
    v |= v >> 8 as ::core::ffi::c_int;
    v |= v >> 16 as ::core::ffi::c_int;
    return log2table[(v.wrapping_mul(0x7c4acdd as uint32_t) >> 27 as ::core::ffi::c_int) as usize];
}
unsafe extern "C" fn flecs_map_get_bucket_count(mut count: int32_t) -> int32_t {
    return flecs_next_pow_of_2(
        ((count * ECS_LOAD_FACTOR as int32_t) as ::core::ffi::c_double * 0.1f64) as int32_t,
    );
}
unsafe extern "C" fn flecs_map_get_bucket_shift(mut bucket_count: int32_t) -> uint8_t {
    return (64 as ::core::ffi::c_uint)
        .wrapping_sub(flecs_log2(bucket_count as uint32_t) as ::core::ffi::c_uint)
        as uint8_t;
}
unsafe extern "C" fn flecs_map_get_bucket_index(
    mut bucket_shift: uint16_t,
    mut key: ecs_map_key_t,
) -> int32_t {
    if !(bucket_shift as ::core::ffi::c_int != 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            7 as int32_t,
            b"bucket_shift != 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                as *const ::core::ffi::c_char,
            51 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if bucket_shift as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
        } else {
            __assert_fail(
                b"bucket_shift != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                51 as ::core::ffi::c_uint,
                b"int32_t flecs_map_get_bucket_index(uint16_t, ecs_map_key_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return ((11400714819323198485 as ::core::ffi::c_ulonglong)
        .wrapping_mul(key as ::core::ffi::c_ulonglong)
        >> bucket_shift as ::core::ffi::c_int) as int32_t;
}
unsafe extern "C" fn flecs_map_get_bucket(
    mut map: *const ecs_map_t,
    mut key: ecs_map_key_t,
) -> *mut ecs_bucket_t {
    if map.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"map != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                as *const ::core::ffi::c_char,
            60 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !map.is_null() {
        } else {
            __assert_fail(
                b"map != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                60 as ::core::ffi::c_uint,
                b"ecs_bucket_t *flecs_map_get_bucket(const ecs_map_t *, ecs_map_key_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut bucket_id: int32_t = flecs_map_get_bucket_index((*map).bucket_shift() as uint16_t, key);
    if !(bucket_id < (*map).bucket_count) {
        ecs_assert_log_(
            7 as int32_t,
            b"bucket_id < map->bucket_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                as *const ::core::ffi::c_char,
            62 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if bucket_id < (*map).bucket_count {
        } else {
            __assert_fail(
                b"bucket_id < map->bucket_count\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                62 as ::core::ffi::c_uint,
                b"ecs_bucket_t *flecs_map_get_bucket(const ecs_map_t *, ecs_map_key_t)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    return (*map).buckets.offset(bucket_id as isize) as *mut ecs_bucket_t;
}
unsafe extern "C" fn flecs_map_bucket_add(
    mut a: *mut ecs_allocator_t,
    mut bucket: *mut ecs_bucket_t,
    mut key: ecs_map_key_t,
) -> *mut ecs_map_val_t {
    let mut new_entry: *mut ecs_bucket_entry_t = (if !a.is_null() {
        flecs_balloc_w_dbg_info(
            flecs_allocator_get(
                a,
                ::core::mem::size_of::<ecs_bucket_entry_t>() as ecs_size_t,
            ),
            b"ecs_bucket_entry_t\0" as *const u8 as *const ::core::ffi::c_char,
        )
    } else {
        ecs_os_api.malloc_.expect("non-null function pointer")(::core::mem::size_of::<
            ecs_bucket_entry_t,
        >() as ecs_size_t) as *mut ecs_bucket_entry_t as *mut ::core::ffi::c_void
    }) as *mut ecs_bucket_entry_t;
    (*new_entry).key = key;
    (*new_entry).next = (*bucket).first as *mut ecs_bucket_entry_t;
    (*bucket).first = new_entry;
    return &raw mut (*new_entry).value;
}
unsafe extern "C" fn flecs_map_bucket_remove(
    mut map: *mut ecs_map_t,
    mut bucket: *mut ecs_bucket_t,
    mut key: ecs_map_key_t,
) -> ecs_map_val_t {
    let mut entry: *mut ecs_bucket_entry_t = ::core::ptr::null_mut::<ecs_bucket_entry_t>();
    entry = (*bucket).first;
    while !entry.is_null() {
        if (*entry).key == key {
            let mut value: ecs_map_val_t = (*entry).value;
            let mut next_holder: *mut *mut ecs_bucket_entry_t = &raw mut (*bucket).first;
            while *next_holder != entry {
                next_holder = &raw mut (**next_holder).next as *mut *mut ecs_bucket_entry_t;
            }
            *next_holder = (*entry).next as *mut ecs_bucket_entry_t;
            if !(*map).allocator.is_null() {
                flecs_bfree_w_dbg_info(
                    if !entry.is_null() {
                        flecs_allocator_get(
                            (*map).allocator as *mut ecs_allocator_t,
                            ::core::mem::size_of::<ecs_bucket_entry_t>() as ecs_size_t,
                        )
                    } else {
                        ::core::ptr::null_mut::<ecs_block_allocator_t>()
                    },
                    entry as *mut ::core::ffi::c_void,
                    b"ecs_bucket_entry_t\0" as *const u8 as *const ::core::ffi::c_char,
                );
            } else {
                ecs_os_api.free_.expect("non-null function pointer")(
                    entry as *mut ::core::ffi::c_void,
                );
            };
            (*map).set_count((*map).count() - 1 as ::core::ffi::c_uint);
            return value;
        }
        entry = (*entry).next as *mut ecs_bucket_entry_t;
    }
    return 0 as ecs_map_val_t;
}
unsafe extern "C" fn flecs_map_bucket_clear(
    mut allocator: *mut ecs_allocator_t,
    mut bucket: *mut ecs_bucket_t,
) {
    let mut entry: *mut ecs_bucket_entry_t = (*bucket).first;
    while !entry.is_null() {
        let mut next: *mut ecs_bucket_entry_t = (*entry).next as *mut ecs_bucket_entry_t;
        if !allocator.is_null() {
            flecs_bfree_w_dbg_info(
                if !entry.is_null() {
                    flecs_allocator_get(
                        allocator,
                        ::core::mem::size_of::<ecs_bucket_entry_t>() as ecs_size_t,
                    )
                } else {
                    ::core::ptr::null_mut::<ecs_block_allocator_t>()
                },
                entry as *mut ::core::ffi::c_void,
                b"ecs_bucket_entry_t\0" as *const u8 as *const ::core::ffi::c_char,
            );
        } else {
            ecs_os_api.free_.expect("non-null function pointer")(entry as *mut ::core::ffi::c_void);
        };
        entry = next;
    }
}
unsafe extern "C" fn flecs_map_bucket_get(
    mut bucket: *mut ecs_bucket_t,
    mut key: ecs_map_key_t,
) -> *mut ecs_map_val_t {
    let mut entry: *mut ecs_bucket_entry_t = ::core::ptr::null_mut::<ecs_bucket_entry_t>();
    entry = (*bucket).first;
    while !entry.is_null() {
        if (*entry).key == key {
            return &raw mut (*entry).value;
        }
        entry = (*entry).next as *mut ecs_bucket_entry_t;
    }
    return ::core::ptr::null_mut::<ecs_map_val_t>();
}
unsafe extern "C" fn flecs_map_rehash(mut map: *mut ecs_map_t, mut count: int32_t) {
    count = flecs_next_pow_of_2(count);
    if count < 2 as int32_t {
        count = 2 as ::core::ffi::c_int as int32_t;
    }
    let mut old_count: int32_t = (*map).bucket_count;
    let mut buckets: *mut ecs_bucket_t = (*map).buckets;
    let mut b: *mut ecs_bucket_t = ::core::ptr::null_mut::<ecs_bucket_t>();
    let mut end: *mut ecs_bucket_t = (buckets as uintptr_t).wrapping_add(
        (::core::mem::size_of::<ecs_bucket_t>() as ecs_size_t
            * old_count as ecs_size_t as ecs_size_t) as uintptr_t,
    ) as *mut ::core::ffi::c_void as *mut ecs_bucket_t;
    (*map).buckets = (if !(*map).allocator.is_null() {
        flecs_bcalloc_w_dbg_info(
            flecs_allocator_get(
                (*map).allocator as *mut ecs_allocator_t,
                ::core::mem::size_of::<ecs_bucket_t>() as ecs_size_t
                    * count as ecs_size_t as ecs_size_t,
            ),
            b"ecs_bucket_t\0" as *const u8 as *const ::core::ffi::c_char,
        )
    } else {
        ecs_os_api.calloc_.expect("non-null function pointer")(
            ::core::mem::size_of::<ecs_bucket_t>() as ecs_size_t
                * count as ecs_size_t as ecs_size_t,
        ) as *mut ecs_bucket_t as *mut ::core::ffi::c_void
    }) as *mut ecs_bucket_t;
    (*map).bucket_count = count;
    (*map).set_bucket_shift(
        (flecs_map_get_bucket_shift(count) as ::core::ffi::c_uint & 0x3f as ::core::ffi::c_uint)
            as ::core::ffi::c_uint,
    );
    b = buckets;
    while b < end {
        let mut entry: *mut ecs_bucket_entry_t = ::core::ptr::null_mut::<ecs_bucket_entry_t>();
        entry = (*b).first;
        while !entry.is_null() {
            let mut next: *mut ecs_bucket_entry_t = (*entry).next as *mut ecs_bucket_entry_t;
            let mut bucket_index: int32_t =
                flecs_map_get_bucket_index((*map).bucket_shift() as uint16_t, (*entry).key);
            let mut bucket: *mut ecs_bucket_t =
                (*map).buckets.offset(bucket_index as isize) as *mut ecs_bucket_t;
            (*entry).next = (*bucket).first as *mut ecs_bucket_entry_t;
            (*bucket).first = entry;
            entry = next;
        }
        b = b.offset(1);
    }
    if !(*map).allocator.is_null() {
        flecs_bfree_w_dbg_info(
            if !buckets.is_null() {
                flecs_allocator_get(
                    (*map).allocator as *mut ecs_allocator_t,
                    ::core::mem::size_of::<ecs_bucket_t>() as ecs_size_t
                        * old_count as ecs_size_t as ecs_size_t,
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            buckets as *mut ::core::ffi::c_void,
            b"ecs_bucket_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        ecs_os_api.free_.expect("non-null function pointer")(buckets as *mut ::core::ffi::c_void);
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_init(
    mut result: *mut ecs_map_t,
    mut allocator: *mut ecs_allocator_t,
) {
    memset(
        result as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_map_t>() as ecs_size_t as size_t,
    );
    (*result).allocator = allocator as *mut ecs_allocator_t;
    flecs_map_rehash(result, 0 as int32_t);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_init_if(
    mut result: *mut ecs_map_t,
    mut allocator: *mut ecs_allocator_t,
) {
    if if !result.is_null() {
        ((*result).bucket_shift() as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    } else {
        false_0
    } == 0
    {
        ecs_map_init(result, allocator);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_fini(mut map: *mut ecs_map_t) {
    if if !map.is_null() {
        ((*map).bucket_shift() as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    } else {
        false_0
    } == 0
    {
        return;
    }
    let mut a: *mut ecs_allocator_t = (*map).allocator as *mut ecs_allocator_t;
    let mut bucket: *mut ecs_bucket_t = (*map).buckets;
    let mut end: *mut ecs_bucket_t =
        bucket.offset((*map).bucket_count as isize) as *mut ecs_bucket_t;
    while bucket != end {
        flecs_map_bucket_clear(a, bucket);
        bucket = bucket.offset(1);
    }
    (*map).set_bucket_shift(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    if !a.is_null() {
        flecs_bfree_w_dbg_info(
            if !(*map).buckets.is_null() {
                flecs_allocator_get(
                    a,
                    ::core::mem::size_of::<ecs_bucket_t>() as ecs_size_t
                        * (*map).bucket_count as ecs_size_t as ecs_size_t,
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            (*map).buckets as *mut ::core::ffi::c_void,
            b"ecs_bucket_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        ecs_os_api.free_.expect("non-null function pointer")(
            (*map).buckets as *mut ::core::ffi::c_void,
        );
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_get(
    mut map: *const ecs_map_t,
    mut key: ecs_map_key_t,
) -> *mut ecs_map_val_t {
    return flecs_map_bucket_get(flecs_map_get_bucket(map, key), key);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_get_deref_(
    mut map: *const ecs_map_t,
    mut key: ecs_map_key_t,
) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ecs_map_val_t = flecs_map_bucket_get(flecs_map_get_bucket(map, key), key);
    if !ptr.is_null() {
        return *ptr.offset(0 as ::core::ffi::c_int as isize) as uintptr_t
            as *mut ::core::ffi::c_void;
    }
    return NULL;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_insert(
    mut map: *mut ecs_map_t,
    mut key: ecs_map_key_t,
    mut value: ecs_map_val_t,
) {
    if !ecs_map_get(map, key).is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"ecs_map_get(map, key) == NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                as *const ::core::ffi::c_char,
            229 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if ecs_map_get(map, key).is_null() {
        } else {
            __assert_fail(
                b"ecs_map_get(map, key) == ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                229 as ::core::ffi::c_uint,
                b"void ecs_map_insert(ecs_map_t *, ecs_map_key_t, ecs_map_val_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*map).set_count((*map).count() + 1 as ::core::ffi::c_uint);
    let mut map_count: int32_t = (*map).count() as int32_t;
    let mut tgt_bucket_count: int32_t = flecs_map_get_bucket_count(map_count);
    let mut bucket_count: int32_t = (*map).bucket_count;
    if tgt_bucket_count > bucket_count {
        flecs_map_rehash(map, tgt_bucket_count);
    }
    let mut bucket: *mut ecs_bucket_t = flecs_map_get_bucket(map, key);
    *flecs_map_bucket_add((*map).allocator as *mut ecs_allocator_t, bucket, key)
        .offset(0 as ::core::ffi::c_int as isize) = value;
    (*map).change_count += 1;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_insert_alloc(
    mut map: *mut ecs_map_t,
    mut elem_size: ecs_size_t,
    mut key: ecs_map_key_t,
) -> *mut ::core::ffi::c_void {
    let mut elem: *mut ::core::ffi::c_void =
        ecs_os_api.calloc_.expect("non-null function pointer")(elem_size);
    ecs_map_insert(map, key, elem as uintptr_t as ecs_map_val_t);
    return elem;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_ensure(
    mut map: *mut ecs_map_t,
    mut key: ecs_map_key_t,
) -> *mut ecs_map_val_t {
    let mut bucket: *mut ecs_bucket_t = flecs_map_get_bucket(map, key);
    let mut result: *mut ecs_map_val_t = flecs_map_bucket_get(bucket, key);
    if !result.is_null() {
        return result;
    }
    (*map).set_count((*map).count() + 1 as ::core::ffi::c_uint);
    let mut map_count: int32_t = (*map).count() as int32_t;
    let mut tgt_bucket_count: int32_t = flecs_map_get_bucket_count(map_count);
    let mut bucket_count: int32_t = (*map).bucket_count;
    if tgt_bucket_count > bucket_count {
        flecs_map_rehash(map, tgt_bucket_count);
        bucket = flecs_map_get_bucket(map, key);
    }
    let mut v: *mut ecs_map_val_t =
        flecs_map_bucket_add((*map).allocator as *mut ecs_allocator_t, bucket, key);
    *v = 0 as ecs_map_val_t;
    (*map).change_count += 1;
    return v;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_ensure_alloc(
    mut map: *mut ecs_map_t,
    mut elem_size: ecs_size_t,
    mut key: ecs_map_key_t,
) -> *mut ::core::ffi::c_void {
    let mut val: *mut ecs_map_val_t = ecs_map_ensure(map, key);
    if *val == 0 {
        let mut elem: *mut ::core::ffi::c_void =
            ecs_os_api.calloc_.expect("non-null function pointer")(elem_size);
        *val = elem as uintptr_t as ecs_map_val_t;
        return elem;
    } else {
        return *val as uintptr_t as *mut ::core::ffi::c_void;
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_remove(
    mut map: *mut ecs_map_t,
    mut key: ecs_map_key_t,
) -> ecs_map_val_t {
    if (*map).last_iterated != key {
        (*map).change_count += 1;
    }
    return flecs_map_bucket_remove(map, flecs_map_get_bucket(map, key), key);
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_reclaim(mut map: *mut ecs_map_t) {
    let mut tgt_bucket_count: int32_t =
        flecs_map_get_bucket_count((*map).count() as int32_t - 1 as int32_t);
    if tgt_bucket_count != (*map).bucket_count {
        flecs_map_rehash(map, tgt_bucket_count);
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_remove_free(mut map: *mut ecs_map_t, mut key: ecs_map_key_t) {
    let mut val: ecs_map_val_t = ecs_map_remove(map, key);
    if val != 0 {
        ecs_os_api.free_.expect("non-null function pointer")(
            val as uintptr_t as *mut ::core::ffi::c_void,
        );
    }
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_clear(mut map: *mut ecs_map_t) {
    if map.is_null() {
        ecs_assert_log_(
            2 as int32_t,
            b"map != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                as *const ::core::ffi::c_char,
            332 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !map.is_null() {
        } else {
            __assert_fail(
                b"map != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                332 as ::core::ffi::c_uint,
                b"void ecs_map_clear(ecs_map_t *)\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut i: int32_t = 0;
    let mut count: int32_t = (*map).bucket_count;
    i = 0 as ::core::ffi::c_int as int32_t;
    while i < count {
        flecs_map_bucket_clear(
            (*map).allocator as *mut ecs_allocator_t,
            (*map).buckets.offset(i as isize) as *mut ecs_bucket_t,
        );
        i += 1;
    }
    if !(*map).allocator.is_null() {
        flecs_bfree_w_dbg_info(
            if !(*map).buckets.is_null() {
                flecs_allocator_get(
                    (*map).allocator as *mut ecs_allocator_t,
                    ::core::mem::size_of::<ecs_bucket_t>() as ecs_size_t
                        * count as ecs_size_t as ecs_size_t,
                )
            } else {
                ::core::ptr::null_mut::<ecs_block_allocator_t>()
            },
            (*map).buckets as *mut ::core::ffi::c_void,
            b"ecs_bucket_t\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else {
        ecs_os_api.free_.expect("non-null function pointer")(
            (*map).buckets as *mut ::core::ffi::c_void,
        );
    };
    (*map).buckets = ::core::ptr::null_mut::<ecs_bucket_t>();
    (*map).bucket_count = 0 as ::core::ffi::c_int as int32_t;
    (*map).set_count(0 as ::core::ffi::c_uint as ::core::ffi::c_uint);
    flecs_map_rehash(map, 2 as int32_t);
    (*map).change_count += 1;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_iter(mut map: *const ecs_map_t) -> ecs_map_iter_t {
    if if !map.is_null() {
        ((*map).bucket_shift() as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    } else {
        false_0
    } != 0
    {
        return ecs_map_iter_t {
            map: map,
            bucket: ::core::ptr::null_mut::<ecs_bucket_t>(),
            entry: ::core::ptr::null_mut::<ecs_bucket_entry_t>(),
            res: ::core::ptr::null_mut::<ecs_map_data_t>(),
            change_count: (*map).change_count,
        };
    } else {
        return ecs_map_iter_t {
            map: ::core::ptr::null::<ecs_map_t>(),
            bucket: ::core::ptr::null_mut::<ecs_bucket_t>(),
            entry: ::core::ptr::null_mut::<ecs_bucket_entry_t>(),
            res: ::core::ptr::null_mut::<ecs_map_data_t>(),
            change_count: 0,
        };
    };
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_iter_valid(mut iter: *mut ecs_map_iter_t) -> bool {
    let mut map: *const ecs_map_t = (*iter).map;
    if map.is_null() {
        return false_0 != 0;
    }
    if (*map).change_count != (*iter).change_count {
        return false_0 != 0;
    }
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_next(mut iter: *mut ecs_map_iter_t) -> bool {
    let mut map: *const ecs_map_t = (*iter).map;
    if map.is_null() {
        return false_0 != 0;
    }
    if !((*map).change_count == (*iter).change_count) {
        ecs_assert_log_(
            2 as int32_t,
            b"map->change_count == iter->change_count\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                as *const ::core::ffi::c_char,
            392 as int32_t,
            b"map cannot be modified while it is being iterated\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*map).change_count == (*iter).change_count {
        } else {
            __assert_fail(
                b"map->change_count == iter->change_count\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                392 as ::core::ffi::c_uint,
                b"_Bool ecs_map_next(ecs_map_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut end: *mut ecs_bucket_t = ::core::ptr::null_mut::<ecs_bucket_t>();
    end = (*map).buckets.offset((*map).bucket_count as isize) as *mut ecs_bucket_t;
    if (*iter).bucket == end {
        return false_0 != 0;
    }
    let mut entry: *mut ecs_bucket_entry_t = ::core::ptr::null_mut::<ecs_bucket_entry_t>();
    if (*iter).bucket.is_null() {
        (*iter).bucket = (*map).buckets;
        while (*iter).bucket != end {
            if !(*(*iter).bucket).first.is_null() {
                entry = (*(*iter).bucket).first;
                break;
            } else {
                (*iter).bucket = (*iter).bucket.offset(1);
            }
        }
        if (*iter).bucket == end {
            return false_0 != 0;
        }
    } else {
        entry = (*iter).entry;
        if entry.is_null() {
            loop {
                (*iter).bucket = (*iter).bucket.offset(1);
                if (*iter).bucket == end {
                    return false_0 != 0;
                }
                if !(*(*iter).bucket).first.is_null() {
                    break;
                }
            }
            entry = (*(*iter).bucket).first;
        }
    }
    if entry.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"entry != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                as *const ::core::ffi::c_char,
            424 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if !entry.is_null() {
        } else {
            __assert_fail(
                b"entry != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                424 as ::core::ffi::c_uint,
                b"_Bool ecs_map_next(ecs_map_iter_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*iter).entry = (*entry).next as *mut ecs_bucket_entry_t;
    (*iter).res = &raw mut (*entry).key as *mut ecs_map_data_t;
    (*(map as uintptr_t as *mut ecs_map_t)).last_iterated = (*entry).key;
    return true_0 != 0;
}
#[no_mangle]
pub unsafe extern "C" fn ecs_map_copy(mut dst: *mut ecs_map_t, mut src: *const ecs_map_t) {
    if if !dst.is_null() {
        ((*dst).bucket_shift() as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    } else {
        false_0
    } != 0
    {
        if !((if !dst.is_null() {
            (*dst).count() as ::core::ffi::c_int
        } else {
            0 as ::core::ffi::c_int
        }) == 0 as ::core::ffi::c_int)
        {
            ecs_assert_log_(
                2 as int32_t,
                b"ecs_map_count(dst) == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                442 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (if !dst.is_null() {
                (*dst).count() as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) == 0 as ::core::ffi::c_int
            {
            } else {
                __assert_fail(
                    b"((dst) ? (dst)->count : 0) == 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/map.c\0" as *const u8
                        as *const ::core::ffi::c_char,
                    442 as ::core::ffi::c_uint,
                    b"void ecs_map_copy(ecs_map_t *, const ecs_map_t *)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        ecs_map_fini(dst);
    }
    if if !src.is_null() {
        ((*src).bucket_shift() as ::core::ffi::c_int != 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int
    } else {
        false_0
    } == 0
    {
        return;
    }
    ecs_map_init(dst, (*src).allocator as *mut ecs_allocator_t);
    let mut it: ecs_map_iter_t = ecs_map_iter(src);
    while ecs_map_next(&raw mut it) {
        ecs_map_insert(
            dst,
            *it.res.offset(0 as ::core::ffi::c_int as isize) as ecs_map_key_t as ecs_map_key_t,
            *it.res.offset(1 as ::core::ffi::c_int as isize) as ecs_map_val_t as ecs_map_val_t,
        );
    }
}

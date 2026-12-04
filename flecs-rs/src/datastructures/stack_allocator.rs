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
    static mut ecs_os_api: ecs_os_api_t;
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
pub type __int16_t = i16;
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
pub type int16_t = __int16_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_stack_t {
    pub first: *mut ecs_stack_page_t,
    pub tail_page: *mut ecs_stack_page_t,
    pub tail_cursor: *mut ecs_stack_cursor_t,
    pub cursor_count: int32_t,
    pub oversized_count: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_stack_cursor_t {
    pub prev: *mut ecs_stack_cursor_t,
    pub page: *mut ecs_stack_page_t,
    pub sp: int16_t,
    pub is_free: bool,
    pub owner: *mut ecs_stack_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_stack_page_t {
    pub data: *mut ::core::ffi::c_void,
    pub next: *mut ecs_stack_page_t,
    pub sp: int16_t,
    pub id: uint32_t,
}
pub type ecs_os_thread_t = uintptr_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ecs_stack_oversized_t {
    pub owner: *mut ecs_stack_t,
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const true_0: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const false_0: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const FLECS_STACK_PAGE_OFFSET: ecs_size_t =
    (::core::mem::size_of::<ecs_stack_page_t>() as ecs_size_t as size_t)
        .wrapping_sub(1 as size_t)
        .wrapping_div(16 as ::core::ffi::c_int as size_t)
        .wrapping_add(1 as size_t)
        .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t;
pub const FLECS_STACK_PAGE_SIZE: ecs_size_t = 1024 as ecs_size_t - FLECS_STACK_PAGE_OFFSET;
pub const flecs_signed_int16_t__: ::core::ffi::c_int = true_0;
#[no_mangle]
pub static mut ecs_stack_allocator_alloc_count: int64_t = 0 as int64_t;
#[no_mangle]
pub static mut ecs_stack_allocator_free_count: int64_t = 0 as int64_t;
unsafe extern "C" fn flecs_stack_page_new(mut page_id: uint32_t) -> *mut ecs_stack_page_t {
    let mut result: *mut ecs_stack_page_t = ecs_os_api.malloc_.expect("non-null function pointer")(
        (::core::mem::size_of::<ecs_stack_page_t>() as ecs_size_t as size_t)
            .wrapping_sub(1 as size_t)
            .wrapping_div(16 as ::core::ffi::c_int as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t
            + (1024 as ecs_size_t
                - (::core::mem::size_of::<ecs_stack_page_t>() as ecs_size_t as size_t)
                    .wrapping_sub(1 as size_t)
                    .wrapping_div(16 as ::core::ffi::c_int as size_t)
                    .wrapping_add(1 as size_t)
                    .wrapping_mul(16 as ::core::ffi::c_int as size_t)
                    as ecs_size_t),
    ) as *mut ecs_stack_page_t;
    (*result).data = (result as uintptr_t).wrapping_add(
        (::core::mem::size_of::<ecs_stack_page_t>() as ecs_size_t as size_t)
            .wrapping_sub(1 as size_t)
            .wrapping_div(16 as ::core::ffi::c_int as size_t)
            .wrapping_add(1 as size_t)
            .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t as uintptr_t,
    ) as *mut ::core::ffi::c_void;
    (*result).next = ::core::ptr::null_mut::<ecs_stack_page_t>();
    (*result).id = page_id.wrapping_add(1 as uint32_t);
    (*result).sp = 0 as int16_t;
    ecs_stack_allocator_alloc_count += 1;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_stack_alloc(
    mut stack: *mut ecs_stack_t,
    mut size: ecs_size_t,
    mut align: ecs_size_t,
) -> *mut ::core::ffi::c_void {
    let mut page: *mut ecs_stack_page_t = ::core::ptr::null_mut::<ecs_stack_page_t>();
    let mut sp: int16_t = 0;
    let mut next_sp: int16_t = 0;
    if !(size > 0 as ecs_size_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"size > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            50 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if size > 0 as ecs_size_t {
        } else {
            __assert_fail(
                b"size > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                50 as ::core::ffi::c_uint,
                b"void *flecs_stack_alloc(ecs_stack_t *, ecs_size_t, ecs_size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut result: *mut ::core::ffi::c_void = NULL;
    if size > FLECS_STACK_PAGE_SIZE {
        let mut hdr: *mut ecs_stack_oversized_t =
            ecs_os_api.malloc_.expect("non-null function pointer")(
                (::core::mem::size_of::<ecs_stack_oversized_t>() as ecs_size_t as size_t)
                    .wrapping_sub(1 as size_t)
                    .wrapping_div(16 as ::core::ffi::c_int as size_t)
                    .wrapping_add(1 as size_t)
                    .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t
                    + size,
            ) as *mut ecs_stack_oversized_t;
        (*hdr).owner = stack;
        (*stack).oversized_count += 1;
        result = (hdr as uintptr_t).wrapping_add(
            (::core::mem::size_of::<ecs_stack_oversized_t>() as ecs_size_t as size_t)
                .wrapping_sub(1 as size_t)
                .wrapping_div(16 as ::core::ffi::c_int as size_t)
                .wrapping_add(1 as size_t)
                .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t
                as uintptr_t,
        ) as *mut ::core::ffi::c_void;
    } else {
        page = (*stack).tail_page;
        if page.is_null() {
            (*stack).first = flecs_stack_page_new(0 as uint32_t);
            page = (*stack).first;
            (*stack).tail_page = page;
        }
        if (*page).data.is_null() {
            ecs_assert_log_(
                7 as int32_t,
                b"page->data != NULL\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                73 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_0: {
            if !(*page).data.is_null() {
            } else {
                __assert_fail(
                    b"page->data != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    73 as ::core::ffi::c_uint,
                    b"void *flecs_stack_alloc(ecs_stack_t *, ecs_size_t, ecs_size_t)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        if !(align != 0 as ecs_size_t) {
            ecs_assert_log_(
                7 as int32_t,
                b"align != 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                75 as int32_t,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_1: {
            if align != 0 as ecs_size_t {
            } else {
                __assert_fail(
                    b"align != 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    75 as ::core::ffi::c_uint,
                    b"void *flecs_stack_alloc(ecs_stack_t *, ecs_size_t, ecs_size_t)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        sp = flecs_ito_(
            ::core::mem::size_of::<int16_t>() as size_t,
            flecs_signed_int16_t__ != 0,
            (((*page).sp as size_t)
                .wrapping_sub(1 as size_t)
                .wrapping_div(align as size_t)
                .wrapping_add(1 as size_t)
                .wrapping_mul(align as size_t) as ecs_size_t) < 0 as ecs_size_t,
            ((*page).sp as size_t)
                .wrapping_sub(1 as size_t)
                .wrapping_div(align as size_t)
                .wrapping_add(1 as size_t)
                .wrapping_mul(align as size_t) as ecs_size_t as uint64_t,
            b"illegal conversion from value ((ecs_size_t)((((((size_t)(page->sp)) - 1) / ((size_t)(align))) + 1) * ((size_t)(align)))) to type int16_t\0"
                as *const u8 as *const ::core::ffi::c_char,
        ) as int16_t;
        next_sp = flecs_ito_(
            ::core::mem::size_of::<int16_t>() as size_t,
            flecs_signed_int16_t__ != 0,
            sp as ecs_size_t + size < 0 as ecs_size_t,
            (sp as ecs_size_t + size) as uint64_t,
            b"illegal conversion from value (sp + size) to type int16_t\0" as *const u8
                as *const ::core::ffi::c_char,
        ) as int16_t;
        if next_sp as ecs_size_t > FLECS_STACK_PAGE_SIZE {
            if !(*page).next.is_null() {
                page = (*page).next as *mut ecs_stack_page_t;
            } else {
                (*page).next = flecs_stack_page_new((*page).id) as *mut ecs_stack_page_t;
                page = (*page).next as *mut ecs_stack_page_t;
            }
            sp = 0 as int16_t;
            next_sp = flecs_ito_(
                ::core::mem::size_of::<int16_t>() as size_t,
                flecs_signed_int16_t__ != 0,
                size < 0 as ecs_size_t,
                size as uint64_t,
                b"illegal conversion from value (size) to type int16_t\0" as *const u8
                    as *const ::core::ffi::c_char,
            ) as int16_t;
            (*stack).tail_page = page;
        }
        (*page).sp = next_sp;
        result =
            ((*page).data as uintptr_t).wrapping_add(sp as uintptr_t) as *mut ::core::ffi::c_void;
    }
    if result.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"result != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            95 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if !result.is_null() {
        } else {
            __assert_fail(
                b"result != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                95 as ::core::ffi::c_uint,
                b"void *flecs_stack_alloc(ecs_stack_t *, ecs_size_t, ecs_size_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_stack_calloc(
    mut stack: *mut ecs_stack_t,
    mut size: ecs_size_t,
    mut align: ecs_size_t,
) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = flecs_stack_alloc(stack, size, align);
    memset(ptr, 0 as ::core::ffi::c_int, size as size_t);
    return ptr;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_stack_free(mut ptr: *mut ::core::ffi::c_void, mut size: ecs_size_t) {
    if size > FLECS_STACK_PAGE_SIZE {
        let mut hdr: *mut ecs_stack_oversized_t = (ptr as uintptr_t).wrapping_add(
            -((::core::mem::size_of::<ecs_stack_oversized_t>() as ecs_size_t as size_t)
                .wrapping_sub(1 as size_t)
                .wrapping_div(16 as ::core::ffi::c_int as size_t)
                .wrapping_add(1 as size_t)
                .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t)
                as uintptr_t,
        ) as *mut ::core::ffi::c_void
            as *mut ecs_stack_oversized_t;
        if !((*(*hdr).owner).oversized_count > 0 as int32_t) {
            ecs_assert_log_(
                15 as int32_t,
                b"hdr->owner->oversized_count > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                121 as int32_t,
                b"double free detected in stack allocator\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label: {
            if (*(*hdr).owner).oversized_count > 0 as int32_t {
            } else {
                __assert_fail(
                    b"hdr->owner->oversized_count > 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    121 as ::core::ffi::c_uint,
                    b"void flecs_stack_free(void *, ecs_size_t)\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
        };
        (*(*hdr).owner).oversized_count -= 1;
        ecs_os_api.free_.expect("non-null function pointer")(hdr as *mut ::core::ffi::c_void);
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_stack_get_cursor(
    mut stack: *mut ecs_stack_t,
) -> *mut ecs_stack_cursor_t {
    if stack.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"stack != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            133 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !stack.is_null() {
        } else {
            __assert_fail(
                b"stack != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                133 as ::core::ffi::c_uint,
                b"ecs_stack_cursor_t *flecs_stack_get_cursor(ecs_stack_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    let mut page: *mut ecs_stack_page_t = (*stack).tail_page;
    if page.is_null() {
        (*stack).first = flecs_stack_page_new(0 as uint32_t);
        page = (*stack).first;
        (*stack).tail_page = page;
    }
    let mut sp: int16_t = (*(*stack).tail_page).sp;
    let mut result: *mut ecs_stack_cursor_t = flecs_stack_alloc(
        stack,
        ::core::mem::size_of::<ecs_stack_cursor_t>() as ecs_size_t,
        ::core::mem::align_of::<ecs_stack_cursor_t>() as int64_t as ecs_size_t,
    ) as *mut ecs_stack_cursor_t;
    (*result).page = page as *mut ecs_stack_page_t;
    (*result).sp = sp;
    (*result).is_free = false_0 != 0;
    (*stack).cursor_count += 1;
    (*result).owner = stack as *mut ecs_stack_t;
    (*result).prev = (*stack).tail_cursor as *mut ecs_stack_cursor_t;
    (*stack).tail_cursor = result;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_stack_get_cursor_w_alloc(
    mut stack: *mut ecs_stack_t,
    mut size: ecs_size_t,
    mut align: ecs_size_t,
    mut data_out: *mut *mut ::core::ffi::c_void,
) -> *mut ecs_stack_cursor_t {
    if stack.is_null() {
        ecs_assert_log_(
            7 as int32_t,
            b"stack != NULL\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            163 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if !stack.is_null() {
        } else {
            __assert_fail(
                b"stack != ((void*)0)\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                163 as ::core::ffi::c_uint,
                b"ecs_stack_cursor_t *flecs_stack_get_cursor_w_alloc(ecs_stack_t *, ecs_size_t, ecs_size_t, void **)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !(align as int64_t >= ::core::mem::align_of::<ecs_stack_cursor_t>() as int64_t) {
        ecs_assert_log_(
            7 as int32_t,
            b"align >= ECS_ALIGNOF(ecs_stack_cursor_t)\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            165 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if align as int64_t >= ::core::mem::align_of::<ecs_stack_cursor_t>() as int64_t {
        } else {
            __assert_fail(
                b"align >= (int64_t)__alignof__(ecs_stack_cursor_t)\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                165 as ::core::ffi::c_uint,
                b"ecs_stack_cursor_t *flecs_stack_get_cursor_w_alloc(ecs_stack_t *, ecs_size_t, ecs_size_t, void **)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut hdr: ecs_size_t = (::core::mem::size_of::<ecs_stack_cursor_t>() as ecs_size_t as size_t)
        .wrapping_sub(1 as size_t)
        .wrapping_div(align as size_t)
        .wrapping_add(1 as size_t)
        .wrapping_mul(align as size_t) as ecs_size_t;
    if !(hdr + size
        <= 1024 as ecs_size_t
            - (::core::mem::size_of::<ecs_stack_page_t>() as ecs_size_t as size_t)
                .wrapping_sub(1 as size_t)
                .wrapping_div(16 as ::core::ffi::c_int as size_t)
                .wrapping_add(1 as size_t)
                .wrapping_mul(16 as ::core::ffi::c_int as size_t) as ecs_size_t)
    {
        ecs_assert_log_(
            7 as int32_t,
            b"(hdr + size) <= FLECS_STACK_PAGE_SIZE\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            169 as int32_t,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if hdr + size
            <= 1024 as ecs_size_t
                - (::core::mem::size_of::<ecs_stack_page_t>() as ecs_size_t as size_t)
                    .wrapping_sub(1 as size_t)
                    .wrapping_div(16 as ::core::ffi::c_int as size_t)
                    .wrapping_add(1 as size_t)
                    .wrapping_mul(16 as ::core::ffi::c_int as size_t)
                    as ecs_size_t
        {
        } else {
            __assert_fail(
                b"(hdr + size) <= (1024 - (ecs_size_t)((((((size_t)(((ecs_size_t)(sizeof(ecs_stack_page_t))))) - 1) / ((size_t)(16))) + 1) * ((size_t)(16))))\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                169 as ::core::ffi::c_uint,
                b"ecs_stack_cursor_t *flecs_stack_get_cursor_w_alloc(ecs_stack_t *, ecs_size_t, ecs_size_t, void **)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    let mut page: *mut ecs_stack_page_t = (*stack).tail_page;
    if page.is_null() {
        (*stack).first = flecs_stack_page_new(0 as uint32_t);
        page = (*stack).first;
        (*stack).tail_page = page;
    }
    let mut sp: int16_t = (*page).sp;
    let mut buf: *mut ::core::ffi::c_char =
        flecs_stack_alloc(stack, hdr + size, align) as *mut ::core::ffi::c_char;
    let mut result: *mut ecs_stack_cursor_t =
        buf as *mut ::core::ffi::c_void as *mut ecs_stack_cursor_t;
    (*result).page = page as *mut ecs_stack_page_t;
    (*result).sp = sp;
    (*result).is_free = false_0 != 0;
    (*stack).cursor_count += 1;
    (*result).owner = stack as *mut ecs_stack_t;
    (*result).prev = (*stack).tail_cursor as *mut ecs_stack_cursor_t;
    (*stack).tail_cursor = result;
    *data_out = buf.offset(hdr as isize) as *mut ::core::ffi::c_void;
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn flecs_stack_restore_cursor(
    mut stack: *mut ecs_stack_t,
    mut cursor: *mut ecs_stack_cursor_t,
) {
    if cursor.is_null() {
        return;
    }
    if !(stack == (*cursor).owner) {
        ecs_assert_log_(
            1 as int32_t,
            b"stack == cursor->owner\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            208 as int32_t,
            b"attempting to restore a cursor for the wrong stack\0" as *const u8
                as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if stack == (*cursor).owner {
        } else {
            __assert_fail(
                b"stack == cursor->owner\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                208 as ::core::ffi::c_uint,
                b"void flecs_stack_restore_cursor(ecs_stack_t *, ecs_stack_cursor_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*stack).cursor_count > 0 as int32_t) {
        ecs_assert_log_(
            15 as int32_t,
            b"stack->cursor_count > 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            210 as int32_t,
            b"double free detected in stack allocator\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*stack).cursor_count > 0 as int32_t {
        } else {
            __assert_fail(
                b"stack->cursor_count > 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                210 as ::core::ffi::c_uint,
                b"void flecs_stack_restore_cursor(ecs_stack_t *, ecs_stack_cursor_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*cursor).is_free as ::core::ffi::c_int == 0 as ::core::ffi::c_int) {
        ecs_assert_log_(
            15 as int32_t,
            b"cursor->is_free == false\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                as *const ::core::ffi::c_char,
            212 as int32_t,
            b"double free detected in stack allocator\0" as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*cursor).is_free as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
        } else {
            __assert_fail(
                b"cursor->is_free == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                212 as ::core::ffi::c_uint,
                b"void flecs_stack_restore_cursor(ecs_stack_t *, ecs_stack_cursor_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    (*cursor).is_free = true_0 != 0;
    (*stack).cursor_count -= 1;
    if cursor != (*stack).tail_cursor {
        return;
    }
    loop {
        let mut prev: *mut ecs_stack_cursor_t = (*cursor).prev as *mut ecs_stack_cursor_t;
        if prev.is_null() || !(*prev).is_free {
            break;
        }
        cursor = prev;
        if cursor.is_null() {
            break;
        }
    }
    (*stack).tail_cursor = (*cursor).prev as *mut ecs_stack_cursor_t;
    (*stack).tail_page = (*cursor).page as *mut ecs_stack_page_t;
    (*(*stack).tail_page).sp = (*cursor).sp;
    if !(((*stack).cursor_count == 0 as int32_t) as ::core::ffi::c_int
        == ((*stack).tail_page == (*stack).first
            && (*(*stack).tail_page).sp as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
            as ::core::ffi::c_int)
    {
        ecs_assert_log_(
            14 as int32_t,
            b"(stack->cursor_count == 0) == (stack->tail_page == stack->first && stack->tail_page->sp == 0)\0"
                as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            243 as int32_t,
            b"a stack allocator leak is most likely due to an unterminated iteration: call ecs_iter_fini to fix\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if ((*stack).cursor_count == 0 as int32_t) as ::core::ffi::c_int
            == ((*stack).tail_page == (*stack).first
                && (*(*stack).tail_page).sp as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
                as ::core::ffi::c_int
        {
        } else {
            __assert_fail(
                b"(stack->cursor_count == 0) == (stack->tail_page == stack->first && stack->tail_page->sp == 0)\0"
                    as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                243 as ::core::ffi::c_uint,
                b"void flecs_stack_restore_cursor(ecs_stack_t *, ecs_stack_cursor_t *)\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
    if (*stack).cursor_count == 0 {
        if !((*stack).oversized_count == 0 as int32_t) {
            ecs_assert_log_(
                14 as int32_t,
                b"stack->oversized_count == 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                    as *const u8 as *const ::core::ffi::c_char,
                248 as int32_t,
                b"an allocation that exceeds FLECS_STACK_PAGE_SIZE was not freed: callers must pair flecs_stack_alloc with flecs_stack_free\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            ecs_os_api.abort_.expect("non-null function pointer")();
        }
        '_c2rust_label_3: {
            if (*stack).oversized_count == 0 as int32_t {
            } else {
                __assert_fail(
                    b"stack->oversized_count == 0\0" as *const u8 as *const ::core::ffi::c_char,
                    b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    248 as ::core::ffi::c_uint,
                    b"void flecs_stack_restore_cursor(ecs_stack_t *, ecs_stack_cursor_t *)\0"
                        as *const u8 as *const ::core::ffi::c_char,
                );
            }
        };
    }
}
#[no_mangle]
pub unsafe extern "C" fn flecs_stack_reset(mut stack: *mut ecs_stack_t) {
    if !((*stack).cursor_count == 0 as int32_t) {
        ecs_assert_log_(
            14 as int32_t,
            b"stack->cursor_count == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            257 as int32_t,
            b"a stack allocator leak is most likely due to an unterminated iteration: call ecs_iter_fini to fix\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*stack).cursor_count == 0 as int32_t {
        } else {
            __assert_fail(
                b"stack->cursor_count == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                257 as ::core::ffi::c_uint,
                b"void flecs_stack_reset(ecs_stack_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*stack).oversized_count == 0 as int32_t) {
        ecs_assert_log_(
            14 as int32_t,
            b"stack->oversized_count == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            259 as int32_t,
            b"an allocation that exceeds FLECS_STACK_PAGE_SIZE was not freed: callers must pair flecs_stack_alloc with flecs_stack_free\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*stack).oversized_count == 0 as int32_t {
        } else {
            __assert_fail(
                b"stack->oversized_count == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                259 as ::core::ffi::c_uint,
                b"void flecs_stack_reset(ecs_stack_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    (*stack).tail_page = (*stack).first;
    if !(*stack).first.is_null() {
        (*(*stack).first).sp = 0 as int16_t;
    }
    (*stack).tail_cursor = ::core::ptr::null_mut::<ecs_stack_cursor_t>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_stack_init(mut stack: *mut ecs_stack_t) {
    memset(
        stack as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<ecs_stack_t>() as ecs_size_t as size_t,
    );
    (*stack).first = ::core::ptr::null_mut::<ecs_stack_page_t>();
    (*stack).tail_page = ::core::ptr::null_mut::<ecs_stack_page_t>();
}
#[no_mangle]
pub unsafe extern "C" fn flecs_stack_fini(mut stack: *mut ecs_stack_t) {
    let mut next: *mut ecs_stack_page_t = ::core::ptr::null_mut::<ecs_stack_page_t>();
    let mut cur: *mut ecs_stack_page_t = (*stack).first;
    if !((*stack).cursor_count == 0 as int32_t) {
        ecs_assert_log_(
            14 as int32_t,
            b"stack->cursor_count == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            281 as int32_t,
            b"a stack allocator leak is most likely due to an unterminated iteration: call ecs_iter_fini to fix\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label: {
        if (*stack).cursor_count == 0 as int32_t {
        } else {
            __assert_fail(
                b"stack->cursor_count == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                281 as ::core::ffi::c_uint,
                b"void flecs_stack_fini(ecs_stack_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*stack).tail_page == (*stack).first) {
        ecs_assert_log_(
            14 as int32_t,
            b"stack->tail_page == stack->first\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            283 as int32_t,
            b"a stack allocator leak is most likely due to an unterminated iteration: call ecs_iter_fini to fix\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_0: {
        if (*stack).tail_page == (*stack).first {
        } else {
            __assert_fail(
                b"stack->tail_page == stack->first\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                283 as ::core::ffi::c_uint,
                b"void flecs_stack_fini(ecs_stack_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*stack).tail_page.is_null()
        || (*(*stack).tail_page).sp as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
    {
        ecs_assert_log_(
            14 as int32_t,
            b"!stack->tail_page || stack->tail_page->sp == 0\0" as *const u8
                as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            285 as int32_t,
            b"a stack allocator leak is most likely due to an unterminated iteration: call ecs_iter_fini to fix\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_1: {
        if (*stack).tail_page.is_null()
            || (*(*stack).tail_page).sp as ::core::ffi::c_int == 0 as ::core::ffi::c_int
        {
        } else {
            __assert_fail(
                b"!stack->tail_page || stack->tail_page->sp == 0\0" as *const u8
                    as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                285 as ::core::ffi::c_uint,
                b"void flecs_stack_fini(ecs_stack_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !((*stack).oversized_count == 0 as int32_t) {
        ecs_assert_log_(
            14 as int32_t,
            b"stack->oversized_count == 0\0" as *const u8 as *const ::core::ffi::c_char,
            b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0"
                as *const u8 as *const ::core::ffi::c_char,
            287 as int32_t,
            b"an allocation that exceeds FLECS_STACK_PAGE_SIZE was not freed: callers must pair flecs_stack_alloc with flecs_stack_free\0"
                as *const u8 as *const ::core::ffi::c_char,
        );
        ecs_os_api.abort_.expect("non-null function pointer")();
    }
    '_c2rust_label_2: {
        if (*stack).oversized_count == 0 as int32_t {
        } else {
            __assert_fail(
                b"stack->oversized_count == 0\0" as *const u8 as *const ::core::ffi::c_char,
                b"/home/runner/work/flecs/flecs/src/datastructures/stack_allocator.c\0" as *const u8
                    as *const ::core::ffi::c_char,
                287 as ::core::ffi::c_uint,
                b"void flecs_stack_fini(ecs_stack_t *)\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    };
    if !cur.is_null() {
        loop {
            next = (*cur).next as *mut ecs_stack_page_t;
            ecs_stack_allocator_free_count += 1;
            ecs_os_api.free_.expect("non-null function pointer")(cur as *mut ::core::ffi::c_void);
            cur = next;
            if cur.is_null() {
                break;
            }
        }
    }
}

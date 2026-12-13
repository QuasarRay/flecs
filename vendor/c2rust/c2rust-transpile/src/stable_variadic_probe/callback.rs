mod stable_va_cursor;
use core::ffi::{c_char, c_int, c_void};
use stable_va_cursor::VaCursor;
extern "C" {
    fn check_cursor(copy: *mut VaCursor, original: *mut VaCursor, format: *const c_char) -> c_int;
}
#[no_mangle]
pub unsafe extern "C" fn rust_body(format: *mut c_void, cursor: *mut VaCursor) -> c_int {
    let mut copy = unsafe { VaCursor::copy_from(cursor) };
    unsafe { check_cursor(&mut copy, cursor, format.cast::<c_char>()) }
}

//! Emitted only for Linux x86-64 LP64 native variadic bridges.
use core::ffi::c_void;

#[cfg(not(all(
    target_os = "linux",
    target_arch = "x86_64",
    target_pointer_width = "64"
)))]
compile_error!("C2Rust variadic cursor requires Linux x86-64 LP64");

/// The single element of the System V AMD64 `va_list` array.
/// This borrows native frame storage and does not own it.
#[repr(C)]
pub struct VaCursor {
    gp_offset: u32,
    fp_offset: u32,
    overflow_arg_area: *mut c_void,
    reg_save_area: *mut c_void,
}

const _: () = {
    assert!(core::mem::size_of::<VaCursor>() == 24);
    assert!(core::mem::align_of::<VaCursor>() == 8);
    assert!(core::mem::offset_of!(VaCursor, overflow_arg_area) == 8);
    assert!(core::mem::offset_of!(VaCursor, reg_save_area) == 16);
};

impl VaCursor {
    /// Copy the position but share the live register-save and argument areas.
    ///
    /// # Safety
    /// The source must point to a readable native cursor initialized by
    /// `va_start` (or a live copy). The copy must not outlive the native
    /// frame or be used concurrently with a change to the same cursor.
    pub unsafe fn copy_from(src: *const Self) -> Self {
        unsafe { src.read() }
    }
}

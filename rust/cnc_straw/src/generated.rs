use std::ffi::{c_void};
#[repr(C)]

pub struct Straw {
    pub ChainTo: *mut Straw,
    pub ChainFrom: *mut Straw,
}
impl Straw {
    // The generated methods are private to this module; the wrapper's public
    // API reaches them through these shims.
    pub unsafe fn get_from_shim(this: &mut Self, straw: *mut Straw) {
        Self::Get_From_3(this, straw)
    }
    pub unsafe fn get_shim(this: &mut Self, source: &mut [u8]) -> i32 {
        Self::Get(this, source.as_mut_ptr().cast(), source.len() as i32)
    }

pub unsafe fn Get_From_4(this: *mut Self, pipe: *mut Straw) {
        (unsafe { (*this).Get_From_3((pipe)) });
    }
unsafe fn Get_From_3(&mut self, straw: *mut Straw) {
        if ((self.ChainTo) != (straw)) {
            if (!((straw).is_null())) && (!(((*straw).ChainFrom).is_null())) {
                (unsafe { (*(*straw).ChainFrom).Get_From_3(std::ptr::null_mut()) });
                (*straw).ChainFrom = std::ptr::null_mut();
            }
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = std::ptr::null_mut();
            }
            self.ChainTo = straw;
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = (self as *mut Straw);
            }
        }
    }
unsafe fn Get(&mut self, source: *mut c_void, slen: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Get(source, slen) });
        }
        return (0);
    }
}

pub unsafe fn __cpp2rust_init_globals() {}

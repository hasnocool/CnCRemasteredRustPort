use std::ffi::{c_void};
#[repr(C)]

pub struct Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,
}
impl Pipe {
    // The generated methods are private to this module; the wrapper's public
    // API reaches them through these shims.
    pub unsafe fn put_to_shim(this: &mut Self, pipe: *mut Pipe) {
        Self::Put_To_5(this, pipe)
    }
    pub unsafe fn put_shim(this: &mut Self, source: &[u8]) -> i32 {
        Self::Put(this, source.as_ptr().cast(), source.len() as i32)
    }
    pub unsafe fn flush_shim(this: &mut Self) -> i32 {
        Self::Flush(this)
    }

pub unsafe fn Put_To_6(this: *mut Self, pipe: *mut Pipe) {
        (unsafe { (*this).Put_To_5((pipe)) });
    }
unsafe fn Put_To_5(&mut self, pipe: *mut Pipe) {
        if ((self.ChainTo) != (pipe)) {
            if (!((pipe).is_null())) && (!(((*pipe).ChainFrom).is_null())) {
                (unsafe { (*(*pipe).ChainFrom).Put_To_5(std::ptr::null_mut()) });
                (*pipe).ChainFrom = std::ptr::null_mut();
            }
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = std::ptr::null_mut();
                (unsafe { (*self.ChainTo).Flush() });
            }
            self.ChainTo = pipe;
            if !((self.ChainTo).is_null()) {
                (*self.ChainTo).ChainFrom = (self as *mut Pipe);
            }
        }
    }
unsafe fn Put(&mut self, source: *const c_void, length: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Put(source, length) });
        }
        return (length);
    }
unsafe fn Flush(&mut self) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Flush() });
        }
        return (0);
    }
}

pub unsafe fn __cpp2rust_init_globals() {}

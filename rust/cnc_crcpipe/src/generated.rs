use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]

pub struct Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,
}
impl Pipe {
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
pub unsafe fn cnc_lrotl_0(mut value: i32, mut shift: i32) -> i32 {
    return ((((value as u32) << (shift)) | ((value as u32) >> ((32) - (shift)))) as i32);
}
#[repr(C)]
#[derive(Copy, Clone)]
pub union anon_1 {
    pub Composite: i32,
    pub Buffer: [c_char; 4],
}
impl Default for anon_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CRCEngine {
    CRC: i32,
    Index: i32,
    StagingBuffer: anon_1,
}
impl CRCEngine {
pub unsafe fn construct(this: *mut Self, mut initial: i32) {
        (&raw mut (*this).CRC).write(initial);
        (&raw mut (*this).Index).write(0);
        (&raw mut (*this).StagingBuffer).write(<anon_1>::default());
        (*this).StagingBuffer.Composite = 0;
    }
pub unsafe fn operator_call_2(this: *const Self) -> i32 {
        return (unsafe { CRCEngine::Value(this) });
    }
pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { CRCEngine::Value(this) });
    }
unsafe fn Buffer_Needs_Data(this: *const Self) -> bool {
        return (((*this).Index) != (0));
    }
unsafe fn Value(this: *const Self) -> i32 {
        if (unsafe { CRCEngine::Buffer_Needs_Data(this) }) {
            return ((unsafe { cnc_lrotl_0((*this).CRC, 1) }).wrapping_add((*this).StagingBuffer.Composite));
        }
        return ((*this).CRC);
    }
pub unsafe fn operator_call_3(this: *mut Self, mut datum: c_char) {
        (*this).StagingBuffer.Buffer[((*this).Index.postfix_inc()) as usize] = datum;
        if (((*this).Index as usize) == (::std::mem::size_of::<i32>())) {
            (*this).CRC = (unsafe { CRCEngine::Value((this).cast_const()) });
            (*this).StagingBuffer.Composite = 0;
            (*this).Index = 0;
        }
    }
pub unsafe fn operator_call_4(
        this: *mut Self,
        mut buffer: *const c_void,
        mut length: i32,
    ) -> i32 {
        if (!((buffer).is_null())) && ((length) > (0)) {
            let mut dataptr: *const c_char = (buffer as *const c_char);
            let mut bytes_left: i32 = length;
            'loop_: while (bytes_left != 0)
                && (unsafe { CRCEngine::Buffer_Needs_Data((this).cast_const()) })
            {
                (unsafe { CRCEngine::operator_call_3(this, (*dataptr)) });
                dataptr.postfix_inc();
                bytes_left.postfix_dec();
            }
            let mut longptr: *const i32 = (dataptr as *const i32);
            let mut longcount: i32 = (((bytes_left as usize)
                .wrapping_div((::std::mem::size_of::<i32>() as usize)))
                as i32);
            'loop_: while (longcount.postfix_dec() != 0) {
                (*this).CRC = ((unsafe { cnc_lrotl_0((*this).CRC, 1) }).wrapping_add(longptr.postfix_inc().read_unaligned()));
                bytes_left = ((bytes_left as usize)
                    .wrapping_sub((::std::mem::size_of::<i32>() as usize)))
                    as i32;
            }
            dataptr = (longptr as *const c_char);
            'loop_: while (bytes_left != 0) {
                (unsafe { CRCEngine::operator_call_3(this, (*dataptr)) });
                dataptr.postfix_inc();
                bytes_left.postfix_dec();
            }
        }
        return (unsafe { CRCEngine::Value((this).cast_const()) });
    }
}
impl Default for CRCEngine {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CRCEngine = std::mem::zeroed();
                CRCEngine::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}
#[repr(C)]

pub struct CRCPipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,

    CRC: CRCEngine,
}
impl Default for CRCPipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CRCPipe = std::mem::zeroed();

                __v
            }
        }
    }
}
impl CRCPipe {    pub unsafe fn put_from_shim(this: *mut Self, next: *mut Self) {
        let chain: &mut Pipe = unsafe { &mut *this.cast::<Pipe>() };
        let other: *mut Pipe = if next.is_null() {
            std::ptr::null_mut()
        } else {
            next.cast::<Pipe>()
        };
        Pipe::Put_To_5(chain, other)
    }
    pub unsafe fn put_shim(this: &mut Self, source: *const c_void, slen: i32) -> i32 {
        Self::Put(this, source, slen)
    }
    pub unsafe fn result_shim(this: &Self) -> i32 {
        Self::Result(this as *const Self as *mut Self)
    }

pub unsafe fn Result(this: *const Self) -> i32 {
        return (unsafe { CRCEngine::operator_call_2(&raw const (*this).CRC) });
    }
unsafe fn Put(&mut self, source: *const c_void, slen: i32) -> i32 {
        (unsafe { CRCEngine::operator_call_4(&raw mut self.CRC, source, slen) });
        let chain: &mut Pipe = unsafe { &mut *std::ptr::from_mut(self).cast::<Pipe>() };
        return (unsafe { Pipe::Put(chain, source, slen) });
    }
}

pub unsafe fn __cpp2rust_init_globals() {}

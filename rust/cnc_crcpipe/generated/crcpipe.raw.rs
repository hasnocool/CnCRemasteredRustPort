extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, MoveAssignableUnsafe)]
pub struct Pipe {
    pub ChainTo: *mut Pipe,
    pub ChainFrom: *mut Pipe,
}
impl Pipe {
    pub unsafe fn Put_To_6(this: *mut Self, pipe: *mut Pipe) {
        (unsafe { (*this).Put_To_5((pipe)) });
    }
}
impl DefaultConstructibleUnsafe for Pipe {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ChainTo).write(std::ptr::null_mut());
        (&raw mut (*this).ChainFrom).write(std::ptr::null_mut());
    }
}
pub unsafe fn cnc_lrotl_0(mut value: i32, mut shift: i32) -> i32 {
    return ((((value as u32) << (shift)) | ((value as u32) >> ((32) - (shift)))) as i32);
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union anon_1 {
    pub Composite: i32,
    pub Buffer: [libc::c_char; 4],
}
impl Default for anon_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct, value)]
#[cpp_into(i32, to_i32)]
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
            return ((unsafe { cnc_lrotl_0((*this).CRC, 1) }) + ((*this).StagingBuffer.Composite));
        }
        return ((*this).CRC);
    }
}
impl DefaultConstructibleUnsafe for CRCEngine {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CRCEngine::construct(this, 0);
        }
    }
}
impl Default for CRCEngine {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CRCEngine = <CRCEngine>::zero_init();
                CRCEngine::construct(&raw mut __v, 0);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MoveAssignableUnsafe)]
pub struct CRCPipe {
    CRC: CRCEngine,
}
impl CRCPipe {}
impl DefaultConstructibleUnsafe for CRCPipe {
    unsafe fn default_constructor(this: *mut Self) {
        CRCEngine::construct(&raw mut (*this).CRC, 0);
    }
}
impl Default for CRCPipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CRCPipe = <CRCPipe>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl CRCPipe {
    pub unsafe fn Result(this: *const Self) -> i32 {
        return (unsafe { CRCEngine::operator_call_2(&raw const (*this).CRC) });
    }
}
impl CRCEngine {
    pub unsafe fn operator_call_3(this: *mut Self, mut datum: libc::c_char) {
        (*this).StagingBuffer.Buffer[((*this).Index.postfix_inc()) as usize] = datum;
        if (((*this).Index as usize) == (::std::mem::size_of::<i32>())) {
            (*this).CRC = (unsafe { CRCEngine::Value((this).cast_const()) });
            (*this).StagingBuffer.Composite = 0;
            (*this).Index = 0;
        }
    }
}
impl CRCEngine {
    pub unsafe fn operator_call_4(
        this: *mut Self,
        mut buffer: *const ::libc::c_void,
        mut length: i32,
    ) -> i32 {
        if (!((buffer).is_null())) && ((length) > (0)) {
            let mut dataptr: *const libc::c_char = (buffer as *const libc::c_char);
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
                (*this).CRC = ((unsafe { cnc_lrotl_0((*this).CRC, 1) }) + (*longptr.postfix_inc()));
                bytes_left = ((bytes_left as usize)
                    .wrapping_sub((::std::mem::size_of::<i32>() as usize)))
                    as i32;
            }
            dataptr = (longptr as *const libc::c_char);
            'loop_: while (bytes_left != 0) {
                (unsafe { CRCEngine::operator_call_3(this, (*dataptr)) });
                dataptr.postfix_inc();
                bytes_left.postfix_dec();
            }
        }
        return (unsafe { CRCEngine::Value((this).cast_const()) });
    }
}
impl DestructibleUnsafe for Pipe {
    unsafe fn destroy(this: *mut Self) {
        if !(((*this).ChainTo).is_null()) {
            (*(*this).ChainTo).ChainFrom = (*this).ChainFrom;
        }
        if !(((*this).ChainFrom).is_null()) {
            (unsafe {
                let _pipe: *mut Pipe = (*this).ChainTo;
                (*(*this).ChainFrom).Put_To_5(_pipe)
            });
        }
        (*this).ChainFrom = std::ptr::null_mut();
        (*this).ChainTo = std::ptr::null_mut();
    }
}
impl Pipe {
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
}
impl Pipe {
    unsafe fn Put(&mut self, source: *const ::libc::c_void, length: i32) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Put(source, length) });
        }
        return (length);
    }
}
impl Pipe {
    unsafe fn Flush(&mut self) -> i32 {
        if !((self.ChainTo).is_null()) {
            return (unsafe { (*self.ChainTo).Flush() });
        }
        return (0);
    }
}
impl CopyAssignableUnsafe for CRCPipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("CRCPipe::copy_assign is never defined")
    }
}
impl CopyAssignableUnsafe for Pipe {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("Pipe::copy_assign is never defined")
    }
}
unsafe impl Pipe for CRCPipe {
    unsafe fn Put(&mut self, source: *const ::libc::c_void, slen: i32) -> i32 {
        (unsafe { CRCEngine::operator_call_4(&raw mut self.CRC, source, slen) });
        return (unsafe { self.Put(source, slen) });
    }
    unsafe fn Put(&mut self, source: *const ::libc::c_void, slen: i32) -> i32 {
        (unsafe { CRCEngine::operator_call_4(&raw mut self.CRC, source, slen) });
        return (unsafe { self.Put(source, slen) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}

extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn cnc_lrotl_0(mut value: i32, mut shift: i32) -> i32 {
    shift &= 31;
    if ((shift) == (0)) {
        return value;
    }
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
pub unsafe fn __cpp2rust_init_globals() {}

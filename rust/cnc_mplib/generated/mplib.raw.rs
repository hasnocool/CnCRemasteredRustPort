extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct WORDREGS {
    pub ax: u16,
    pub bx: u16,
    pub cx: u16,
    pub dx: u16,
    pub si: u16,
    pub di: u16,
    pub cflag: u16,
    pub interrupt: u16,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct DWORDREGS {
    pub eax: u32,
    pub ebx: u32,
    pub ecx: u32,
    pub edx: u32,
    pub esi: u32,
    pub edi: u32,
    pub cs: u32,
    pub flg: u32,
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
pub union REGS {
    pub w: WORDREGS,
    pub x: DWORDREGS,
}
impl Default for REGS {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct RTQ_NODE {
    pub rtqDatum: *mut ::libc::c_void,
    pub rtqUpCtr: u16,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CNC_MPLIB_Record {
    pub Int386Calls: i32,
    pub LastInt: i32,
    pub InEax: u32,
    pub InEbx: u32,
    pub InEcx: u32,
    pub InEdx: u32,
    pub InAx: u32,
    pub OutEax: u32,
    pub OutEbx: u32,
    pub OutEcx: u32,
    pub OutEdx: u32,
}
pub static mut Record_0: std::cell::LazyCell<CNC_MPLIB_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_MPLIB_Record>::default() });
pub unsafe fn CNC_MPLIB_Record_Get_1() -> *mut CNC_MPLIB_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0))
        as *mut CNC_MPLIB_Record);
}
pub unsafe fn CNC_MPLIB_Record_Reset_2() {
    {
        let byte_0 = ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0))
            as *mut CNC_MPLIB_Record) as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_MPLIB_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0))
            as *mut CNC_MPLIB_Record) as *mut ::libc::c_void)
    };
}
pub unsafe fn CNC_MPLIB_Int386_OutEax_Set_3(mut value: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).OutEax = value;
}
pub unsafe fn CNC_MPLIB_Int386_OutEbx_Set_4(mut value: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).OutEbx = value;
}
pub unsafe fn CNC_MPLIB_Int386_OutEcx_Set_5(mut value: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).OutEcx = value;
}
pub unsafe fn CNC_MPLIB_Int386_OutEdx_Set_6(mut value: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).OutEdx = value;
}
pub unsafe fn int386_7(mut intnum: i32, mut inregs: *mut REGS, mut outregs: *mut REGS) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0))
        .Int386Calls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).LastInt = intnum;
    if !((inregs).is_null()) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).InEax = (*inregs).x.eax;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).InEbx = (*inregs).x.ebx;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).InEcx = (*inregs).x.ecx;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).InEdx = (*inregs).x.edx;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).InAx = ((*inregs).w.ax as u32);
    }
    if !((outregs).is_null()) {
        (*outregs).x.eax = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).OutEax;
        (*outregs).x.ebx = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).OutEbx;
        (*outregs).x.ecx = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).OutEcx;
        (*outregs).x.edx = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_0)).OutEdx;
    }
    return 0;
}
pub unsafe fn Yield_8() {
    let mut regs: REGS = <REGS>::default();
    regs.w.ax = 5760_u16;
    (unsafe {
        let _inregs: *mut REGS = (&mut regs as *mut REGS);
        let _outregs: *mut REGS = (&mut regs as *mut REGS);
        int386_7(47, _inregs, _outregs)
    });
}
pub unsafe fn PostWindowsMessage_9() {
    let mut regs: REGS = <REGS>::default();
    regs.x.eax = ((((1) << (16)) | (19783)) as u32);
    regs.x.ebx = 0_u32;
    regs.x.ecx = 0_u32;
    (unsafe {
        let _inregs: *mut REGS = (&mut regs as *mut REGS);
        let _outregs: *mut REGS = (&mut regs as *mut REGS);
        int386_7(72, _inregs, _outregs)
    });
}
pub unsafe fn MGenGetQueueCtr_10(mut qNo: i32) -> i32 {
    let mut regs: REGS = <REGS>::default();
    regs.x.eax = ((((2) << (16)) | (19783)) as u32);
    regs.x.ebx = (qNo as u32);
    (unsafe {
        let _inregs: *mut REGS = (&mut regs as *mut REGS);
        let _outregs: *mut REGS = (&mut regs as *mut REGS);
        int386_7(72, _inregs, _outregs)
    });
    return (regs.x.eax as i32);
}
pub unsafe fn MGenMoveTo_11(mut qFrom: i32, mut qTo: i32) -> *mut RTQ_NODE {
    let mut regs: REGS = <REGS>::default();
    regs.x.eax = ((((3) << (16)) | (19783)) as u32);
    regs.x.ebx = (qFrom as u32);
    regs.x.ecx = (qTo as u32);
    (unsafe {
        let _inregs: *mut REGS = (&mut regs as *mut REGS);
        let _outregs: *mut REGS = (&mut regs as *mut REGS);
        int386_7(72, _inregs, _outregs)
    });
    return (regs.x.eax as *mut RTQ_NODE);
}
pub unsafe fn MGenGetNode_12(mut q: i32) -> *mut RTQ_NODE {
    let mut regs: REGS = <REGS>::default();
    regs.x.eax = ((((4) << (16)) | (19783)) as u32);
    regs.x.ebx = (q as u32);
    (unsafe {
        let _inregs: *mut REGS = (&mut regs as *mut REGS);
        let _outregs: *mut REGS = (&mut regs as *mut REGS);
        int386_7(72, _inregs, _outregs)
    });
    return (regs.x.eax as *mut RTQ_NODE);
}
pub unsafe fn MGenGetMasterNode_13(mut size: *mut u32) -> *mut RTQ_NODE {
    let mut regs: REGS = <REGS>::default();
    regs.x.eax = ((((5) << (16)) | (19783)) as u32);
    (unsafe {
        let _inregs: *mut REGS = (&mut regs as *mut REGS);
        let _outregs: *mut REGS = (&mut regs as *mut REGS);
        int386_7(72, _inregs, _outregs)
    });
    (*size) = regs.x.ecx;
    return (regs.x.eax as *mut RTQ_NODE);
}
pub unsafe fn MGenFlushNodes_14(mut qFrom: i32, mut qTo: i32) -> i32 {
    let mut regs: REGS = <REGS>::default();
    regs.x.eax = ((((6) << (16)) | (19783)) as u32);
    regs.x.ebx = (qFrom as u32);
    regs.x.ecx = (qTo as u32);
    (unsafe {
        let _inregs: *mut REGS = (&mut regs as *mut REGS);
        let _outregs: *mut REGS = (&mut regs as *mut REGS);
        int386_7(72, _inregs, _outregs)
    });
    return (regs.x.eax as i32);
}
pub unsafe fn MGenMCount_15(mut lowerOrderBits: u32, mut upperOrderBits: u32) -> i32 {
    let mut regs: REGS = <REGS>::default();
    regs.x.eax = ((((7) << (16)) | (19783)) as u32);
    regs.x.ebx = lowerOrderBits;
    regs.x.ecx = upperOrderBits;
    (unsafe {
        let _inregs: *mut REGS = (&mut regs as *mut REGS);
        let _outregs: *mut REGS = (&mut regs as *mut REGS);
        int386_7(72, _inregs, _outregs)
    });
    return (regs.x.eax as i32);
}
pub unsafe fn MGenSanityCheck_16() -> i32 {
    let mut regs: REGS = <REGS>::default();
    regs.x.eax = ((((8) << (16)) | (19783)) as u32);
    (unsafe {
        let _inregs: *mut REGS = (&mut regs as *mut REGS);
        let _outregs: *mut REGS = (&mut regs as *mut REGS);
        int386_7(72, _inregs, _outregs)
    });
    return (regs.x.eax as i32);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Record_0);
}

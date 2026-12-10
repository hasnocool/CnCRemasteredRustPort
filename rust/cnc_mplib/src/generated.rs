use std::ffi::{c_void};
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct RTQ_NODE {
    pub rtqDatum: *mut c_void,
    pub rtqUpCtr: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Record_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_0_SyncCell<T> {}
unsafe impl<T> Send for Record_0_SyncCell<T> {}

unsafe fn __static_init_Record_0() -> Record_0_SyncCell<CNC_MPLIB_Record> {
    Record_0_SyncCell(unsafe {  <CNC_MPLIB_Record>::default() 
    })
}

/// The static, initialised exactly once.
pub static Record_0: std::sync::OnceLock<Record_0_SyncCell<CNC_MPLIB_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_0_get() -> &'static CNC_MPLIB_Record {
    &Record_0.get_or_init(|| unsafe { __static_init_Record_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_0_get_mut() -> &'static mut CNC_MPLIB_Record {
    let cell = Record_0.get_or_init(|| unsafe { __static_init_Record_0() });
    &mut (*(cell as *const Record_0_SyncCell<CNC_MPLIB_Record> as *mut Record_0_SyncCell<CNC_MPLIB_Record>)).0
}
pub unsafe fn CNC_MPLIB_Record_Get_1() -> *mut CNC_MPLIB_Record {
    return (&raw mut (*Record_0_get_mut())
        as *mut CNC_MPLIB_Record);
}
pub unsafe fn CNC_MPLIB_Record_Reset_2() {
    {
        let mut byte_0 = ((&raw mut (*Record_0_get_mut())
            as *mut CNC_MPLIB_Record) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_MPLIB_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Record_0_get_mut())
            as *mut CNC_MPLIB_Record) as *mut c_void)
    };
}
pub unsafe fn CNC_MPLIB_Int386_OutEax_Set_3(mut value: u32) {
    (*Record_0_get_mut()).OutEax = value;
}
pub unsafe fn CNC_MPLIB_Int386_OutEbx_Set_4(mut value: u32) {
    (*Record_0_get_mut()).OutEbx = value;
}
pub unsafe fn CNC_MPLIB_Int386_OutEcx_Set_5(mut value: u32) {
    (*Record_0_get_mut()).OutEcx = value;
}
pub unsafe fn CNC_MPLIB_Int386_OutEdx_Set_6(mut value: u32) {
    (*Record_0_get_mut()).OutEdx = value;
}
pub unsafe fn int386_7(mut intnum: i32, mut inregs: *mut REGS, mut outregs: *mut REGS) -> i32 {
    (*Record_0_get_mut())
        .Int386Calls
        .postfix_inc();
    (*Record_0_get_mut()).LastInt = intnum;
    if !((inregs).is_null()) {
        (*Record_0_get_mut()).InEax = (*inregs).x.eax;
        (*Record_0_get_mut()).InEbx = (*inregs).x.ebx;
        (*Record_0_get_mut()).InEcx = (*inregs).x.ecx;
        (*Record_0_get_mut()).InEdx = (*inregs).x.edx;
        (*Record_0_get_mut()).InAx = ((*inregs).w.ax as u32);
    }
    if !((outregs).is_null()) {
        (*outregs).x.eax = (*Record_0_get_mut()).OutEax;
        (*outregs).x.ebx = (*Record_0_get_mut()).OutEbx;
        (*outregs).x.ecx = (*Record_0_get_mut()).OutEcx;
        (*outregs).x.edx = (*Record_0_get_mut()).OutEdx;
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
    *Record_0_get();
}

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
pub struct tagPOINT {
    pub x: i32,
    pub y: i32,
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
pub struct tagRECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
const _: () = assert!(
    ((::std::mem::size_of::<tagPOINT>()) == (8_usize)),
    "sizeof(POINT) == 8"
);
const _: () = assert!(
    ((::std::mem::size_of::<tagRECT>()) == (16_usize)),
    "sizeof(RECT) == 16"
);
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
pub struct CRITICAL_SECTION {
    pub EnterCount: i32,
    pub LeaveCount: i32,
    pub InitCount: i32,
    pub DeleteCount: i32,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct GraphicBufferClass {
    pub StubId: i32,
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).StubId).write(0);
    }
}
impl DestructibleUnsafe for GraphicBufferClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicViewPortClass {
    pub GfxBuff: *mut GraphicBufferClass,
    pub Width: i32,
    pub Height: i32,
    pub LockCount: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut gbuf: *mut GraphicBufferClass,
        mut width: i32,
        mut height: i32,
    ) {
        (&raw mut (*this).GfxBuff).write(std::ptr::null_mut());
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).LockCount).write(0_i32);
        (*this).GfxBuff = gbuf;
        (*this).Width = width;
        (*this).Height = height;
        (*this).LockCount = 0;
    }
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return ((*this).Height);
    }
    pub unsafe fn Get_LockCount(this: *mut Self) -> i32 {
        return ((*this).LockCount);
    }
    pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return ((*this).GfxBuff);
    }
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).GfxBuff).write(std::ptr::null_mut());
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).LockCount).write(0_i32);
        (*this).GfxBuff = std::ptr::null_mut();
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).LockCount = 0;
    }
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_0 = u32;
pub const anon_0_CONDHIDE: anon_0 = 1;
pub const anon_0_CONDHIDDEN: anon_0 = 2;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct WWMouseClass {
    pub MouseCursor: *mut libc::c_char,
    pub MouseXHot: i32,
    pub MouseYHot: i32,
    pub CursorWidth: i32,
    pub CursorHeight: i32,
    pub MouseBuffer: *mut libc::c_char,
    pub MouseBuffX: i32,
    pub MouseBuffY: i32,
    pub MaxWidth: i32,
    pub MaxHeight: i32,
    pub MouseCXLeft: i32,
    pub MouseCYUpper: i32,
    pub MouseCXRight: i32,
    pub MouseCYLower: i32,
    pub MCFlags: libc::c_char,
    pub MCCount: libc::c_char,
    pub Screen: *mut GraphicViewPortClass,
    pub PrevCursor: *mut libc::c_char,
    pub MouseUpdate: i32,
    pub State: i32,
    pub EraseBuffer: *mut libc::c_char,
    pub EraseBuffX: i32,
    pub EraseBuffY: i32,
    pub EraseBuffHotX: i32,
    pub EraseBuffHotY: i32,
    pub EraseFlags: i32,
    pub MouseCriticalSection: CRITICAL_SECTION,
    pub TimerHandle: u32,
}
impl WWMouseClass {}
pub static mut StubCursorX_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubCursorY_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CursorPosCalls_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BeginCalls_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut EndCalls_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut KillCalls_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GameInFocus_7: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut DLLForceMouseX_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub static mut DLLForceMouseY_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 });
pub unsafe fn InitializeCriticalSection_10(mut cs: *mut CRITICAL_SECTION) {
    (*cs).EnterCount = 0;
    (*cs).LeaveCount = 0;
    (*cs).InitCount = 1;
    (*cs).DeleteCount = 0;
}
pub unsafe fn DeleteCriticalSection_11(mut cs: *mut CRITICAL_SECTION) {
    (*cs).DeleteCount.postfix_inc();
}
pub unsafe fn EnterCriticalSection_12(mut cs: *mut CRITICAL_SECTION) {
    (*cs).EnterCount.postfix_inc();
}
pub unsafe fn LeaveCriticalSection_13(mut cs: *mut CRITICAL_SECTION) {
    (*cs).LeaveCount.postfix_inc();
}
pub unsafe fn GetCursorPos_14(mut pt: *mut tagPOINT) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CursorPosCalls_3)).postfix_inc();
    (*pt).x = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubCursorX_1));
    (*pt).y = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubCursorY_2));
    return (1);
}
pub unsafe fn timeBeginPeriod_15(mut uPeriod: u32) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BeginCalls_4)).postfix_inc();
    return ((0) as u32);
}
pub unsafe fn timeEndPeriod_16(mut uPeriod: u32) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut EndCalls_5)).postfix_inc();
    return ((0) as u32);
}
pub unsafe fn timeSetEvent_17(
    mut uDelay: u32,
    mut uResolution: u32,
    mut lpFunction: Option<unsafe fn(u32, u32, u32, u32, u32)>,
    mut dwUser: u32,
    mut fuEvent: u32,
) -> u32 {
    return ((42) as u32);
}
pub unsafe fn timeKillEvent_18(mut uTimerID: u32) -> u32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KillCalls_6)).postfix_inc();
    return ((0) as u32);
}
impl GraphicViewPortClass {}
pub unsafe fn CNC_MOUSEWW_W32_TD_Reset_19() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubCursorX_1)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubCursorY_2)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CursorPosCalls_3)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BeginCalls_4)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut EndCalls_5)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KillCalls_6)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameInFocus_7)) = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_8)) = -1_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_9)) = -1_i32;
}
pub unsafe fn CNC_MOUSEWW_W32_TD_SetCursorPos_20(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubCursorX_1)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubCursorY_2)) = y;
}
pub unsafe fn CNC_MOUSEWW_W32_TD_CursorPosCalls_21() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CursorPosCalls_3));
}
pub unsafe fn CNC_MOUSEWW_W32_TD_SetForceMouseX_22(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_8)) = value;
}
pub unsafe fn CNC_MOUSEWW_W32_TD_SetForceMouseY_23(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_9)) = value;
}
pub unsafe fn CNC_MOUSEWW_W32_TD_BeginCalls_24() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BeginCalls_4));
}
pub unsafe fn CNC_MOUSEWW_W32_TD_EndCalls_25() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut EndCalls_5));
}
pub unsafe fn CNC_MOUSEWW_W32_TD_KillCalls_26() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut KillCalls_6));
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<tagPOINT>()) == (8_usize)),
    "sizeof(POINT) == 8"
);
const _: () = assert!(
    ((::std::mem::size_of::<tagRECT>()) == (16_usize)),
    "sizeof(RECT) == 16"
);
pub unsafe fn MAX_27(mut a: i32, mut b: i32) -> i32 {
    return if ((b) > (a)) { b } else { a };
}
pub unsafe fn MIN_28(mut a: i32, mut b: i32) -> i32 {
    return if ((b) < (a)) { b } else { a };
}
impl WWMouseClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut scr: *mut GraphicViewPortClass,
        mut mouse_max_width: i32,
        mut mouse_max_height: i32,
    ) {
        (&raw mut (*this).MouseCursor).write(std::ptr::null_mut());
        (&raw mut (*this).MouseXHot).write(0_i32);
        (&raw mut (*this).MouseYHot).write(0_i32);
        (&raw mut (*this).CursorWidth).write(0_i32);
        (&raw mut (*this).CursorHeight).write(0_i32);
        (&raw mut (*this).MouseBuffer).write(std::ptr::null_mut());
        (&raw mut (*this).MouseBuffX).write(0_i32);
        (&raw mut (*this).MouseBuffY).write(0_i32);
        (&raw mut (*this).MaxWidth).write(0_i32);
        (&raw mut (*this).MaxHeight).write(0_i32);
        (&raw mut (*this).MouseCXLeft).write(0_i32);
        (&raw mut (*this).MouseCYUpper).write(0_i32);
        (&raw mut (*this).MouseCXRight).write(0_i32);
        (&raw mut (*this).MouseCYLower).write(0_i32);
        (&raw mut (*this).MCFlags).write((0 as libc::c_char));
        (&raw mut (*this).MCCount).write((0 as libc::c_char));
        (&raw mut (*this).Screen).write(std::ptr::null_mut());
        (&raw mut (*this).PrevCursor).write(std::ptr::null_mut());
        (&raw mut (*this).MouseUpdate).write(0_i32);
        (&raw mut (*this).State).write(0_i32);
        (&raw mut (*this).EraseBuffer).write(std::ptr::null_mut());
        (&raw mut (*this).EraseBuffX).write(0_i32);
        (&raw mut (*this).EraseBuffY).write(0_i32);
        (&raw mut (*this).EraseBuffHotX).write(0_i32);
        (&raw mut (*this).EraseBuffHotY).write(0_i32);
        (&raw mut (*this).EraseFlags).write(0_i32);
        (&raw mut (*this).MouseCriticalSection).write(<CRITICAL_SECTION>::default());
        (&raw mut (*this).TimerHandle).write(0_u32);
        (*this).MouseCursor = Box::leak(
            (0..(((mouse_max_width) * (mouse_max_height)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
        (*this).MouseXHot = 0;
        (*this).MouseYHot = 0;
        (*this).CursorWidth = 0;
        (*this).CursorHeight = 0;
        (*this).MouseBuffer = Box::leak(
            (0..(((mouse_max_width) * (mouse_max_height)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
        (*this).MouseBuffX = -1_i32;
        (*this).MouseBuffY = -1_i32;
        (*this).MaxWidth = mouse_max_width;
        (*this).MaxHeight = mouse_max_height;
        (*this).MouseCXLeft = 0;
        (*this).MouseCYUpper = 0;
        (*this).MouseCXRight = 0;
        (*this).MouseCYLower = 0;
        (*this).MCFlags = (0 as libc::c_char);
        (*this).MCCount = (0 as libc::c_char);
        (*this).Screen = scr;
        (*this).PrevCursor = std::ptr::null_mut();
        (*this).MouseUpdate = 0;
        (*this).State = 1;
        (unsafe { timeBeginPeriod_15((((1000) / (60)) as u32)) });
        (unsafe {
            InitializeCriticalSection_10(
                (&mut (*this).MouseCriticalSection as *mut CRITICAL_SECTION),
            )
        });
        (*this).EraseBuffer = Box::leak(
            (0..(((mouse_max_width) * (mouse_max_height)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        );
        (*this).EraseBuffX = -1_i32;
        (*this).EraseBuffY = -1_i32;
        (*this).EraseBuffHotX = -1_i32;
        (*this).EraseBuffHotY = -1_i32;
        (*this).EraseFlags = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29)) = this;
        (unsafe { WWMouseClass::Set_Cursor_Clip(this) });
    }
}
pub static mut _Mouse_29: std::cell::LazyCell<*mut WWMouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl WWMouseClass {}
impl DestructibleUnsafe for WWMouseClass {
    unsafe fn destroy(this: *mut Self) {
        (*this).MouseUpdate.postfix_inc();
        if !((*this).MouseCursor).is_null() {
            {
                let __p = (*this).MouseCursor;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
        }
        if !((*this).MouseBuffer).is_null() {
            {
                let __p = (*this).MouseBuffer;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
        }
        if ((*this).TimerHandle != 0) {
            (unsafe { timeKillEvent_18((*this).TimerHandle) });
            (*this).TimerHandle = 0_u32;
        }
        (unsafe { timeEndPeriod_16((((1000) / (60)) as u32)) });
        (unsafe {
            DeleteCriticalSection_11((&mut (*this).MouseCriticalSection as *mut CRITICAL_SECTION))
        });
        (unsafe { WWMouseClass::Clear_Cursor_Clip(this) });
    }
}
pub unsafe fn Block_Mouse_30(mut buffer: *mut GraphicBufferClass) {
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29)).is_null() {
        (unsafe {
            WWMouseClass::Block_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29))),
                buffer,
            )
        });
    }
}
pub unsafe fn Unblock_Mouse_31(mut buffer: *mut GraphicBufferClass) {
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29)).is_null() {
        (unsafe {
            WWMouseClass::Unblock_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29))),
                buffer,
            )
        });
    }
}
impl WWMouseClass {
    pub unsafe fn Block_Mouse(this: *mut Self, mut buffer: *mut GraphicBufferClass) {
        if ((buffer)
            == (unsafe { GraphicViewPortClass::Get_Graphic_Buffer(&raw mut (*(*this).Screen)) }))
        {
            (unsafe {
                EnterCriticalSection_12(
                    (&mut (*this).MouseCriticalSection as *mut CRITICAL_SECTION),
                )
            });
        }
    }
}
impl WWMouseClass {
    pub unsafe fn Unblock_Mouse(this: *mut Self, mut buffer: *mut GraphicBufferClass) {
        if ((buffer)
            == (unsafe { GraphicViewPortClass::Get_Graphic_Buffer(&raw mut (*(*this).Screen)) }))
        {
            (unsafe {
                LeaveCriticalSection_13(
                    (&mut (*this).MouseCriticalSection as *mut CRITICAL_SECTION),
                )
            });
        }
    }
}
impl WWMouseClass {
    pub unsafe fn Set_Cursor_Clip(this: *mut Self) {}
}
impl WWMouseClass {
    pub unsafe fn Clear_Cursor_Clip(this: *mut Self) {}
}
impl WWMouseClass {
    pub unsafe fn Process_Mouse(this: *mut Self) {
        return;
    }
}
impl WWMouseClass {
    pub unsafe fn Set_Cursor(
        this: *mut Self,
        mut xhotspot: i32,
        mut yhotspot: i32,
        mut cursor: *mut ::libc::c_void,
    ) -> *mut ::libc::c_void {
        xhotspot;
        yhotspot;
        cursor;
        return cursor;
    }
}
impl WWMouseClass {
    pub unsafe fn Low_Hide_Mouse(this: *mut Self) {
        (*this).State.postfix_inc();
    }
}
impl WWMouseClass {
    pub unsafe fn Hide_Mouse(this: *mut Self) {
        (*this).MouseUpdate.postfix_inc();
        (unsafe { WWMouseClass::Low_Hide_Mouse(this) });
        (*this).MouseUpdate.postfix_dec();
    }
}
impl WWMouseClass {
    pub unsafe fn Low_Show_Mouse(this: *mut Self, mut x: i32, mut y: i32) {
        if (((*this).State) == (0)) {
            return;
        }
        (*this).State.postfix_dec();
    }
}
impl WWMouseClass {
    pub unsafe fn Show_Mouse(this: *mut Self) {
        let mut pt: tagPOINT = <tagPOINT>::default();
        (unsafe { GetCursorPos_14((&mut pt as *mut tagPOINT)) });
        (*this).MouseUpdate.postfix_inc();
        (unsafe {
            let _x: i32 = pt.x;
            let _y: i32 = pt.y;
            WWMouseClass::Low_Show_Mouse(this, _x, _y)
        });
        (*this).MouseUpdate.postfix_dec();
    }
}
impl WWMouseClass {
    pub unsafe fn Conditional_Hide_Mouse(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
    ) {
        let mut pt: tagPOINT = <tagPOINT>::default();
        (*this).MouseUpdate.postfix_inc();
        x1 -= (((*this).CursorWidth) - ((*this).MouseXHot));
        x1 = (unsafe { MAX_27(0, x1) });
        y1 -= (((*this).CursorHeight) - ((*this).MouseYHot));
        y1 = (unsafe { MAX_27(0, y1) });
        x2 += (*this).MouseXHot;
        x2 = (unsafe {
            MIN_28(
                x2,
                (unsafe { GraphicViewPortClass::Get_Width(&raw mut (*(*this).Screen)) }),
            )
        });
        y2 += (*this).MouseYHot;
        y2 = (unsafe {
            MIN_28(
                y2,
                (unsafe { GraphicViewPortClass::Get_Height(&raw mut (*(*this).Screen)) }),
            )
        });
        if !((*this).MCCount != 0) {
            (*this).MouseCXLeft = x1;
            (*this).MouseCYUpper = y1;
            (*this).MouseCXRight = x2;
            (*this).MouseCYLower = y2;
        } else {
            (*this).MouseCXLeft = (unsafe { MIN_28(x1, (*this).MouseCXLeft) });
            (*this).MouseCYUpper = (unsafe { MIN_28(y1, (*this).MouseCYUpper) });
            (*this).MouseCXRight = (unsafe { MAX_27(x2, (*this).MouseCXRight) });
            (*this).MouseCYLower = (unsafe { MAX_27(y2, (*this).MouseCYLower) });
        }
        if !((((*this).MCFlags as i32) & (anon_0_CONDHIDDEN as i32)) != 0) {
            (unsafe { GetCursorPos_14((&mut pt as *mut tagPOINT)) });
            if (((((*this).MouseBuffX) >= ((*this).MouseCXLeft))
                && (((*this).MouseBuffX) <= ((*this).MouseCXRight)))
                && (((*this).MouseBuffY) >= ((*this).MouseCYUpper)))
                && (((*this).MouseBuffY) <= ((*this).MouseCYLower))
            {
                (unsafe { WWMouseClass::Low_Hide_Mouse(this) });
                (*this).MCFlags =
                    (((*this).MCFlags as i32) | (anon_0_CONDHIDDEN as i32)) as libc::c_char;
            }
        }
        (*this).MCFlags = (((*this).MCFlags as i32) | (anon_0_CONDHIDE as i32)) as libc::c_char;
        (*this).MCCount.postfix_inc();
        (*this).MouseUpdate.postfix_dec();
    }
}
impl WWMouseClass {
    pub unsafe fn Conditional_Show_Mouse(this: *mut Self) {
        (*this).MouseUpdate.postfix_inc();
        if ((*this).MCCount != 0) {
            (*this).MCCount.postfix_dec();
            if !((*this).MCCount != 0) {
                if ((((*this).MCFlags as i32) & (anon_0_CONDHIDDEN as i32)) != 0) {
                    (unsafe { WWMouseClass::Show_Mouse(this) });
                }
                (*this).MCFlags = (0 as libc::c_char);
            }
        }
        (*this).MouseUpdate.postfix_dec();
    }
}
impl WWMouseClass {
    pub unsafe fn Draw_Mouse(this: *mut Self, mut scr: *mut GraphicViewPortClass) {
        scr;
        return;
    }
}
impl WWMouseClass {
    pub unsafe fn Erase_Mouse(
        this: *mut Self,
        mut scr: *mut GraphicViewPortClass,
        mut forced: i32,
    ) {
        scr;
        forced;
        return;
    }
}
impl WWMouseClass {
    pub unsafe fn Get_Mouse_State(this: *mut Self) -> i32 {
        return ((*this).State);
    }
}
impl WWMouseClass {
    pub unsafe fn Get_Mouse_X(this: *mut Self) -> i32 {
        let mut pt: tagPOINT = <tagPOINT>::default();
        (unsafe { GetCursorPos_14((&mut pt as *mut tagPOINT)) });
        return (pt.x);
    }
}
impl WWMouseClass {
    pub unsafe fn Get_Mouse_Y(this: *mut Self) -> i32 {
        let mut pt: tagPOINT = <tagPOINT>::default();
        (unsafe { GetCursorPos_14((&mut pt as *mut tagPOINT)) });
        return (pt.y);
    }
}
impl WWMouseClass {
    pub unsafe fn Get_Mouse_XY(this: *mut Self, x: *mut i32, y: *mut i32) {
        let mut pt: tagPOINT = <tagPOINT>::default();
        (unsafe { GetCursorPos_14((&mut pt as *mut tagPOINT)) });
        (*x) = pt.x;
        (*y) = pt.y;
    }
}
pub unsafe fn Process_Mouse_32(
    mut event_id: u32,
    mut res1: u32,
    mut user: u32,
    mut res2: u32,
    mut res3: u32,
) {
    if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29)).is_null())
        && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut in_mouse_callback_33)) != 0))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut in_mouse_callback_33)) = 1;
        (unsafe {
            WWMouseClass::Process_Mouse(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29))),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut in_mouse_callback_33)) = 0;
    }
}
static mut in_mouse_callback_33: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (false as i32) });
pub unsafe fn Hide_Mouse_34() {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29)).is_null()) {
        return;
    }
    (unsafe {
        WWMouseClass::Hide_Mouse(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29))),
        )
    });
}
pub unsafe fn Show_Mouse_35() {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29)).is_null()) {
        return;
    }
    (unsafe {
        WWMouseClass::Show_Mouse(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29))),
        )
    });
}
pub unsafe fn Conditional_Hide_Mouse_36(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29)).is_null()) {
        return;
    }
    (unsafe {
        WWMouseClass::Conditional_Hide_Mouse(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29))),
            x1,
            y1,
            x2,
            y2,
        )
    });
}
pub unsafe fn Conditional_Show_Mouse_37() {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29)).is_null()) {
        return;
    }
    (unsafe {
        WWMouseClass::Conditional_Show_Mouse(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29))),
        )
    });
}
pub unsafe fn Get_Mouse_State_38() -> i32 {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29)).is_null()) {
        return (0);
    }
    return (unsafe {
        WWMouseClass::Get_Mouse_State(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29))),
        )
    });
}
pub unsafe fn Set_Mouse_Cursor_39(
    mut hotx: i32,
    mut hoty: i32,
    mut cursor: *mut ::libc::c_void,
) -> *mut ::libc::c_void {
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29)).is_null()) {
        return std::ptr::null_mut();
    }
    return (unsafe {
        WWMouseClass::Set_Cursor(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29))),
            hotx,
            hoty,
            cursor,
        )
    });
}
pub unsafe fn Get_Mouse_X_40() -> i32 {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_8)) >= (0)) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseX_8));
    }
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29)).is_null()) {
        return (0);
    }
    return (unsafe {
        WWMouseClass::Get_Mouse_X(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29))),
        )
    });
}
pub unsafe fn Get_Mouse_Y_41() -> i32 {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_9)) >= (0)) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut DLLForceMouseY_9));
    }
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29)).is_null()) {
        return (0);
    }
    return (unsafe {
        WWMouseClass::Get_Mouse_Y(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut _Mouse_29))),
        )
    });
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StubCursorX_1);
    std::cell::LazyCell::force(&*&raw const StubCursorY_2);
    std::cell::LazyCell::force(&*&raw const CursorPosCalls_3);
    std::cell::LazyCell::force(&*&raw const BeginCalls_4);
    std::cell::LazyCell::force(&*&raw const EndCalls_5);
    std::cell::LazyCell::force(&*&raw const KillCalls_6);
    std::cell::LazyCell::force(&*&raw const GameInFocus_7);
    std::cell::LazyCell::force(&*&raw const DLLForceMouseX_8);
    std::cell::LazyCell::force(&*&raw const DLLForceMouseY_9);
    std::cell::LazyCell::force(&*&raw const _Mouse_29);
}

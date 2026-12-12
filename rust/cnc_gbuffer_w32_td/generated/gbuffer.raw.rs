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
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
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
pub struct DDSCAPS {
    pub dwCaps: u64,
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
pub struct DDSURFACEDESC {
    pub dwSize: u64,
    pub dwFlags: u64,
    pub dwHeight: u64,
    pub dwWidth: u64,
    pub lPitch: i64,
    pub lpSurface: *mut ::libc::c_void,
    pub ddsCaps: DDSCAPS,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DirectDrawSurfaceStub {
    pub StubId: i32,
}
impl DefaultConstructibleUnsafe for DirectDrawSurfaceStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).StubId).write(0_i32);
        (*this).StubId = 7;
    }
}
impl Default for DirectDrawSurfaceStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DirectDrawSurfaceStub = <DirectDrawSurfaceStub>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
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
pub struct DirectDrawStub {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
    pub Surface: [*mut DirectDrawSurfaceStub; 20],
    pub InFocus: i32,
}
impl DefaultConstructibleUnsafe for SurfaceMonitorClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SurfacesRestored).write(0_i32);
        (&raw mut (*this).Surface).write([std::ptr::null_mut(); 20]);
        (&raw mut (*this).InFocus).write(0_i32);
        (*this).SurfacesRestored = 0;
        (*this).InFocus = 1;
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    (*this).Surface[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for SurfaceMonitorClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SurfaceMonitorClass = <SurfaceMonitorClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type GBC_Enum = u32;
pub const GBC_Enum_GBC_NONE: GBC_Enum = 0;
pub const GBC_Enum_GBC_VIDEOMEM: GBC_Enum = 1;
pub const GBC_Enum_GBC_VISIBLE: GBC_Enum = 2;
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
pub struct BufferClass {
    pub Buffer: *mut ::libc::c_void,
    pub Size: i32,
    pub Allocated: i32,
}
impl BufferClass {
    pub unsafe fn construct_2(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Size = size;
        if !(buffer).is_null() {
            (*this).Buffer = buffer;
            (*this).Allocated = 0;
        } else {
            (*this).Buffer = (Box::leak(
                (0..((*this).Size as usize))
                    .map(|_| 0_u8)
                    .collect::<Box<[u8]>>(),
            ) as *mut ::libc::c_void);
            (*this).Allocated = 1;
        }
    }
    pub unsafe fn construct_1(this: *mut Self, mut size: i32) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Size = size;
        (*this).Buffer = (Box::leak(
            (0..((*this).Size as usize))
                .map(|_| 0_u8)
                .collect::<Box<[u8]>>(),
        ) as *mut ::libc::c_void);
        (*this).Allocated = 1;
    }
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut ::libc::c_void {
        return ((*this).Buffer);
    }
    pub unsafe fn Get_Size(this: *mut Self) -> i32 {
        return ((*this).Size);
    }
}
impl DefaultConstructibleUnsafe for BufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Buffer = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).Allocated = 0;
    }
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
pub struct GraphicViewPortClass {
    pub Offset: i32,
    pub Width: i32,
    pub Height: i32,
    pub XAdd: i32,
    pub XPos: i32,
    pub YPos: i32,
    pub Pitch: i32,
    pub GraphicBuff: *mut GraphicBufferClass,
    pub IsDirectDraw: i32,
    pub LockCount: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn Get_Offset(this: *mut Self) -> i32 {
        return ((*this).Offset);
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return ((*this).Height);
    }
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
    pub unsafe fn Get_XAdd(this: *mut Self) -> i32 {
        return ((*this).XAdd);
    }
    pub unsafe fn Get_XPos(this: *mut Self) -> i32 {
        return ((*this).XPos);
    }
    pub unsafe fn Get_YPos(this: *mut Self) -> i32 {
        return ((*this).YPos);
    }
    pub unsafe fn Get_Pitch(this: *mut Self) -> i32 {
        return ((*this).Pitch);
    }
    pub unsafe fn Get_IsDirectDraw(this: *mut Self) -> i32 {
        return ((*this).IsDirectDraw);
    }
    pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return ((*this).GraphicBuff);
    }
    pub unsafe fn Get_LockCount(this: *mut Self) -> i32 {
        return ((*this).LockCount);
    }
}
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe)]
pub struct GraphicBufferClass {
    pub VideoSurfacePtr: *mut DirectDrawSurfaceStub,
    pub VideoSurfaceDescription: DDSURFACEDESC,
}
impl GraphicBufferClass {
    pub unsafe fn Get_DD_Surface(this: *mut Self) -> *mut DirectDrawSurfaceStub {
        return ((*this).VideoSurfacePtr);
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Lock(this: *mut Self) -> i32 {
        let mut lock: i32 = (unsafe { GraphicBufferClass::Lock(&raw mut (*(*this).GraphicBuff)) });
        if !(lock != 0) {
            return (0);
        }
        if ((this) != ((*this).GraphicBuff)) {
            (unsafe {
                let _graphic_buff: *mut GraphicBufferClass = (*this).GraphicBuff;
                let _x: i32 = (*this).XPos;
                let _y: i32 = (*this).YPos;
                let _w: i32 = (*this).Width;
                let _h: i32 = (*this).Height;
                GraphicViewPortClass::Attach(this, _graphic_buff, _x, _y, _w, _h)
            });
        }
        return (1);
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Unlock(this: *mut Self) -> i32 {
        let mut unlock: i32 =
            (unsafe { GraphicBufferClass::Unlock(&raw mut (*(*this).GraphicBuff)) });
        if !(unlock != 0) {
            return (0);
        }
        if (((this) != ((*this).GraphicBuff)) && ((*this).IsDirectDraw != 0))
            && (!((*(*this).GraphicBuff).LockCount != 0))
        {
            (*this).Offset = 0;
        }
        return (1);
    }
}
pub static mut StubSurface_6: std::cell::LazyCell<DirectDrawSurfaceStub> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: DirectDrawSurfaceStub = <DirectDrawSurfaceStub>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut StubDD_7: std::cell::LazyCell<DirectDrawStub> =
    std::cell::LazyCell::new(|| unsafe { <DirectDrawStub>::default() });
pub static mut StubLockResult_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubUnlockResult_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubBltResult_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubSurfacePtr_11: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut StubPitchValue_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CreateCalls_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CreateDescFlags_14: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut CreateDescCaps_15: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut CreateDescHeight_16: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut CreateDescWidth_17: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut CreateDescSize_18: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut AddCalls_19: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RemoveCalls_20: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RestoreCalls_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SurfaceLockCalls_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SurfaceUnlockCalls_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BltCalls_24: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BltFlags_25: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut BltDestLeft_26: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BltDestTop_27: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BltDestRight_28: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BltDestBottom_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BltSrcLeft_30: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BltSrcTop_31: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BltSrcRight_32: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BltSrcBottom_33: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ReleaseCalls_34: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut AttachSurfaceCalls_35: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BlockCalls_36: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UnblockCalls_37: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut DirectDrawObject_0: std::cell::LazyCell<*mut DirectDrawStub> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubDD_7)) as *mut DirectDrawStub)
    });
pub static mut PaletteSurface_1: std::cell::LazyCell<*mut DirectDrawSurfaceStub> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Gbuffer_Focus_Loss_Function_3: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub static mut GameInFocus_4: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut LogicPage_5: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut AllSurfaces_2: std::cell::LazyCell<SurfaceMonitorClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SurfaceMonitorClass = <SurfaceMonitorClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
impl DirectDrawSurfaceStub {
    pub unsafe fn Lock(
        this: *mut Self,
        mut reserved1: *mut ::libc::c_void,
        mut desc: *mut DDSURFACEDESC,
        mut flags: u64,
        mut reserved2: *mut ::libc::c_void,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SurfaceLockCalls_22)).postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubLockResult_8)) == (0))
            && (!(desc).is_null())
        {
            (*desc).lpSurface = (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSurfacePtr_11));
            (*desc).lPitch =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubPitchValue_12)) as i64);
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubLockResult_8)) as i32);
    }
}
impl DirectDrawSurfaceStub {
    pub unsafe fn Unlock(this: *mut Self, mut reserved: *mut ::libc::c_void) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SurfaceUnlockCalls_23)).postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubUnlockResult_9)) as i32);
    }
}
impl DirectDrawSurfaceStub {
    pub unsafe fn Blt(
        this: *mut Self,
        mut dest_rect: *mut tagRECT,
        mut src_surface: *mut DirectDrawSurfaceStub,
        mut src_rect: *mut tagRECT,
        mut flags: u64,
        mut reserved: *mut ::libc::c_void,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BltCalls_24)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BltFlags_25)) = (flags as u32);
        if !(dest_rect).is_null() {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestLeft_26)) =
                ((*dest_rect).left as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestTop_27)) =
                ((*dest_rect).top as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestRight_28)) =
                ((*dest_rect).right as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestBottom_29)) =
                ((*dest_rect).bottom as i32);
        }
        if !(src_rect).is_null() {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcLeft_30)) =
                ((*src_rect).left as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcTop_31)) =
                ((*src_rect).top as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcRight_32)) =
                ((*src_rect).right as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcBottom_33)) =
                ((*src_rect).bottom as i32);
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubBltResult_10)) as i32);
    }
}
impl DirectDrawSurfaceStub {
    pub unsafe fn AddAttachedSurface(
        this: *mut Self,
        mut surface: *mut DirectDrawSurfaceStub,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AttachSurfaceCalls_35)).postfix_inc();
        return (0);
    }
}
impl DirectDrawSurfaceStub {
    pub unsafe fn Release(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ReleaseCalls_34)).postfix_inc();
    }
}
impl DirectDrawStub {
    pub unsafe fn CreateSurface(
        this: *mut Self,
        mut desc: *mut DDSURFACEDESC,
        mut surface: *mut *mut DirectDrawSurfaceStub,
        mut outer: *mut ::libc::c_void,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CreateCalls_13)).postfix_inc();
        if !(desc).is_null() {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CreateDescSize_18)) =
                ((*desc).dwSize as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CreateDescFlags_14)) =
                ((*desc).dwFlags as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CreateDescCaps_15)) =
                ((*desc).ddsCaps.dwCaps as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CreateDescHeight_16)) =
                ((*desc).dwHeight as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CreateDescWidth_17)) =
                ((*desc).dwWidth as u32);
        }
        if !(surface).is_null() {
            (*surface) = (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSurface_6))
                as *mut DirectDrawSurfaceStub);
        }
        return (0);
    }
}
impl SurfaceMonitorClass {
    pub unsafe fn Add_DD_Surface(this: *mut Self, mut surface: *mut DirectDrawSurfaceStub) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut AddCalls_19)).postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if !(!((*this).Surface[(i) as usize]).is_null()) {
                        (*this).Surface[(i) as usize] = surface;
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl SurfaceMonitorClass {
    pub unsafe fn Remove_DD_Surface(this: *mut Self, mut surface: *mut DirectDrawSurfaceStub) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveCalls_20)).postfix_inc();
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if (((*this).Surface[(i) as usize]) == (surface)) {
                        (*this).Surface[(i) as usize] = std::ptr::null_mut();
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
impl SurfaceMonitorClass {
    pub unsafe fn Got_Surface_Already(
        this: *mut Self,
        mut surface: *mut DirectDrawSurfaceStub,
    ) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if (((*this).Surface[(i) as usize]) == (surface)) {
                        return (1);
                    }
                }
                i.postfix_inc();
            }
        }
        return (0);
    }
}
impl SurfaceMonitorClass {
    pub unsafe fn Restore_Surfaces(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RestoreCalls_21)).postfix_inc();
    }
}
impl SurfaceMonitorClass {
    pub unsafe fn Set_Surface_Focus(this: *mut Self, mut in_focus: i32) {
        (*this).InFocus = in_focus;
    }
}
impl SurfaceMonitorClass {
    pub unsafe fn Release(this: *mut Self) {}
}
impl BufferClass {}
impl BufferClass {}
impl DestructibleUnsafe for BufferClass {
    unsafe fn destroy(this: *mut Self) {
        if ((*this).Allocated != 0) {
            {
                let __p = ((*this).Buffer as *mut u8);
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u8>(),
                    )))
                }
            };
        }
    }
}
pub unsafe fn Block_Mouse_38(mut buffer: *mut GraphicBufferClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BlockCalls_36)).postfix_inc();
}
pub unsafe fn Unblock_Mouse_39(mut buffer: *mut GraphicBufferClass) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnblockCalls_37)).postfix_inc();
}
pub unsafe fn CNC_GBUFFER_W32_TD_Reset_40() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubLockResult_8)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubUnlockResult_9)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubBltResult_10)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSurfacePtr_11)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubPitchValue_12)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CreateCalls_13)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CreateDescFlags_14)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CreateDescCaps_15)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CreateDescHeight_16)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CreateDescWidth_17)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CreateDescSize_18)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AddCalls_19)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveCalls_20)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RestoreCalls_21)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SurfaceLockCalls_22)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SurfaceUnlockCalls_23)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BltCalls_24)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BltFlags_25)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestLeft_26)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestTop_27)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestRight_28)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestBottom_29)) = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestBottom_29))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestRight_28))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestTop_27))
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcLeft_30)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcTop_31)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcRight_32)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcBottom_33)) = 0;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcBottom_33))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcRight_32))
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcTop_31))
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ReleaseCalls_34)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut AttachSurfaceCalls_35)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BlockCalls_36)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut UnblockCalls_37)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteSurface_1)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Gbuffer_Focus_Loss_Function_3)) = None;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameInFocus_4)) = true;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_5)) = std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut DirectDrawObject_0)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubDD_7))
            as *mut DirectDrawStub);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (20)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_2)).Surface
                    [(i) as usize] = std::ptr::null_mut();
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CNC_GBUFFER_W32_TD_SetGameInFocus_41(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameInFocus_4)) = ((value) != (0));
}
pub unsafe fn CNC_GBUFFER_W32_TD_SetLockResult_42(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubLockResult_8)) = value;
}
pub unsafe fn CNC_GBUFFER_W32_TD_SetUnlockResult_43(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubUnlockResult_9)) = value;
}
pub unsafe fn CNC_GBUFFER_W32_TD_SetBltResult_44(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubBltResult_10)) = value;
}
pub unsafe fn CNC_GBUFFER_W32_TD_SetSurfacePtr_45(mut ptr: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubSurfacePtr_11)) = ptr;
}
pub unsafe fn CNC_GBUFFER_W32_TD_SetPitch_46(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubPitchValue_12)) = value;
}
pub unsafe fn CNC_GBUFFER_W32_TD_CreateCalls_47() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CreateCalls_13));
}
pub unsafe fn CNC_GBUFFER_W32_TD_AddCalls_48() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut AddCalls_19));
}
pub unsafe fn CNC_GBUFFER_W32_TD_RemoveCalls_49() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RemoveCalls_20));
}
pub unsafe fn CNC_GBUFFER_W32_TD_RestoreCalls_50() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RestoreCalls_21));
}
pub unsafe fn CNC_GBUFFER_W32_TD_SurfaceLockCalls_51() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SurfaceLockCalls_22));
}
pub unsafe fn CNC_GBUFFER_W32_TD_SurfaceUnlockCalls_52() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SurfaceUnlockCalls_23));
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltCalls_53() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BltCalls_24));
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltFlags_54() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BltFlags_25));
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltDestLeft_55() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestLeft_26));
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltDestTop_56() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestTop_27));
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltDestRight_57() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestRight_28));
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltDestBottom_58() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BltDestBottom_29));
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltSrcLeft_59() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcLeft_30));
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltSrcTop_60() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcTop_31));
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltSrcRight_61() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcRight_32));
}
pub unsafe fn CNC_GBUFFER_W32_TD_BltSrcBottom_62() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BltSrcBottom_33));
}
pub unsafe fn CNC_GBUFFER_W32_TD_ReleaseCalls_63() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ReleaseCalls_34));
}
pub unsafe fn CNC_GBUFFER_W32_TD_AttachSurfaceCalls_64() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut AttachSurfaceCalls_35));
}
pub unsafe fn CNC_GBUFFER_W32_TD_BlockCalls_65() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut BlockCalls_36));
}
pub unsafe fn CNC_GBUFFER_W32_TD_UnblockCalls_66() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut UnblockCalls_37));
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl GraphicViewPortClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut gbuffer: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).Offset).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).XAdd).write(0_i32);
        (&raw mut (*this).XPos).write(0_i32);
        (&raw mut (*this).YPos).write(0_i32);
        (&raw mut (*this).Pitch).write(0_i32);
        (&raw mut (*this).GraphicBuff).write(std::ptr::null_mut());
        (&raw mut (*this).IsDirectDraw).write(0_i32);
        (&raw mut (*this).LockCount).write(0);
        (unsafe { GraphicViewPortClass::Attach(this, gbuffer, x, y, w, h) });
    }
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Offset).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).XAdd).write(0_i32);
        (&raw mut (*this).XPos).write(0_i32);
        (&raw mut (*this).YPos).write(0_i32);
        (&raw mut (*this).Pitch).write(0_i32);
        (&raw mut (*this).GraphicBuff).write(std::ptr::null_mut());
        (&raw mut (*this).IsDirectDraw).write(0_i32);
        (&raw mut (*this).LockCount).write(0_i32);
    }
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32, mut flags: GBC_Enum) {
        (&raw mut (*this).VideoSurfacePtr).write(std::ptr::null_mut());
        (&raw mut (*this).VideoSurfaceDescription).write(<DDSURFACEDESC>::default());
        (unsafe {
            let _w: i32 = w;
            let _h: i32 = h;
            let _size: i32 = ((w) * (h));
            GraphicBufferClass::Init(this, _w, _h, std::ptr::null_mut(), _size, flags)
        });
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut ::libc::c_void,
        mut size: i32,
    ) {
        (&raw mut (*this).VideoSurfacePtr).write(std::ptr::null_mut());
        (&raw mut (*this).VideoSurfaceDescription).write(<DDSURFACEDESC>::default());
        (unsafe { GraphicBufferClass::Init(this, w, h, buffer, size, GBC_Enum_GBC_NONE) });
    }
    pub unsafe fn construct_3(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut ::libc::c_void,
    ) {
        (&raw mut (*this).VideoSurfacePtr).write(std::ptr::null_mut());
        (&raw mut (*this).VideoSurfaceDescription).write(<DDSURFACEDESC>::default());
        (unsafe {
            let _w: i32 = w;
            let _h: i32 = h;
            let _size: i32 = ((w) * (h));
            GraphicBufferClass::Init(this, _w, _h, buffer, _size, GBC_Enum_GBC_NONE)
        });
    }
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).VideoSurfacePtr).write(std::ptr::null_mut());
        (&raw mut (*this).VideoSurfaceDescription).write(<DDSURFACEDESC>::default());
        (*this).GraphicBuff = this;
        (*this).VideoSurfacePtr = std::ptr::null_mut();
        {
            let mut __tmp_0 = {
                ((&mut (*this).VideoSurfaceDescription as *mut DDSURFACEDESC)
                    as *mut ::libc::c_void)
            };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<DDSURFACEDESC>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
}
pub static mut TotalLocks_67: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut AllowHardwareBlitFills_68: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
impl GraphicViewPortClass {}
impl DestructibleUnsafe for GraphicViewPortClass {
    unsafe fn destroy(this: *mut Self) {
        (*this).Offset = 0;
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).XAdd = 0;
        (*this).XPos = 0;
        (*this).YPos = 0;
        (*this).Pitch = 0;
        (*this).IsDirectDraw = 0;
        (*this).LockCount = 0;
        (*this).GraphicBuff = std::ptr::null_mut();
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Attach(
        this: *mut Self,
        mut gbuffer: *mut GraphicBufferClass,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        if ((this) == (unsafe { GraphicViewPortClass::Get_Graphic_Buffer(this) })) {
            return;
        }
        if ((x) < (0)) {
            x = 0;
        }
        if ((x) >= (unsafe { GraphicViewPortClass::Get_Width(&raw mut (*gbuffer)) })) {
            x = ((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*gbuffer)) }) - (1));
        }
        if ((y) < (0)) {
            y = 0;
        }
        if ((y) >= (unsafe { GraphicViewPortClass::Get_Height(&raw mut (*gbuffer)) })) {
            y = ((unsafe { GraphicViewPortClass::Get_Height(&raw mut (*gbuffer)) }) - (1));
        }
        if (((x) + (w)) > (unsafe { GraphicViewPortClass::Get_Width(&raw mut (*gbuffer)) })) {
            w = ((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*gbuffer)) }) - (x));
        }
        if (((y) + (h)) > (unsafe { GraphicViewPortClass::Get_Height(&raw mut (*gbuffer)) })) {
            h = ((unsafe { GraphicViewPortClass::Get_Height(&raw mut (*gbuffer)) }) - (y));
        }
        (*this).Offset = (((unsafe { GraphicViewPortClass::Get_Offset(&raw mut (*gbuffer)) })
            + (((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*gbuffer)) })
                + (unsafe { GraphicViewPortClass::Get_Pitch(&raw mut (*gbuffer)) }))
                * (y)))
            + (x));
        (*this).XPos = x;
        (*this).YPos = y;
        (*this).XAdd = ((unsafe { GraphicViewPortClass::Get_Width(&raw mut (*gbuffer)) }) - (w));
        (*this).Width = w;
        (*this).Height = h;
        (*this).Pitch = (unsafe { GraphicViewPortClass::Get_Pitch(&raw mut (*gbuffer)) });
        (*this).GraphicBuff = gbuffer;
        (*this).IsDirectDraw = (*gbuffer).IsDirectDraw;
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Change(this: *mut Self, mut x: i32, mut y: i32, mut w: i32, mut h: i32) -> i32 {
        if ((this) == (unsafe { GraphicViewPortClass::Get_Graphic_Buffer(this) })) {
            return (0);
        }
        (unsafe {
            let _gbuffer: *mut GraphicBufferClass =
                (unsafe { GraphicViewPortClass::Get_Graphic_Buffer(this) });
            GraphicViewPortClass::Attach(this, _gbuffer, x, y, w, h)
        });
        return (1);
    }
}
impl GraphicBufferClass {
    pub unsafe fn DD_Init(this: *mut Self, mut flags: GBC_Enum) {
        {
            let mut __tmp_1 = {
                ((&mut (*this).VideoSurfaceDescription as *mut DDSURFACEDESC)
                    as *mut ::libc::c_void)
            };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..::std::mem::size_of::<DDSURFACEDESC>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
        (*this).VideoSurfaceDescription.dwSize = (::std::mem::size_of::<DDSURFACEDESC>() as u64);
        (*this).VideoSurfaceDescription.dwFlags = 1_u64;
        (*this).VideoSurfaceDescription.ddsCaps.dwCaps = 512_u64;
        if !(((flags as i32) & (GBC_Enum_GBC_VISIBLE as i32)) != 0) {
            (*this).VideoSurfaceDescription.ddsCaps.dwCaps = 64_u64;
            (*this).VideoSurfaceDescription.dwFlags |= (((2_i64) | (4_i64)) as u64);
            (*this).VideoSurfaceDescription.dwHeight = ((*this).Height as u64);
            (*this).VideoSurfaceDescription.dwWidth = ((*this).Width as u64);
        }
        if (((*this).Width) == (320)) {
            (*this).VideoSurfaceDescription.ddsCaps.dwCaps |= 2097152_u64;
        }
        (unsafe {
            let _desc: *mut DDSURFACEDESC =
                (&mut (*this).VideoSurfaceDescription as *mut DDSURFACEDESC);
            let _surface: *mut *mut DirectDrawSurfaceStub =
                (&mut (*this).VideoSurfacePtr as *mut *mut DirectDrawSurfaceStub);
            DirectDrawStub::CreateSurface(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DirectDrawObject_0))),
                _desc,
                _surface,
                std::ptr::null_mut(),
            )
        });
        (unsafe {
            SurfaceMonitorClass::Add_DD_Surface(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_2)),
                (*this).VideoSurfacePtr,
            )
        });
        if (((GBC_Enum_GBC_VISIBLE as i32) & (flags as i32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteSurface_1)) =
                (*this).VideoSurfacePtr;
        }
        (*this).Allocated = 0;
        (*this).IsDirectDraw = 1;
        (*this).Offset = (Default::default() as i32);
        (*this).LockCount = 0;
    }
}
impl GraphicBufferClass {
    pub unsafe fn Attach_DD_Surface(this: *mut Self, mut attach_buffer: *mut GraphicBufferClass) {
        (unsafe {
            DirectDrawSurfaceStub::AddAttachedSurface(
                &raw mut (*(*this).VideoSurfacePtr),
                (unsafe { GraphicBufferClass::Get_DD_Surface(&raw mut (*attach_buffer)) }),
            )
        });
    }
}
impl GraphicBufferClass {
    pub unsafe fn Init(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut ::libc::c_void,
        mut size: i32,
        mut flags: GBC_Enum,
    ) {
        (*this).Size = size;
        (*this).Width = w;
        (*this).Height = h;
        if (((flags as i32) & ((GBC_Enum_GBC_VIDEOMEM as i32) | (GBC_Enum_GBC_VISIBLE as i32)))
            != 0)
        {
            (unsafe { GraphicBufferClass::DD_Init(this, flags) });
        } else {
            if !(buffer).is_null() {
                (*this).Buffer = ((buffer as *mut u8) as *mut ::libc::c_void);
                (*this).Allocated = 0;
            } else {
                if !((*this).Size != 0) {
                    (*this).Size = ((w) * (h));
                }
                (*this).Buffer = (Box::leak(
                    (0..((*this).Size as usize))
                        .map(|_| 0_u8)
                        .collect::<Box<[u8]>>(),
                ) as *mut ::libc::c_void);
                (*this).Allocated = 1;
            }
            (*this).Offset = ((*this).Buffer as i32).clone();
            (*this).IsDirectDraw = 0;
        }
        (*this).Pitch = 0;
        (*this).XAdd = 0;
        (*this).XPos = 0;
        (*this).YPos = 0;
        (*this).GraphicBuff = this;
    }
}
impl GraphicBufferClass {
    pub unsafe fn Un_Init(this: *mut Self) {
        if ((*this).IsDirectDraw != 0) {
            if !((*this).VideoSurfacePtr).is_null() {
                'loop_: while ((*this).LockCount != 0) {
                    if ((unsafe {
                        DirectDrawSurfaceStub::Unlock(
                            &raw mut (*(*this).VideoSurfacePtr),
                            std::ptr::null_mut(),
                        )
                    }) == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((450) as u32))
                        as i32))
                    {
                        if !(*std::cell::LazyCell::force_mut(
                            &mut *&raw mut Gbuffer_Focus_Loss_Function_3,
                        ))
                        .is_none()
                        {
                            (unsafe {
                                (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Gbuffer_Focus_Loss_Function_3,
                                ))
                                .unwrap()()
                            });
                        }
                        (unsafe {
                            SurfaceMonitorClass::Restore_Surfaces(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut AllSurfaces_2,
                                )),
                            )
                        });
                    }
                }
                (unsafe {
                    SurfaceMonitorClass::Remove_DD_Surface(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut AllSurfaces_2)),
                        (*this).VideoSurfacePtr,
                    )
                });
                (unsafe { DirectDrawSurfaceStub::Release(&raw mut (*(*this).VideoSurfacePtr)) });
                (*this).VideoSurfacePtr = std::ptr::null_mut();
            }
        }
    }
}
impl GraphicBufferClass {}
impl GraphicBufferClass {}
impl GraphicBufferClass {}
impl DestructibleUnsafe for GraphicBufferClass {
    unsafe fn destroy(this: *mut Self) {
        (unsafe { GraphicBufferClass::Un_Init(this) });
    }
}
pub unsafe fn Set_Logic_Page_69(mut ptr: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    let mut old: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_5));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_5)) = ptr;
    return (old);
}
pub unsafe fn Set_Logic_Page_70(ptr: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    let mut old: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_5));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_5)) = (ptr);
    return (old);
}
impl GraphicBufferClass {
    pub unsafe fn Lock(this: *mut Self) -> i32 {
        let mut result: i32 = 0_i32;
        let mut restore_attempts: i32 = 0;
        if !((*this).IsDirectDraw != 0) {
            return (1);
        }
        if !(!((*this).VideoSurfacePtr).is_null()) {
            return (0);
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut GameInFocus_4)) {
            return (0);
        }
        (unsafe { Block_Mouse_38(this) });
        if ((*this).LockCount != 0) {
            (*this).LockCount.postfix_inc();
            (unsafe { Unblock_Mouse_39(this) });
            return (1);
        }
        if !((*this).VideoSurfacePtr).is_null() {
            'loop_: while (!((*this).LockCount != 0)) && ((restore_attempts) < (2)) {
                result = (unsafe {
                    let _desc: *mut DDSURFACEDESC =
                        (&mut ((*this).VideoSurfaceDescription) as *mut DDSURFACEDESC);
                    DirectDrawSurfaceStub::Lock(
                        &raw mut (*(*this).VideoSurfacePtr),
                        std::ptr::null_mut(),
                        _desc,
                        1_u64,
                        std::ptr::null_mut(),
                    )
                });
                'switch: {
                    match { result } {
                        __v if __v == 0 => {
                            (*this).Offset =
                                (((*this).VideoSurfaceDescription.lpSurface as u32) as i32);
                            (*this).Pitch = ((*this).VideoSurfaceDescription.lPitch as i32);
                            (*this).Pitch -= (*this).Width;
                            (*this).LockCount.postfix_inc();
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut TotalLocks_67))
                                .postfix_inc();
                            (unsafe { Unblock_Mouse_39(this) });
                            return (1);
                        }
                        __v if __v
                            == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((450) as u32))
                                as i32) =>
                        {
                            if !(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Gbuffer_Focus_Loss_Function_3,
                            ))
                            .is_none()
                            {
                                (unsafe {
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Gbuffer_Focus_Loss_Function_3,
                                    ))
                                    .unwrap()()
                                });
                            }
                            (unsafe {
                                SurfaceMonitorClass::Restore_Surfaces(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut AllSurfaces_2,
                                    )),
                                )
                            });
                            restore_attempts.postfix_inc();
                            break 'switch;
                        }
                        _ => {
                            (unsafe { Unblock_Mouse_39(this) });
                            return (0);
                        }
                    }
                };
            }
        }
        (unsafe { Unblock_Mouse_39(this) });
        return (0);
    }
}
impl GraphicBufferClass {
    pub unsafe fn Unlock(this: *mut Self) -> i32 {
        if !(((*this).LockCount != 0) && ((*this).IsDirectDraw != 0)) {
            return (1);
        }
        if (((*this).LockCount) == (1)) && (!((*this).VideoSurfacePtr).is_null()) {
            (unsafe { Block_Mouse_38(this) });
            if ((unsafe {
                DirectDrawSurfaceStub::Unlock(
                    &raw mut (*(*this).VideoSurfacePtr),
                    std::ptr::null_mut(),
                )
            }) != (0))
            {
                (unsafe { Unblock_Mouse_39(this) });
                return (0);
            } else {
                (*this).Offset = (Default::default() as i32);
                (*this).LockCount.postfix_dec();
                (unsafe { Unblock_Mouse_39(this) });
                return (1);
            }
        }
        (*this).LockCount.postfix_dec();
        return (1);
    }
}
impl GraphicViewPortClass {
    pub unsafe fn DD_Linear_Blit_To_Linear(
        this: *mut Self,
        dest: *mut GraphicViewPortClass,
        mut source_x: i32,
        mut source_y: i32,
        mut dest_x: i32,
        mut dest_y: i32,
        mut width: i32,
        mut height: i32,
        mut mask: i32,
    ) -> i32 {
        let mut source_rectangle: tagRECT = unsafe { std::mem::zeroed::<tagRECT>() };
        let mut dest_rectangle: tagRECT = unsafe { std::mem::zeroed::<tagRECT>() };
        let mut key_source: i32 = 0;
        if (mask != 0) {
            key_source = 32768_i32;
        }
        source_rectangle.left = (source_x as i64);
        source_rectangle.top = (source_y as i64);
        source_rectangle.right = (((source_x) + (width)) as i64);
        source_rectangle.bottom = (((source_y) + (height)) as i64);
        dest_rectangle.left = (dest_x as i64);
        dest_rectangle.top = (dest_y as i64);
        dest_rectangle.right = (((dest_x) + (width)) as i64);
        dest_rectangle.bottom = (((dest_y) + (height)) as i64);
        return (unsafe {
            let _src_surface: *mut DirectDrawSurfaceStub =
                (unsafe { GraphicBufferClass::Get_DD_Surface(&raw mut (*(*this).GraphicBuff)) });
            DirectDrawSurfaceStub::Blt(
                &raw mut (*(unsafe {
                    GraphicBufferClass::Get_DD_Surface(&raw mut (*(*dest).GraphicBuff))
                })),
                (&mut dest_rectangle as *mut tagRECT),
                _src_surface,
                (&mut source_rectangle as *mut tagRECT),
                ((((key_source as i64) | (16777216_i64)) | (512_i64)) as u64),
                std::ptr::null_mut(),
            )
        });
    }
}
impl CopyAssignableUnsafe for BufferClass {
    unsafe fn copy_assign(this: *mut Self, _: *const Self) -> *mut Self {
        unreachable!("BufferClass::copy_assign is never defined")
    }
}
impl CopyConstructibleUnsafe for BufferClass {
    unsafe fn copy_constructor(this: *mut Self, _: *const Self) {
        unreachable!("BufferClass::copy_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StubSurface_6);
    std::cell::LazyCell::force(&*&raw const StubDD_7);
    std::cell::LazyCell::force(&*&raw const StubLockResult_8);
    std::cell::LazyCell::force(&*&raw const StubUnlockResult_9);
    std::cell::LazyCell::force(&*&raw const StubBltResult_10);
    std::cell::LazyCell::force(&*&raw const StubSurfacePtr_11);
    std::cell::LazyCell::force(&*&raw const StubPitchValue_12);
    std::cell::LazyCell::force(&*&raw const CreateCalls_13);
    std::cell::LazyCell::force(&*&raw const CreateDescFlags_14);
    std::cell::LazyCell::force(&*&raw const CreateDescCaps_15);
    std::cell::LazyCell::force(&*&raw const CreateDescHeight_16);
    std::cell::LazyCell::force(&*&raw const CreateDescWidth_17);
    std::cell::LazyCell::force(&*&raw const CreateDescSize_18);
    std::cell::LazyCell::force(&*&raw const AddCalls_19);
    std::cell::LazyCell::force(&*&raw const RemoveCalls_20);
    std::cell::LazyCell::force(&*&raw const RestoreCalls_21);
    std::cell::LazyCell::force(&*&raw const SurfaceLockCalls_22);
    std::cell::LazyCell::force(&*&raw const SurfaceUnlockCalls_23);
    std::cell::LazyCell::force(&*&raw const BltCalls_24);
    std::cell::LazyCell::force(&*&raw const BltFlags_25);
    std::cell::LazyCell::force(&*&raw const BltDestLeft_26);
    std::cell::LazyCell::force(&*&raw const BltDestTop_27);
    std::cell::LazyCell::force(&*&raw const BltDestRight_28);
    std::cell::LazyCell::force(&*&raw const BltDestBottom_29);
    std::cell::LazyCell::force(&*&raw const BltSrcLeft_30);
    std::cell::LazyCell::force(&*&raw const BltSrcTop_31);
    std::cell::LazyCell::force(&*&raw const BltSrcRight_32);
    std::cell::LazyCell::force(&*&raw const BltSrcBottom_33);
    std::cell::LazyCell::force(&*&raw const ReleaseCalls_34);
    std::cell::LazyCell::force(&*&raw const AttachSurfaceCalls_35);
    std::cell::LazyCell::force(&*&raw const BlockCalls_36);
    std::cell::LazyCell::force(&*&raw const UnblockCalls_37);
    std::cell::LazyCell::force(&*&raw const DirectDrawObject_0);
    std::cell::LazyCell::force(&*&raw const PaletteSurface_1);
    std::cell::LazyCell::force(&*&raw const Gbuffer_Focus_Loss_Function_3);
    std::cell::LazyCell::force(&*&raw const GameInFocus_4);
    std::cell::LazyCell::force(&*&raw const LogicPage_5);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_2);
    std::cell::LazyCell::force(&*&raw const TotalLocks_67);
    std::cell::LazyCell::force(&*&raw const AllowHardwareBlitFills_68);
}

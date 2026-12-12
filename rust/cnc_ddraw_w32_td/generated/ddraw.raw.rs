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
pub struct DDCAPS {
    pub dwSize: u64,
    pub dwCaps: u64,
    pub dwVidMemFree: u64,
    pub dwSVBCaps: u64,
    pub dwVSBCaps: u64,
    pub dwSSBCaps: u64,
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
pub struct PALETTEENTRY {
    pub peRed: u8,
    pub peGreen: u8,
    pub peBlue: u8,
    pub peFlags: u8,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DirectDrawSurfaceStub {
    pub StubId: i32,
}
impl DefaultConstructibleUnsafe for DirectDrawSurfaceStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).StubId).write(0_i32);
        (*this).StubId = 11;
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
pub struct DirectDrawPaletteStub {
    pub StubId: i32,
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
pub type GBC_Enum = u32;
pub const GBC_Enum_GBC_NONE: GBC_Enum = 0;
pub const GBC_Enum_GBC_VIDEOMEM: GBC_Enum = 1;
pub const GBC_Enum_GBC_VISIBLE: GBC_Enum = 2;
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
    pub Buffer: *mut u8,
    pub Size: i32,
    pub Width: i32,
    pub Height: i32,
    pub Allocated: i32,
}
impl GraphicBufferClass {
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return ((*this).Height);
    }
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).Size).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Allocated).write(0_i32);
        (*this).Buffer = std::ptr::null_mut();
        (*this).Size = 0;
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).Allocated = 0;
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
    pub Surface: [*mut DirectDrawSurfaceStub; 20],
    pub InFocus: i32,
}
pub static mut GetCapsResult_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubCaps_2: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut StubVidMemFree_3: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut WaitResult_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut RestoreResult_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BltStatusBusyCalls_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BltStatusCalls_7: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BltStatusLost_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut BlitSmear_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MessageBoxCalls_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut MbText_11: std::cell::LazyCell<[libc::c_char; 512]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 512] });
pub static mut MbCaption_12: std::cell::LazyCell<[libc::c_char; 128]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 128] });
pub static mut MbType_13: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut RestoreDisplayModeCalls_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ReleaseCalls_15: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GetCapsCalls_16: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WaitCalls_17: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut WaitFlags_18: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut SetPaletteCalls_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SetEntriesCalls_20: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LastEntries_21: std::cell::LazyCell<[PALETTEENTRY; 256]> =
    std::cell::LazyCell::new(|| unsafe { [<PALETTEENTRY>::default(); 256] });
pub static mut LastSetEntriesFlags_22: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut LastSetEntriesStart_23: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut LastSetEntriesCount_24: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut ScreenWidth_25: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 640 });
pub static mut CurrentPalette_0: std::cell::LazyCell<[u8; 768]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 768] });
impl DirectDrawSurfaceStub {
    pub unsafe fn Restore(this: *mut Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut RestoreResult_5)) as i32);
    }
}
impl DirectDrawSurfaceStub {
    pub unsafe fn Release(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ReleaseCalls_15)).postfix_inc();
    }
}
impl DirectDrawSurfaceStub {
    pub unsafe fn SetPalette(this: *mut Self, mut palette: *mut ::libc::c_void) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SetPaletteCalls_19)).postfix_inc();
        return (0);
    }
}
impl DirectDrawSurfaceStub {
    pub unsafe fn GetBltStatus(this: *mut Self, mut flags: u64) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut BltStatusCalls_7)).postfix_inc();
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BltStatusCalls_7))
            <= (*std::cell::LazyCell::force_mut(&mut *&raw mut BltStatusBusyCalls_6)))
        {
            return (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((540) as u32)) as i32);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BltStatusLost_8)) != 0) {
            return (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((450) as u32)) as i32);
        }
        return (0);
    }
}
impl DirectDrawPaletteStub {
    pub unsafe fn SetEntries(
        this: *mut Self,
        mut flags: u64,
        mut start: u64,
        mut count: u64,
        mut entries: *mut PALETTEENTRY,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SetEntriesCalls_20)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastSetEntriesFlags_22)) = (flags as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastSetEntriesStart_23)) = (start as u32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LastSetEntriesCount_24)) = (count as u32);
        if !(entries).is_null() {
            {
                let mut __tmp_0 = { (entries as *const ::libc::c_void) };
                if ::std::mem::size_of::<[PALETTEENTRY; 256]>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_0,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastEntries_21))
                            .as_mut_ptr() as *mut ::libc::c_void),
                        ::std::mem::size_of::<[PALETTEENTRY; 256]>(),
                    )
                }
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastEntries_21)).as_mut_ptr()
                    as *mut ::libc::c_void)
            };
        }
        return (0);
    }
}
impl DirectDrawStub {
    pub unsafe fn RestoreDisplayMode(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RestoreDisplayModeCalls_14)).postfix_inc();
        return (0);
    }
}
impl DirectDrawStub {
    pub unsafe fn Release(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ReleaseCalls_15)).postfix_inc();
        return (0);
    }
}
impl DirectDrawStub {
    pub unsafe fn GetCaps(
        this: *mut Self,
        mut caps: *mut DDCAPS,
        mut emulated: *mut DDCAPS,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut GetCapsCalls_16)).postfix_inc();
        if !(caps).is_null() {
            (*caps).dwCaps = ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubCaps_2)) as u64);
            (*caps).dwVidMemFree =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubVidMemFree_3)) as u64);
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut GetCapsResult_1)) as i32);
    }
}
impl DirectDrawStub {
    pub unsafe fn WaitForVerticalBlank(
        this: *mut Self,
        mut flags: u64,
        mut event: *mut ::libc::c_void,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WaitCalls_17)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut WaitFlags_18)) = (flags as u32);
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut WaitResult_4)) as i32);
    }
}
pub unsafe fn MessageBox_26(
    mut hwnd: *mut ::libc::c_void,
    mut text: *const libc::c_char,
    mut caption: *const libc::c_char,
    mut type_: u32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MessageBoxCalls_10)).postfix_inc();
    (unsafe {
        let ___dest: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MbText_11)).as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize);
        strncpy_27(
            ___dest,
            if !(text).is_null() {
                text
            } else {
                c"".as_ptr()
            },
            ___n,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MbText_11))
        [((::std::mem::size_of::<[libc::c_char; 512]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as libc::c_char);
    (unsafe {
        let ___dest: *mut libc::c_char =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MbCaption_12)).as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize);
        strncpy_27(
            ___dest,
            if !(caption).is_null() {
                caption
            } else {
                c"".as_ptr()
            },
            ___n,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MbCaption_12))
        [((::std::mem::size_of::<[libc::c_char; 128]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MbType_13)) = type_;
    return (1);
}
impl DestructibleUnsafe for GraphicBufferClass {
    unsafe fn destroy(this: *mut Self) {
        if ((*this).Allocated != 0) {
            {
                let __p = (*this).Buffer;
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
impl GraphicBufferClass {
    pub unsafe fn Init(
        this: *mut Self,
        mut w: i32,
        mut h: i32,
        mut buffer: *mut ::libc::c_void,
        mut size: i32,
        mut flags: GBC_Enum,
    ) {
        (*this).Width = w;
        (*this).Height = h;
        (*this).Size = size;
        if !(buffer).is_null() {
            (*this).Buffer = (buffer as *mut u8);
            (*this).Allocated = 0;
        } else {
            if !((*this).Size != 0) {
                (*this).Size = ((w) * (h));
            }
            (*this).Buffer = Box::leak(
                (0..((*this).Size as usize))
                    .map(|_| 0_u8)
                    .collect::<Box<[u8]>>(),
            );
            (*this).Allocated = 1;
        }
    }
}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        if !((*this).Buffer).is_null() {
            {
                let mut __tmp_1 = { ((*this).Buffer as *mut ::libc::c_void) };
                let byte_0 = __tmp_1 as *mut u8;
                for offset in 0..((*this).Size as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_1
            };
        }
    }
}
impl GraphicBufferClass {
    pub unsafe fn Put_Pixel(this: *mut Self, mut x: i32, mut y: i32, mut color: u8) {
        if ((((!((*this).Buffer).is_null()) && ((x) >= (0))) && ((y) >= (0)))
            && ((x) < ((*this).Width)))
            && ((y) < ((*this).Height))
        {
            (*(*this)
                .Buffer
                .offset((((y) * ((*this).Width)) + (x)) as isize)) = color;
        }
    }
}
impl GraphicBufferClass {
    pub unsafe fn Get_Pixel(this: *mut Self, mut x: i32, mut y: i32) -> i32 {
        if ((((!(!((*this).Buffer).is_null())) || ((x) < (0))) || ((y) < (0)))
            || ((x) >= ((*this).Width)))
            || ((y) >= ((*this).Height))
        {
            return (0);
        }
        return ((*(*this)
            .Buffer
            .offset((((y) * ((*this).Width)) + (x)) as isize)) as i32);
    }
}
impl GraphicBufferClass {
    pub unsafe fn Blit(
        this: *mut Self,
        dest: *mut GraphicBufferClass,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut w: i32,
        mut h: i32,
    ) -> i32 {
        if (!(!((*this).Buffer).is_null())) || (!(!((*dest).Buffer).is_null())) {
            return (0);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut BlitSmear_9)) != 0) {
            {
                let mut row: i32 = 0;
                'loop_: while ((row) < (h)) {
                    'for_body: {
                        let mut srow: *mut u8 = (*this)
                            .Buffer
                            .offset((((sy) + (row)) * ((*this).Width)) as isize)
                            .offset((sx) as isize);
                        let mut drow: *mut u8 = (*dest)
                            .Buffer
                            .offset((((dy) + (row)) * ((*dest).Width)) as isize)
                            .offset((dx) as isize);
                        {
                            let mut col: i32 = 0;
                            'loop_: while ((col) < (w)) {
                                'for_body: {
                                    (*drow.offset((col) as isize)) = (*srow.offset((col) as isize));
                                }
                                col.postfix_inc();
                            }
                        }
                    }
                    row.postfix_inc();
                }
            }
        } else {
            let mut tmp: *mut u8 = Box::leak(
                (0..(((w) * (h)) as usize))
                    .map(|_| 0_u8)
                    .collect::<Box<[u8]>>(),
            )
            .as_mut_ptr();
            {
                let mut row: i32 = 0;
                'loop_: while ((row) < (h)) {
                    'for_body: {
                        {
                            let mut __tmp_2 =
                                { (tmp.offset(((row) * (w)) as isize) as *mut ::libc::c_void) };
                            let mut __tmp_3 = {
                                ((*this)
                                    .Buffer
                                    .offset((((sy) + (row)) * ((*this).Width)) as isize)
                                    .offset((sx) as isize)
                                    as *const ::libc::c_void)
                            };
                            let mut __tmp_4 = { (w as usize) };
                            if __tmp_4 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_3, __tmp_2, __tmp_4)
                            }
                            __tmp_2
                        };
                    }
                    row.postfix_inc();
                }
            }
            {
                let mut row: i32 = 0;
                'loop_: while ((row) < (h)) {
                    'for_body: {
                        {
                            let mut __tmp_5 = {
                                ((*dest)
                                    .Buffer
                                    .offset((((dy) + (row)) * ((*dest).Width)) as isize)
                                    .offset((dx) as isize)
                                    as *mut ::libc::c_void)
                            };
                            let mut __tmp_6 =
                                { (tmp.offset(((row) * (w)) as isize) as *const ::libc::c_void) };
                            let mut __tmp_7 = { (w as usize) };
                            if __tmp_7 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_6, __tmp_5, __tmp_7)
                            }
                            __tmp_5
                        };
                    }
                    row.postfix_inc();
                }
            }
            {
                let __p = tmp;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u8>(),
                    )))
                }
            };
        }
        return (0);
    }
}
pub static mut StubDDInstance_28: std::cell::LazyCell<DirectDrawStub> =
    std::cell::LazyCell::new(|| unsafe { <DirectDrawStub>::default() });
pub unsafe fn CNC_DDRAW_W32_TD_Reset_29() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GetCapsResult_1)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubCaps_2)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVidMemFree_3)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WaitResult_4)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RestoreResult_5)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BltStatusBusyCalls_6)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BltStatusCalls_7)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BltStatusLost_8)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitSmear_9)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MessageBoxCalls_10)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MbText_11))[(0) as usize] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MbCaption_12))[(0) as usize] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MbType_13)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RestoreDisplayModeCalls_14)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ReleaseCalls_15)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GetCapsCalls_16)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WaitCalls_17)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WaitFlags_18)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetPaletteCalls_19)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetEntriesCalls_20)) = 0;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastEntries_21)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[PALETTEENTRY; 256]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastEntries_21)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastSetEntriesFlags_22)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastSetEntriesStart_23)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastSetEntriesCount_24)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_25)) = 640;
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_0))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[u8; 768]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_0)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
}
pub unsafe fn CNC_DDRAW_W32_TD_NewSurface_30() -> *mut DirectDrawSurfaceStub {
    return ({
        let __p: *mut DirectDrawSurfaceStub =
            Box::leak(Box::new(<DirectDrawSurfaceStub>::zero_init()));
        DefaultConstructibleUnsafe::default_constructor(__p);
        __p
    });
}
pub unsafe fn CNC_DDRAW_W32_TD_GetDD_31() -> *mut DirectDrawStub {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut StubDDInstance_28))
        as *mut DirectDrawStub);
}
pub unsafe fn CNC_DDRAW_W32_TD_SetGetCapsResult_32(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GetCapsResult_1)) = value;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetCaps_33(mut caps: u32, mut vid_mem_free: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubCaps_2)) = caps;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubVidMemFree_3)) = vid_mem_free;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetWaitResult_34(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WaitResult_4)) = value;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetRestoreResult_35(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RestoreResult_5)) = value;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetBltStatusBusy_36(mut calls: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BltStatusBusyCalls_6)) = calls;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BltStatusCalls_7)) = 0;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetBltStatusLost_37(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BltStatusLost_8)) = value;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetBlitSmear_38(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut BlitSmear_9)) = value;
}
pub unsafe fn CNC_DDRAW_W32_TD_SetScreenWidth_39(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_25)) = value;
}
pub unsafe fn CNC_DDRAW_W32_TD_MessageBoxCalls_40() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MessageBoxCalls_10));
}
pub unsafe fn CNC_DDRAW_W32_TD_MessageBoxLastText_41(mut buf: *mut libc::c_char, mut cap: i32) {
    (unsafe {
        strncpy_27(
            buf,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MbText_11)).as_mut_ptr()).cast_const(),
            (((cap) - (1)) as usize),
        )
    });
    (*buf.offset(((cap) - (1)) as isize)) = ('\0' as libc::c_char);
}
pub unsafe fn CNC_DDRAW_W32_TD_MessageBoxLastCaption_42(mut buf: *mut libc::c_char, mut cap: i32) {
    (unsafe {
        strncpy_27(
            buf,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut MbCaption_12)).as_mut_ptr())
                .cast_const(),
            (((cap) - (1)) as usize),
        )
    });
    (*buf.offset(((cap) - (1)) as isize)) = ('\0' as libc::c_char);
}
pub unsafe fn CNC_DDRAW_W32_TD_MessageBoxLastType_43() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut MbType_13));
}
pub unsafe fn CNC_DDRAW_W32_TD_RestoreDisplayModeCalls_44() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RestoreDisplayModeCalls_14));
}
pub unsafe fn CNC_DDRAW_W32_TD_ReleaseCalls_45() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut ReleaseCalls_15));
}
pub unsafe fn CNC_DDRAW_W32_TD_GetCapsCalls_46() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut GetCapsCalls_16));
}
pub unsafe fn CNC_DDRAW_W32_TD_WaitCalls_47() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut WaitCalls_17));
}
pub unsafe fn CNC_DDRAW_W32_TD_WaitFlags_48() -> u32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut WaitFlags_18));
}
pub unsafe fn CNC_DDRAW_W32_TD_SetPaletteCalls_49() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetPaletteCalls_19));
}
pub unsafe fn CNC_DDRAW_W32_TD_SetEntriesCalls_50() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetEntriesCalls_20));
}
pub unsafe fn CNC_DDRAW_W32_TD_SetEntriesLast_51(mut out: *mut PALETTEENTRY) {
    {
        let mut __tmp_8 = { (out as *mut ::libc::c_void) };
        if ::std::mem::size_of::<[PALETTEENTRY; 256]>() != 0 {
            ::std::ptr::copy_nonoverlapping(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastEntries_21)).as_mut_ptr()
                    as *const ::libc::c_void),
                __tmp_8,
                ::std::mem::size_of::<[PALETTEENTRY; 256]>(),
            )
        }
        __tmp_8
    };
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl DefaultConstructibleUnsafe for SurfaceMonitorClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SurfacesRestored).write(0_i32);
        (&raw mut (*this).Surface).write([std::ptr::null_mut(); 20]);
        (&raw mut (*this).InFocus).write(0_i32);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    (*this).Surface[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
        (*this).InFocus = 0;
        (*this).SurfacesRestored = 0;
    }
}
pub static mut DirectDrawObject_52: std::cell::LazyCell<*mut DirectDrawStub> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut DirectDraw2Interface_53: std::cell::LazyCell<*mut DirectDrawStub> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut MainWindow_54: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut PaletteEntries_55: std::cell::LazyCell<[PALETTEENTRY; 256]> =
    std::cell::LazyCell::new(|| unsafe { [<PALETTEENTRY>::default(); 256] });
pub static mut PalettePtr_56: std::cell::LazyCell<*mut DirectDrawPaletteStub> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut FirstPaletteSet_57: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PaletteSurface_58: std::cell::LazyCell<*mut DirectDrawSurfaceStub> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut AllSurfaces_59: std::cell::LazyCell<SurfaceMonitorClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SurfaceMonitorClass = <SurfaceMonitorClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CanVblankSync_60: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut SystemToVideoBlits_61: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut VideoToSystemBlits_62: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SystemToSystemBlits_63: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut OverlappedVideoBlits_64: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut Misc_Focus_Loss_Function_65: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub static mut Misc_Focus_Restore_Function_66: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn Process_DD_Result_67(mut result: i32, mut display_ok_msg: i32) {
    'switch: {
        match { result } {
            __v if __v == 0 => {
                if (display_ok_msg != 0) {
                    (unsafe {
                        MessageBox_26(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                            c"Direct Draw request went ok.".as_ptr(),
                            c"Note".as_ptr(),
                            (((48) | (0)) as u32),
                        )
                    });
                }
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((5) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"This object is already initialized ".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((574) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Return if a clipper object is attached to the source surface passed into a BltFast call." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((10) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"This surface can not be attached to the requested surface.\t".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((20) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"This surface can not be detached from the requested surface.\t".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((585) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Windows can not create any more DCs".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((583) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Can\'t duplicate primary & 3D surfaces, or surfaces that are implicitly created." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((435) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Unable to lock surface because no driver exists which can supply a pointer to the surface." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((567) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"An attempt was made to set a cliplist for a clipper object that is already monitoring an hwnd." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((400) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"No src color key specified for this operation.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((40) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Support is currently not available.\t".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((562) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"A DirectDraw object representing this driver has already been created for this process.\t" .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((55) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"An exception was encountered while performing the requested operation.\t"
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((581) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"An attempt was made to set the cooperative level when it was already set to exclusive." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v == (-2147467259_i32) => {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Generic failure.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((90) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Height of rectangle provided is not a multiple of reqd alignment."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((571) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"The CooperativeLevel HWND has already been set. It can not be reset while the process has surfaces or palettes created." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((570) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"HWND used by DirectDraw CooperativeLevel has been subclassed, this prevents DirectDraw from restoring state." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((588) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"This surface can not be restored because it is an implicitly created surface." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((95) as u32)) as i32) => {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Unable to match primary surface creation request with existing primary surface." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((100) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"One or more of the caps bits passed to the callback are incorrect."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((110) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"DirectDraw does not support the provided cliplist.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((561) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"The GUID passed to DirectDrawCreate is not a valid DirectDraw driver identifier." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((120) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"DirectDraw does not support the requested mode.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((130) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"DirectDraw received a pointer that was an invalid DIRECTDRAW object."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v == (-2147024809_i32) => {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"One or more of the parameters passed to the function are incorrect."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((145) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"The pixel format was invalid as specified.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((579) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Returned when the position of the overlay on the destination is no longer legal for that destination." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((150) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Rectangle provided was invalid.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((592) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"The requested action could not be performed because the surface was of the wrong type." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((160) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Operation could not be carried out because one or more surfaces are locked." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((170) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"There is no 3D present.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((180) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Operation could not be carried out because there is no alpha accleration hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((575) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"No blter hardware present.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((205) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"No cliplist available.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((568) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"No clipper object attached to surface object.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((210) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Operation could not be carried out because there is no color conversion hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((215) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Surface doesn\'t currently have a color key".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((220) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Operation could not be carried out because there is no hardware support of the destination color key." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((212) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Create function called without DirectDraw object method SetCooperativeLevel being called." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((586) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"No DC was ever created for this surface.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((576) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"No DirectDraw ROP hardware.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((563) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"A hardware-only DirectDraw object creation was attempted but the driver did not support any hardware." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((222) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"No DirectDraw support possible with current display driver.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((565) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Software emulation not available.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((225) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Operation requires the application to have exclusive mode but the application does not have exclusive mode." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((230) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Flipping visible surfaces is not supported.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((240) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"There is no GDI present.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((569) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Clipper notification requires an HWND or no HWND has previously been set as the CooperativeLevel HWND." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((250) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Operation could not be carried out because there is no hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((578) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Returned when GetOverlayPosition is called on an overlay that UpdateOverlay has never been called on to establish a destination." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((260) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Operation could not be carried out because there is no overlay hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((572) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"No palette object attached to this surface.\t".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((573) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"No hardware support for 16 or 256 color palettes.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((280) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Operation could not be carried out because there is no appropriate raster op hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((290) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Operation could not be carried out because there is no rotation hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((310) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Operation could not be carried out because there is no hardware support for stretching." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((316) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"DirectDrawSurface is not in 4 bit color palette and the requested operation requires 4 bit color palette." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((317) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"DirectDrawSurface is not in 4 bit color index palette and the requested operation requires 4 bit color index palette." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((320) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"DirectDrawSurface is not in 8 bit color mode and the requested operation requires 8 bit color." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((580) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Returned when an overlay member is called for a non-overlay surface."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((330) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Operation could not be carried out because there is no texture mapping hardware present or available." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((582) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"An attempt has been made to flip a surface that is not flippable."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((255) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Requested item was not found.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((584) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Surface was not locked.  An attempt to unlock a surface that was not locked at all, or by this process, has been attempted." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((589) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"The surface being used is not a palette-based surface.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((335) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Operation could not be carried out because there is no hardware support for vertical blank synchronized operations." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((340) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Operation could not be carried out because there is no hardware support for zbuffer blting." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((350) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Overlay surfaces could not be z layered based on their BltOrder because the hardware does not support z layering of overlays." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((360) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"The hardware needed for the requested operation has already been allocated." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v == (-2147024882_i32) => {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"DirectDraw does not have enough memory to perform the operation."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((380) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"DirectDraw does not have enough memory to perform the operation."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((382) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"The hardware does not support clipped overlays.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((384) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Can only have ony color key active at one time for overlays.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((577) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Returned when GetOverlayPosition is called on a hidden overlay.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((387) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Access to this palette is being refused because the palette is already locked by another thread." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((564) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"This process already has created a primary surface.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((566) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Region passed to Clipper::GetClipList is too small.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((410) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"This surface is already attached to the surface it is being attached to."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((420) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"This surface is already a dependency of the surface it is being made a dependency of." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((430) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Access to this surface is being refused because the surface is already locked by another thread." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((440) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Access to surface refused because the surface is obscured.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((450) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Access to this surface is being refused because the surface memory is gone. The DirectDrawSurface object representing this surface should have Restore called on it." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((460) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"The requested surface is not attached.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((470) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Height requested by DirectDraw is too large.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((480) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Size requested by DirectDraw is too large --\tthe individual height and width are OK." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((490) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Width requested by DirectDraw is too large.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v == (-2147467263_i32) => {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Action not supported.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((510) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"FOURCC format requested is unsupported by DirectDraw.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((520) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Bitmask in the pixel format requested is unsupported by DirectDraw."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((537) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Vertical blank is in progress.".as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((540) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"Informs DirectDraw that the previous Blt which is transfering information to or from this Surface is incomplete." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((587) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26 ( (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)) , c"This surface can not be restored because it was created in a different mode." .as_ptr() , c"Note" .as_ptr() , ( ( ( ( 48 ) | ( 0 ) ) ) as u32 ) , )
                });
                break 'switch;
            }
            __v if __v
                == (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((560) as u32)) as i32) =>
            {
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        c"Rectangle provided was not horizontally aligned on required boundary."
                            .as_ptr(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
            _ => {
                let mut string: [libc::c_char; 256] = [(0 as libc::c_char); 256];
                (unsafe {
                    sprintf_68(
                        string.as_mut_ptr(),
                        c"Unrecognised Direct Draw result code: %d".as_ptr(),
                        Box::new([((result) & (65535)).into()]),
                    )
                });
                (unsafe {
                    MessageBox_26(
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_54)),
                        (string.as_mut_ptr()).cast_const(),
                        c"Note".as_ptr(),
                        (((48) | (0)) as u32),
                    )
                });
                break 'switch;
            }
        }
    };
}
pub unsafe fn Check_Overlapped_Blit_Capability_69() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlappedVideoBlits_64)) = 1;
    object_unsafe!(test_buffer, GraphicBufferClass);
    (unsafe {
        GraphicBufferClass::Init(
            &raw mut test_buffer,
            64,
            64,
            std::ptr::null_mut(),
            0,
            (GBC_Enum_GBC_VIDEOMEM as GBC_Enum),
        )
    });
    (unsafe { GraphicBufferClass::Clear(&raw mut test_buffer) });
    (unsafe { GraphicBufferClass::Put_Pixel(&raw mut test_buffer, 0, 0, 255_u8) });
    (unsafe {
        let _dest: *mut GraphicBufferClass = &mut test_buffer;
        let _w: i32 = (unsafe { GraphicBufferClass::Get_Width(&raw mut test_buffer) });
        let _h: i32 = ((unsafe { GraphicBufferClass::Get_Height(&raw mut test_buffer) }) - (1));
        GraphicBufferClass::Blit(&raw mut test_buffer, _dest, 0, 0, 0, 1, _w, _h)
    });
    if ((unsafe { GraphicBufferClass::Get_Pixel(&raw mut test_buffer, 0, 5) }) == (255)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlappedVideoBlits_64)) = 0;
    }
}
pub unsafe fn Set_Video_Mode_70(
    mut hwnd: *mut ::libc::c_void,
    mut w: i32,
    mut h: i32,
    mut bits_per_pixel: i32,
) -> i32 {
    return 1;
}
pub unsafe fn Reset_Video_Mode_71() {
    let mut result: i32 = 0_i32;
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut DirectDrawObject_52)).is_null() {
        result = (unsafe {
            DirectDrawStub::RestoreDisplayMode(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DirectDrawObject_52))),
            )
        });
        (unsafe { Process_DD_Result_67(result, 0) });
        result = (unsafe {
            DirectDrawStub::Release(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DirectDrawObject_52))),
            )
        });
        (unsafe { Process_DD_Result_67(result, 0) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut DirectDrawObject_52)) =
            std::ptr::null_mut();
    }
}
pub unsafe fn Get_Free_Video_Memory_72() -> u32 {
    let mut video_capabilities: DDCAPS = <DDCAPS>::default();
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut DirectDrawObject_52)).is_null() {
        video_capabilities.dwSize = (::std::mem::size_of::<DDCAPS>() as u64);
        if ((0)
            == (unsafe {
                DirectDrawStub::GetCaps(
                    &raw mut (*(*std::cell::LazyCell::force_mut(
                        &mut *&raw mut DirectDrawObject_52,
                    ))),
                    (&mut video_capabilities as *mut DDCAPS),
                    std::ptr::null_mut(),
                )
            }))
        {
            let mut string: [libc::c_char; 256] = [(0 as libc::c_char); 256];
            (unsafe {
                sprintf_68(
                    string.as_mut_ptr(),
                    c"In Get_Free_Video_Memory. About to return %d bytes".as_ptr(),
                    Box::new([(video_capabilities.dwVidMemFree).into()]),
                )
            });
            return ((video_capabilities.dwVidMemFree) as u32);
        }
    }
    return ((0) as u32);
}
pub unsafe fn Get_Video_Hardware_Capabilities_73() -> u32 {
    let mut video_capabilities: DDCAPS = <DDCAPS>::default();
    let mut video: u32 = 0_u32;
    if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut DirectDrawObject_52)).is_null()) {
        return ((0) as u32);
    }
    video_capabilities.dwSize = (::std::mem::size_of::<DDCAPS>() as u64);
    let mut result: i32 = (unsafe {
        DirectDrawStub::GetCaps(
            &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DirectDrawObject_52))),
            (&mut video_capabilities as *mut DDCAPS),
            std::ptr::null_mut(),
        )
    });
    if ((result) != (0)) {
        (unsafe { Process_DD_Result_67(result, 0) });
        return ((0) as u32);
    }
    video = 0_u32;
    if (((video_capabilities.dwCaps) & (64_u64)) != 0) {
        video |= 1_u32;
    }
    if (((video_capabilities.dwCaps) & (128_u64)) != 0) {
        video |= 2_u32;
    }
    if (((video_capabilities.dwCaps) & (65536_u64)) != 0) {
        video |= 4_u32;
    }
    if (((video_capabilities.dwCaps) & (134217728_u64)) != 0) {
        video |= 8_u32;
    }
    if (((video_capabilities.dwCaps) & (67108864_u64)) != 0) {
        video |= 16_u32;
    }
    if (((video_capabilities.dwCaps) & (33554432_u64)) != 0) {
        video |= 32_u32;
    }
    return (video);
}
pub unsafe fn Wait_Vert_Blank_74() {
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut DirectDrawObject_52)).is_null() {
        return;
    }
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScreenWidth_25)) != (320))
        && ((*std::cell::LazyCell::force_mut(&mut *&raw mut CanVblankSync_60)) != 0)
    {
        let mut result: i32 = (unsafe {
            DirectDrawStub::WaitForVerticalBlank(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut DirectDrawObject_52))),
                1_u64,
                std::ptr::null_mut(),
            )
        });
        if ((result) == (-2147467263_i32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CanVblankSync_60)) = 0;
            return;
        }
        (unsafe { Process_DD_Result_67(result, 0) });
    }
}
pub unsafe fn Set_DD_Palette_75(mut palette: *mut ::libc::c_void) {
    if !(!(palette).is_null()) {
        return;
    }
    let mut j: i32 = 0_i32;
    let mut k: i32 = 0_i32;
    let mut palette_get: *mut libc::c_char = std::ptr::null_mut();
    if (!(*std::cell::LazyCell::force_mut(&mut *&raw mut DirectDrawObject_52)).is_null())
        && (!(*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteSurface_58)).is_null())
    {
        k = 0;
        palette_get = (palette as *mut libc::c_char);
        j = 0;
        'loop_: while ((j) < (768)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteEntries_55))[(k) as usize]
                    .peRed = ((((*palette_get.postfix_inc()) as i32) << (2)) as u8);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteEntries_55))[(k) as usize]
                    .peGreen = ((((*palette_get.postfix_inc()) as i32) << (2)) as u8);
                (*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteEntries_55))[(k) as usize]
                    .peBlue = ((((*palette_get.postfix_inc()) as i32) << (2)) as u8);
                k.postfix_inc();
            }
            j += 3;
        }
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut FirstPaletteSet_57)) != 0) {
            (unsafe {
                DirectDrawSurfaceStub::SetPalette(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteSurface_58))),
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut PalettePtr_56))
                        as *mut ::libc::c_void),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut FirstPaletteSet_57)) = 1;
        }
        (unsafe {
            DirectDrawPaletteStub::SetEntries(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PalettePtr_56))),
                0_u64,
                0_u64,
                256_u64,
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteEntries_55))
                    [(0) as usize] as *mut PALETTEENTRY),
            )
        });
    }
}
pub unsafe fn Wait_Blit_76() {
    let mut return_code: i32 = 0_i32;
    let mut __do_while = true;
    'loop_: while __do_while
        || (((return_code) != (0))
            && ((return_code)
                != (((((1_u32) << (31)) | ((2166_u32) << (16))) | ((450) as u32)) as i32)))
    {
        __do_while = false;
        return_code = (unsafe {
            DirectDrawSurfaceStub::GetBltStatus(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteSurface_58))),
                2_u64,
            )
        });
    }
}
impl SurfaceMonitorClass {
    pub unsafe fn Add_DD_Surface(this: *mut Self, mut new_surface: *mut DirectDrawSurfaceStub) {
        if !((unsafe { SurfaceMonitorClass::Got_Surface_Already(this, new_surface) }) != 0) {
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (20)) {
                    'for_body: {
                        if ((*this).Surface[(i) as usize]).is_null() {
                            (*this).Surface[(i) as usize] = new_surface;
                            return;
                        }
                    }
                    i.postfix_inc();
                }
            }
        }
    }
}
impl SurfaceMonitorClass {
    pub unsafe fn Remove_DD_Surface(this: *mut Self, mut old_surface: *mut DirectDrawSurfaceStub) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if (((*this).Surface[(i) as usize]) == (old_surface)) {
                        (*this).Surface[(i) as usize] = std::ptr::null_mut();
                        return;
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
        mut test_surface: *mut DirectDrawSurfaceStub,
    ) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if (((*this).Surface[(i) as usize]) == (test_surface)) {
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
        if ((*this).InFocus != 0) {
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (20)) {
                    'for_body: {
                        if !((*this).Surface[(i) as usize]).is_null() {
                            if ((unsafe {
                                DirectDrawSurfaceStub::Restore(
                                    &raw mut (*(*this).Surface[(i) as usize]),
                                )
                            }) != (0))
                            {
                                if !(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Misc_Focus_Loss_Function_65,
                                ))
                                .is_none()
                                {
                                    (unsafe {
                                        (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Misc_Focus_Loss_Function_65,
                                        ))
                                        .unwrap()()
                                    });
                                };
                                return;
                            }
                        }
                    }
                    i.postfix_inc();
                }
            }
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Misc_Focus_Restore_Function_66))
                .is_none()
            {
                (unsafe {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Misc_Focus_Restore_Function_66))
                        .unwrap()()
                });
            }
            (*this).SurfacesRestored = 1;
            (unsafe {
                Set_DD_Palette_75(
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_0)).as_mut_ptr()
                        as *mut ::libc::c_void),
                )
            });
        }
    }
}
impl SurfaceMonitorClass {
    pub unsafe fn Set_Surface_Focus(this: *mut Self, mut in_focus: i32) {
        (*this).InFocus = in_focus;
    }
}
impl SurfaceMonitorClass {
    pub unsafe fn Release(this: *mut Self) {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    if !((*this).Surface[(i) as usize]).is_null() {
                        (unsafe {
                            DirectDrawSurfaceStub::Release(
                                &raw mut (*(*this).Surface[(i) as usize]),
                            )
                        });
                        (*this).Surface[(i) as usize] = std::ptr::null_mut();
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const GetCapsResult_1);
    std::cell::LazyCell::force(&*&raw const StubCaps_2);
    std::cell::LazyCell::force(&*&raw const StubVidMemFree_3);
    std::cell::LazyCell::force(&*&raw const WaitResult_4);
    std::cell::LazyCell::force(&*&raw const RestoreResult_5);
    std::cell::LazyCell::force(&*&raw const BltStatusBusyCalls_6);
    std::cell::LazyCell::force(&*&raw const BltStatusCalls_7);
    std::cell::LazyCell::force(&*&raw const BltStatusLost_8);
    std::cell::LazyCell::force(&*&raw const BlitSmear_9);
    std::cell::LazyCell::force(&*&raw const MessageBoxCalls_10);
    std::cell::LazyCell::force(&*&raw const MbText_11);
    std::cell::LazyCell::force(&*&raw const MbCaption_12);
    std::cell::LazyCell::force(&*&raw const MbType_13);
    std::cell::LazyCell::force(&*&raw const RestoreDisplayModeCalls_14);
    std::cell::LazyCell::force(&*&raw const ReleaseCalls_15);
    std::cell::LazyCell::force(&*&raw const GetCapsCalls_16);
    std::cell::LazyCell::force(&*&raw const WaitCalls_17);
    std::cell::LazyCell::force(&*&raw const WaitFlags_18);
    std::cell::LazyCell::force(&*&raw const SetPaletteCalls_19);
    std::cell::LazyCell::force(&*&raw const SetEntriesCalls_20);
    std::cell::LazyCell::force(&*&raw const LastEntries_21);
    std::cell::LazyCell::force(&*&raw const LastSetEntriesFlags_22);
    std::cell::LazyCell::force(&*&raw const LastSetEntriesStart_23);
    std::cell::LazyCell::force(&*&raw const LastSetEntriesCount_24);
    std::cell::LazyCell::force(&*&raw const ScreenWidth_25);
    std::cell::LazyCell::force(&*&raw const CurrentPalette_0);
    std::cell::LazyCell::force(&*&raw const StubDDInstance_28);
    std::cell::LazyCell::force(&*&raw const DirectDrawObject_52);
    std::cell::LazyCell::force(&*&raw const DirectDraw2Interface_53);
    std::cell::LazyCell::force(&*&raw const MainWindow_54);
    std::cell::LazyCell::force(&*&raw const PaletteEntries_55);
    std::cell::LazyCell::force(&*&raw const PalettePtr_56);
    std::cell::LazyCell::force(&*&raw const FirstPaletteSet_57);
    std::cell::LazyCell::force(&*&raw const PaletteSurface_58);
    std::cell::LazyCell::force(&*&raw const AllSurfaces_59);
    std::cell::LazyCell::force(&*&raw const CanVblankSync_60);
    std::cell::LazyCell::force(&*&raw const SystemToVideoBlits_61);
    std::cell::LazyCell::force(&*&raw const VideoToSystemBlits_62);
    std::cell::LazyCell::force(&*&raw const SystemToSystemBlits_63);
    std::cell::LazyCell::force(&*&raw const OverlappedVideoBlits_64);
    std::cell::LazyCell::force(&*&raw const Misc_Focus_Loss_Function_65);
    std::cell::LazyCell::force(&*&raw const Misc_Focus_Restore_Function_66);
}

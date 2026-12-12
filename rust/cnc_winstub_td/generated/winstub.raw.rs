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
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(WPARAM) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(LPARAM) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<*mut ::libc::c_void>())
        == (::std::mem::size_of::<*mut ::libc::c_void>())),
    "sizeof(DLGPROC) == sizeof(void *)"
);
pub type FileAccessType = u32;
pub const FileAccessType_READ: FileAccessType = 0;
pub const FileAccessType_WRITE: FileAccessType = 1;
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
pub struct RGB {
    pub red: libc::c_char,
    pub green: libc::c_char,
    pub blue: libc::c_char,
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
)]
pub struct PCX_HEADER {
    pub id: libc::c_char,
    pub version: libc::c_char,
    pub encoding: libc::c_char,
    pub pixelsize: libc::c_char,
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
    pub xres: i16,
    pub yres: i16,
    pub ega_palette: [RGB; 16],
    pub nothing: libc::c_char,
    pub color_planes: libc::c_char,
    pub byte_per_line: i16,
    pub palette_type: i16,
    pub filler: [libc::c_char; 58],
}
impl Default for PCX_HEADER {
    fn default() -> Self {
        unsafe {
            PCX_HEADER {
                id: (0 as libc::c_char),
                version: (0 as libc::c_char),
                encoding: (0 as libc::c_char),
                pixelsize: (0 as libc::c_char),
                x: 0_i16,
                y: 0_i16,
                width: 0_i16,
                height: 0_i16,
                xres: 0_i16,
                yres: 0_i16,
                ega_palette: [<RGB>::default(); 16],
                nothing: (0 as libc::c_char),
                color_planes: (0 as libc::c_char),
                byte_per_line: 0_i16,
                palette_type: 0_i16,
                filler: [(0 as libc::c_char); 58],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
    pub Buffer: *mut u8,
    pub LockCount: i32,
    pub ClearCalls: i32,
    pub BlitCalls: i32,
    pub LastSrcW: i32,
    pub LastSrcH: i32,
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
        (&raw mut (*this).Buffer).write(std::ptr::null_mut());
        (&raw mut (*this).LockCount).write(0);
        (&raw mut (*this).ClearCalls).write(0);
        (&raw mut (*this).BlitCalls).write(0);
        (&raw mut (*this).LastSrcW).write(0);
        (&raw mut (*this).LastSrcH).write(0);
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
pub struct GraphicBufferClass {
    pub Width: i32,
    pub Height: i32,
    pub Buffer: *mut u8,
    pub Size: i32,
    pub Owned: bool,
}
impl GraphicBufferClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut width: i32,
        mut height: i32,
        mut buffer: *mut u8,
        mut size: i32,
    ) {
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
        (&raw mut (*this).Buffer).write(buffer);
        (&raw mut (*this).Size).write(size);
        (&raw mut (*this).Owned).write(false);
        if !(!((*this).Buffer).is_null()) {
            (*this).Buffer = Box::leak(
                (0..(if ((size) > (0)) { size } else { 1 } as usize))
                    .map(|_| 0_u8)
                    .collect::<Box<[u8]>>(),
            );
            {
                let mut __tmp_0 = { ((*this).Buffer as *mut ::libc::c_void) };
                let byte_0 = __tmp_0 as *mut u8;
                for offset in 0..((if ((size) > (0)) { size } else { 1 }) as usize) {
                    *byte_0.offset(offset as isize) = 0 as u8;
                }
                __tmp_0
            };
            (*this).Owned = true;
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
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(*const libc::c_char , construct, value)]
pub struct CCFileClass {
    pub Name: [libc::c_char; 32],
    pub Data: *const u8,
    pub Len: i32,
    pub Pos: i32,
    pub Available: bool,
    pub IsOpen: bool,
}
impl CCFileClass {
    pub unsafe fn construct(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 32]);
        (&raw mut (*this).Data).write(std::ptr::null());
        (&raw mut (*this).Len).write(0);
        (&raw mut (*this).Pos).write(0);
        (&raw mut (*this).Available).write(false);
        (&raw mut (*this).IsOpen).write(false);
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
        if !(name).is_null() {
            (unsafe { strncpy_0((*this).Name.as_mut_ptr(), name, 31_usize) });
            (*this).Name[(31) as usize] = ('\0' as libc::c_char);
        }
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (*std::cell::LazyCell::force_mut(&mut *&raw mut RegCount_1))) {
                'for_body: {
                    if ((libc::strcmp(
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut RegNames_2))
                            [(i) as usize]
                            .as_mut_ptr())
                        .cast_const(),
                        ((*this).Name.as_mut_ptr()).cast_const(),
                    )) == (0))
                    {
                        (*this).Data = (*std::cell::LazyCell::force_mut(&mut *&raw mut RegData_3))
                            [(i) as usize];
                        (*this).Len = (*std::cell::LazyCell::force_mut(&mut *&raw mut RegLen_4))
                            [(i) as usize];
                        (*this).Available = true;
                        break 'loop_;
                    }
                }
                i.postfix_inc();
            }
        }
    }
}
pub type ThemeType = libc::c_char;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_FIRST: ThemeType = 0;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ThemeClass {
    pub SuspendCalls: i32,
    pub StopCalls: i32,
    pub WhatPlayingCalls: i32,
    pub Playing: ThemeType,
}
impl DefaultConstructibleUnsafe for ThemeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SuspendCalls).write(0);
        (&raw mut (*this).StopCalls).write(0);
        (&raw mut (*this).WhatPlayingCalls).write(0);
        (&raw mut (*this).Playing).write(ThemeType_THEME_NONE);
    }
}
impl Default for ThemeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ThemeClass = <ThemeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapStub {
    pub FlagCalls: i32,
    pub LastFlag: bool,
}
impl DefaultConstructibleUnsafe for MapStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FlagCalls).write(0);
        (&raw mut (*this).LastFlag).write(false);
    }
}
impl Default for MapStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapStub = <MapStub>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MouseClass {
    pub ClearCalls: i32,
    pub SetCalls: i32,
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ClearCalls).write(0);
        (&raw mut (*this).SetCalls).write(0);
    }
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = <MouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct PaletteClass {
    pub SetCalls: i32,
}
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SetCalls).write(0);
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = <PaletteClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct KeyboardStub {
    pub CheckCalls: i32,
}
impl DefaultConstructibleUnsafe for KeyboardStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CheckCalls).write(0);
    }
}
impl Default for KeyboardStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: KeyboardStub = <KeyboardStub>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct WWMessageBox {}
impl DefaultConstructibleUnsafe for WWMessageBox {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for WWMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: WWMessageBox = <WWMessageBox>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCMessageBox {}
impl DefaultConstructibleUnsafe for CCMessageBox {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for CCMessageBox {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCMessageBox = <CCMessageBox>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut Theme_5: std::cell::LazyCell<ThemeClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: ThemeClass = <ThemeClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut Map_6: std::cell::LazyCell<MapStub> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: MapStub = <MapStub>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub static mut WWMouse_7: std::cell::LazyCell<*mut MouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut VisiblePage_8: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HiddenPage_9: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut SeenBuff_10: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HidPage_11: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicViewPortClass = <GraphicViewPortClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut CCPalette_12: std::cell::LazyCell<PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PaletteClass = <PaletteClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Keyboard_13: std::cell::LazyCell<*mut KeyboardStub> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut SoundOn_15: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut GamePaletteBuf_49: std::cell::LazyCell<[u8; 768]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 768] });
pub static mut GamePalette_16: std::cell::LazyCell<*mut u8> = std::cell::LazyCell::new(|| unsafe {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePaletteBuf_49)).as_mut_ptr()
});
pub static mut MainWindow_17: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut PaletteInterpolationTable_18: std::cell::LazyCell<[[u8; 256]; 256]> =
    std::cell::LazyCell::new(|| unsafe { [[0_u8; 256]; 256] });
pub static mut InterpolatedPalettes_19: std::cell::LazyCell<[*mut u8; 100]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null_mut(); 100] });
pub static mut PalettesRead_20: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut PaletteCounter_21: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut CNC_Winstub_StopSoundCalls_22: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_StartSoundCalls_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_StartSoundLastArg_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_RestoreIconsCalls_25: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_IncreaseCalls_26: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_IncreaseLast_27: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0, 0, 0, 0] });
pub static mut CNC_Winstub_IncreasePalette_28: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut CNC_Winstub_SetPaletteCalls_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_SetPaletteLast_30: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut CNC_Winstub_MouseStateCalls_31: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_MouseTrueRemaining_32: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_ShowMouseCalls_33: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_PostMessageCalls_34: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_PostLastMsg_35: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut CNC_Winstub_PostLastW_36: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut CNC_Winstub_PostLastL_37: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_PostLastHwnd_38: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut CNC_Winstub_ExitCalls_39: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_ExitCode_40: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut CNC_Winstub_MsgBoxCalls_41: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_MsgBoxA_42: std::cell::LazyCell<[libc::c_char; 128]> =
    std::cell::LazyCell::new(|| unsafe { [0 as libc::c_char; 128] });
pub static mut CNC_Winstub_MsgBoxB_43: std::cell::LazyCell<[libc::c_char; 128]> =
    std::cell::LazyCell::new(|| unsafe { [0 as libc::c_char; 128] });
pub static mut CNC_Winstub_MsgBoxC_44: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_QuitAfter_45: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_GlyphCalls_47: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_InvalidateIconsCalls_46: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Winstub_GlyphText_48: std::cell::LazyCell<[libc::c_char; 128]> =
    std::cell::LazyCell::new(|| unsafe { [0 as libc::c_char; 128] });
pub static mut RegNames_2: std::cell::LazyCell<[[libc::c_char; 32]; 8]> =
    std::cell::LazyCell::new(|| unsafe { [[(0 as libc::c_char); 32]; 8] });
pub static mut RegData_3: std::cell::LazyCell<[*const u8; 8]> =
    std::cell::LazyCell::new(|| unsafe { [std::ptr::null(); 8] });
pub static mut RegLen_4: std::cell::LazyCell<[i32; 8]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 8] });
pub static mut RegCount_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn CNC_Winstub_ResetRecorders_50() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_StopSoundCalls_22)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_StartSoundCalls_23)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_StartSoundLastArg_24)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_RestoreIconsCalls_25)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_IncreaseCalls_26)) = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_IncreaseLast_27))
                    [(i) as usize] = 0;
            }
            i.postfix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_IncreasePalette_28)) =
        std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_SetPaletteCalls_29)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_SetPaletteLast_30)) =
        std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MouseStateCalls_31)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MouseTrueRemaining_32)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_ShowMouseCalls_33)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_PostMessageCalls_34)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_PostLastMsg_35)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_PostLastW_36)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_PostLastL_37)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_PostLastHwnd_38)) =
        std::ptr::null_mut();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_ExitCalls_39)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_ExitCode_40)) = 0_u32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxCalls_41)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxA_42))[(0) as usize] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxB_43))[(0) as usize] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxC_44)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_QuitAfter_45)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_GlyphCalls_47)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_InvalidateIconsCalls_46)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_GlyphText_48))[(0) as usize] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_5)).SuspendCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_5)).StopCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_5)).WhatPlayingCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).FlagCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).LastFlag = false;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_8)).ClearCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_9)).ClearCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_8)).BlitCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_9)).BlitCalls = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CCPalette_12)).SetCalls = 0;
}
pub unsafe fn CNC_Winstub_RegisterFile_51(
    mut name: *const libc::c_char,
    mut data: *const u8,
    mut len: i32,
) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RegCount_1)) >= (8)) {
        return;
    }
    (unsafe {
        strncpy_0(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RegNames_2))
                [(*std::cell::LazyCell::force_mut(&mut *&raw mut RegCount_1)) as usize]
                .as_mut_ptr(),
            name,
            31_usize,
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RegNames_2))
        [(*std::cell::LazyCell::force_mut(&mut *&raw mut RegCount_1)) as usize][(31) as usize] =
        ('\0' as libc::c_char);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RegData_3))
        [(*std::cell::LazyCell::force_mut(&mut *&raw mut RegCount_1)) as usize] = data;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RegLen_4))
        [(*std::cell::LazyCell::force_mut(&mut *&raw mut RegCount_1)) as usize] = len;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RegCount_1)).postfix_inc();
}
impl GraphicViewPortClass {
    pub unsafe fn Clear(this: *mut Self) {
        (*this).ClearCalls.postfix_inc();
    }
}
impl GraphicViewPortClass {
    pub unsafe fn Get_LockCount(this: *mut Self) -> i32 {
        return (*this).LockCount;
    }
}
impl GraphicBufferClass {}
impl DestructibleUnsafe for GraphicBufferClass {
    unsafe fn destroy(this: *mut Self) {
        if (*this).Owned {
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
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut u8 {
        return (*this).Buffer;
    }
}
impl GraphicBufferClass {
    pub unsafe fn Blit(this: *mut Self, dst: *mut GraphicViewPortClass) {
        (*dst).BlitCalls.postfix_inc();
        (*dst).LastSrcW = (*this).Width;
        (*dst).LastSrcH = (*this).Height;
        if (((((!((*this).Buffer).is_null()) && (!((*dst).Buffer).is_null()))
            && (((*this).Width) > (0)))
            && (((*this).Height) > (0)))
            && (((*dst).Width) > (0)))
            && (((*dst).Height) > (0))
        {
            let mut w: i32 = if (((*this).Width) < ((*dst).Width)) {
                (*this).Width
            } else {
                (*dst).Width
            };
            let mut h: i32 = if (((*this).Height) < ((*dst).Height)) {
                (*this).Height
            } else {
                (*dst).Height
            };
            {
                let mut y: i32 = 0;
                'loop_: while ((y) < (h)) {
                    'for_body: {
                        {
                            let mut __tmp_1 = {
                                ((*dst).Buffer.offset(((y) * ((*dst).Width)) as isize)
                                    as *mut ::libc::c_void)
                            };
                            let mut __tmp_2 = {
                                ((*this).Buffer.offset(((y) * ((*this).Width)) as isize)
                                    as *const ::libc::c_void)
                            };
                            let mut __tmp_3 = { (w as usize) };
                            if __tmp_3 != 0 {
                                ::std::ptr::copy_nonoverlapping(__tmp_2, __tmp_1, __tmp_3)
                            }
                            __tmp_1
                        };
                    }
                    y.postfix_inc();
                }
            }
        }
    }
}
impl CCFileClass {}
impl CCFileClass {
    pub unsafe fn Is_Available(this: *mut Self) -> bool {
        return (*this).Available;
    }
}
impl CCFileClass {
    pub unsafe fn Open(this: *mut Self, mut _a0: FileAccessType) -> i32 {
        (*this).IsOpen = (*this).Available;
        return if (*this).IsOpen { 1 } else { 0 };
    }
}
impl CCFileClass {
    pub unsafe fn Read(this: *mut Self, mut buf: *mut ::libc::c_void, mut len: i32) -> i32 {
        if ((!(!((*this).Data).is_null())) || ((len) <= (0))) || (((*this).Pos) >= ((*this).Len)) {
            return 0;
        }
        let mut n: i32 = if ((((*this).Len) - ((*this).Pos)) < (len)) {
            (((*this).Len) - ((*this).Pos))
        } else {
            len
        };
        {
            let mut __tmp_4 =
                { ((*this).Data.offset(((*this).Pos) as isize) as *const ::libc::c_void) };
            let mut __tmp_5 = { (n as usize) };
            if __tmp_5 != 0 {
                ::std::ptr::copy_nonoverlapping(__tmp_4, buf, __tmp_5)
            }
            buf
        };
        (*this).Pos += n;
        return n;
    }
}
impl CCFileClass {
    pub unsafe fn Seek(this: *mut Self, mut offset: i32, mut whence: i32) -> i32 {
        if ((whence) == (::libc::SEEK_END)) {
            (*this).Pos = (((*this).Len) + (offset as i32));
        } else if ((whence) == (::libc::SEEK_SET)) {
            (*this).Pos = (offset as i32);
        } else {
            (*this).Pos += (offset as i32);
        }
        if (((*this).Pos) < (0)) {
            (*this).Pos = 0;
        }
        return (*this).Pos;
    }
}
impl CCFileClass {
    pub unsafe fn Close(this: *mut Self) {
        (*this).IsOpen = false;
    }
}
impl ThemeClass {
    pub unsafe fn Suspend(this: *mut Self) {
        (*this).SuspendCalls.postfix_inc();
    }
}
impl ThemeClass {
    pub unsafe fn Stop(this: *mut Self) {
        (*this).StopCalls.postfix_inc();
    }
}
impl ThemeClass {
    pub unsafe fn What_Is_Playing(this: *mut Self) -> ThemeType {
        (*this).WhatPlayingCalls.postfix_inc();
        return (*this).Playing;
    }
}
impl MapStub {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut flag: bool) {
        (*this).FlagCalls.postfix_inc();
        (*this).LastFlag = flag;
    }
}
impl MouseClass {
    pub unsafe fn Clear_Cursor_Clip(this: *mut Self) {
        (*this).ClearCalls.postfix_inc();
    }
}
impl MouseClass {
    pub unsafe fn Set_Cursor_Clip(this: *mut Self) {
        (*this).SetCalls.postfix_inc();
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*this).SetCalls.postfix_inc();
    }
}
impl KeyboardStub {
    pub unsafe fn Check(this: *mut Self) {
        (*this).CheckCalls.postfix_inc();
    }
}
impl CCMessageBox {
    pub unsafe fn Process(
        this: *mut Self,
        mut a: *const libc::c_char,
        mut b: *const libc::c_char,
        mut c: bool,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxCalls_41)).postfix_inc();
        if !(a).is_null() {
            (unsafe {
                strncpy_0(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxA_42))
                        .as_mut_ptr(),
                    a,
                    127_usize,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxA_42))
                [(127) as usize] = ('\0' as libc::c_char);
        }
        if !(b).is_null() {
            (unsafe {
                strncpy_0(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxB_43))
                        .as_mut_ptr(),
                    b,
                    127_usize,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxB_43))
                [(127) as usize] = ('\0' as libc::c_char);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxC_44)) =
            if c { 1 } else { 0 };
        return 1;
    }
}
pub unsafe fn GlyphX_Debug_Print_52(mut text: *const libc::c_char) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_GlyphCalls_47)).postfix_inc();
    if !(text).is_null() {
        (unsafe {
            strncpy_0(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_GlyphText_48))
                    .as_mut_ptr(),
                text,
                127_usize,
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_GlyphText_48))
            [(127) as usize] = ('\0' as libc::c_char);
    }
}
impl WWMessageBox {
    pub unsafe fn Process(
        this: *mut Self,
        mut a: *const libc::c_char,
        mut b: *const libc::c_char,
        mut c: bool,
    ) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxCalls_41)).postfix_inc();
        if !(a).is_null() {
            (unsafe {
                strncpy_0(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxA_42))
                        .as_mut_ptr(),
                    a,
                    127_usize,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxA_42))
                [(127) as usize] = ('\0' as libc::c_char);
        }
        if !(b).is_null() {
            (unsafe {
                strncpy_0(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxB_43))
                        .as_mut_ptr(),
                    b,
                    127_usize,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxB_43))
                [(127) as usize] = ('\0' as libc::c_char);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MsgBoxC_44)) =
            if c { 1 } else { 0 };
        return 1;
    }
}
pub unsafe fn Stop_Primary_Sound_Buffer_53() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_StopSoundCalls_22)).postfix_inc();
}
pub unsafe fn Start_Primary_Sound_Buffer_54(mut flag: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_StartSoundCalls_23)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_StartSoundLastArg_24)) = flag;
}
pub unsafe fn Restore_Cached_Icons_55() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_RestoreIconsCalls_25))
        .postfix_inc();
}
pub unsafe fn Invalidate_Cached_Icons_56() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_InvalidateIconsCalls_46))
        .postfix_inc();
}
pub unsafe fn Increase_Palette_Luminance_57(
    mut palette: *mut u8,
    mut r: i32,
    mut g: i32,
    mut b: i32,
    mut cap: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_IncreaseCalls_26)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_IncreasePalette_28)) = palette;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_IncreaseLast_27))[(0) as usize] = r;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_IncreaseLast_27))[(1) as usize] = g;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_IncreaseLast_27))[(2) as usize] = b;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_IncreaseLast_27))[(3) as usize] =
        cap;
}
pub unsafe fn Set_Palette_58(mut palette: *mut u8) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_SetPaletteCalls_29)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_SetPaletteLast_30)) = palette;
}
pub unsafe fn Get_Mouse_State_59() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MouseStateCalls_31)).postfix_inc();
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MouseTrueRemaining_32)) > (0)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_MouseTrueRemaining_32))
            .postfix_dec();
        return 1;
    }
    return 0;
}
pub unsafe fn Show_Mouse_60() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_ShowMouseCalls_33)).postfix_inc();
}
pub unsafe fn PostMessage_61(
    mut hwnd: *mut ::libc::c_void,
    mut msg: u32,
    mut wparam: u32,
    mut lparam: i32,
) -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_PostMessageCalls_34)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_PostLastHwnd_38)) = hwnd;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_PostLastMsg_35)) = msg;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_PostLastW_36)) = wparam;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_PostLastL_37)) = lparam;
    return 1;
}
pub unsafe fn ExitProcess_62(mut code: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_ExitCalls_39)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Winstub_ExitCode_40)) = code;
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
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(WPARAM) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(LPARAM) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<*mut ::libc::c_void>())
        == (::std::mem::size_of::<*mut ::libc::c_void>())),
    "sizeof(DLGPROC) == sizeof(void *)"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn output_63(mut _a0: i16, mut _a1: i16) {}
pub static mut InDebugger_64: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut ReadyToQuit_14: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut CCFocusMessage_65: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1024) + (50)) as u32) });
pub static mut OldTheme_66: std::cell::LazyCell<ThemeType> =
    std::cell::LazyCell::new(|| unsafe { ThemeType_THEME_NONE });
pub unsafe fn Focus_Loss_67() {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut SoundOn_15)) != 0) {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut OldTheme_66)) as i32)
            == (ThemeType_THEME_NONE as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut OldTheme_66)) = (unsafe {
                ThemeClass::What_Is_Playing(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_5)),
                )
            });
        }
    }
    (unsafe {
        ThemeClass::Stop(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_5)))
    });
    (unsafe { Stop_Primary_Sound_Buffer_53() });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_7)).is_null() {
        (unsafe {
            MouseClass::Clear_Cursor_Clip(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_7))),
            )
        });
    }
}
pub unsafe fn Focus_Restore_68() {
    (unsafe { Restore_Cached_Icons_55() });
    (unsafe {
        MapStub::Flag_To_Redraw(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)),
            true,
        )
    });
    (unsafe { Start_Primary_Sound_Buffer_54(1) });
    if !(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_7)).is_null() {
        (unsafe {
            MouseClass::Set_Cursor_Clip(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_7))),
            )
        });
    }
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_8)),
        )
    });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_9)),
        )
    });
}
pub unsafe fn Check_For_Focus_Loss_69() {}
pub static mut ShowCommand_71: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn Create_Main_Window_72(
    mut instance: *mut ::libc::c_void,
    mut command_show: i32,
    mut width: i32,
    mut height: i32,
) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut MainWindow_17)) = std::ptr::null_mut();
    return;
}
pub unsafe fn Window_Dialog_Box_73(
    mut hinst: *mut ::libc::c_void,
    mut lpszTemplate: *const libc::c_char,
    mut hwndOwner: *mut ::libc::c_void,
    mut dlgprc: *mut ::libc::c_void,
) {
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
pub struct tColourList {
    pub Red: libc::c_char,
    pub Green: libc::c_char,
    pub Blue: libc::c_char,
}
pub static mut ColourLookup_74: std::cell::LazyCell<[tColourList; 9]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            tColourList {
                Red: (0 as libc::c_char),
                Green: (0 as libc::c_char),
                Blue: (0 as libc::c_char),
            },
            tColourList {
                Red: (63 as libc::c_char),
                Green: (0 as libc::c_char),
                Blue: (0 as libc::c_char),
            },
            tColourList {
                Red: (0 as libc::c_char),
                Green: (63 as libc::c_char),
                Blue: (0 as libc::c_char),
            },
            tColourList {
                Red: (0 as libc::c_char),
                Green: (0 as libc::c_char),
                Blue: (63 as libc::c_char),
            },
            tColourList {
                Red: (63 as libc::c_char),
                Green: (0 as libc::c_char),
                Blue: (63 as libc::c_char),
            },
            tColourList {
                Red: (63 as libc::c_char),
                Green: (63 as libc::c_char),
                Blue: (0 as libc::c_char),
            },
            tColourList {
                Red: (0 as libc::c_char),
                Green: (63 as libc::c_char),
                Blue: (63 as libc::c_char),
            },
            tColourList {
                Red: (32 as libc::c_char),
                Green: (32 as libc::c_char),
                Blue: (32 as libc::c_char),
            },
            tColourList {
                Red: (63 as libc::c_char),
                Green: (63 as libc::c_char),
                Blue: (63 as libc::c_char),
            },
        ]
    });
pub static mut DebugColour_75: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub unsafe fn Colour_Debug_76(mut call_number: i32) {}
pub unsafe fn Any_Locked_77() -> i32 {
    if ((unsafe {
        GraphicViewPortClass::Get_LockCount(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_10)),
        )
    }) != 0)
        || ((unsafe {
            GraphicViewPortClass::Get_LockCount(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_11)),
            )
        }) != 0)
    {
        return (1);
    } else {
        return (0);
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut DebugFile_78: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { ((-1_i32 as i64) as *mut ::libc::c_void) });
pub unsafe fn CCDebugString_79(mut string: *mut libc::c_char) {
    string = string;
}
pub static mut VQPalette_80: std::cell::LazyCell<*mut u8> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut VQNumBytes_81: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut VQSlowpal_82: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 0_u32 });
pub static mut VQPaletteChange_83: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn Flag_To_Set_Palette_84(mut palette: *mut u8, mut numbytes: i32, mut slowpal: u32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VQPalette_80)) = palette;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VQNumBytes_81)) = numbytes;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VQSlowpal_82)) = slowpal;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut VQPaletteChange_83)) = true;
}
pub unsafe fn Check_VQ_Palette_Set_85() {
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut VQPaletteChange_83)) {
        (unsafe {
            SetPalette_86(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut VQPalette_80)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut VQNumBytes_81)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut VQSlowpal_82)),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut VQPaletteChange_83)) = false;
    }
}
pub unsafe fn SetPalette_86(mut palette: *mut u8, mut _a1: i32, mut _a2: u32) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < ((256) * (3))) {
            'for_body: {
                (*(palette.offset((i) as isize))) =
                    (((*(palette.offset((i) as isize))) as i32) & 63) as u8;
            }
            i.postfix_inc();
        }
    }
    (unsafe { Increase_Palette_Luminance_57(palette, 15, 15, 15, 63) });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut PalettesRead_20)) != 0) {
        {
            let mut __tmp_0 = {
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut InterpolatedPalettes_19))
                    [((*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteCounter_21))
                        .postfix_inc()) as usize] as *const ::libc::c_void)
            };
            if 65536_usize != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_0,
                    ((&mut (*std::cell::LazyCell::force_mut(
                        &mut *&raw mut PaletteInterpolationTable_18,
                    ))[(0) as usize][(0) as usize] as *mut u8)
                        as *mut ::libc::c_void),
                    65536_usize,
                )
            }
            ((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PaletteInterpolationTable_18))
                [(0) as usize][(0) as usize] as *mut u8) as *mut ::libc::c_void)
        };
    }
    (unsafe { Set_Palette_58(palette) });
}
pub unsafe fn Memory_Error_Handler_87() {
    (unsafe { GlyphX_Debug_Print_52(c"Error - out of memory.".as_ptr()) });
    (unsafe {
        GraphicViewPortClass::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_8)),
        )
    });
    (unsafe { Set_Palette_58((*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_16))) });
    'loop_: while ((unsafe { Get_Mouse_State_59() }) != 0) {
        (unsafe { Show_Mouse_60() });
    }
    {
        let mut __tmp_1: CCMessageBox = <CCMessageBox>::zero_init();
        (unsafe {
            CCMessageBox::Process(
                &mut (*{
                    DefaultConstructibleUnsafe::default_constructor(&raw mut __tmp_1);
                    &mut __tmp_1
                }),
                c"Error - out of memory.".as_ptr(),
                c"Abort".as_ptr(),
                false,
            )
        })
    };
    (unsafe { Invalidate_Cached_Icons_56() });
}
pub unsafe fn Load_Title_Screen_88(
    mut name: *mut libc::c_char,
    mut video_page: *mut GraphicViewPortClass,
    mut palette: *mut u8,
) {
    let mut load_buffer: *mut GraphicBufferClass = std::ptr::null_mut();
    load_buffer = (unsafe {
        Read_PCX_File_89(
            name,
            (palette as *mut libc::c_char),
            std::ptr::null_mut(),
            0,
        )
    });
    if !(load_buffer).is_null() {
        (unsafe { GraphicBufferClass::Blit(&raw mut (*load_buffer), &mut (*video_page)) });
        {
            let __p = load_buffer;
            if !__p.is_null() {
                DestructibleUnsafe::destroy(__p);
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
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
pub struct PG_RGB {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}
pub unsafe fn Read_PCX_File_89(
    mut name: *mut libc::c_char,
    mut palette: *mut libc::c_char,
    mut Buff: *mut ::libc::c_void,
    mut Size: i32,
) -> *mut GraphicBufferClass {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut rle: u32 = 0_u32;
    let mut color: u32 = 0_u32;
    let mut scan_pos: i32 = 0_i32;
    let mut file_ptr: *mut u8 = std::ptr::null_mut();
    let mut width: i32 = 0_i32;
    let mut height: i32 = 0_i32;
    let mut buffer: *mut u8 = std::ptr::null_mut();
    let mut header: PCX_HEADER = <PCX_HEADER>::default();
    let mut pal: *mut PG_RGB = std::ptr::null_mut();
    let mut pool: [u8; 2048] = [0_u8; 2048];
    let mut pic: *mut GraphicBufferClass = std::ptr::null_mut();
    object_unsafe!(file_handle, CCFileClass((name).cast_const()));
    if !(unsafe { CCFileClass::Is_Available(&raw mut file_handle) }) {
        return std::ptr::null_mut();
    }
    (unsafe { CCFileClass::Open(&raw mut file_handle, FileAccessType_READ) });
    (unsafe {
        CCFileClass::Read(
            &raw mut file_handle,
            ((&mut header as *mut PCX_HEADER) as *mut ::libc::c_void),
            (::std::mem::size_of::<PCX_HEADER>() as i32),
        )
    });
    if (((header.id as i32) != (10)) && ((header.version as i32) != (5)))
        && ((header.pixelsize as i32) != (8))
    {
        return std::ptr::null_mut();
    }
    width = (((header.width as i32) - (header.x as i32)) + (1));
    height = (((header.height as i32) - (header.y as i32)) + (1));
    if !(Buff).is_null() {
        buffer = (Buff as *mut u8);
        i = ((Size) / (width));
        height = (if (((i) - (1)) < (height)) {
            ((i) - (1))
        } else {
            (height)
        });
        pic = {
            let __p: *mut GraphicBufferClass =
                Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
            GraphicBufferClass::construct(__p, width, height, buffer, Size);
            __p
        };
        if !((!(pic).is_null())
            && (!(unsafe { GraphicBufferClass::Get_Buffer(&raw mut (*pic)) }).is_null()))
        {
            return std::ptr::null_mut();
        }
    } else {
        pic = {
            let __p: *mut GraphicBufferClass =
                Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
            GraphicBufferClass::construct(
                __p,
                width,
                height,
                std::ptr::null_mut(),
                ((width) * ((height) + (4))),
            );
            __p
        };
        if !((!(pic).is_null())
            && (!(unsafe { GraphicBufferClass::Get_Buffer(&raw mut (*pic)) }).is_null()))
        {
            return std::ptr::null_mut();
        }
    }
    buffer = (unsafe { GraphicBufferClass::Get_Buffer(&raw mut (*pic)) });
    file_ptr = pool.as_mut_ptr();
    (unsafe {
        CCFileClass::Read(
            &raw mut file_handle,
            (pool.as_mut_ptr() as *mut ::libc::c_void),
            2048,
        )
    });
    if ((header.byte_per_line as i32) != (width)) {
        scan_pos = {
            j = 0;
            j
        };
        'loop_: while ((j) < (height)) {
            'for_body: {
                i = 0;
                'loop_: while ((i) < (width)) {
                    rle = ((*file_ptr.postfix_inc()) as u32);
                    if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
                        (unsafe {
                            CCFileClass::Read(
                                &raw mut file_handle,
                                (pool.as_mut_ptr() as *mut ::libc::c_void),
                                2048,
                            )
                        });
                        file_ptr = pool.as_mut_ptr();
                    };
                    if ((rle) > (192_u32)) {
                        rle = (rle).wrapping_sub(192_u32);
                        color = ((*file_ptr.postfix_inc()) as u32);
                        if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
                            (unsafe {
                                CCFileClass::Read(
                                    &raw mut file_handle,
                                    (pool.as_mut_ptr() as *mut ::libc::c_void),
                                    2048,
                                )
                            });
                            file_ptr = pool.as_mut_ptr();
                        };
                        {
                            let mut __tmp_2 = {
                                (buffer.offset((scan_pos) as isize).offset((i) as isize)
                                    as *mut ::libc::c_void)
                            };
                            let mut __tmp_3 = { (color as i32) };
                            let byte_0 = __tmp_2 as *mut u8;
                            for offset in 0..(rle as usize) {
                                *byte_0.offset(offset as isize) = __tmp_3 as u8;
                            }
                            __tmp_2
                        };
                        i = ((i as u32).wrapping_add(rle)) as i32;
                    } else {
                        (*(buffer
                            .offset((scan_pos) as isize)
                            .offset((i.postfix_inc()) as isize))) = ((rle as libc::c_char) as u8);
                    };
                }
            }
            {
                j.postfix_inc();
                scan_pos += width
            };
        }
        if ((i) == (width)) {
            rle = ((*file_ptr.postfix_inc()) as u32);
        }
        if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
            (unsafe {
                CCFileClass::Read(
                    &raw mut file_handle,
                    (pool.as_mut_ptr() as *mut ::libc::c_void),
                    2048,
                )
            });
            file_ptr = pool.as_mut_ptr();
        };
        if ((rle) > (192_u32)) {
            rle = ((*file_ptr.postfix_inc()) as u32);
        }
        if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
            (unsafe {
                CCFileClass::Read(
                    &raw mut file_handle,
                    (pool.as_mut_ptr() as *mut ::libc::c_void),
                    2048,
                )
            });
            file_ptr = pool.as_mut_ptr();
        };
    } else {
        i = 0;
        'loop_: while ((i) < ((width) * (height))) {
            rle = ((*file_ptr.postfix_inc()) as u32);
            if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
                (unsafe {
                    CCFileClass::Read(
                        &raw mut file_handle,
                        (pool.as_mut_ptr() as *mut ::libc::c_void),
                        2048,
                    )
                });
                file_ptr = pool.as_mut_ptr();
            };
            rle &= 255_u32;
            if ((rle) > (192_u32)) {
                rle = (rle).wrapping_sub(192_u32);
                color = ((*file_ptr.postfix_inc()) as u32);
                if ((file_ptr) >= (&mut pool[(2048) as usize] as *mut u8)) {
                    (unsafe {
                        CCFileClass::Read(
                            &raw mut file_handle,
                            (pool.as_mut_ptr() as *mut ::libc::c_void),
                            2048,
                        )
                    });
                    file_ptr = pool.as_mut_ptr();
                };
                {
                    let mut __tmp_4 = { (buffer.offset((i) as isize) as *mut ::libc::c_void) };
                    let mut __tmp_5 = { (color as i32) };
                    let byte_0 = __tmp_4 as *mut u8;
                    for offset in 0..(rle as usize) {
                        *byte_0.offset(offset as isize) = __tmp_5 as u8;
                    }
                    __tmp_4
                };
                i = ((i as u32).wrapping_add(rle)) as i32;
            } else {
                (*(buffer.offset((i.postfix_inc()) as isize))) = (rle as u8);
            };
        }
    }
    if !(palette).is_null() {
        (unsafe {
            CCFileClass::Seek(
                &raw mut file_handle,
                -((256) * (::std::mem::size_of::<PG_RGB>() as i32)),
                ::libc::SEEK_END,
            )
        });
        (unsafe {
            CCFileClass::Read(
                &raw mut file_handle,
                (palette as *mut ::libc::c_void),
                (((256_usize).wrapping_mul((::std::mem::size_of::<PG_RGB>() as usize))) as i32),
            )
        });
        pal = (palette as *mut PG_RGB);
        i = 0;
        'loop_: while ((i) < (256)) {
            'for_body: {
                (*pal).red = (((*pal).red as i32) >> 2) as u8;
                (*pal).green = (((*pal).green as i32) >> 2) as u8;
                (*pal).blue = (((*pal).blue as i32) >> 2) as u8;
                pal.postfix_inc();
            }
            i.postfix_inc();
        }
    }
    (unsafe { CCFileClass::Close(&raw mut file_handle) });
    return pic;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Theme_5);
    std::cell::LazyCell::force(&*&raw const Map_6);
    std::cell::LazyCell::force(&*&raw const WWMouse_7);
    std::cell::LazyCell::force(&*&raw const VisiblePage_8);
    std::cell::LazyCell::force(&*&raw const HiddenPage_9);
    std::cell::LazyCell::force(&*&raw const SeenBuff_10);
    std::cell::LazyCell::force(&*&raw const HidPage_11);
    std::cell::LazyCell::force(&*&raw const CCPalette_12);
    std::cell::LazyCell::force(&*&raw const Keyboard_13);
    std::cell::LazyCell::force(&*&raw const SoundOn_15);
    std::cell::LazyCell::force(&*&raw const GamePaletteBuf_49);
    std::cell::LazyCell::force(&*&raw const GamePalette_16);
    std::cell::LazyCell::force(&*&raw const MainWindow_17);
    std::cell::LazyCell::force(&*&raw const PaletteInterpolationTable_18);
    std::cell::LazyCell::force(&*&raw const InterpolatedPalettes_19);
    std::cell::LazyCell::force(&*&raw const PalettesRead_20);
    std::cell::LazyCell::force(&*&raw const PaletteCounter_21);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_StopSoundCalls_22);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_StartSoundCalls_23);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_StartSoundLastArg_24);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_RestoreIconsCalls_25);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_IncreaseCalls_26);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_IncreaseLast_27);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_IncreasePalette_28);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_SetPaletteCalls_29);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_SetPaletteLast_30);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_MouseStateCalls_31);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_MouseTrueRemaining_32);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_ShowMouseCalls_33);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_PostMessageCalls_34);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_PostLastMsg_35);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_PostLastW_36);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_PostLastL_37);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_PostLastHwnd_38);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_ExitCalls_39);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_ExitCode_40);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_MsgBoxCalls_41);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_MsgBoxA_42);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_MsgBoxB_43);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_MsgBoxC_44);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_QuitAfter_45);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_GlyphCalls_47);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_InvalidateIconsCalls_46);
    std::cell::LazyCell::force(&*&raw const CNC_Winstub_GlyphText_48);
    std::cell::LazyCell::force(&*&raw const RegNames_2);
    std::cell::LazyCell::force(&*&raw const RegData_3);
    std::cell::LazyCell::force(&*&raw const RegLen_4);
    std::cell::LazyCell::force(&*&raw const RegCount_1);
    std::cell::LazyCell::force(&*&raw const InDebugger_64);
    std::cell::LazyCell::force(&*&raw const ReadyToQuit_14);
    std::cell::LazyCell::force(&*&raw const CCFocusMessage_65);
    std::cell::LazyCell::force(&*&raw const OldTheme_66);
    std::cell::LazyCell::force(&*&raw const ShowCommand_71);
    std::cell::LazyCell::force(&*&raw const ColourLookup_74);
    std::cell::LazyCell::force(&*&raw const DebugColour_75);
    std::cell::LazyCell::force(&*&raw const DebugFile_78);
    std::cell::LazyCell::force(&*&raw const VQPalette_80);
    std::cell::LazyCell::force(&*&raw const VQNumBytes_81);
    std::cell::LazyCell::force(&*&raw const VQSlowpal_82);
    std::cell::LazyCell::force(&*&raw const VQPaletteChange_83);
}

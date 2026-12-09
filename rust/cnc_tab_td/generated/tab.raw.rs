extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type MouseType = libc::c_char;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub type TextPrintType = u16;
pub const TextPrintType_TPF_GREEN12: TextPrintType = 8;
pub const TextPrintType_TPF_CENTER: TextPrintType = 256;
pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;
pub unsafe fn operator_bitor_0(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return (((a as i32) | (b as i32)) as TextPrintType);
}
pub type anon_1 = u32;
pub const anon_1_SHAPE_NORMAL: anon_1 = 0;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_LMOUSE: KeyNumType = 1;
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
pub struct GraphicViewPortClass {}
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
pub struct SpecialClass {
    pub IsScrollMod: u32,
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
pub struct CreditClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct SidebarClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct TabClass {
    pub Credits: CreditClass,
    IsToRedraw: u32,
    Eva_Width: i32,
    Tab_Height: i32,
}
impl TabClass {
    pub unsafe fn Redraw_Tab(this: *mut Self) {
        (*this).IsToRedraw = (true as u32);
        (unsafe { SidebarClass::Flag_To_Redraw(this, false) });
    }
    pub unsafe fn Get_Tab_Height(this: *mut Self) -> i32 {
        return ((*this).Tab_Height);
    }
}
impl DefaultConstructibleUnsafe for TabClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Credits).write(<CreditClass>::default());
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).Eva_Width).write(0_i32);
        (&raw mut (*this).Tab_Height).write(0_i32);
        (*this).IsToRedraw = (false as u32);
    }
}
impl Default for TabClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TabClass = <TabClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut TabShape_6: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
impl TabClass {
    unsafe fn Draw_It(&mut self, complete: bool) {
        (unsafe { SidebarClass::Draw_It((self as *mut TabClass), complete) });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_3)) {
            return;
        }
        self.IsToRedraw = (false as u32);
    }
}
impl TabClass {
    pub unsafe fn Draw_Credits_Tab() {
        (unsafe {
            CC_Draw_Shape_9(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TabShape_6)),
                0,
                320,
                0,
                WindowNumberType_WINDOW_MAIN,
                (anon_1_SHAPE_NORMAL as u16),
            )
        });
    }
}
impl TabClass {
    pub unsafe fn Hilite_Tab(mut tab: i32) {
        let mut xpos: i32 = 0;
        let mut text: i32 = 179;
        tab = tab;
        (unsafe {
            CC_Draw_Shape_9(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TabShape_6)),
                1,
                xpos,
                0,
                WindowNumberType_WINDOW_MAIN,
                (anon_1_SHAPE_NORMAL as u16),
            )
        });
        (unsafe {
            Fancy_Text_Print_10(
                179,
                80_u32,
                0_u32,
                11_u32,
                0_u32,
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        operator_bitor_0(TextPrintType_TPF_GREEN12, TextPrintType_TPF_CENTER)
                    });
                    operator_bitor_0(_a, TextPrintType_TPF_USE_GRAD_PAL)
                }),
                Box::new([]),
            )
        });
    }
}
impl TabClass {
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        if ((((y) >= (0)) && ((y) < (self.Tab_Height)))
            && ((x)
                < ((unsafe {
                    GraphicViewPortClass::Get_Width(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)),
                    )
                }) - (1))))
            && ((x) > (0))
        {
            let ok: bool = false;
            let width: i32 = (unsafe {
                GraphicViewPortClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)),
                )
            });
            if ((y) > (0))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_4)).IsScrollMod != 0)
                    && ((((x) > (3)) && ((x) < (self.Eva_Width)))
                        || (((x) < ((width) - (3))) && ((x) > ((width) - (self.Eva_Width))))))
            {
                ok = true;
            }
            if ok {
                if (((*input) as i32) == (KeyNumType_KN_LMOUSE as i32)) {
                    let sel: i32 = -1_i32;
                    if ((x) < (self.Eva_Width)) {
                        sel = 0;
                    }
                    if ((x) > ((width) - (self.Eva_Width))) {
                        sel = 1;
                    }
                    if ((sel) >= (0)) {
                        (unsafe { TabClass::Set_Active((self as *mut TabClass), sel) });
                        (*input) = KeyNumType_KN_NONE;
                    }
                }
                (unsafe { Override_Mouse_Shape_7(MouseType_MOUSE_NORMAL, false) });
            }
        }
        (unsafe { CreditClass::AI(&raw mut self.Credits) });
        (unsafe { SidebarClass::AI((self as *mut TabClass), input, x, y) });
    }
}
impl TabClass {
    unsafe fn Set_Active(this: *mut Self, mut select: i32) {
        'switch: {
            match { select } {
                __v if __v == 0 => {
                    (unsafe { Queue_Options_11() });
                    break 'switch;
                }
                __v if __v == 1 => {
                    (unsafe {
                        SidebarClass::Activate(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
                            -1_i32,
                        )
                    });
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
}
impl TabClass {
    unsafe fn One_Time(&mut self) {
        let factor: i32 = if ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        self.Eva_Width = ((80) * (factor));
        self.Tab_Height = 0;
        (unsafe { SidebarClass::One_Time((self as *mut TabClass)) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TabShape_6)) =
            (unsafe { Hires_Retrieve_8((c"TABS.SHP".as_ptr()).cast_mut()) });
    }
}
impl DefaultConstructibleUnsafe for SidebarClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("SidebarClass::default_constructor is never defined")
    }
}
unsafe impl SidebarClass for TabClass {
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        if ((((y) >= (0)) && ((y) < (self.Tab_Height)))
            && ((x)
                < ((unsafe {
                    GraphicViewPortClass::Get_Width(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)),
                    )
                }) - (1))))
            && ((x) > (0))
        {
            let ok: bool = false;
            let width: i32 = (unsafe {
                GraphicViewPortClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)),
                )
            });
            if ((y) > (0))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Special_4)).IsScrollMod != 0)
                    && ((((x) > (3)) && ((x) < (self.Eva_Width)))
                        || (((x) < ((width) - (3))) && ((x) > ((width) - (self.Eva_Width))))))
            {
                ok = true;
            }
            if ok {
                if (((*input) as i32) == (KeyNumType_KN_LMOUSE as i32)) {
                    let sel: i32 = -1_i32;
                    if ((x) < (self.Eva_Width)) {
                        sel = 0;
                    }
                    if ((x) > ((width) - (self.Eva_Width))) {
                        sel = 1;
                    }
                    if ((sel) >= (0)) {
                        (unsafe { TabClass::Set_Active((self as *mut TabClass), sel) });
                        (*input) = KeyNumType_KN_NONE;
                    }
                }
                (unsafe { Override_Mouse_Shape_7(MouseType_MOUSE_NORMAL, false) });
            }
        }
        (unsafe { CreditClass::AI(&raw mut self.Credits) });
        (unsafe { SidebarClass::AI((self as *mut TabClass), input, x, y) });
    }
    unsafe fn Draw_It(&mut self, complete: bool) {
        (unsafe { SidebarClass::Draw_It((self as *mut TabClass), complete) });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_3)) {
            return;
        }
        self.IsToRedraw = (false as u32);
    }
    unsafe fn One_Time(&mut self) {
        let factor: i32 = if ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_2)),
            )
        }) == (320))
        {
            1
        } else {
            2
        };
        self.Eva_Width = ((80) * (factor));
        self.Tab_Height = 0;
        (unsafe { SidebarClass::One_Time((self as *mut TabClass)) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TabShape_6)) =
            (unsafe { Hires_Retrieve_8((c"TABS.SHP".as_ptr()).cast_mut()) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const TabShape_6);
}

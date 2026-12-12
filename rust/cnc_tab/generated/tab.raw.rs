extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type MouseType = u8;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub type TextPrintType = u16;
pub const TextPrintType_TPF_METAL12: TextPrintType = 8;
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
pub const KeyNumType_KN_LMOUSE: KeyNumType = 4097;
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
pub struct RemapControlType {
    pub Color: u8,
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
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct RawFileClass {}
impl RawFileClass {}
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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct MouseClass {
    pub MoneyFlashTimer: u32,
    pub FlasherTimer: u32,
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
pub struct MissionTimerClass {}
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
pub struct ScenarioClass {
    pub MissionTimer: MissionTimerClass,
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
pub struct RulesClass {
    pub TimerWarning: i32,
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
pub struct MFCD {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct TabClass {
    pub Credits: CreditClass,
    pub FlasherTimer: u32,
    IsToRedraw: u32,
    MoneyFlashTimer: u32,
}
impl TabClass {
    pub unsafe fn Redraw_Tab(this: *mut Self) {
        (*this).IsToRedraw = (true as u32);
        (unsafe { SidebarClass::Flag_To_Redraw(this, false) });
    }
}
impl DefaultConstructibleUnsafe for TabClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Credits).write(<CreditClass>::default());
        (&raw mut (*this).FlasherTimer).write(0_u32);
        (&raw mut (*this).IsToRedraw).write((false as u32));
        (&raw mut (*this).MoneyFlashTimer).write(0_u32);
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
static mut TabShape_8: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
impl TabClass {
    unsafe fn Draw_It(&mut self, complete: bool) {
        (unsafe { SidebarClass::Draw_It((self as *mut TabClass), complete) });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_4)) {
            return;
        }
        self.IsToRedraw = (false as u32);
    }
}
impl TabClass {
    pub unsafe fn Draw_Credits_Tab() {
        (unsafe {
            CC_Draw_Shape_10(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TabShape_8)),
                if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).MoneyFlashTimer)
                    > (1_u32))
                {
                    8
                } else {
                    6
                },
                (((320) - (80)) * (2)),
                0,
                WindowNumberType_WINDOW_MAIN,
                (anon_1_SHAPE_NORMAL as u16),
            )
        });
        if (unsafe {
            MissionTimerClass::Is_Active(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_6)).MissionTimer,
            )
        }) {
            let mut light: bool = (((unsafe {
                MissionTimerClass::to_u32(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_6))
                        .MissionTimer,
                )
            }) as i32)
                < (((15) * (60))
                    * ((*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_7)).TimerWarning)))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).FlasherTimer)
                    > (0_u32));
            (unsafe {
                CC_Draw_Shape_10(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut TabShape_8)),
                    if light { 4 } else { 2 },
                    320,
                    0,
                    WindowNumberType_WINDOW_MAIN,
                    (anon_1_SHAPE_NORMAL as u16),
                )
            });
        }
    }
}
impl TabClass {
    pub unsafe fn Hilite_Tab(mut tab: i32) {
        let mut xpos: i32 = 0;
        let mut text: i32 = 142;
        let mut textx: i32 = (((80) / (2)) * (2));
        if (tab != 0) {
            xpos = (((320) - (80)) * (2));
            text = 141;
            textx = (((320) - ((80) / (2))) * (2));
        }
        (unsafe {
            CC_Draw_Shape_10(
                (*std::cell::LazyCell::force_mut(&mut *&raw mut TabShape_8)),
                1,
                xpos,
                0,
                WindowNumberType_WINDOW_MAIN,
                (anon_1_SHAPE_NORMAL as u16),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_2)).Color =
            (((128) + (6)) as u8);
        (unsafe {
            Fancy_Text_Print_11(
                142,
                ((((80) / (2)) * (2)) as u32),
                0_u32,
                (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_2))
                    as *mut RemapControlType),
                0_u32,
                (unsafe {
                    let _a: TextPrintType = (unsafe {
                        operator_bitor_0(TextPrintType_TPF_METAL12, TextPrintType_TPF_CENTER)
                    });
                    operator_bitor_0(_a, TextPrintType_TPF_USE_GRAD_PAL)
                }),
                Box::new([]),
            )
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MetalScheme_2)).Color = 128_u8;
    }
}
impl TabClass {
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        if ((((y) >= (0)) && ((y) < ((8) * (2))))
            && ((x)
                < ((unsafe {
                    GraphicViewPortClass::Get_Width(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)),
                    )
                }) - (1))))
            && ((x) > (0))
        {
            let ok: bool = false;
            let width: i32 = (unsafe {
                GraphicViewPortClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)),
                )
            });
            if ((y) > (0)) {
                ok = true;
            }
            if ok {
                if (((*input) as i32) == (KeyNumType_KN_LMOUSE as i32)) {
                    let sel: i32 = -1_i32;
                    if ((x) < ((80) * (2))) {
                        sel = 0;
                    }
                    if ((sel) >= (0)) {
                        (unsafe { TabClass::Set_Active((self as *mut TabClass), sel) });
                        (*input) = KeyNumType_KN_NONE;
                    }
                }
                (unsafe { Override_Mouse_Shape_9(MouseType_MOUSE_NORMAL, false) });
            }
        }
        if ((self.MoneyFlashTimer) == (1_u32)) {
            self.IsToRedraw = (true as u32);
            (unsafe { SidebarClass::Flag_To_Redraw((self as *mut TabClass), false) });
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
                    (unsafe { Queue_Options_12() });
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
        (unsafe { SidebarClass::One_Time((self as *mut TabClass)) });
        object_unsafe!(file, RawFileClass(c"tabs.shp".as_ptr()));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TabShape_8)) =
            (unsafe { MFCD::Retrieve(c"TABS.SHP".as_ptr()) });
    }
}
impl TabClass {
    pub unsafe fn Flash_Money(this: *mut Self) {
        (*this).IsToRedraw = (true as u32);
        (unsafe { SidebarClass::Flag_To_Redraw(this, false) });
        (*this).MoneyFlashTimer = 7_u32;
    }
}
impl DefaultConstructibleUnsafe for SidebarClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("SidebarClass::default_constructor is never defined")
    }
}
unsafe impl SidebarClass for TabClass {
    unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        if ((((y) >= (0)) && ((y) < ((8) * (2))))
            && ((x)
                < ((unsafe {
                    GraphicViewPortClass::Get_Width(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)),
                    )
                }) - (1))))
            && ((x) > (0))
        {
            let ok: bool = false;
            let width: i32 = (unsafe {
                GraphicViewPortClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)),
                )
            });
            if ((y) > (0)) {
                ok = true;
            }
            if ok {
                if (((*input) as i32) == (KeyNumType_KN_LMOUSE as i32)) {
                    let sel: i32 = -1_i32;
                    if ((x) < ((80) * (2))) {
                        sel = 0;
                    }
                    if ((sel) >= (0)) {
                        (unsafe { TabClass::Set_Active((self as *mut TabClass), sel) });
                        (*input) = KeyNumType_KN_NONE;
                    }
                }
                (unsafe { Override_Mouse_Shape_9(MouseType_MOUSE_NORMAL, false) });
            }
        }
        if ((self.MoneyFlashTimer) == (1_u32)) {
            self.IsToRedraw = (true as u32);
            (unsafe { SidebarClass::Flag_To_Redraw((self as *mut TabClass), false) });
        }
        (unsafe { CreditClass::AI(&raw mut self.Credits) });
        (unsafe { SidebarClass::AI((self as *mut TabClass), input, x, y) });
    }
    unsafe fn Draw_It(&mut self, complete: bool) {
        (unsafe { SidebarClass::Draw_It((self as *mut TabClass), complete) });
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Map_4)) {
            return;
        }
        self.IsToRedraw = (false as u32);
    }
    unsafe fn One_Time(&mut self) {
        (unsafe { SidebarClass::One_Time((self as *mut TabClass)) });
        object_unsafe!(file, RawFileClass(c"tabs.shp".as_ptr()));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TabShape_8)) =
            (unsafe { MFCD::Retrieve(c"TABS.SHP".as_ptr()) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const TabShape_8);
}

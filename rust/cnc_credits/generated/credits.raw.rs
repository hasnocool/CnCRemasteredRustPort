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
pub struct NoInitClass {}
pub type ColorType = u16;
pub const ColorType_TBLACK: ColorType = 0;
pub const ColorType_PURPLE: ColorType = 1;
pub const ColorType_CYAN: ColorType = 2;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_LTGREEN: ColorType = 4;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
pub const ColorType_BROWN: ColorType = 7;
pub const ColorType_RED: ColorType = 8;
pub const ColorType_LTCYAN: ColorType = 9;
pub const ColorType_LTBLUE: ColorType = 10;
pub const ColorType_BLUE: ColorType = 11;
pub const ColorType_BLACK: ColorType = 12;
pub const ColorType_GREY: ColorType = 13;
pub const ColorType_LTGREY: ColorType = 14;
pub const ColorType_WHITE: ColorType = 15;
pub const ColorType_COLOR_PADDING: ColorType = 4096;
pub type TextPrintType = u16;
pub const TextPrintType_TPF_6PT_GRAD: TextPrintType = 6;
pub const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;
pub const TextPrintType_TPF_CENTER: TextPrintType = 256;
pub const TextPrintType_TPF_BRIGHT_COLOR: TextPrintType = 8192;
pub unsafe fn operator_bitor_0(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return (((a as i32) | (b as i32)) as TextPrintType);
}
pub type VocType = i16;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_MONEY_UP: VocType = 82;
pub const VocType_VOC_MONEY_DOWN: VocType = 83;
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
pub struct fixed {
    pub Raw: u32,
}
impl fixed {
    pub unsafe fn construct(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        if ((denominator) == (0)) {
            (*this).Raw = 0_u32;
        } else {
            (*this).Raw = ((((numerator as u64).wrapping_mul((((1) << (16)) as u64)))
                .wrapping_div((denominator as u64))) as u32);
        }
    }
}
impl fixed {}
pub unsafe fn ABS_1(mut a: i32) -> i32 {
    return if ((a) < (0)) { -a } else { a };
}
pub unsafe fn max_2(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) > (value2)) {
        return (value1);
    }
    return (value2);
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
pub struct RemapControlType {
    pub BrightColor: u8,
    pub Color: u8,
    pub RemapTable: [u8; 256],
    pub FontRemap: [u8; 16],
    pub Shadow: u8,
    pub Background: u8,
    pub Corners: u8,
    pub Highlight: u8,
    pub Box: u8,
    pub Bright: u8,
    pub Underline: u8,
    pub Bar: u8,
}
impl Default for RemapControlType {
    fn default() -> Self {
        unsafe {
            RemapControlType {
                BrightColor: 0_u8,
                Color: 0_u8,
                RemapTable: [0_u8; 256],
                FontRemap: [0_u8; 16],
                Shadow: 0_u8,
                Background: 0_u8,
                Corners: 0_u8,
                Highlight: 0_u8,
                Box: 0_u8,
                Bright: 0_u8,
                Underline: 0_u8,
                Bar: 0_u8,
            }
        }
    }
}
pub type PlayerColorType = libc::c_char;
pub const PlayerColorType_PCOLOR_NONE: PlayerColorType = -1;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_PCOLOR_RED: PlayerColorType = 2;
pub const PlayerColorType_PCOLOR_GREEN: PlayerColorType = 3;
pub const PlayerColorType_PCOLOR_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_PCOLOR_BLUE: PlayerColorType = 5;
pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;
pub const PlayerColorType_PCOLOR_BROWN: PlayerColorType = 7;
pub const PlayerColorType_PCOLOR_TYPE: PlayerColorType = 8;
pub const PlayerColorType_PCOLOR_REALLY_BLUE: PlayerColorType = 9;
pub const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;
pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;
pub const PlayerColorType_PCOLOR_FIRST: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LAST: PlayerColorType = 10;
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
pub struct GraphicViewPortClass {
    pub Width: i32,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(u32, construct, value)]
#[cpp_into(u32, to_u32)]
pub struct CDTimerClass {
    pub Started: u32,
    pub DelayTime: u32,
    pub WasStarted: bool,
}
impl CDTimerClass {
    pub unsafe fn construct(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Started)
            .write(((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_5)) as u32));
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_5)) as u32)
                .wrapping_sub((*this).Started);
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            } else {
                return ((0) as u32);
            }
        }
        return (remain);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (unsafe { CDTimerClass::Value(this) });
    }
    pub unsafe fn Is_Active(this: *const Self) -> bool {
        return (((*this).Started) != (4294967295_u32));
    }
}
impl DefaultConstructibleUnsafe for CDTimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CDTimerClass::construct(this, 0_u32);
        }
    }
}
impl Default for CDTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDTimerClass = <CDTimerClass>::zero_init();
                CDTimerClass::construct(&raw mut __v, 0_u32);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct ScenarioClass {
    pub MissionTimer: CDTimerClass,
}
impl DefaultConstructibleUnsafe for ScenarioClass {
    unsafe fn default_constructor(this: *mut Self) {
        CDTimerClass::construct(&raw mut (*this).MissionTimer, 0_u32);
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
pub struct MouseClass {}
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
pub struct HouseClass {
    pub Tiberium: i32,
    pub Credits: i32,
}
impl HouseClass {
    pub unsafe fn Available_Money(this: *const Self) -> i32 {
        return (((*this).Credits) + ((*this).Tiberium));
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct CreditClass {
    pub Credits: i32,
    pub Current: i32,
    pub IsToRedraw: u32,
    pub IsUp: u32,
    pub IsAudible: u32,
    Countdown: i32,
}
impl CreditClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Credits).write(0_i32);
        (&raw mut (*this).Current).write(0_i32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).IsUp).write(0_u32);
        (&raw mut (*this).IsAudible).write(0_u32);
        (&raw mut (*this).Countdown).write(0_i32);
    }
}
impl DefaultConstructibleUnsafe for CreditClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).Current).write(0);
        (&raw mut (*this).IsToRedraw).write((false as u32));
        (&raw mut (*this).IsUp).write((false as u32));
        (&raw mut (*this).IsAudible).write((false as u32));
        (&raw mut (*this).Countdown).write(0);
    }
}
impl Default for CreditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CreditClass = <CreditClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl CreditClass {
    pub unsafe fn Graphic_Logic(this: *mut Self, mut forced: bool) {
        if (forced) || ((*this).IsToRedraw != 0) {
            let mut xx: i32 = ((unsafe {
                GraphicViewPortClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_4)),
                )
            }) - ((120) * (2)));
            xx += ((80) * (2));
            if ((*this).IsAudible != 0) {
                if ((*this).IsUp != 0) {
                    (unsafe {
                        Sound_Effect_9(VocType_VOC_MONEY_UP, {
                            let mut __v: fixed = <fixed>::zero_init();
                            fixed::construct(&raw mut __v, 1, 2);
                            __v
                        })
                    });
                } else {
                    (unsafe {
                        Sound_Effect_9(VocType_VOC_MONEY_DOWN, {
                            let mut __v: fixed = <fixed>::zero_init();
                            fixed::construct(&raw mut __v, 1, 2);
                            __v
                        })
                    });
                }
            }
            if (unsafe {
                CDTimerClass::Is_Active(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_6))
                        .MissionTimer,
                )
            }) {
                let mut secs: i32 = (((unsafe {
                    CDTimerClass::to_u32(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_6))
                            .MissionTimer,
                    )
                })
                .wrapping_div(15_u32)) as i32);
                let mut mins: i32 = ((secs) / (60));
                let mut hours: i32 = ((mins) / (60));
                secs %= 60;
                mins %= 60;
            }
            (*this).IsToRedraw = (false as u32);
            (*this).IsAudible = (false as u32);
        }
    }
}
impl CreditClass {
    pub unsafe fn AI(
        this: *mut Self,
        mut forced: bool,
        mut player_ptr: *mut HouseClass,
        mut logic_only: bool,
    ) {
        if ((!(forced)) && (!(logic_only)))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_5))
                == (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_10)))
        {
            return;
        }
        if !(logic_only) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _last_10)) =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_5));
        }
        if (player_ptr).is_null() {
            return;
        }
        (*this).Credits =
            (unsafe { HouseClass::Available_Money(&raw const (*(player_ptr).cast_const())) });
        (*this).Credits = (unsafe { max_2((*this).Credits, 0) });
        if (unsafe {
            CDTimerClass::Is_Active(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_6)).MissionTimer,
            )
        }) || ((unsafe {
            CDTimerClass::to_u32(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_6)).MissionTimer,
            )
        }) != 0)
        {
            (*this).IsToRedraw = (true as u32);
            (unsafe {
                MouseClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_7)),
                    false,
                )
            });
        }
        if (((*this).Current) == ((*this).Credits)) {
            return;
        }
        if forced {
            (*this).IsAudible = (false as u32);
            (*this).Current = (*this).Credits;
        } else {
            if ((*this).Countdown != 0) {
                (*this).Countdown.postfix_dec();
            }
            if ((*this).Countdown != 0) {
                return;
            }
            let mut adder: i32 = (((*this).Credits) - ((*this).Current));
            if ((adder) > (0)) {
                (*this).Countdown = 1;
            } else {
                (*this).Countdown = 3;
            }
            adder = (unsafe { ABS_1(adder) });
            adder >>= 3;
            adder = (unsafe { Bound_11(adder, 1, ((71) + (72))) });
            if (((*this).Current) > ((*this).Credits)) {
                adder = -adder;
            }
            (*this).Current += adder;
            if ((((*this).Current) - (adder)) != ((*this).Current)) {
                (*this).IsAudible = (true as u32);
                (*this).IsUp = (((adder) > (0)) as u32);
            }
        }
        (*this).IsToRedraw = (true as u32);
        if !(logic_only) {
            (unsafe {
                MouseClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_7)),
                    false,
                )
            });
        }
    }
}
static mut _last_10: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn __cpp2rust_init_globals() {}

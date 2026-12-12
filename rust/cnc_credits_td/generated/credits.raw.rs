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
pub type ColorType = u32;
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
pub const TextPrintType_TPF_GREEN12_GRAD: TextPrintType = 9;
pub const TextPrintType_TPF_CENTER: TextPrintType = 256;
pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;
pub unsafe fn operator_bitor_0(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return (((a as i32) | (b as i32)) as TextPrintType);
}
pub type VolType = u8;
pub const VolType_VOL_OFF: VolType = 0;
pub const VolType_VOL_0: VolType = 0;
pub const VolType_VOL_1: VolType = 25;
pub type VocType = libc::c_char;
pub const VocType_VOC_NONE: VocType = -1;
pub const VocType_VOC_UP: VocType = 69;
pub const VocType_VOC_DOWN: VocType = 70;
pub unsafe fn ABS_1(mut a: i32) -> i32 {
    return if ((a) < (0)) { -a } else { a };
}
pub unsafe fn MAX_2(mut a: i32, mut b: i32) -> i32 {
    return if ((b) > (a)) { b } else { a };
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
pub struct GraphicViewPortClass {
    pub Width: i32,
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
pub struct HouseClass {
    pub Tiberium: i32,
    pub Credits: i32,
}
impl HouseClass {
    pub unsafe fn Available_Money(this: *const Self) -> i32 {
        return (((*this).Tiberium) + ((*this).Credits));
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
pub struct DisplayClass {}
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
pub struct TabClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CreditClass {
    pub Credits: i32,
    pub Current: i32,
    pub IsToRedraw: u32,
    pub IsUp: u32,
    pub IsAudible: u32,
    Countdown: i32,
}
impl DefaultConstructibleUnsafe for CreditClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Credits).write(0_i32);
        (&raw mut (*this).Current).write(0_i32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).IsUp).write(0_u32);
        (&raw mut (*this).IsAudible).write(0_u32);
        (&raw mut (*this).Countdown).write(0_i32);
        (*this).IsToRedraw = (false as u32);
        (*this).IsUp = (false as u32);
        (*this).IsAudible = (false as u32);
        (*this).Credits = 0;
        (*this).Current = 0;
        (*this).Countdown = 0;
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
        let mut factor: i32 = (unsafe { Get_Resolution_Factor_6() });
        let mut xx: i32 = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)),
            )
        }) - ((120) << (factor)));
        if (forced) || ((*this).IsToRedraw != 0) {
            if ((*this).IsAudible != 0) {
                if ((*this).IsUp != 0) {
                    (unsafe { Sound_Effect_7(VocType_VOC_UP, VolType_VOL_1, 1, 0_i16) });
                } else {
                    (unsafe { Sound_Effect_7(VocType_VOC_DOWN, VolType_VOL_1, 1, 0_i16) });
                }
            }
            (unsafe { TabClass::Draw_Credits_Tab() });
            (unsafe {
                Fancy_Text_Print_8(
                    c"%ld".as_ptr(),
                    (xx as u32),
                    0_u32,
                    11_u32,
                    (ColorType_TBLACK as u32),
                    (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_0(
                                TextPrintType_TPF_GREEN12_GRAD,
                                TextPrintType_TPF_CENTER,
                            )
                        });
                        operator_bitor_0(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    }),
                    Box::new([((*this).Current).into()]),
                )
            });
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
        if (player_ptr).is_null() {
            return;
        }
        (*this).Credits =
            (unsafe { HouseClass::Available_Money(&raw const (*(player_ptr).cast_const())) });
        (*this).Credits = (unsafe { MAX_2((*this).Credits, 0) });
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
            adder = (unsafe { ABS_1(adder) });
            adder >>= 5;
            adder = (unsafe { Bound_9(adder, 1_i32, ((71) + (72))) });
            if (((*this).Current) > ((*this).Credits)) {
                adder = -adder;
            }
            (*this).Current += adder;
            (*this).Countdown = 1;
            if ((((*this).Current) - (adder)) != ((*this).Current)) {
                (*this).IsAudible = (true as u32);
                (*this).IsUp = (((adder) > (0)) as u32);
            }
        }
        (*this).IsToRedraw = (true as u32);
        if !(logic_only) {
            (unsafe {
                DisplayClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
                    false,
                )
            });
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}

use std::ffi::{c_char};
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
pub type VocType = c_char;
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
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Width: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone, Default)]
pub struct DisplayClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TabClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CreditClass {
    pub Credits: i32,
    pub Current: i32,
    pub IsToRedraw: u32,
    pub IsUp: u32,
    pub IsAudible: u32,
    pub Countdown: i32,
}
impl Default for CreditClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CreditClass = std::mem::zeroed();

                __v
            }
        }
    }
}
impl CreditClass {
    /// `CreditClass::CreditClass(void)` (`CREDITS.CPP:54-61`): the credit
    /// display starts null.
    pub unsafe fn construct(this: *mut Self) {
        (*this).IsToRedraw = (false as u32);
        (*this).IsUp = (false as u32);
        (*this).IsAudible = (false as u32);
        (*this).Credits = 0_i32;
        (*this).Current = 0_i32;
        (*this).Countdown = 0;
    }
}

impl CreditClass {
pub unsafe fn Graphic_Logic(this: *mut Self, mut forced: bool) {
        let mut factor: i32 = (unsafe { crate::resolution_factor() });
        let mut xx: i32 = ((crate::seen_width()) - ((120) << (factor)));
        if (forced) || ((*this).IsToRedraw != 0) {
            if ((*this).IsAudible != 0) {
                if ((*this).IsUp != 0) {
                    (unsafe { crate::rec_sound_effect(VocType_VOC_UP as i32, VolType_VOL_1 as i32, 1) });
                } else {
                    (unsafe { crate::rec_sound_effect(VocType_VOC_DOWN as i32, VolType_VOL_1 as i32, 1) });
                }
            }
            (unsafe { crate::rec_tab_draw() });
            (unsafe {
                crate::rec_text_print(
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
                    ((*this).Current) as i64,
                )
            });
            (*this).IsToRedraw = (false as u32);
            (*this).IsAudible = (false as u32);
        }
    }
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
            adder = (unsafe { crate::bound(adder, 1_i32, ((71) + (72))) });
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
            (unsafe { crate::rec_map_flag(false) });
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {}

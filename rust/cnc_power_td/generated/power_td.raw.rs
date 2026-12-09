extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTHELD: GadgetClass_FlagEnum = 2;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_LEFTUP: GadgetClass_FlagEnum = 8;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
pub type MouseType = libc::c_char;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub type WindowIndexType = u32;
pub const WindowIndexType_WINDOWX: WindowIndexType = 0;
pub const WindowIndexType_WINDOWY: WindowIndexType = 1;
pub const WindowIndexType_WINDOWWIDTH: WindowIndexType = 2;
pub const WindowIndexType_WINDOWHEIGHT: WindowIndexType = 3;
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
pub struct HouseClass {
    pub Power: i32,
    pub Drain: i32,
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
pub struct MixFileClass {}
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
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsSticky: u32,
}
impl GadgetClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct RadarClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct MouseClass {
    pub IsSidebarActive: u32,
    pub RadWidth: i32,
    pub RadY: i32,
    pub RadHeight: i32,
}
pub type PowerClass_PowerEnums = u32;
pub const PowerClass_PowerEnums_POWER_STEP_LEVEL: PowerClass_PowerEnums = 100;
pub const PowerClass_PowerEnums_POWER_STEP_FACTOR: PowerClass_PowerEnums = 6;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
struct PowerClass_PowerButtonClass {}
impl DefaultConstructibleUnsafe for PowerClass_PowerButtonClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for PowerClass_PowerButtonClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PowerClass_PowerButtonClass =
                    <PowerClass_PowerButtonClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct PowerClass {
    pub PowX: i32,
    pub PowY: i32,
    pub PowWidth: i32,
    pub PowHeight: i32,
    pub PowLineSpace: i32,
    pub PowLineWidth: i32,
    pub IsToRedraw: u32,
    IsActive: u32,
    RecordedDrain: i32,
    RecordedPower: i32,
    DesiredDrainHeight: i32,
    DesiredPowerHeight: i32,
    DrainHeight: i32,
    PowerHeight: i32,
    DrainBounce: i32,
    PowerBounce: i32,
    PowerDir: i16,
    DrainDir: i16,
}
impl DefaultConstructibleUnsafe for PowerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).PowX).write(0_i32);
        (&raw mut (*this).PowY).write(0_i32);
        (&raw mut (*this).PowWidth).write(0_i32);
        (&raw mut (*this).PowHeight).write(0_i32);
        (&raw mut (*this).PowLineSpace).write(0_i32);
        (&raw mut (*this).PowLineWidth).write(0_i32);
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).RecordedDrain).write(0_i32);
        (&raw mut (*this).RecordedPower).write(0_i32);
        (&raw mut (*this).DesiredDrainHeight).write(0_i32);
        (&raw mut (*this).DesiredPowerHeight).write(0_i32);
        (&raw mut (*this).DrainHeight).write(0_i32);
        (&raw mut (*this).PowerHeight).write(0_i32);
        (&raw mut (*this).DrainBounce).write(0_i32);
        (&raw mut (*this).PowerBounce).write(0_i32);
        (&raw mut (*this).PowerDir).write(0_i16);
        (&raw mut (*this).DrainDir).write(0_i16);
        (*this).IsToRedraw = (false as u32);
        (*this).RecordedDrain = -1_i32;
        (*this).RecordedPower = -1_i32;
        (*this).DesiredDrainHeight = 0;
        (*this).DesiredPowerHeight = 0;
        (*this).DrainHeight = 0;
        (*this).PowerHeight = 0;
        (*this).PowerBounce = 0;
        (*this).DrainBounce = 0;
        (*this).DrainDir = 0_i16;
        (*this).PowerDir = 0_i16;
    }
}
impl Default for PowerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PowerClass = <PowerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut _modtable_10: std::cell::LazyCell<[i32; 13]> = std::cell::LazyCell::new(|| unsafe {
    [0, -1_i32, 0, 1, 0, -1_i32, -2_i32, -1_i32, 0, 1, 2, 1, 0]
});
static mut PowerShape_6: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
static mut PowerBarShape_7: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
static mut PowerButton_5: std::cell::LazyCell<PowerClass_PowerButtonClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: PowerClass_PowerButtonClass = <PowerClass_PowerButtonClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
impl PowerClass {
    unsafe fn Init_Clear(&mut self) {
        (unsafe { RadarClass::Init_Clear((self as *mut PowerClass)) });
        self.RecordedDrain = -1_i32;
        self.RecordedPower = -1_i32;
        self.DesiredDrainHeight = 0;
        self.DesiredPowerHeight = 0;
        self.DrainHeight = 0;
        self.PowerHeight = 0;
        self.PowerBounce = 0;
        self.DrainBounce = 0;
        self.DrainDir = 0_i16;
        self.PowerDir = 0_i16;
    }
}
impl PowerClass {
    unsafe fn One_Time(&mut self) {
        (unsafe { RadarClass::One_Time((self as *mut PowerClass)) });
        let factor: i32 = (unsafe { Get_Resolution_Factor_8() });
        self.PowX = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
            )
        }) - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)).RadWidth));
        self.PowY = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)).RadY)
            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)).RadHeight))
            + ((13) << (factor)));
        self.PowWidth = ((8) << (factor));
        self.PowHeight = ((unsafe {
            GraphicViewPortClass::Get_Height(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
            )
        }) - (self.PowY));
        self.PowLineSpace = ((5) << (factor));
        self.PowLineWidth = ((self.PowWidth) - (4));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_5)).X = self.PowX;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_5)).Y = self.PowY;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_5)).Width =
            ((self.PowWidth) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_5)).Height = self.PowHeight;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerShape_6)) = (unsafe {
            MixFileClass::Retrieve(if ((factor) != 0) {
                c"HPOWER.SHP".as_ptr()
            } else {
                c"POWER.SHP".as_ptr()
            })
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_7)) =
            (unsafe { Hires_Retrieve_9((c"PWRBAR.SHP".as_ptr()).cast_mut()) });
    }
}
impl PowerClass {
    unsafe fn Draw_It(&mut self, complete: bool) {
        let power_color: i32 = 0_i32;
        if (complete) || (self.IsToRedraw != 0) {
            if (unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                )
            }) {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)).IsSidebarActive != 0) {
                    self.IsToRedraw = (false as u32);
                    let bottom: i32 = (((self.PowY) + (self.PowHeight)) - (1));
                    let power_height: i32 = if ((self.PowerHeight) == (self.DesiredPowerHeight)) {
                        ((self.PowerHeight)
                            + (((*std::cell::LazyCell::force_mut(&mut *&raw mut _modtable_10))
                                [(self.PowerBounce) as usize])
                                * (self.PowerDir as i32)))
                    } else {
                        self.PowerHeight
                    };
                    let drain_height: i32 = if ((self.DrainHeight) == (self.DesiredDrainHeight)) {
                        ((self.DrainHeight)
                            + (((*std::cell::LazyCell::force_mut(&mut *&raw mut _modtable_10))
                                [(self.DrainBounce) as usize])
                                * (self.DrainDir as i32)))
                    } else {
                        self.DrainHeight
                    };
                    power_height = (unsafe { Bound_11(power_height, 0, ((self.PowHeight) - (2))) });
                    drain_height = (unsafe { Bound_11(drain_height, 0, ((self.PowHeight) - (2))) });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWX) as usize] = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWY) as usize] = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWWIDTH) as usize] = (unsafe {
                        GraphicViewPortClass::Get_Width(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWHEIGHT) as usize] = ((bottom) - (power_height));
                    (unsafe {
                        let _x: i32 = self.PowX;
                        let _y: i32 = self.PowY;
                        CC_Draw_Shape_12(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_7)),
                            0,
                            _x,
                            _y,
                            WindowNumberType_WINDOW_CUSTOM,
                            16_u16,
                        )
                    });
                    (unsafe {
                        let _x: i32 = self.PowX;
                        let _y: i32 = ((self.PowY) + (100));
                        CC_Draw_Shape_12(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_7)),
                            1,
                            _x,
                            _y,
                            WindowNumberType_WINDOW_CUSTOM,
                            16_u16,
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWY) as usize] = ((bottom) - (power_height));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWHEIGHT) as usize] = ((unsafe {
                        GraphicViewPortClass::Get_Height(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
                        )
                    })
                        - ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                            [(WindowNumberType_WINDOW_CUSTOM) as usize]
                            [(WindowIndexType_WINDOWY) as usize]));
                    if (power_height != 0) {
                        power_color = 0;
                        if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3)))
                            .Drain)
                            > ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3)))
                                .Power))
                        {
                            power_color = 2;
                        }
                        if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3)))
                            .Drain)
                            > (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3)))
                                .Power)
                                * (2)))
                        {
                            power_color = 4;
                        }
                        (unsafe {
                            let _x: i32 = self.PowX;
                            let _y: i32 = ((self.PowY)
                                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                                    [(WindowNumberType_WINDOW_CUSTOM) as usize]
                                    [(WindowIndexType_WINDOWY) as usize]));
                            CC_Draw_Shape_12(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_7)),
                                ((2) + (power_color)),
                                _x,
                                _y,
                                WindowNumberType_WINDOW_CUSTOM,
                                16_u16,
                            )
                        });
                        (unsafe {
                            let _x: i32 = self.PowX;
                            let _y: i32 = (((self.PowY)
                                - ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut WindowList_2,
                                ))[(WindowNumberType_WINDOW_CUSTOM) as usize]
                                    [(WindowIndexType_WINDOWY) as usize]))
                                + (100));
                            CC_Draw_Shape_12(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_7)),
                                ((3) + (power_color)),
                                _x,
                                _y,
                                WindowNumberType_WINDOW_CUSTOM,
                                16_u16,
                            )
                        });
                    }
                    (unsafe {
                        CC_Draw_Shape_12(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerShape_6)),
                            0,
                            self.PowX,
                            (((bottom) - (drain_height)) + (1)),
                            WindowNumberType_WINDOW_MAIN,
                            0_u16,
                        )
                    });
                }
                (unsafe {
                    GraphicViewPortClass::Unlock(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                    )
                });
            }
        }
        (unsafe { RadarClass::Draw_It((self as *mut PowerClass), complete) });
    }
}
impl PowerClass {
    unsafe fn AI(&mut self, input: *mut i32, x: i32, y: i32) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)).IsSidebarActive != 0) {
            let olddrain: i32 = self.DrainHeight;
            let oldpower: i32 = self.PowerHeight;
            if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Power)
                != (self.RecordedPower))
            {
                self.DesiredPowerHeight = (unsafe {
                    PowerClass::Power_Height(
                        (self as *mut PowerClass),
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Power,
                    )
                });
                self.RecordedPower =
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Power;
                self.PowerBounce = 12;
                if ((self.PowerHeight) > (self.DesiredPowerHeight)) {
                    self.PowerDir = (-1_i32 as i16);
                } else if ((self.PowerHeight) < (self.DesiredPowerHeight)) {
                    self.PowerDir = 1_i16;
                } else {
                    self.PowerBounce = 0;
                }
            }
            if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Drain)
                != (self.RecordedDrain))
            {
                self.DesiredDrainHeight = (unsafe {
                    PowerClass::Power_Height(
                        (self as *mut PowerClass),
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Drain,
                    )
                });
                self.RecordedDrain =
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Drain;
                self.DrainBounce = 12;
                if ((self.DrainHeight) > (self.DesiredDrainHeight)) {
                    self.DrainDir = (-1_i32 as i16);
                } else if ((self.DrainHeight) < (self.DesiredDrainHeight)) {
                    self.DrainDir = 1_i16;
                } else {
                    self.DrainBounce = 0;
                }
            }
            if (self.DrainBounce != 0) && ((self.DrainHeight) == (self.DesiredDrainHeight)) {
                self.IsToRedraw = (true as u32);
                (unsafe { RadarClass::Flag_To_Redraw((self as *mut PowerClass), false) });
                self.DrainBounce.postfix_dec();
            } else {
                if ((self.DrainHeight) != (self.DesiredDrainHeight)) {
                    self.DrainHeight += (self.DrainDir as i32);
                }
            }
            if (self.PowerBounce != 0) && ((self.PowerHeight) == (self.DesiredPowerHeight)) {
                self.IsToRedraw = (true as u32);
                (unsafe { RadarClass::Flag_To_Redraw((self as *mut PowerClass), false) });
                self.PowerBounce.postfix_dec();
            } else {
                if ((self.PowerHeight) != (self.DesiredPowerHeight)) {
                    self.PowerHeight += (self.PowerDir as i32);
                }
            }
            if ((olddrain) != (self.DrainHeight)) || ((oldpower) != (self.PowerHeight)) {
                self.IsToRedraw = (true as u32);
                (unsafe { RadarClass::Flag_To_Redraw((self as *mut PowerClass), false) });
            }
        }
        (unsafe { RadarClass::AI((self as *mut PowerClass), input, x, y) });
    }
}
impl PowerClass {
    unsafe fn Refresh_Cells(&mut self, cell: i16, list: *const i16) {
        if (((*list) as i32) == (32766)) {
            self.IsToRedraw = (true as u32);
            (unsafe { RadarClass::Flag_To_Redraw((self as *mut PowerClass), false) });
        }
        (unsafe { RadarClass::Refresh_Cells((self as *mut PowerClass), cell, list) });
    }
}
impl PowerClass {
    unsafe fn Power_Height(this: *mut Self, mut value: i32) -> i32 {
        let mut num: i32 = ((value) / (PowerClass_PowerEnums_POWER_STEP_LEVEL as i32));
        let mut retval: i32 = 0;
        {
            let mut lp: i32 = 0;
            'loop_: while ((lp) < (num)) {
                'for_body: {
                    retval = ((retval)
                        + (((((*this).PowHeight) - (2)) - (retval))
                            / (PowerClass_PowerEnums_POWER_STEP_FACTOR as i32)));
                    value -= (PowerClass_PowerEnums_POWER_STEP_LEVEL as i32);
                }
                lp.postfix_inc();
            }
        }
        if (value != 0) {
            retval = ((retval)
                + (((((((*this).PowHeight) - (2)) - (retval))
                    / (PowerClass_PowerEnums_POWER_STEP_FACTOR as i32))
                    * (value))
                    / (PowerClass_PowerEnums_POWER_STEP_LEVEL as i32)));
        }
        retval = (unsafe { Bound_11(retval, 0, (((*this).PowHeight) - (2))) });
        return (retval);
    }
}
impl PowerClass_PowerButtonClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)).IsSidebarActive != 0) {
            return ((false) as i32);
        }
        (unsafe {
            MouseClass::Override_Mouse_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)),
                MouseType_MOUSE_NORMAL,
                false,
            )
        });
        if ((unsafe {
            HouseClass::Power_Fraction(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))
                    .cast_const()),
            )
        }) < (256))
            && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Power) > (0))
        {
            (unsafe {
                MouseClass::Help_Text(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)),
                    683,
                    -1_i32,
                    -1_i32,
                    3,
                    false,
                    0,
                )
            });
        } else {
            (unsafe {
                MouseClass::Help_Text(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)),
                    682,
                    -1_i32,
                    -1_i32,
                    3,
                    false,
                    0,
                )
            });
        }
        (unsafe { GadgetClass::Action((self as *mut PowerClass_PowerButtonClass), flags, key) });
        return ((true) as i32);
    }
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("MouseClass::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for RadarClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("RadarClass::default_constructor is never defined")
    }
}
unsafe impl GadgetClass for PowerClass_PowerButtonClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)).IsSidebarActive != 0) {
            return ((false) as i32);
        }
        (unsafe {
            MouseClass::Override_Mouse_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)),
                MouseType_MOUSE_NORMAL,
                false,
            )
        });
        if ((unsafe {
            HouseClass::Power_Fraction(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))
                    .cast_const()),
            )
        }) < (256))
            && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Power) > (0))
        {
            (unsafe {
                MouseClass::Help_Text(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)),
                    683,
                    -1_i32,
                    -1_i32,
                    3,
                    false,
                    0,
                )
            });
        } else {
            (unsafe {
                MouseClass::Help_Text(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)),
                    682,
                    -1_i32,
                    -1_i32,
                    3,
                    false,
                    0,
                )
            });
        }
        (unsafe { GadgetClass::Action((self as *mut PowerClass_PowerButtonClass), flags, key) });
        return ((true) as i32);
    }
}
unsafe impl RadarClass for PowerClass {
    unsafe fn One_Time(&mut self) {
        (unsafe { RadarClass::One_Time((self as *mut PowerClass)) });
        let factor: i32 = (unsafe { Get_Resolution_Factor_8() });
        self.PowX = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
            )
        }) - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)).RadWidth));
        self.PowY = ((((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)).RadY)
            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)).RadHeight))
            + ((13) << (factor)));
        self.PowWidth = ((8) << (factor));
        self.PowHeight = ((unsafe {
            GraphicViewPortClass::Get_Height(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
            )
        }) - (self.PowY));
        self.PowLineSpace = ((5) << (factor));
        self.PowLineWidth = ((self.PowWidth) - (4));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_5)).X = self.PowX;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_5)).Y = self.PowY;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_5)).Width =
            ((self.PowWidth) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_5)).Height = self.PowHeight;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerShape_6)) = (unsafe {
            MixFileClass::Retrieve(if ((factor) != 0) {
                c"HPOWER.SHP".as_ptr()
            } else {
                c"POWER.SHP".as_ptr()
            })
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_7)) =
            (unsafe { Hires_Retrieve_9((c"PWRBAR.SHP".as_ptr()).cast_mut()) });
    }
    unsafe fn Init_Clear(&mut self) {
        (unsafe { RadarClass::Init_Clear((self as *mut PowerClass)) });
        self.RecordedDrain = -1_i32;
        self.RecordedPower = -1_i32;
        self.DesiredDrainHeight = 0;
        self.DesiredPowerHeight = 0;
        self.DrainHeight = 0;
        self.PowerHeight = 0;
        self.PowerBounce = 0;
        self.DrainBounce = 0;
        self.DrainDir = 0_i16;
        self.PowerDir = 0_i16;
    }
    unsafe fn Draw_It(&mut self, complete: bool) {
        let power_color: i32 = 0_i32;
        if (complete) || (self.IsToRedraw != 0) {
            if (unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                )
            }) {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)).IsSidebarActive != 0) {
                    self.IsToRedraw = (false as u32);
                    let bottom: i32 = (((self.PowY) + (self.PowHeight)) - (1));
                    let power_height: i32 = if ((self.PowerHeight) == (self.DesiredPowerHeight)) {
                        ((self.PowerHeight)
                            + (((*std::cell::LazyCell::force_mut(&mut *&raw mut _modtable_10))
                                [(self.PowerBounce) as usize])
                                * (self.PowerDir as i32)))
                    } else {
                        self.PowerHeight
                    };
                    let drain_height: i32 = if ((self.DrainHeight) == (self.DesiredDrainHeight)) {
                        ((self.DrainHeight)
                            + (((*std::cell::LazyCell::force_mut(&mut *&raw mut _modtable_10))
                                [(self.DrainBounce) as usize])
                                * (self.DrainDir as i32)))
                    } else {
                        self.DrainHeight
                    };
                    power_height = (unsafe { Bound_11(power_height, 0, ((self.PowHeight) - (2))) });
                    drain_height = (unsafe { Bound_11(drain_height, 0, ((self.PowHeight) - (2))) });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWX) as usize] = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWY) as usize] = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWWIDTH) as usize] = (unsafe {
                        GraphicViewPortClass::Get_Width(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWHEIGHT) as usize] = ((bottom) - (power_height));
                    (unsafe {
                        let _x: i32 = self.PowX;
                        let _y: i32 = self.PowY;
                        CC_Draw_Shape_12(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_7)),
                            0,
                            _x,
                            _y,
                            WindowNumberType_WINDOW_CUSTOM,
                            16_u16,
                        )
                    });
                    (unsafe {
                        let _x: i32 = self.PowX;
                        let _y: i32 = ((self.PowY) + (100));
                        CC_Draw_Shape_12(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_7)),
                            1,
                            _x,
                            _y,
                            WindowNumberType_WINDOW_CUSTOM,
                            16_u16,
                        )
                    });
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWY) as usize] = ((bottom) - (power_height));
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                        [(WindowNumberType_WINDOW_CUSTOM) as usize]
                        [(WindowIndexType_WINDOWHEIGHT) as usize] = ((unsafe {
                        GraphicViewPortClass::Get_Height(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_0)),
                        )
                    })
                        - ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                            [(WindowNumberType_WINDOW_CUSTOM) as usize]
                            [(WindowIndexType_WINDOWY) as usize]));
                    if (power_height != 0) {
                        power_color = 0;
                        if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3)))
                            .Drain)
                            > ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3)))
                                .Power))
                        {
                            power_color = 2;
                        }
                        if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3)))
                            .Drain)
                            > (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3)))
                                .Power)
                                * (2)))
                        {
                            power_color = 4;
                        }
                        (unsafe {
                            let _x: i32 = self.PowX;
                            let _y: i32 = ((self.PowY)
                                - ((*std::cell::LazyCell::force_mut(&mut *&raw mut WindowList_2))
                                    [(WindowNumberType_WINDOW_CUSTOM) as usize]
                                    [(WindowIndexType_WINDOWY) as usize]));
                            CC_Draw_Shape_12(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_7)),
                                ((2) + (power_color)),
                                _x,
                                _y,
                                WindowNumberType_WINDOW_CUSTOM,
                                16_u16,
                            )
                        });
                        (unsafe {
                            let _x: i32 = self.PowX;
                            let _y: i32 = (((self.PowY)
                                - ((*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut WindowList_2,
                                ))[(WindowNumberType_WINDOW_CUSTOM) as usize]
                                    [(WindowIndexType_WINDOWY) as usize]))
                                + (100));
                            CC_Draw_Shape_12(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_7)),
                                ((3) + (power_color)),
                                _x,
                                _y,
                                WindowNumberType_WINDOW_CUSTOM,
                                16_u16,
                            )
                        });
                    }
                    (unsafe {
                        CC_Draw_Shape_12(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerShape_6)),
                            0,
                            self.PowX,
                            (((bottom) - (drain_height)) + (1)),
                            WindowNumberType_WINDOW_MAIN,
                            0_u16,
                        )
                    });
                }
                (unsafe {
                    GraphicViewPortClass::Unlock(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                    )
                });
            }
        }
        (unsafe { RadarClass::Draw_It((self as *mut PowerClass), complete) });
    }
    unsafe fn AI(&mut self, input: *mut i32, x: i32, y: i32) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_4)).IsSidebarActive != 0) {
            let olddrain: i32 = self.DrainHeight;
            let oldpower: i32 = self.PowerHeight;
            if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Power)
                != (self.RecordedPower))
            {
                self.DesiredPowerHeight = (unsafe {
                    PowerClass::Power_Height(
                        (self as *mut PowerClass),
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Power,
                    )
                });
                self.RecordedPower =
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Power;
                self.PowerBounce = 12;
                if ((self.PowerHeight) > (self.DesiredPowerHeight)) {
                    self.PowerDir = (-1_i32 as i16);
                } else if ((self.PowerHeight) < (self.DesiredPowerHeight)) {
                    self.PowerDir = 1_i16;
                } else {
                    self.PowerBounce = 0;
                }
            }
            if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Drain)
                != (self.RecordedDrain))
            {
                self.DesiredDrainHeight = (unsafe {
                    PowerClass::Power_Height(
                        (self as *mut PowerClass),
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Drain,
                    )
                });
                self.RecordedDrain =
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_3))).Drain;
                self.DrainBounce = 12;
                if ((self.DrainHeight) > (self.DesiredDrainHeight)) {
                    self.DrainDir = (-1_i32 as i16);
                } else if ((self.DrainHeight) < (self.DesiredDrainHeight)) {
                    self.DrainDir = 1_i16;
                } else {
                    self.DrainBounce = 0;
                }
            }
            if (self.DrainBounce != 0) && ((self.DrainHeight) == (self.DesiredDrainHeight)) {
                self.IsToRedraw = (true as u32);
                (unsafe { RadarClass::Flag_To_Redraw((self as *mut PowerClass), false) });
                self.DrainBounce.postfix_dec();
            } else {
                if ((self.DrainHeight) != (self.DesiredDrainHeight)) {
                    self.DrainHeight += (self.DrainDir as i32);
                }
            }
            if (self.PowerBounce != 0) && ((self.PowerHeight) == (self.DesiredPowerHeight)) {
                self.IsToRedraw = (true as u32);
                (unsafe { RadarClass::Flag_To_Redraw((self as *mut PowerClass), false) });
                self.PowerBounce.postfix_dec();
            } else {
                if ((self.PowerHeight) != (self.DesiredPowerHeight)) {
                    self.PowerHeight += (self.PowerDir as i32);
                }
            }
            if ((olddrain) != (self.DrainHeight)) || ((oldpower) != (self.PowerHeight)) {
                self.IsToRedraw = (true as u32);
                (unsafe { RadarClass::Flag_To_Redraw((self as *mut PowerClass), false) });
            }
        }
        (unsafe { RadarClass::AI((self as *mut PowerClass), input, x, y) });
    }
    unsafe fn Refresh_Cells(&mut self, cell: i16, list: *const i16) {
        if (((*list) as i32) == (32766)) {
            self.IsToRedraw = (true as u32);
            (unsafe { RadarClass::Flag_To_Redraw((self as *mut PowerClass), false) });
        }
        (unsafe { RadarClass::Refresh_Cells((self as *mut PowerClass), cell, list) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PowerShape_6);
    std::cell::LazyCell::force(&*&raw const PowerBarShape_7);
    std::cell::LazyCell::force(&*&raw const PowerButton_5);
}

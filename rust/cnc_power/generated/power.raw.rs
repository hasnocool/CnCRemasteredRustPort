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
    pub BrightColor: u8,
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
pub struct MFCD {}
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
}
pub type PowerClass_PowerEnums = u32;
pub const PowerClass_PowerEnums_POWER_X: PowerClass_PowerEnums = 240;
pub const PowerClass_PowerEnums_POWER_Y: PowerClass_PowerEnums = 97;
pub const PowerClass_PowerEnums_POWER_HEIGHT: PowerClass_PowerEnums = 80;
pub const PowerClass_PowerEnums_POWER_WIDTH: PowerClass_PowerEnums = 8;
pub const PowerClass_PowerEnums_POWER_LINE_SPACE: PowerClass_PowerEnums = 5;
pub const PowerClass_PowerEnums_POWER_LINE_WIDTH: PowerClass_PowerEnums = 3;
pub const PowerClass_PowerEnums_POWER_STEP_LEVEL: PowerClass_PowerEnums = 100;
pub const PowerClass_PowerEnums_POWER_STEP_FACTOR: PowerClass_PowerEnums = 5;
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
    pub IsToRedraw: u32,
    IsActive: u32,
    FlashTimer: u32,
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
        (&raw mut (*this).IsToRedraw).write((false as u32));
        (&raw mut (*this).IsActive).write((false as u32));
        (&raw mut (*this).FlashTimer).write(0_u32);
        (&raw mut (*this).RecordedDrain).write(-1_i32);
        (&raw mut (*this).RecordedPower).write(-1_i32);
        (&raw mut (*this).DesiredDrainHeight).write(0);
        (&raw mut (*this).DesiredPowerHeight).write(0);
        (&raw mut (*this).DrainHeight).write(0);
        (&raw mut (*this).PowerHeight).write(0);
        (&raw mut (*this).DrainBounce).write(0);
        (&raw mut (*this).PowerBounce).write(0);
        (&raw mut (*this).PowerDir).write(0_i16);
        (&raw mut (*this).DrainDir).write(0_i16);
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
static mut _modtable_7: std::cell::LazyCell<[i32; 13]> = std::cell::LazyCell::new(|| unsafe {
    [0, -1_i32, 0, 1, 0, -1_i32, -2_i32, -1_i32, 0, 1, 2, 1, 0]
});
static mut PowerShape_5: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
static mut PowerBarShape_6: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
static mut PowerButton_4: std::cell::LazyCell<PowerClass_PowerButtonClass> =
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
        self.FlashTimer = 0_u32;
    }
}
impl PowerClass {
    unsafe fn One_Time(&mut self) {
        (unsafe { RadarClass::One_Time((self as *mut PowerClass)) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_4)).X =
            ((PowerClass_PowerEnums_POWER_X as i32) * (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_4)).Y =
            ((PowerClass_PowerEnums_POWER_Y as i32) * (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_4)).Width =
            (((PowerClass_PowerEnums_POWER_WIDTH as i32) * (1)) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_4)).Height =
            ((PowerClass_PowerEnums_POWER_HEIGHT as i32) * (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerShape_5)) =
            (unsafe { MFCD::Retrieve(c"POWER.SHP".as_ptr()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_6)) =
            (unsafe { MFCD::Retrieve(c"POWERBAR.SHP".as_ptr()) });
    }
}
impl PowerClass {
    unsafe fn Draw_It(&mut self, complete: bool) {
        if (complete) || (self.IsToRedraw != 0) {
            if (unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))),
                )
            }) {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_3)).IsSidebarActive != 0) {
                    self.IsToRedraw = (false as u32);
                    let flags: u16 = 0_u16;
                    let remap: *const ::libc::c_void = std::ptr::null();
                    if ((self.FlashTimer) > (1_u32))
                        && ((((self.FlashTimer).wrapping_rem(3_u32)) & (1_u32)) != (0_u32))
                    {
                        flags = (((flags as i32) | (256)) as u16);
                        remap = ((*std::cell::LazyCell::force_mut(&mut *&raw mut FadingRed_2))
                            .as_mut_ptr()
                            as *const ::libc::c_void);
                    }
                    (unsafe {
                        CC_Draw_Shape_8(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_6)),
                            0,
                            ((240) * (1)),
                            ((88) * (1)),
                            WindowNumberType_WINDOW_MAIN,
                            ((((flags as i32) | (0)) | (16)) as u16),
                            remap,
                        )
                    });
                    let bottom: i32 = ((((PowerClass_PowerEnums_POWER_Y as i32)
                        + (PowerClass_PowerEnums_POWER_HEIGHT as i32))
                        - (1))
                        * (1));
                    let power_height: i32 = if ((self.PowerHeight) == (self.DesiredPowerHeight)) {
                        ((self.PowerHeight)
                            + (((*std::cell::LazyCell::force_mut(&mut *&raw mut _modtable_7))
                                [(self.PowerBounce) as usize])
                                * (self.PowerDir as i32)))
                    } else {
                        self.PowerHeight
                    };
                    let drain_height: i32 = if ((self.DrainHeight) == (self.DesiredDrainHeight)) {
                        ((self.DrainHeight)
                            + (((*std::cell::LazyCell::force_mut(&mut *&raw mut _modtable_7))
                                [(self.DrainBounce) as usize])
                                * (self.DrainDir as i32)))
                    } else {
                        self.DrainHeight
                    };
                    power_height = (unsafe {
                        Bound_9(
                            power_height,
                            0,
                            ((PowerClass_PowerEnums_POWER_HEIGHT as i32) - (2)),
                        )
                    });
                    drain_height = (unsafe {
                        Bound_9(
                            drain_height,
                            0,
                            ((PowerClass_PowerEnums_POWER_HEIGHT as i32) - (2)),
                        )
                    });
                    if (power_height != 0) {
                        let color1: i32 = 3;
                        let color2: i32 = 4;
                        if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1)))
                            .Drain)
                            > ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1)))
                                .Power))
                        {
                            color1 = 214;
                            color2 = 211;
                        }
                        if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1)))
                            .Drain)
                            > (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1)))
                                .Power)
                                * (2)))
                        {
                            color1 = 235;
                            color2 = 230;
                        }
                        bottom = (((175) * (1)) + (1));
                        (unsafe {
                            let _sy: i32 = ((bottom) - (power_height));
                            let _dy: i32 = bottom;
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_0,
                                ))),
                                ((245) * (1)),
                                _sy,
                                (((245) * (1)) + (1)),
                                _dy,
                                (color2 as u8),
                            )
                        });
                        (unsafe {
                            let _sy: i32 = ((bottom) - (power_height));
                            let _dy: i32 = bottom;
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_0,
                                ))),
                                ((246) * (1)),
                                _sy,
                                (((246) * (1)) + (1)),
                                _dy,
                                (color1 as u8),
                            )
                        });
                    }
                    (unsafe {
                        CC_Draw_Shape_8(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerShape_5)),
                            0,
                            (((PowerClass_PowerEnums_POWER_X as i32) * (1)) + (1)),
                            ((bottom) - ((drain_height) + ((2) * (1)))),
                            WindowNumberType_WINDOW_MAIN,
                            (((flags as i32) | (0)) as u16),
                            remap,
                        )
                    });
                }
                (unsafe {
                    GraphicViewPortClass::Unlock(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))),
                    )
                });
            };
        }
        (unsafe { RadarClass::Draw_It((self as *mut PowerClass), complete) });
    }
}
impl PowerClass {
    unsafe fn AI(&mut self, input: *mut i32, x: i32, y: i32) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_3)).IsSidebarActive != 0) {
            let olddrain: i32 = self.DrainHeight;
            let oldpower: i32 = self.PowerHeight;
            if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Power)
                != (self.RecordedPower))
            {
                self.DesiredPowerHeight = (unsafe {
                    PowerClass::Power_Height(
                        (self as *mut PowerClass),
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Power,
                    )
                });
                self.RecordedPower =
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Power;
                self.PowerBounce = 12;
                if ((self.PowerHeight) > (self.DesiredPowerHeight)) {
                    self.PowerDir = (-1_i32 as i16);
                } else if ((self.PowerHeight) < (self.DesiredPowerHeight)) {
                    self.PowerDir = 1_i16;
                } else {
                    self.PowerBounce = 0;
                }
            }
            if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Drain)
                != (self.RecordedDrain))
            {
                self.DesiredDrainHeight = (unsafe {
                    PowerClass::Power_Height(
                        (self as *mut PowerClass),
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Drain,
                    )
                });
                self.RecordedDrain =
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Drain;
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
            if ((self.FlashTimer) > (0_u32)) {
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
                        + ((((PowerClass_PowerEnums_POWER_HEIGHT as i32) - (2)) - (retval))
                            / (PowerClass_PowerEnums_POWER_STEP_FACTOR as i32)));
                    value -= (PowerClass_PowerEnums_POWER_STEP_LEVEL as i32);
                }
                lp.postfix_inc();
            }
        }
        if (value != 0) {
            retval = ((retval)
                + ((((((PowerClass_PowerEnums_POWER_HEIGHT as i32) - (2)) - (retval))
                    / (PowerClass_PowerEnums_POWER_STEP_FACTOR as i32))
                    * (value))
                    / (PowerClass_PowerEnums_POWER_STEP_LEVEL as i32)));
        }
        retval = (unsafe {
            Bound_9(
                retval,
                0,
                ((PowerClass_PowerEnums_POWER_HEIGHT as i32) - (2)),
            )
        });
        return (retval);
    }
}
impl PowerClass_PowerButtonClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_3)).IsSidebarActive != 0) {
            return ((false) as i32);
        }
        (unsafe {
            MouseClass::Override_Mouse_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_3)),
                MouseType_MOUSE_NORMAL,
                false,
            )
        });
        if ((unsafe {
            HouseClass::Power_Fraction(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))
                    .cast_const()),
            )
        }) < (1))
            && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Power) > (0))
        {
            (unsafe {
                MouseClass::Help_Text(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_3)),
                    683,
                    -1_i32,
                    -1_i32,
                    ((*(unsafe { GadgetClass::Get_Color_Scheme() })).Color as i32),
                    false,
                    0,
                )
            });
        } else {
            (unsafe {
                MouseClass::Help_Text(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_3)),
                    682,
                    -1_i32,
                    -1_i32,
                    ((*(unsafe { GadgetClass::Get_Color_Scheme() })).Color as i32),
                    false,
                    0,
                )
            });
        }
        (unsafe { GadgetClass::Action((self as *mut PowerClass_PowerButtonClass), flags, key) });
        return ((true) as i32);
    }
}
impl PowerClass {
    pub unsafe fn Flash_Power(this: *mut Self) {
        (*this).FlashTimer = 15_u32;
        (*this).IsToRedraw = (true as u32);
        (unsafe { RadarClass::Flag_To_Redraw(this, false) });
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
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_3)).IsSidebarActive != 0) {
            return ((false) as i32);
        }
        (unsafe {
            MouseClass::Override_Mouse_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_3)),
                MouseType_MOUSE_NORMAL,
                false,
            )
        });
        if ((unsafe {
            HouseClass::Power_Fraction(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))
                    .cast_const()),
            )
        }) < (1))
            && (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Power) > (0))
        {
            (unsafe {
                MouseClass::Help_Text(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_3)),
                    683,
                    -1_i32,
                    -1_i32,
                    ((*(unsafe { GadgetClass::Get_Color_Scheme() })).Color as i32),
                    false,
                    0,
                )
            });
        } else {
            (unsafe {
                MouseClass::Help_Text(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_3)),
                    682,
                    -1_i32,
                    -1_i32,
                    ((*(unsafe { GadgetClass::Get_Color_Scheme() })).Color as i32),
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_4)).X =
            ((PowerClass_PowerEnums_POWER_X as i32) * (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_4)).Y =
            ((PowerClass_PowerEnums_POWER_Y as i32) * (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_4)).Width =
            (((PowerClass_PowerEnums_POWER_WIDTH as i32) * (1)) - (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerButton_4)).Height =
            ((PowerClass_PowerEnums_POWER_HEIGHT as i32) * (1));
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerShape_5)) =
            (unsafe { MFCD::Retrieve(c"POWER.SHP".as_ptr()) });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_6)) =
            (unsafe { MFCD::Retrieve(c"POWERBAR.SHP".as_ptr()) });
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
        self.FlashTimer = 0_u32;
    }
    unsafe fn Draw_It(&mut self, complete: bool) {
        if (complete) || (self.IsToRedraw != 0) {
            if (unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))),
                )
            }) {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_3)).IsSidebarActive != 0) {
                    self.IsToRedraw = (false as u32);
                    let flags: u16 = 0_u16;
                    let remap: *const ::libc::c_void = std::ptr::null();
                    if ((self.FlashTimer) > (1_u32))
                        && ((((self.FlashTimer).wrapping_rem(3_u32)) & (1_u32)) != (0_u32))
                    {
                        flags = (((flags as i32) | (256)) as u16);
                        remap = ((*std::cell::LazyCell::force_mut(&mut *&raw mut FadingRed_2))
                            .as_mut_ptr()
                            as *const ::libc::c_void);
                    }
                    (unsafe {
                        CC_Draw_Shape_8(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerBarShape_6)),
                            0,
                            ((240) * (1)),
                            ((88) * (1)),
                            WindowNumberType_WINDOW_MAIN,
                            ((((flags as i32) | (0)) | (16)) as u16),
                            remap,
                        )
                    });
                    let bottom: i32 = ((((PowerClass_PowerEnums_POWER_Y as i32)
                        + (PowerClass_PowerEnums_POWER_HEIGHT as i32))
                        - (1))
                        * (1));
                    let power_height: i32 = if ((self.PowerHeight) == (self.DesiredPowerHeight)) {
                        ((self.PowerHeight)
                            + (((*std::cell::LazyCell::force_mut(&mut *&raw mut _modtable_7))
                                [(self.PowerBounce) as usize])
                                * (self.PowerDir as i32)))
                    } else {
                        self.PowerHeight
                    };
                    let drain_height: i32 = if ((self.DrainHeight) == (self.DesiredDrainHeight)) {
                        ((self.DrainHeight)
                            + (((*std::cell::LazyCell::force_mut(&mut *&raw mut _modtable_7))
                                [(self.DrainBounce) as usize])
                                * (self.DrainDir as i32)))
                    } else {
                        self.DrainHeight
                    };
                    power_height = (unsafe {
                        Bound_9(
                            power_height,
                            0,
                            ((PowerClass_PowerEnums_POWER_HEIGHT as i32) - (2)),
                        )
                    });
                    drain_height = (unsafe {
                        Bound_9(
                            drain_height,
                            0,
                            ((PowerClass_PowerEnums_POWER_HEIGHT as i32) - (2)),
                        )
                    });
                    if (power_height != 0) {
                        let color1: i32 = 3;
                        let color2: i32 = 4;
                        if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1)))
                            .Drain)
                            > ((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1)))
                                .Power))
                        {
                            color1 = 214;
                            color2 = 211;
                        }
                        if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1)))
                            .Drain)
                            > (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1)))
                                .Power)
                                * (2)))
                        {
                            color1 = 235;
                            color2 = 230;
                        }
                        bottom = (((175) * (1)) + (1));
                        (unsafe {
                            let _sy: i32 = ((bottom) - (power_height));
                            let _dy: i32 = bottom;
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_0,
                                ))),
                                ((245) * (1)),
                                _sy,
                                (((245) * (1)) + (1)),
                                _dy,
                                (color2 as u8),
                            )
                        });
                        (unsafe {
                            let _sy: i32 = ((bottom) - (power_height));
                            let _dy: i32 = bottom;
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_0,
                                ))),
                                ((246) * (1)),
                                _sy,
                                (((246) * (1)) + (1)),
                                _dy,
                                (color1 as u8),
                            )
                        });
                    }
                    (unsafe {
                        CC_Draw_Shape_8(
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut PowerShape_5)),
                            0,
                            (((PowerClass_PowerEnums_POWER_X as i32) * (1)) + (1)),
                            ((bottom) - ((drain_height) + ((2) * (1)))),
                            WindowNumberType_WINDOW_MAIN,
                            (((flags as i32) | (0)) as u16),
                            remap,
                        )
                    });
                }
                (unsafe {
                    GraphicViewPortClass::Unlock(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))),
                    )
                });
            };
        }
        (unsafe { RadarClass::Draw_It((self as *mut PowerClass), complete) });
    }
    unsafe fn AI(&mut self, input: *mut i32, x: i32, y: i32) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_3)).IsSidebarActive != 0) {
            let olddrain: i32 = self.DrainHeight;
            let oldpower: i32 = self.PowerHeight;
            if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Power)
                != (self.RecordedPower))
            {
                self.DesiredPowerHeight = (unsafe {
                    PowerClass::Power_Height(
                        (self as *mut PowerClass),
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Power,
                    )
                });
                self.RecordedPower =
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Power;
                self.PowerBounce = 12;
                if ((self.PowerHeight) > (self.DesiredPowerHeight)) {
                    self.PowerDir = (-1_i32 as i16);
                } else if ((self.PowerHeight) < (self.DesiredPowerHeight)) {
                    self.PowerDir = 1_i16;
                } else {
                    self.PowerBounce = 0;
                }
            }
            if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Drain)
                != (self.RecordedDrain))
            {
                self.DesiredDrainHeight = (unsafe {
                    PowerClass::Power_Height(
                        (self as *mut PowerClass),
                        (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Drain,
                    )
                });
                self.RecordedDrain =
                    (*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_1))).Drain;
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
            if ((self.FlashTimer) > (0_u32)) {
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
    std::cell::LazyCell::force(&*&raw const PowerShape_5);
    std::cell::LazyCell::force(&*&raw const PowerBarShape_6);
    std::cell::LazyCell::force(&*&raw const PowerButton_4);
}

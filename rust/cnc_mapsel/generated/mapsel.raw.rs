extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type MouseType = u8;
pub const MouseType_MOUSE_NORMAL: MouseType = 0;
pub const MouseType_MOUSE_CAN_ATTACK: MouseType = 22;
pub const MouseType_MOUSE_COUNT: MouseType = 42;
pub type ColorType = u16;
pub const ColorType_WHITE: ColorType = 15;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
pub struct RGBClass {
    pub Red: u8,
    pub Green: u8,
    pub Blue: u8,
}
impl RGBClass {
    pub unsafe fn construct_1(this: *mut Self, mut red: u8, mut green: u8, mut blue: u8) {
        (&raw mut (*this).Red).write((((red as i32) >> (2)) as u8));
        (&raw mut (*this).Green).write((((green as i32) >> (2)) as u8));
        (&raw mut (*this).Blue).write((((blue as i32) >> (2)) as u8));
    }
}
impl DefaultConstructibleUnsafe for RGBClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Red).write(0_u8);
        (&raw mut (*this).Green).write(0_u8);
        (&raw mut (*this).Blue).write(0_u8);
    }
}
impl CopyAssignableUnsafe for RGBClass {
    unsafe fn copy_assign(this: *mut Self, rgb: *const RGBClass) -> *mut RGBClass {
        if (((this).cast_const()) == (rgb)) {
            return &mut (*this);
        }
        (*this).Red = (*rgb).Red;
        (*this).Green = (*rgb).Green;
        (*this).Blue = (*rgb).Blue;
        return &mut (*this);
    }
}
impl Default for RGBClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RGBClass = <RGBClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_0 = u32;
pub const anon_0_COLOR_COUNT: anon_0 = 256;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct PaletteClass {
    pub SetCalls: i32,
    Palette: [RGBClass; 256],
}
impl PaletteClass {
    pub unsafe fn operator_index_2(this: *mut Self, mut index: u32) -> *mut RGBClass {
        return &mut ((*this).Palette
            [((index).wrapping_rem((anon_0_COLOR_COUNT as u32))) as usize]);
    }
    pub unsafe fn operator_index_3(this: *const Self, mut index: u32) -> *const RGBClass {
        return &((*this).Palette[((index).wrapping_rem((anon_0_COLOR_COUNT as u32))) as usize]);
    }
    pub unsafe fn Set(this: *mut Self) {
        (*this).SetCalls.postfix_inc();
    }
}
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SetCalls).write(0);
        (&raw mut (*this).Palette).write(std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: RGBClass = <RGBClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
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
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_into(i32, to_i32)]
pub struct SystemTimerClass {}
impl SystemTimerClass {
    pub unsafe fn operator_call(this: *const Self) -> i32 {
        return (unsafe { Get_System_Tick_Count_3() });
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { Get_System_Tick_Count_3() });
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
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(u32, construct_1, value)]
pub struct BasicTimerClass_SystemTimerClass_ {
    Timer: SystemTimerClass,
    Started: u32,
}
impl BasicTimerClass_SystemTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<SystemTimerClass>::default());
        (&raw mut (*this).Started).write(
            ((unsafe { SystemTimerClass::operator_call(&raw const (*this).Timer) }) as u32)
                .wrapping_sub(set),
        );
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        return (((unsafe { SystemTimerClass::operator_call(&raw const (*this).Timer) }) as u32)
            .wrapping_sub((*this).Started));
    }
}
impl DestructibleUnsafe for BasicTimerClass_SystemTimerClass_ {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_from(u32, construct_1, value)]
#[cpp_into(u32, to_u32)]
pub struct CDTimerClass_SystemTimerClass_ {
    DelayTime: u32,
    WasStarted: bool,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
    }
    pub unsafe fn Value(this: *const Self) -> u32 {
        let mut remain: u32 = (*this).DelayTime;
        if (((*this).Started) != (4294967295_u32)) {
            let mut value: u32 =
                (unsafe { BasicTimerClass_SystemTimerClass_::Value((this).cast_const()) });
            if ((value) < (remain)) {
                return ((remain).wrapping_sub(value));
            } else {
                return ((0) as u32);
            }
        }
        return (remain);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (unsafe { CDTimerClass_SystemTimerClass_::Value(this) });
    }
}
impl DestructibleUnsafe for CDTimerClass_SystemTimerClass_ {
    unsafe fn destroy(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for CDTimerClass_SystemTimerClass_ {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CDTimerClass_SystemTimerClass_::construct_1(this, 0_u32);
        }
    }
}
pub static mut antmission_5: std::cell::LazyCell<[*const libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            std::ptr::null(),
            c"SCA01EA.INI".as_ptr(),
            c"SCA02EA.INI".as_ptr(),
            c"SCA03EA.INI".as_ptr(),
            c"SCA04EA.INI".as_ptr(),
        ]
    });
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
pub struct point {
    pub x: i32,
    pub y: i32,
}
pub static mut MapCoords_6: std::cell::LazyCell<[[[point; 3]; 14]; 2]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            [
                [
                    point { x: 185, y: 123 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 173, y: 112 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 196, y: 100 },
                    point { x: 200, y: 112 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 175, y: 113 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 187, y: 91 },
                    point { x: 202, y: 93 },
                    point { x: 206, y: 105 },
                ],
                [
                    point { x: 207, y: 161 },
                    point { x: 212, y: 172 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 172, y: 92 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 132, y: 119 },
                    point { x: 146, y: 125 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 199, y: 73 },
                    point { x: 205, y: 86 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 236, y: 114 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 219, y: 64 },
                    point { x: 225, y: 76 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 256, y: 69 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 262, y: 77 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 249, y: 97 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
            ],
            [
                [
                    point { x: 178, y: 105 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 163, y: 101 },
                    point { x: 163, y: 113 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 160, y: 89 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 142, y: 101 },
                    point { x: 142, y: 117 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 212, y: 163 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 155, y: 133 },
                    point { x: 171, y: 144 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 216, y: 103 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 132, y: 145 },
                    point { x: 154, y: 154 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 122, y: 117 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 117, y: 130 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 99, y: 107 },
                    point { x: 109, y: 146 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 134, y: 125 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 32, y: 156 },
                    point { x: 46, y: 171 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
                [
                    point { x: 108, y: 97 },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                    point {
                        x: -1_i32,
                        y: -1_i32,
                    },
                ],
            ],
        ]
    });
pub unsafe fn Map_Selection_8() -> *const libc::c_char {
    return std::ptr::null();
}
pub unsafe fn Mouse_Over_Spot_9(mut house: i32, mut scenario: i32) -> i32 {
    let mut retval: i32 = -1_i32;
    {
        let mut selection: i32 = 0;
        'loop_: while ((selection) < (3))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCoords_6))[(house) as usize]
                [(scenario) as usize][(selection) as usize]
                .x)
                != (-1_i32))
        {
            'for_body: {
                let mut mousex: i32 = ((unsafe { Get_Mouse_X_10() }) / (2));
                let mut mousey: i32 = ((unsafe { Get_Mouse_Y_11() }) / (2));
                if ((((mousex)
                    >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCoords_6))
                        [(house) as usize][(scenario) as usize][(selection) as usize]
                        .x))
                    && ((mousey)
                        >= ((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCoords_6))
                            [(house) as usize][(scenario) as usize]
                            [(selection) as usize]
                            .y)))
                    && ((mousex)
                        <= (((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCoords_6))
                            [(house) as usize][(scenario) as usize]
                            [(selection) as usize]
                            .x)
                            + (11))))
                    && ((mousey)
                        <= (((*std::cell::LazyCell::force_mut(&mut *&raw mut MapCoords_6))
                            [(house) as usize][(scenario) as usize]
                            [(selection) as usize]
                            .y)
                            + (9)))
                {
                    retval = selection;
                    break 'loop_;
                }
            }
            selection.postfix_inc();
        }
    }
    return (retval);
}
pub unsafe fn Cycle_Call_Back_Delay_12(mut time: i32, pal: *mut PaletteClass) {
    'loop_: while (time.postfix_dec() != 0) {
        if !((unsafe {
            CDTimerClass_SystemTimerClass_::to_u32(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut _ftimer_13)),
            )
        }) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut _ftimer_13)) = {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    <CDTimerClass_SystemTimerClass_>::zero_init();
                CDTimerClass_SystemTimerClass_::construct_1(&raw mut __v, (((60) / (6)) as u32));
                __v
            };
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut _up_14)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut val_15)) += 20;
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut val_15)) > (150)) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut val_15)) = 150;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _up_14)) = false;
                }
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut val_15)) -= 20;
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut val_15)) < (32)) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut val_15)) = 32;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _up_14)) = true;
                }
            }
            (unsafe {
                let _rgb: *const RGBClass = &(*(unsafe {
                    PaletteClass::operator_index_2(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_1)),
                        (ColorType_WHITE as u32),
                    )
                }));
                assign_unsafe!(
                    (*(unsafe { PaletteClass::operator_index_2(&raw mut (*pal), 254_u32,) })) =
                        *_rgb
                )
            });
            (unsafe {
                RGBClass::Adjust(
                    &raw mut (*(unsafe {
                        PaletteClass::operator_index_2(&raw mut (*pal), 254_u32)
                    })),
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut val_15)),
                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut BlackColor_2)),
                )
            });
            (unsafe { PaletteClass::Set(&raw mut (*pal)) });
        }
        (unsafe { Call_Back_Delay_16(1) });
    }
}
static mut _ftimer_13: std::cell::LazyCell<CDTimerClass_SystemTimerClass_> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    <CDTimerClass_SystemTimerClass_>::zero_init();
                CDTimerClass_SystemTimerClass_::construct_1(&raw mut __v, 0_u32);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut _ftimer_13,
                ))
            });
            __static
        }
    });
static mut _up_14: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
static mut val_15: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 255 });
pub unsafe fn Set_Mouse_17(
    mut shape: MouseType,
    start: *mut i32,
    count: *mut i32,
    delay: *mut i32,
    xspot: *mut i32,
    yspot: *mut i32,
) {
    'switch: {
        match { (shape as i32) } {
            __v if __v == (MouseType_MOUSE_NORMAL as i32) => {
                (*start) = 0;
                (*count) = 1;
                (*delay) = 0;
                (*xspot) = 0;
                (*yspot) = 0;
                break 'switch;
            }
            _ => {
                (*start) = 21;
                (*count) = 8;
                (*delay) = 4;
                (*xspot) = 14;
                (*yspot) = 11;
                break 'switch;
            }
        }
    };
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const antmission_5);
    std::cell::LazyCell::force(&*&raw const MapCoords_6);
}

extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type GameType = u32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
static mut PRECISION_0: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(i32, construct_1, value)]
#[cpp_into(u32, to_u32)]
pub struct fixed {
    Raw: u32,
}
impl fixed {
    pub unsafe fn construct_2(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        if ((denominator) == (0)) {
            (*this).Raw = 0_u32;
        } else {
            (*this).Raw = ((((numerator as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = (value as u32)
            .wrapping_mul((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)));
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign_6(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64)))
            as u32);
        return &mut (*this);
    }
    pub unsafe fn operator_mul_assign_7(this: *mut Self, mut rvalue: i32) -> *mut fixed {
        (*this).Raw = ((*this).Raw).wrapping_mul((rvalue as u32));
        return &mut (*this);
    }
    pub unsafe fn operator_div_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        if (((*rvalue).Raw) != (0_u32))
            && (((*rvalue).Raw) != (*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)))
        {
            (*this).Raw = ((((((*this).Raw as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64),
            ))
            .wrapping_add(
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) >> (1)) as u64),
            ))
            .wrapping_div(((*rvalue).Raw as u64))) as u32);
        }
        return &mut (*this);
    }
    pub unsafe fn operator_add_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = ((*this).Raw).wrapping_add((*rvalue).Raw);
        return &mut (*this);
    }
    pub unsafe fn operator_sub_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = ((*this).Raw).wrapping_sub((*rvalue).Raw);
        return &mut (*this);
    }
    pub unsafe fn operator_mul_11(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_0: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_mul_assign_6(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_0, &(*this));
                            &mut __tmp_0
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_mul_12(this: *const Self, mut rvalue: i32) -> i32 {
        return {
            let mut __tmp_1: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &raw const (*(unsafe {
                        fixed::operator_mul_assign_7(
                            &mut (*{
                                ConstructFromUnsafe::construct_from(&raw mut __tmp_1, &(*this));
                                &mut __tmp_1
                            }),
                            rvalue,
                        )
                    })),
                )
            }) as i32)
        };
    }
    pub unsafe fn operator_div(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_2: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_div_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_2, &(*this));
                            &mut __tmp_2
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_add(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_3: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_add_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_3, &(*this));
                            &mut __tmp_3
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_sub(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_4: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_sub_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_4, &(*this));
                            &mut __tmp_4
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn Raw_Bits(this: *const Self) -> u32 {
        return (*this).Raw;
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Raw).write(0_u32);
    }
}
impl CopyConstructibleUnsafe for fixed {
    unsafe fn copy_constructor(this: *mut Self, rvalue: *const fixed) {
        (&raw mut (*this).Raw).write(0_u32);
        (*this).Raw = (*rvalue).Raw;
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = <fixed>::zero_init();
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
pub struct PaletteClass {}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct OptionsClass {
    pub Brightness: fixed,
    pub Tint: fixed,
    pub Saturation: fixed,
    pub Contrast: fixed,
}
impl OptionsClass {
    pub unsafe fn Set_Brightness(this: *mut Self, brightness: *mut fixed) {
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                let mut _rvalue: fixed = <fixed>::zero_init();
                (unsafe {
                    fixed::operator_mul_11(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_1)),
                        &raw mut _rvalue,
                        brightness,
                    )
                });
                fixed::operator_add(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_4_2)),
                    &raw mut _arg0,
                    &mut _rvalue,
                )
            });
            assign_unsafe!((*this).Brightness = _arg0)
        });
        (unsafe {
            let mut _arg2: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg2, &(*this).Brightness);
            let mut _arg3: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg3, &(*this).Saturation);
            let mut _arg4: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg4, &(*this).Tint);
            let mut _arg5: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg5, &(*this).Contrast);
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_3)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_4)),
                &mut _arg2,
                &mut _arg3,
                &mut _arg4,
                &mut _arg5,
            )
        });
        (unsafe {
            PaletteClass::Set(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_4)),
            )
        });
        (unsafe {
            CNC_Record_Option_5(
                4,
                (unsafe { fixed::Raw_Bits(&raw const (*this).Brightness) }),
            )
        });
    }
    pub unsafe fn Get_Brightness(this: *const Self, __return: *mut fixed) {
        let mut value: fixed = {
            let mut __tmp_5: fixed = <fixed>::zero_init();
            {
                let mut __v: fixed = <fixed>::zero_init();
                (unsafe {
                    fixed::operator_div(
                        &(*{
                            (unsafe {
                                fixed::operator_sub(
                                    &raw const (*this).Brightness,
                                    &raw mut __tmp_5,
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_4_2)),
                                )
                            });
                            &mut __tmp_5
                        }),
                        &raw mut __v,
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_1)),
                    )
                });
                __v
            }
        };
        (unsafe { CNC_Record_Option_5(0, (unsafe { fixed::Raw_Bits(&raw const value) })) });
        ConstructFromUnsafe::construct_from(__return, &(value));
        return;
    }
    pub unsafe fn Set_Saturation(this: *mut Self, color: *mut fixed) {
        assign_unsafe!((*this).Saturation = (*color));
        (unsafe {
            let mut _arg2: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg2, &(*this).Brightness);
            let mut _arg3: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg3, &(*this).Saturation);
            let mut _arg4: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg4, &(*this).Tint);
            let mut _arg5: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg5, &(*this).Contrast);
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_3)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_4)),
                &mut _arg2,
                &mut _arg3,
                &mut _arg4,
                &mut _arg5,
            )
        });
        (unsafe {
            PaletteClass::Set(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_4)),
            )
        });
        (unsafe {
            CNC_Record_Option_5(
                5,
                (unsafe { fixed::Raw_Bits(&raw const (*this).Saturation) }),
            )
        });
    }
    pub unsafe fn Get_Saturation(this: *const Self, __return: *mut fixed) {
        (unsafe {
            CNC_Record_Option_5(
                1,
                (unsafe { fixed::Raw_Bits(&raw const (*this).Saturation) }),
            )
        });
        ConstructFromUnsafe::construct_from(__return, &((*this).Saturation));
        return;
    }
    pub unsafe fn Set_Contrast(this: *mut Self, contrast: *mut fixed) {
        (unsafe {
            let mut _arg0: fixed = <fixed>::zero_init();
            (unsafe {
                let mut _rvalue: fixed = <fixed>::zero_init();
                (unsafe {
                    fixed::operator_mul_11(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_1)),
                        &raw mut _rvalue,
                        contrast,
                    )
                });
                fixed::operator_add(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut _1_4_2)),
                    &raw mut _arg0,
                    &mut _rvalue,
                )
            });
            assign_unsafe!((*this).Contrast = _arg0)
        });
        (unsafe {
            let mut _arg2: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg2, &(*this).Brightness);
            let mut _arg3: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg3, &(*this).Saturation);
            let mut _arg4: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg4, &(*this).Tint);
            let mut _arg5: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg5, &(*this).Contrast);
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_3)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_4)),
                &mut _arg2,
                &mut _arg3,
                &mut _arg4,
                &mut _arg5,
            )
        });
        (unsafe {
            PaletteClass::Set(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_4)),
            )
        });
        (unsafe {
            CNC_Record_Option_5(6, (unsafe { fixed::Raw_Bits(&raw const (*this).Contrast) }))
        });
    }
    pub unsafe fn Get_Contrast(this: *const Self, __return: *mut fixed) {
        let mut value: fixed = {
            let mut __tmp_6: fixed = <fixed>::zero_init();
            {
                let mut __v: fixed = <fixed>::zero_init();
                (unsafe {
                    fixed::operator_div(
                        &(*{
                            (unsafe {
                                fixed::operator_sub(
                                    &raw const (*this).Contrast,
                                    &raw mut __tmp_6,
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_4_2)),
                                )
                            });
                            &mut __tmp_6
                        }),
                        &raw mut __v,
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_1)),
                    )
                });
                __v
            }
        };
        (unsafe { CNC_Record_Option_5(2, (unsafe { fixed::Raw_Bits(&raw const value) })) });
        ConstructFromUnsafe::construct_from(__return, &(value));
        return;
    }
    pub unsafe fn Set_Tint(this: *mut Self, tint: *mut fixed) {
        assign_unsafe!((*this).Tint = (*tint));
        (unsafe {
            let mut _arg2: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg2, &(*this).Brightness);
            let mut _arg3: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg3, &(*this).Saturation);
            let mut _arg4: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg4, &(*this).Tint);
            let mut _arg5: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(&raw mut _arg5, &(*this).Contrast);
            OptionsClass::Adjust_Palette(
                (this).cast_const(),
                &(*std::cell::LazyCell::force_mut(&mut *&raw mut OriginalPalette_3)),
                &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_4)),
                &mut _arg2,
                &mut _arg3,
                &mut _arg4,
                &mut _arg5,
            )
        });
        (unsafe {
            PaletteClass::Set(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut InGamePalette_4)),
            )
        });
        (unsafe { CNC_Record_Option_5(7, (unsafe { fixed::Raw_Bits(&raw const (*this).Tint) })) });
    }
    pub unsafe fn Get_Tint(this: *const Self, __return: *mut fixed) {
        (unsafe { CNC_Record_Option_5(3, (unsafe { fixed::Raw_Bits(&raw const (*this).Tint) })) });
        ConstructFromUnsafe::construct_from(__return, &((*this).Tint));
        return;
    }
    unsafe fn Adjust_Palette(
        this: *const Self,
        _a0: *const PaletteClass,
        _a1: *mut PaletteClass,
        _a2: *mut fixed,
        _a3: *mut fixed,
        _a4: *mut fixed,
        _a5: *mut fixed,
    ) {
    }
}
impl DefaultConstructibleUnsafe for OptionsClass {
    unsafe fn default_constructor(this: *mut Self) {
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).Brightness,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_1)),
        );
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).Tint,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_1)),
        );
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).Saturation,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_1)),
        );
        ConstructFromUnsafe::construct_from(
            &raw mut (*this).Contrast,
            &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_1)),
        );
    }
}
impl Default for OptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OptionsClass = <OptionsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SessionClass {
    pub Type: GameType,
}
impl DefaultConstructibleUnsafe for SessionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(GameType_GAME_NORMAL);
    }
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = <SessionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn construct_1(this: *mut Self, mut width: i32, mut height: i32) {
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
    }
    pub unsafe fn Get_Width(this: *const Self) -> i32 {
        return (*this).Width;
    }
    pub unsafe fn Get_Height(this: *const Self) -> i32 {
        return (*this).Height;
    }
}
impl DefaultConstructibleUnsafe for GraphicViewPortClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Height).write(0);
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
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTHELD: GadgetClass_FlagEnum = 2;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,
}
impl GadgetClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_Kind).write(0_u32);
        (&raw mut (*this).CNC_ID).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Flags = flags;
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((GadgetClass_FlagEnum_LEFTPRESS as i32)
                | (GadgetClass_FlagEnum_LEFTRELEASE as i32)) as u32);
        }
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 0_u32;
        (*this).CNC_ID = 0_u32;
    }
    pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return (*this).Next;
    }
    pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_11));
    }
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_Kind).write(0_u32);
        (&raw mut (*this).CNC_ID).write(0_u32);
        (*this).X = 0;
        (*this).Y = 0;
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (false as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 0_u32;
        (*this).CNC_ID = 0_u32;
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = <GadgetClass>::zero_init();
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ControlClass {
    pub ID: u32,
}
impl ControlClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).ID).write(id);
        (*this).CNC_Kind = 1_u32;
        (*this).CNC_ID = id;
    }
}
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
pub struct ToggleClass {
    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}
impl ToggleClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
        (*this).CNC_Kind = 2_u32;
        (*this).CNC_ID = id;
    }
}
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
pub struct TextButtonClass {
    pub String: *const libc::c_char,
    pub PrintFlags: u32,
    pub IsBlackBorder: u32,
}
impl TextButtonClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut text: i32,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut blackborder: i32,
    ) {
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u32);
        (&raw mut (*this).IsBlackBorder).write(0_u32);
        (*this).PrintFlags = (style as u32);
        (*this).IsBlackBorder = (blackborder as u32);
        (unsafe { TextButtonClass::Set_Text(this, text) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_12((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height = (((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_9))
                    + (*std::cell::LazyCell::force_mut(&mut *&raw mut FontYSpacing_10)))
                    + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
        (*this).CNC_ID = id;
        (unsafe {
            let _w: i32 = (*this).Width;
            let _h: i32 = (*this).Height;
            CNC_Record_TextButton_13((id as i32), text, (style as i32), x, y, _w, _h)
        });
    }
}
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
pub struct GaugeClass {
    pub IsColorized: u32,
    pub HasThumb: u32,
    pub IsHorizontal: u32,
    pub MaxValue: i32,
    pub CurValue: i32,
    pub ClickDiff: i32,
}
impl GaugeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        (&raw mut (*this).IsColorized).write(0_u32);
        (&raw mut (*this).HasThumb).write(0_u32);
        (&raw mut (*this).IsHorizontal).write(0_u32);
        (&raw mut (*this).MaxValue).write(0_i32);
        (&raw mut (*this).CurValue).write(0_i32);
        (&raw mut (*this).ClickDiff).write(0_i32);
        (*this).MaxValue = 0;
        (*this).CurValue = 0;
        (unsafe { GaugeClass::Set_Maximum(this, 255) });
        (unsafe { GaugeClass::Set_Value(this, 0) });
        (*this).HasThumb = (true as u32);
        (*this).IsHorizontal = (((w) > (h)) as u32);
        (*this).IsColorized = (true as u32);
        (*this).ClickDiff = 0;
    }
    pub unsafe fn Get_Value(this: *const Self) -> i32 {
        return (*this).CurValue;
    }
}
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
pub struct SliderClass {
    pub BelongToList: u32,
    pub Thumb: i32,
    pub ThumbSize: i32,
    pub ThumbStart: i32,
}
impl SliderClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut belong_to_list: i32,
    ) {
        (&raw mut (*this).BelongToList).write(0_u32);
        (&raw mut (*this).Thumb).write(0_i32);
        (&raw mut (*this).ThumbSize).write(0_i32);
        (&raw mut (*this).ThumbStart).write(0_i32);
        (*this).CNC_Kind = 5_u32;
        (*this).CNC_ID = id;
        (unsafe { CNC_Record_SliderCreate_14((id as i32), x, y, w, h, belong_to_list) });
        (*this).BelongToList = (if (belong_to_list != 0) { true } else { false } as u32);
        (unsafe { SliderClass::Set_Thumb_Size(this, 1) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
        (*this).IsColorized = 0_u32;
    }
}
impl GadgetClass {}
impl GadgetClass {
    pub unsafe fn Add_Tail(this: *mut Self, object: *mut GadgetClass) -> *mut GadgetClass {
        (unsafe {
            let _this_kind: i32 = ((*this).CNC_Kind as i32);
            let _this_id: i32 = ((*this).CNC_ID as i32);
            let _this_x: i32 = (*this).X;
            let _this_y: i32 = (*this).Y;
            let _this_w: i32 = (*this).Width;
            let _this_h: i32 = (*this).Height;
            let _list_kind: i32 = ((*object).CNC_Kind as i32);
            let _list_id: i32 = ((*object).CNC_ID as i32);
            let _list_x: i32 = (*object).X;
            let _list_y: i32 = (*object).Y;
            let _list_w: i32 = (*object).Width;
            let _list_h: i32 = (*object).Height;
            CNC_Record_AddTail_15(
                _this_kind, _this_id, _this_x, _this_y, _this_w, _this_h, _list_kind, _list_id,
                _list_x, _list_y, _list_w, _list_h,
            )
        });
        let mut ptr: *mut GadgetClass = (object);
        'loop_: while !((*ptr).Next).is_null() {
            ptr = (*ptr).Next;
        }
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        let mut link: *mut GadgetClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
        }
        return &mut (*link);
    }
}
impl GadgetClass {
    pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (unsafe { CNC_Record_DrawAll_16((forced as i32)) });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            let mut redrew: i32 =
                (unsafe { GadgetClass::Draw_Me(&raw mut (*gadget), (forced as i32)) });
            (unsafe {
                let _kind: i32 = ((*gadget).CNC_Kind as i32);
                let _id: i32 = ((*gadget).CNC_ID as i32);
                let _x: i32 = (*gadget).X;
                let _y: i32 = (*gadget).Y;
                let _w: i32 = (*gadget).Width;
                let _h: i32 = (*gadget).Height;
                let _repaint: i32 = ((*gadget).IsToRepaint as i32);
                CNC_Record_DrawVisit_17(_kind, _id, _x, _y, _w, _h, redrew, _repaint)
            });
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
}
impl GadgetClass {
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        if (forced != 0) || ((*this).IsToRepaint != 0) {
            (*this).IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GadgetClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        let mut key: i32 = (unsafe { CNC_Next_Input_18() });
        (unsafe { CNC_Record_Input_19((key as i32)) });
        return (key);
    }
}
impl GadgetClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (unsafe {
            let _kind: i32 = ((*this).CNC_Kind as i32);
            let _id: i32 = ((*this).CNC_ID as i32);
            CNC_Record_FlagToRedraw_20(_kind, _id)
        });
        (*this).IsToRepaint = (true as u32);
    }
}
impl ControlClass {}
impl ToggleClass {}
impl ToggleClass {
    pub unsafe fn Turn_On(this: *mut Self) {
        (unsafe { CNC_Record_Toggle_21(((*this).CNC_ID as i32), 1) });
        (*this).IsOn = (true as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
    }
}
impl ToggleClass {
    pub unsafe fn Turn_Off(this: *mut Self) {
        (unsafe { CNC_Record_Toggle_21(((*this).CNC_ID as i32), 0) });
        (*this).IsOn = (false as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
    }
}
impl TextButtonClass {}
impl TextButtonClass {
    pub unsafe fn Set_Text(this: *mut Self, mut text: i32) {
        if ((text) != (-1_i32)) {
            (*this).String = (unsafe { Text_String_22(text) });
            (unsafe { GadgetClass::Flag_To_Redraw(this) });
        }
    }
}
impl GaugeClass {}
impl GaugeClass {
    pub unsafe fn Set_Maximum(this: *mut Self, mut value: i32) -> i32 {
        if ((value) != ((*this).MaxValue)) {
            (*this).MaxValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GaugeClass {
    pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = if ((value) < (0)) {
            0
        } else {
            (if ((value) > ((*this).MaxValue)) {
                (*this).MaxValue
            } else {
                value
            })
        };
        if ((value) != ((*this).CurValue)) {
            (*this).CurValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(this) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl SliderClass {}
impl SliderClass {
    pub unsafe fn Set_Thumb_Size(this: *mut Self, mut value: i32) {
        (*this).Thumb = if ((value) < ((*this).MaxValue)) {
            value
        } else {
            (*this).MaxValue
        };
        (*this).Thumb = if (((*this).Thumb) > (1)) {
            (*this).Thumb
        } else {
            1
        };
        (unsafe { GadgetClass::Flag_To_Redraw(this) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
        (unsafe {
            let _id: i32 = ((*this).CNC_ID as i32);
            let _thumb: i32 = (*this).Thumb;
            let _thumb_size: i32 = (*this).ThumbSize;
            CNC_Record_SliderThumb_23(_id, _thumb, _thumb_size)
        });
    }
}
impl SliderClass {
    pub unsafe fn Set_Value(this: *mut Self, mut value: i32) -> i32 {
        value = if ((value) < (((*this).MaxValue) - ((*this).Thumb))) {
            value
        } else {
            (((*this).MaxValue) - ((*this).Thumb))
        };
        let mut changed: i32 = (unsafe { GaugeClass::Set_Value(this, value) });
        if (changed != 0) {
            (unsafe { SliderClass::Recalc_Thumb(this) });
        }
        (unsafe {
            let _id: i32 = ((*this).CNC_ID as i32);
            let _value: i32 = (*this).CurValue;
            CNC_Record_SliderValue_24(_id, _value, changed)
        });
        return (changed);
    }
}
impl SliderClass {
    unsafe fn Recalc_Thumb(this: *mut Self) {
        let mut length: i32 = if ((*this).IsHorizontal != 0) {
            (*this).Width
        } else {
            (*this).Height
        };
        let mut size: i32 = {
            let mut __tmp_7: fixed = <fixed>::zero_init();
            (((length as u32).wrapping_mul(
                (unsafe {
                    fixed::to_u32(
                        &(*{
                            fixed::construct_2(&raw mut __tmp_7, (*this).Thumb, (*this).MaxValue);
                            &mut __tmp_7
                        }),
                    )
                }),
            )) as i32)
        };
        (*this).ThumbSize = if ((size) > (4)) { size } else { 4 };
        let mut start: i32 = {
            let mut __tmp_8: fixed = <fixed>::zero_init();
            (((length as u32).wrapping_mul(
                (unsafe {
                    fixed::to_u32(
                        &(*{
                            fixed::construct_2(
                                &raw mut __tmp_8,
                                (*this).CurValue,
                                (*this).MaxValue,
                            );
                            &mut __tmp_8
                        }),
                    )
                }),
            )) as i32)
        };
        (*this).ThumbStart = if ((start) < ((length) - ((*this).ThumbSize))) {
            start
        } else {
            ((length) - ((*this).ThumbSize))
        };
    }
}
impl SliderClass {
    pub unsafe fn Bump(this: *mut Self, mut up: i32) -> i32 {
        let mut changed: i32 = if (up != 0) {
            (unsafe {
                let _value: i32 = (((*this).CurValue) - ((*this).Thumb));
                SliderClass::Set_Value(this, _value)
            })
        } else {
            (unsafe {
                let _value: i32 = (((*this).CurValue) + ((*this).Thumb));
                SliderClass::Set_Value(this, _value)
            })
        };
        (unsafe {
            let _id: i32 = ((*this).CNC_ID as i32);
            let _value: i32 = (*this).CurValue;
            CNC_Record_SliderBump_25(_id, up, changed, _value)
        });
        return (changed);
    }
}
pub type VisualControlsClass_VisualControlEnums = u32;
pub const VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS:
    VisualControlsClass_VisualControlEnums = 1;
pub const VisualControlsClass_VisualControlEnums_BUTTON_COLOR:
    VisualControlsClass_VisualControlEnums = 2;
pub const VisualControlsClass_VisualControlEnums_BUTTON_CONTRAST:
    VisualControlsClass_VisualControlEnums = 3;
pub const VisualControlsClass_VisualControlEnums_BUTTON_TINT:
    VisualControlsClass_VisualControlEnums = 4;
pub const VisualControlsClass_VisualControlEnums_BUTTON_RESET:
    VisualControlsClass_VisualControlEnums = 5;
pub const VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS:
    VisualControlsClass_VisualControlEnums = 6;
pub const VisualControlsClass_VisualControlEnums_OPTION_WIDTH:
    VisualControlsClass_VisualControlEnums = 216;
pub const VisualControlsClass_VisualControlEnums_OPTION_HEIGHT:
    VisualControlsClass_VisualControlEnums = 122;
pub const VisualControlsClass_VisualControlEnums_OPTION_X: VisualControlsClass_VisualControlEnums =
    52;
pub const VisualControlsClass_VisualControlEnums_OPTION_Y: VisualControlsClass_VisualControlEnums =
    39;
pub const VisualControlsClass_VisualControlEnums_TEXT_X: VisualControlsClass_VisualControlEnums =
    80;
pub const VisualControlsClass_VisualControlEnums_TEXT_Y: VisualControlsClass_VisualControlEnums =
    69;
pub const VisualControlsClass_VisualControlEnums_SLIDER_X: VisualControlsClass_VisualControlEnums =
    157;
pub const VisualControlsClass_VisualControlEnums_SLIDER_Y: VisualControlsClass_VisualControlEnums =
    69;
pub const VisualControlsClass_VisualControlEnums_SLIDER_WIDTH:
    VisualControlsClass_VisualControlEnums = 70;
pub const VisualControlsClass_VisualControlEnums_SLIDER_HEIGHT:
    VisualControlsClass_VisualControlEnums = 5;
pub const VisualControlsClass_VisualControlEnums_SLIDER_Y_SPACING:
    VisualControlsClass_VisualControlEnums = 11;
pub const VisualControlsClass_VisualControlEnums_BUTTON_X: VisualControlsClass_VisualControlEnums =
    115;
pub const VisualControlsClass_VisualControlEnums_BUTTON_Y: VisualControlsClass_VisualControlEnums =
    141;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct VisualControlsClass {}
impl DefaultConstructibleUnsafe for VisualControlsClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for VisualControlsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VisualControlsClass = <VisualControlsClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
impl VisualControlsClass {
    pub unsafe fn Process(this: *mut Self) {
        let mut option_width: i32 =
            ((VisualControlsClass_VisualControlEnums_OPTION_WIDTH as i32) * (1));
        let mut option_height: i32 =
            ((VisualControlsClass_VisualControlEnums_OPTION_HEIGHT as i32) * (1));
        let mut option_x: i32 = ((VisualControlsClass_VisualControlEnums_OPTION_X as i32) * (1));
        let mut option_y: i32 = ((VisualControlsClass_VisualControlEnums_OPTION_Y as i32) * (1));
        let mut text_x: i32 = ((VisualControlsClass_VisualControlEnums_TEXT_X as i32) * (1));
        let mut text_y: i32 = ((VisualControlsClass_VisualControlEnums_TEXT_Y as i32) * (1));
        let mut slider_x: i32 = ((VisualControlsClass_VisualControlEnums_SLIDER_X as i32) * (1));
        let mut slider_y: i32 = ((VisualControlsClass_VisualControlEnums_SLIDER_Y as i32) * (1));
        let mut slider_width: i32 =
            ((VisualControlsClass_VisualControlEnums_SLIDER_WIDTH as i32) * (1));
        let mut slider_height: i32 =
            ((VisualControlsClass_VisualControlEnums_SLIDER_HEIGHT as i32) * (1));
        let mut slider_y_spacing: i32 =
            ((VisualControlsClass_VisualControlEnums_SLIDER_Y_SPACING as i32) * (1));
        let mut button_x: i32 = ((VisualControlsClass_VisualControlEnums_BUTTON_X as i32) * (1));
        let mut button_y: i32 = ((VisualControlsClass_VisualControlEnums_BUTTON_Y as i32) * (1));
        let mut selection: i32 = 0_i32;
        let mut pressed: bool = false;
        let mut curbutton: i32 = 0_i32;
        let mut buttons: [*mut TextButtonClass; 6] = [std::ptr::null_mut(); 6];
        let mut buttonsliders: [*mut SliderClass; 6] = [std::ptr::null_mut(); 6];
        (unsafe {
            Set_Logic_Page_28(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_8)))
        });
        object_unsafe!(
            optionsbtn,
            TextButtonClass(
                (VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS as u32),
                23,
                ((((256) | (6)) | (16)) as u16),
                0,
                button_y,
                ((60) * (1)),
                -1_i32,
                (false as i32)
            )
        );
        object_unsafe!(
            resetbtn,
            TextButtonClass(
                (VisualControlsClass_VisualControlEnums_BUTTON_RESET as u32),
                158,
                ((((256) | (6)) | (16)) as u16),
                0,
                button_y,
                ((80) * (1)),
                -1_i32,
                (false as i32)
            )
        );
        optionsbtn.X = ((option_x) + (((option_width) - (optionsbtn.Width)) - ((17) * (1))));
        resetbtn.X = ((option_x) + ((17) * (1)));
        (unsafe { GadgetClass::Add_Tail(&raw mut resetbtn, &mut optionsbtn) });
        object_unsafe!(
            brightness,
            SliderClass(
                (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as u32),
                slider_x,
                ((slider_y) + ((slider_y_spacing) * (0))),
                slider_width,
                slider_height,
                (true as i32)
            )
        );
        (unsafe { SliderClass::Set_Thumb_Size(&raw mut brightness, ((20) * (1))) });
        {
            let mut __tmp_9: fixed = <fixed>::zero_init();
            (unsafe {
                SliderClass::Set_Value(
                    &raw mut brightness,
                    (unsafe {
                        fixed::operator_mul_12(
                            &(*{
                                (unsafe {
                                    OptionsClass::Get_Brightness(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Options_6,
                                        )),
                                        &raw mut __tmp_9,
                                    )
                                });
                                &mut __tmp_9
                            }),
                            256,
                        )
                    }),
                )
            })
        };
        (unsafe { GadgetClass::Add_Tail(&raw mut brightness, &mut optionsbtn) });
        object_unsafe!(
            color,
            SliderClass(
                (VisualControlsClass_VisualControlEnums_BUTTON_COLOR as u32),
                slider_x,
                ((slider_y) + ((slider_y_spacing) * (1))),
                slider_width,
                slider_height,
                (true as i32)
            )
        );
        (unsafe { SliderClass::Set_Thumb_Size(&raw mut color, ((20) * (1))) });
        {
            let mut __tmp_10: fixed = <fixed>::zero_init();
            (unsafe {
                SliderClass::Set_Value(
                    &raw mut color,
                    (unsafe {
                        fixed::operator_mul_12(
                            &(*{
                                (unsafe {
                                    OptionsClass::Get_Saturation(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Options_6,
                                        )),
                                        &raw mut __tmp_10,
                                    )
                                });
                                &mut __tmp_10
                            }),
                            256,
                        )
                    }),
                )
            })
        };
        (unsafe { GadgetClass::Add_Tail(&raw mut color, &mut optionsbtn) });
        object_unsafe!(
            contrast,
            SliderClass(
                (VisualControlsClass_VisualControlEnums_BUTTON_CONTRAST as u32),
                slider_x,
                ((slider_y) + ((slider_y_spacing) * (2))),
                slider_width,
                slider_height,
                (true as i32)
            )
        );
        (unsafe { SliderClass::Set_Thumb_Size(&raw mut contrast, ((20) * (1))) });
        {
            let mut __tmp_11: fixed = <fixed>::zero_init();
            (unsafe {
                SliderClass::Set_Value(
                    &raw mut contrast,
                    (unsafe {
                        fixed::operator_mul_12(
                            &(*{
                                (unsafe {
                                    OptionsClass::Get_Contrast(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Options_6,
                                        )),
                                        &raw mut __tmp_11,
                                    )
                                });
                                &mut __tmp_11
                            }),
                            256,
                        )
                    }),
                )
            })
        };
        (unsafe { GadgetClass::Add_Tail(&raw mut contrast, &mut optionsbtn) });
        object_unsafe!(
            tint,
            SliderClass(
                (VisualControlsClass_VisualControlEnums_BUTTON_TINT as u32),
                slider_x,
                ((slider_y) + ((slider_y_spacing) * (3))),
                slider_width,
                slider_height,
                (true as i32)
            )
        );
        (unsafe { SliderClass::Set_Thumb_Size(&raw mut tint, ((20) * (1))) });
        {
            let mut __tmp_12: fixed = <fixed>::zero_init();
            (unsafe {
                SliderClass::Set_Value(
                    &raw mut tint,
                    (unsafe {
                        fixed::operator_mul_12(
                            &(*{
                                (unsafe {
                                    OptionsClass::Get_Tint(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Options_6,
                                        )),
                                        &raw mut __tmp_12,
                                    )
                                });
                                &mut __tmp_12
                            }),
                            256,
                        )
                    }),
                )
            })
        };
        (unsafe { GadgetClass::Add_Tail(&raw mut tint, &mut optionsbtn) });
        object_unsafe!(
            dialog,
            GadgetClass::construct_2(
                option_x,
                option_y,
                option_width,
                option_height,
                (GadgetClass_FlagEnum_LEFTPRESS as u32),
                (false as i32)
            )
        );
        (unsafe { GadgetClass::Add_Tail(&raw mut dialog, &mut optionsbtn) });
        object_unsafe!(
            background,
            ControlClass(
                (VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS as u32),
                0,
                0,
                (unsafe {
                    GraphicViewPortClass::Get_Width(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_8)),
                    )
                }),
                (unsafe {
                    GraphicViewPortClass::Get_Height(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_8)),
                    )
                }),
                (((GadgetClass_FlagEnum_LEFTPRESS as i32)
                    | (GadgetClass_FlagEnum_RIGHTPRESS as i32)) as u32),
                (false as i32)
            )
        );
        (unsafe { GadgetClass::Add_Tail(&raw mut background, &mut optionsbtn) });
        curbutton = 0;
        buttons[(0) as usize] = std::ptr::null_mut();
        buttons[(1) as usize] = std::ptr::null_mut();
        buttons[(2) as usize] = std::ptr::null_mut();
        buttons[(3) as usize] = std::ptr::null_mut();
        buttons[(4) as usize] = (&mut resetbtn as *mut TextButtonClass);
        buttons[(5) as usize] = (&mut optionsbtn as *mut TextButtonClass);
        buttonsliders[(0) as usize] = (&mut brightness as *mut SliderClass);
        buttonsliders[(1) as usize] = (&mut color as *mut SliderClass);
        buttonsliders[(2) as usize] = (&mut contrast as *mut SliderClass);
        buttonsliders[(3) as usize] = (&mut tint as *mut SliderClass);
        buttonsliders[(4) as usize] = std::ptr::null_mut();
        buttonsliders[(5) as usize] = std::ptr::null_mut();
        let mut display: bool = true;
        let mut process: bool = true;
        let mut partial: bool = true;
        pressed = false;
        'loop_: while process {
            if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_7)).Type as i32)
                == (GameType_GAME_NORMAL as i32))
                || (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_7)).Type as i32)
                    == (GameType_GAME_SKIRMISH as i32))
            {
                (unsafe { Call_Back_29() });
            } else {
                if (unsafe { Main_Loop_30() }) {
                    process = false;
                }
            }
            if display {
                (unsafe { Hide_Mouse_31() });
                (unsafe { Dialog_Box_32(option_x, option_y, option_width, option_height) });
                (unsafe { Draw_Caption_33(44, option_x, option_y, option_width) });
                (unsafe { Show_Mouse_34() });
                display = false;
                partial = true;
            }
            if partial {
                (unsafe { Hide_Mouse_31() });
                {
                    let mut i: i32 = 0;
                    'loop_: while ((i as usize)
                        < ((::std::mem::size_of::<[i32; 4]>() as usize)
                            .wrapping_div((::std::mem::size_of::<i32>() as usize))))
                    {
                        'for_body: {
                            (unsafe {
                                let _text: i32 =
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut _titles_26))
                                        [(i) as usize];
                                let _y: u32 = (((text_y) + ((i) * (slider_y_spacing))) as u32);
                                let _flag: u16 = (((((6) | (16)) | (512))
                                    | (if ((curbutton) == (i)) {
                                        8192
                                    } else {
                                        ((6) | (16))
                                    })) as u16);
                                Fancy_Text_Print_35(
                                    _text,
                                    (((slider_x) - ((8) * (1))) as u32),
                                    _y,
                                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                                    0_u32,
                                    _flag,
                                )
                            });
                        }
                        i.postfix_inc();
                    }
                }
                (unsafe { GadgetClass::Draw_All(&raw mut optionsbtn, true) });
                (unsafe { Show_Mouse_34() });
                partial = false;
            }
            let mut input: i32 = (unsafe { GadgetClass::Input(&raw mut optionsbtn) });
            'switch: {
                match { input } {
                    __v if __v
                        == ((VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32)
                            | (32768)) =>
                    {
                        (unsafe {
                            let mut _brightness: fixed = {
                                let mut __v: fixed = <fixed>::zero_init();
                                fixed::construct_2(
                                    &raw mut __v,
                                    (unsafe { GaugeClass::Get_Value(&raw const brightness) }),
                                    256,
                                );
                                __v
                            };
                            OptionsClass::Set_Brightness(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_6,
                                )),
                                &mut _brightness,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v
                        == ((VisualControlsClass_VisualControlEnums_BUTTON_COLOR as i32)
                            | (32768)) =>
                    {
                        (unsafe {
                            let mut _color: fixed = {
                                let mut __v: fixed = <fixed>::zero_init();
                                fixed::construct_2(
                                    &raw mut __v,
                                    (unsafe { GaugeClass::Get_Value(&raw const color) }),
                                    256,
                                );
                                __v
                            };
                            OptionsClass::Set_Saturation(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_6,
                                )),
                                &mut _color,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v
                        == ((VisualControlsClass_VisualControlEnums_BUTTON_CONTRAST as i32)
                            | (32768)) =>
                    {
                        (unsafe {
                            let mut _contrast: fixed = {
                                let mut __v: fixed = <fixed>::zero_init();
                                fixed::construct_2(
                                    &raw mut __v,
                                    (unsafe { GaugeClass::Get_Value(&raw const contrast) }),
                                    256,
                                );
                                __v
                            };
                            OptionsClass::Set_Contrast(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_6,
                                )),
                                &mut _contrast,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v
                        == ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                            | (32768)) =>
                    {
                        (unsafe {
                            let mut _tint: fixed = {
                                let mut __v: fixed = <fixed>::zero_init();
                                fixed::construct_2(
                                    &raw mut __v,
                                    (unsafe { GaugeClass::Get_Value(&raw const tint) }),
                                    256,
                                );
                                __v
                            };
                            OptionsClass::Set_Tint(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Options_6,
                                )),
                                &mut _tint,
                            )
                        });
                        break 'switch;
                    }
                    __v if __v
                        == ((VisualControlsClass_VisualControlEnums_BUTTON_RESET as i32)
                            | (32768)) =>
                    {
                        selection = (VisualControlsClass_VisualControlEnums_BUTTON_RESET as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == 27
                        || __v
                            == ((VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS as i32)
                                | (32768)) =>
                    {
                        selection = (VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS as i32);
                        pressed = true;
                        break 'switch;
                    }
                    __v if __v == (37) => {
                        if ((curbutton)
                            <= ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            (unsafe {
                                SliderClass::Bump(
                                    &raw mut (*buttonsliders[(curbutton) as usize]),
                                    1,
                                )
                            });
                            'switch: {
                                match { curbutton  } { __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { let mut _brightness : fixed  = { let mut __v: fixed = <fixed>::zero_init(); fixed::construct_2(&raw mut __v, ( unsafe { GaugeClass :: Get_Value ( &raw const brightness , ) } ) , 256 ) ;
__v } ; OptionsClass :: Set_Brightness ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_6)) , & mut _brightness , ) } ) ;
break 'switch ;
}, __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_COLOR as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { let mut _color : fixed  = { let mut __v: fixed = <fixed>::zero_init(); fixed::construct_2(&raw mut __v, ( unsafe { GaugeClass :: Get_Value ( &raw const color , ) } ) , 256 ) ;
__v } ; OptionsClass :: Set_Saturation ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_6)) , & mut _color , ) } ) ;
break 'switch ;
}, __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_CONTRAST as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { let mut _contrast : fixed  = { let mut __v: fixed = <fixed>::zero_init(); fixed::construct_2(&raw mut __v, ( unsafe { GaugeClass :: Get_Value ( &raw const contrast , ) } ) , 256 ) ;
__v } ; OptionsClass :: Set_Contrast ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_6)) , & mut _contrast , ) } ) ;
break 'switch ;
}, __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { let mut _tint : fixed  = { let mut __v: fixed = <fixed>::zero_init(); fixed::construct_2(&raw mut __v, ( unsafe { GaugeClass :: Get_Value ( &raw const tint , ) } ) , 256 ) ;
__v } ; OptionsClass :: Set_Tint ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_6)) , & mut _tint , ) } ) ;
break 'switch ;
},  _ => {} }
                            };
                        } else {
                            (unsafe {
                                ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                            curbutton.postfix_dec();
                            if ((curbutton)
                                < ((VisualControlsClass_VisualControlEnums_BUTTON_RESET as i32)
                                    - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                        as i32)))
                            {
                                curbutton = ((VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS
                                    as i32)
                                    - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                        as i32));
                            }
                            (unsafe {
                                ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (39) => {
                        if ((curbutton)
                            <= ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            (unsafe {
                                SliderClass::Bump(
                                    &raw mut (*buttonsliders[(curbutton) as usize]),
                                    0,
                                )
                            });
                            'switch: {
                                match { curbutton  } { __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { let mut _brightness : fixed  = { let mut __v: fixed = <fixed>::zero_init(); fixed::construct_2(&raw mut __v, ( unsafe { GaugeClass :: Get_Value ( &raw const brightness , ) } ) , 256 ) ;
__v } ; OptionsClass :: Set_Brightness ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_6)) , & mut _brightness , ) } ) ;
break 'switch ;
}, __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_COLOR as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { let mut _color : fixed  = { let mut __v: fixed = <fixed>::zero_init(); fixed::construct_2(&raw mut __v, ( unsafe { GaugeClass :: Get_Value ( &raw const color , ) } ) , 256 ) ;
__v } ; OptionsClass :: Set_Saturation ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_6)) , & mut _color , ) } ) ;
break 'switch ;
}, __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_CONTRAST as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { let mut _contrast : fixed  = { let mut __v: fixed = <fixed>::zero_init(); fixed::construct_2(&raw mut __v, ( unsafe { GaugeClass :: Get_Value ( &raw const contrast , ) } ) , 256 ) ;
__v } ; OptionsClass :: Set_Contrast ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_6)) , & mut _contrast , ) } ) ;
break 'switch ;
}, __v if __v == ( ( ( ( VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32 ) ) - ( ( VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32 ) ) ) )  => { ( unsafe { let mut _tint : fixed  = { let mut __v: fixed = <fixed>::zero_init(); fixed::construct_2(&raw mut __v, ( unsafe { GaugeClass :: Get_Value ( &raw const tint , ) } ) , 256 ) ;
__v } ; OptionsClass :: Set_Tint ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_6)) , & mut _tint , ) } ) ;
break 'switch ;
},  _ => {} }
                            };
                        } else {
                            (unsafe {
                                ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                            curbutton.postfix_inc();
                            if ((curbutton)
                                > ((VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS as i32)
                                    - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                        as i32)))
                            {
                                curbutton = ((VisualControlsClass_VisualControlEnums_BUTTON_RESET
                                    as i32)
                                    - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                        as i32));
                            }
                            (unsafe {
                                ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (38) => {
                        if ((curbutton)
                            <= ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            partial = true;
                        } else {
                            (unsafe {
                                ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                        }
                        curbutton.postfix_dec();
                        if ((curbutton)
                            == ((VisualControlsClass_VisualControlEnums_BUTTON_RESET as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            curbutton.postfix_dec();
                        }
                        if ((curbutton) < (0)) {
                            curbutton = ((VisualControlsClass_VisualControlEnums_BUTTON_RESET
                                as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32));
                        }
                        if ((curbutton)
                            <= ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            partial = true;
                        } else {
                            (unsafe {
                                ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (40) => {
                        if ((curbutton)
                            <= ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            partial = true;
                        } else {
                            (unsafe {
                                ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                        }
                        curbutton.postfix_inc();
                        if ((curbutton)
                            > ((VisualControlsClass_VisualControlEnums_BUTTON_RESET as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            curbutton = 0;
                        }
                        if ((curbutton)
                            <= ((VisualControlsClass_VisualControlEnums_BUTTON_TINT as i32)
                                - (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS
                                    as i32)))
                        {
                            partial = true;
                        } else {
                            (unsafe {
                                ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]))
                            });
                            (unsafe {
                                GadgetClass::Flag_To_Redraw(
                                    &raw mut (*buttons[(curbutton) as usize]),
                                )
                            });
                        }
                        break 'switch;
                    }
                    __v if __v == (13) => {
                        selection = ((curbutton)
                            + (VisualControlsClass_VisualControlEnums_BUTTON_BRIGHTNESS as i32));
                        pressed = true;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            if pressed {
                'switch: {
                    match { selection } {
                        __v if __v
                            == ((VisualControlsClass_VisualControlEnums_BUTTON_RESET) as i32) =>
                        {
                            (unsafe { SliderClass::Set_Value(&raw mut brightness, 128) });
                            (unsafe { SliderClass::Set_Value(&raw mut contrast, 128) });
                            (unsafe { SliderClass::Set_Value(&raw mut color, 128) });
                            (unsafe { SliderClass::Set_Value(&raw mut tint, 128) });
                            (unsafe {
                                let mut _brightness: fixed = <fixed>::zero_init();
                                ConstructFromUnsafe::construct_from(
                                    &raw mut _brightness,
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_1)),
                                );
                                OptionsClass::Set_Brightness(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_6,
                                    )),
                                    &mut _brightness,
                                )
                            });
                            (unsafe {
                                let mut _contrast: fixed = <fixed>::zero_init();
                                ConstructFromUnsafe::construct_from(
                                    &raw mut _contrast,
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_1)),
                                );
                                OptionsClass::Set_Contrast(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_6,
                                    )),
                                    &mut _contrast,
                                )
                            });
                            (unsafe {
                                let mut _color: fixed = <fixed>::zero_init();
                                ConstructFromUnsafe::construct_from(
                                    &raw mut _color,
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_1)),
                                );
                                OptionsClass::Set_Saturation(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_6,
                                    )),
                                    &mut _color,
                                )
                            });
                            (unsafe {
                                let mut _tint: fixed = <fixed>::zero_init();
                                ConstructFromUnsafe::construct_from(
                                    &raw mut _tint,
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut _1_2_1)),
                                );
                                OptionsClass::Set_Tint(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Options_6,
                                    )),
                                    &mut _tint,
                                )
                            });
                            break 'switch;
                        }
                        __v if __v
                            == ((VisualControlsClass_VisualControlEnums_BUTTON_OPTIONS) as i32) =>
                        {
                            process = false;
                            break 'switch;
                        }
                        _ => {}
                    }
                };
                pressed = false;
            }
        }
    }
}
static mut _titles_26: std::cell::LazyCell<[i32; 4]> =
    std::cell::LazyCell::new(|| unsafe { [51, 58, 55, 54] });
pub type anon_27 = u32;
pub const anon_27_NUM_OF_BUTTONS: anon_27 = 6;
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct RemapControlType;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_0);
}

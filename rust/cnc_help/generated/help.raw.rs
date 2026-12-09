extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type TextPrintType = u16;
pub const TextPrintType_TPF_MAP: TextPrintType = 7;
pub const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;
pub unsafe fn operator_bitor_0(mut a: TextPrintType, mut b: TextPrintType) -> TextPrintType {
    return (((a as i32) | (b as i32)) as TextPrintType);
}
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_LMOUSE: KeyNumType = 1;
pub type DirType = u8;
pub const DirType_DIR_N: DirType = 0;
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
pub struct SystemTimerClass {}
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
#[cpp_from(u32, construct, value)]
#[cpp_into(u32, to_u32)]
pub struct CDTimerClass_SystemTimerClass_ {
    pub DelayTime: u32,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn construct(this: *mut Self, mut set: u32) {
        (&raw mut (*this).DelayTime).write(set);
    }
    pub unsafe fn operator_assign_2(
        this: *mut Self,
        mut set: u32,
    ) -> *mut CDTimerClass_SystemTimerClass_ {
        (*this).DelayTime = set;
        return &mut (*this);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return ((*this).DelayTime);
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
pub struct CreditClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct TabClass {
    pub TacticalCoord: u32,
    pub TacLeptonWidth: u16,
    pub TacLeptonHeight: u16,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub Credits: CreditClass,
    pub IsToRedraw: u32,
}
pub unsafe fn Lepton_To_Pixel_3(mut lepton: u16) -> i32 {
    return ((((((lepton as i16) as i32) * (24)) + ((256) / (2)))
        - (if ((lepton as i32) < (0)) {
            ((256) - (1))
        } else {
            0
        }))
        / (256));
}
pub unsafe fn min_4(mut value1: i32, mut value2: i32) -> i32 {
    return if ((value1) < (value2)) {
        value1
    } else {
        value2
    };
}
pub type HelpClass_HelpClassEnum = u32;
pub const HelpClass_HelpClassEnum_HELP_DELAY: HelpClass_HelpClassEnum = 60;
pub const HelpClass_HelpClassEnum_Y_OFFSET: HelpClass_HelpClassEnum = 0;
pub const HelpClass_HelpClassEnum_X_OFFSET: HelpClass_HelpClassEnum = 12;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct HelpClass {
    HelpX: i32,
    HelpY: i32,
    HelpWidth: i32,
    IsRight: u32,
    Cost: i32,
    X: i32,
    Y: i32,
    DrawX: i32,
    DrawY: i32,
    Width: i32,
    Text: i32,
    Color: i32,
    CountDownTimer: CDTimerClass_SystemTimerClass_,
}
impl DefaultConstructibleUnsafe for HelpClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).HelpX).write(0);
        (&raw mut (*this).HelpY).write(0);
        (&raw mut (*this).HelpWidth).write(0);
        (&raw mut (*this).IsRight).write((false as u32));
        (&raw mut (*this).Cost).write(0);
        (&raw mut (*this).X).write(0);
        (&raw mut (*this).Y).write(0);
        (&raw mut (*this).DrawX).write(0);
        (&raw mut (*this).DrawY).write(0);
        (&raw mut (*this).Width).write(0);
        (&raw mut (*this).Text).write(0);
        (&raw mut (*this).Color).write(14);
        CDTimerClass_SystemTimerClass_::construct(&raw mut (*this).CountDownTimer, 0_u32);
    }
}
impl Default for HelpClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HelpClass = <HelpClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
static mut OverlapList_6: std::cell::LazyCell<[i16; 60]> = std::cell::LazyCell::new(|| unsafe {
    [
        32767_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16,
        0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16,
        0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16,
        0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16,
        0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16,
    ]
});
static mut HelpText_5: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
impl HelpClass {
    unsafe fn Init_Clear(&mut self) {
        (unsafe { TabClass::Init_Clear((self as *mut HelpClass)) });
        (unsafe { HelpClass::Set_Text((self as *mut HelpClass), 0) });
    }
}
impl HelpClass {
    pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        if (((*this).Text) == (0))
            || ((unsafe {
                CDTimerClass_SystemTimerClass_::to_u32(&raw const (*this).CountDownTimer)
            }) != 0)
        {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapList_6))[(0) as usize]) =
                32767_i16;
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapList_6)).as_mut_ptr())
            .cast_const();
    }
}
impl HelpClass {
    unsafe fn AI(&mut self, key: *mut KeyNumType, x: i32, y: i32) {
        if ((!((unsafe {
            CDTimerClass_SystemTimerClass_::to_u32(&raw const self.CountDownTimer)
        }) != 0))
            && (!(self.IsRight != 0)))
            && (((x) != (self.X)) || ((y) != (self.Y)))
        {
            (unsafe {
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false)
            });
        }
        if (((unsafe { CDTimerClass_SystemTimerClass_::to_u32(&raw const self.CountDownTimer) })
            != 0)
            && (!(!(*std::cell::LazyCell::force_mut(&mut *&raw mut HelpText_5)).is_null())))
            && ((self.Text) != (0))
        {
            if (!(self.IsRight != 0)) && (((self.X) != (x)) || ((self.Y) != (y))) {
                self.X = x;
                self.Y = y;
                (unsafe {
                    CDTimerClass_SystemTimerClass_::operator_assign_2(
                        &raw mut self.CountDownTimer,
                        (HelpClass_HelpClassEnum_HELP_DELAY as u32),
                    )
                });
                (unsafe {
                    HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false)
                });
            } else {
                (unsafe {
                    let _text: i32 = self.Text;
                    HelpClass::Set_Text((self as *mut HelpClass), _text)
                });
            }
        }
        (unsafe { TabClass::AI((self as *mut HelpClass), key, x, y) });
    }
}
impl HelpClass {
    pub unsafe fn Help_Text(
        this: *mut Self,
        mut text: i32,
        mut x: i32,
        mut y: i32,
        mut color: i32,
        mut quick: bool,
    ) {
        if ((text) != ((*this).Text)) {
            if (((*this).Text) != (0)) {
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_11((*this).TacticalCoord) });
                    TabClass::Refresh_Cells(
                        this,
                        _cell,
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapList_6))
                            [(0) as usize] as *mut i16)
                            .cast_const(),
                    )
                });
            }
            (*this).X = x;
            if ((x) == (-1_i32)) {
                (*this).X = (unsafe { Get_Mouse_X_12() });
            }
            (*this).Y = y;
            if ((y) == (-1_i32)) {
                (*this).Y = (unsafe { Get_Mouse_Y_13() });
            }
            (*this).IsRight = ((((y) != (-1_i32)) || ((x) != (-1_i32))) as u32);
            if quick {
                (unsafe {
                    CDTimerClass_SystemTimerClass_::operator_assign_2(
                        &raw mut (*this).CountDownTimer,
                        1_u32,
                    )
                });
            } else {
                (unsafe {
                    CDTimerClass_SystemTimerClass_::operator_assign_2(
                        &raw mut (*this).CountDownTimer,
                        (HelpClass_HelpClassEnum_HELP_DELAY as u32),
                    )
                });
            }
            color = color;
            (*this).Color = 80;
            (*this).Text = text;
            (*this).Cost = 0;
        }
    }
}
impl HelpClass {
    unsafe fn Draw_It(&mut self, forced: bool) {
        (unsafe { TabClass::Draw_It((self as *mut HelpClass), forced) });
        forced = false;
        if ((self.Text) != (0))
            && ((forced)
                || (!((unsafe {
                    CDTimerClass_SystemTimerClass_::to_u32(&raw const self.CountDownTimer)
                }) != 0)))
        {
            if (unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                )
            }) {
                (unsafe {
                    let _text: i32 = self.Text;
                    let _x: u32 = (self.DrawX as u32);
                    let _y: u32 = (self.DrawY as u32);
                    let _fore: u32 = (self.Color as u32);
                    Plain_Text_Print_7(
                        _text,
                        _x,
                        _y,
                        _fore,
                        12_u32,
                        (unsafe {
                            operator_bitor_0(TextPrintType_TPF_MAP, TextPrintType_TPF_NOSHADOW)
                        }),
                        Box::new([]),
                    )
                });
                (unsafe {
                    let _sx: i32 = ((self.DrawX) - (1));
                    let _sy: i32 = ((self.DrawY) - (1));
                    let _dx: i32 = (((self.DrawX) + (self.Width)) + (1));
                    let _dy: i32 = ((self.DrawY)
                        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2)) as i32));
                    let _color: u8 = (self.Color as u8);
                    GraphicViewPortClass::Draw_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        _color,
                    )
                });
                if (self.Cost != 0) {
                    let buffer: [libc::c_char; 15] = [(0 as libc::c_char); 15];
                    (unsafe {
                        sprintf_8(
                            buffer.as_mut_ptr(),
                            c"$%d".as_ptr(),
                            Box::new([(self.Cost).into()]),
                        )
                    });
                    let width: i32 =
                        ((unsafe { String_Pixel_Width_9((buffer.as_mut_ptr()).cast_const()) })
                            as i32);
                    (unsafe {
                        let _x: u32 = (self.DrawX as u32);
                        let _y: u32 = (((self.DrawY)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32)) as u32);
                        let _fore: u32 = (self.Color as u32);
                        Plain_Text_Print_10(
                            (buffer.as_mut_ptr()).cast_const(),
                            _x,
                            _y,
                            _fore,
                            12_u32,
                            (unsafe {
                                operator_bitor_0(TextPrintType_TPF_MAP, TextPrintType_TPF_NOSHADOW)
                            }),
                            Box::new([]),
                        )
                    });
                    (unsafe {
                        let _sx: i32 = ((self.DrawX) - (1));
                        let _sy: i32 = ((self.DrawY)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32));
                        let _dx: i32 = (((self.DrawX) + (width)) + (1));
                        let _dy: i32 = ((((self.DrawY)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32))
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32))
                            - (1));
                        let _color: u8 = (self.Color as u8);
                        GraphicViewPortClass::Draw_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_1,
                            ))),
                            _sx,
                            _sy,
                            _dx,
                            _dy,
                            _color,
                        )
                    });
                    (unsafe {
                        let _sx: i32 = self.DrawX;
                        let _sy: i32 = ((self.DrawY)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32));
                        let _dx: i32 = (((self.DrawX)
                            + (unsafe { min_4(((width) + (1)), self.Width) }))
                            - (1));
                        let _dy: i32 = ((self.DrawY)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32));
                        GraphicViewPortClass::Draw_Line(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_1,
                            ))),
                            _sx,
                            _sy,
                            _dx,
                            _dy,
                            12_u8,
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
    }
}
impl HelpClass {
    unsafe fn Set_Text(this: *mut Self, mut text: i32) {
        if ((text) != (0)) {
            (*this).Text = text;
            (unsafe {
                Plain_Text_Print_7(
                    0,
                    0_u32,
                    0_u32,
                    0_u32,
                    0_u32,
                    (unsafe {
                        operator_bitor_0(TextPrintType_TPF_MAP, TextPrintType_TPF_NOSHADOW)
                    }),
                    Box::new([]),
                )
            });
            (*this).Width =
                ((unsafe { String_Pixel_Width_9((unsafe { Text_String_14((*this).Text) })) })
                    as i32);
            if ((*this).IsRight != 0) {
                (*this).DrawX = (((*this).X) - ((*this).Width));
                (*this).DrawY = (*this).Y;
            } else {
                let mut right: i32 = ((((*this).TacPixelX)
                    + (unsafe { Lepton_To_Pixel_3((*this).TacLeptonWidth) }))
                    - ((3) * (2)));
                let mut bottom: i32 = ((((*this).TacPixelY)
                    + (unsafe { Lepton_To_Pixel_3((*this).TacLeptonHeight) }))
                    - ((1) * (2)));
                (*this).DrawX = (((*this).X) + (HelpClass_HelpClassEnum_X_OFFSET as i32));
                (*this).DrawY = (((*this).Y) + (HelpClass_HelpClassEnum_Y_OFFSET as i32));
                if ((((*this).DrawX) + ((*this).Width)) > (right)) {
                    (*this).DrawX -= ((((*this).DrawX) + ((*this).Width)) - (right));
                }
                if ((((*this).DrawY) + ((10) * (2))) > (bottom)) {
                    (*this).DrawY -= ((((*this).DrawY) + ((10) * (2))) - (bottom));
                }
                if (((*this).DrawX) < (((*this).TacPixelX) + (1))) {
                    (*this).DrawX = (((*this).TacPixelX) + (1));
                }
                if (((*this).DrawY) < (((*this).TacPixelY) + (1))) {
                    (*this).DrawY = (((*this).TacPixelY) + (1));
                }
            }
            {
                let mut __tmp_0 = {
                    ((unsafe {
                        let _text: *const libc::c_char = (unsafe { Text_String_14((*this).Text) });
                        let _x: i32 = (((*this).DrawX) - (1));
                        let _y: i32 = (*this).DrawY;
                        TabClass::Text_Overlap_List(this, _text, _x, _y)
                    }) as *const ::libc::c_void)
                };
                if ::std::mem::size_of::<[i16; 60]>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_0,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapList_6))
                            .as_mut_ptr() as *mut ::libc::c_void),
                        ::std::mem::size_of::<[i16; 60]>(),
                    )
                }
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapList_6)).as_mut_ptr()
                    as *mut ::libc::c_void)
            };
            (*(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapList_6))
                [((((::std::mem::size_of::<[i16; 60]>() as usize)
                    .wrapping_div((::std::mem::size_of::<i16>() as usize)))
                    as usize)
                    .wrapping_sub(1_usize))] as *mut i16)) = 32767_i16;
        }
    }
}
impl HelpClass {
    unsafe fn Scroll_Map(&mut self, facing: DirType, distance: *mut i32, really: bool) -> bool {
        if really {
            (unsafe {
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false)
            });
        }
        return (unsafe {
            TabClass::Scroll_Map((self as *mut HelpClass), facing, distance, really)
        });
    }
}
impl HelpClass {
    pub unsafe fn Set_Cost(this: *mut Self, mut cost: i32) {
        (*this).Cost = cost;
    }
}
impl HelpClass {
    unsafe fn Set_Tactical_Position(&mut self, coord: u32) {
        if ((self.TacticalCoord) != (coord)) {
            (unsafe {
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false)
            });
        }
        (unsafe { TabClass::Set_Tactical_Position((self as *mut HelpClass), coord) });
    }
}
impl DefaultConstructibleUnsafe for TabClass {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TabClass::default_constructor is never defined")
    }
}
unsafe impl TabClass for HelpClass {
    unsafe fn Init_Clear(&mut self) {
        (unsafe { TabClass::Init_Clear((self as *mut HelpClass)) });
        (unsafe { HelpClass::Set_Text((self as *mut HelpClass), 0) });
    }
    unsafe fn Draw_It(&mut self, forced: bool) {
        (unsafe { TabClass::Draw_It((self as *mut HelpClass), forced) });
        forced = false;
        if ((self.Text) != (0))
            && ((forced)
                || (!((unsafe {
                    CDTimerClass_SystemTimerClass_::to_u32(&raw const self.CountDownTimer)
                }) != 0)))
        {
            if (unsafe {
                GraphicViewPortClass::Lock(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                )
            }) {
                (unsafe {
                    let _text: i32 = self.Text;
                    let _x: u32 = (self.DrawX as u32);
                    let _y: u32 = (self.DrawY as u32);
                    let _fore: u32 = (self.Color as u32);
                    Plain_Text_Print_7(
                        _text,
                        _x,
                        _y,
                        _fore,
                        12_u32,
                        (unsafe {
                            operator_bitor_0(TextPrintType_TPF_MAP, TextPrintType_TPF_NOSHADOW)
                        }),
                        Box::new([]),
                    )
                });
                (unsafe {
                    let _sx: i32 = ((self.DrawX) - (1));
                    let _sy: i32 = ((self.DrawY) - (1));
                    let _dx: i32 = (((self.DrawX) + (self.Width)) + (1));
                    let _dy: i32 = ((self.DrawY)
                        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2)) as i32));
                    let _color: u8 = (self.Color as u8);
                    GraphicViewPortClass::Draw_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_1))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        _color,
                    )
                });
                if (self.Cost != 0) {
                    let buffer: [libc::c_char; 15] = [(0 as libc::c_char); 15];
                    (unsafe {
                        sprintf_8(
                            buffer.as_mut_ptr(),
                            c"$%d".as_ptr(),
                            Box::new([(self.Cost).into()]),
                        )
                    });
                    let width: i32 =
                        ((unsafe { String_Pixel_Width_9((buffer.as_mut_ptr()).cast_const()) })
                            as i32);
                    (unsafe {
                        let _x: u32 = (self.DrawX as u32);
                        let _y: u32 = (((self.DrawY)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32)) as u32);
                        let _fore: u32 = (self.Color as u32);
                        Plain_Text_Print_10(
                            (buffer.as_mut_ptr()).cast_const(),
                            _x,
                            _y,
                            _fore,
                            12_u32,
                            (unsafe {
                                operator_bitor_0(TextPrintType_TPF_MAP, TextPrintType_TPF_NOSHADOW)
                            }),
                            Box::new([]),
                        )
                    });
                    (unsafe {
                        let _sx: i32 = ((self.DrawX) - (1));
                        let _sy: i32 = ((self.DrawY)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32));
                        let _dx: i32 = (((self.DrawX) + (width)) + (1));
                        let _dy: i32 = ((((self.DrawY)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32))
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32))
                            - (1));
                        let _color: u8 = (self.Color as u8);
                        GraphicViewPortClass::Draw_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_1,
                            ))),
                            _sx,
                            _sy,
                            _dx,
                            _dy,
                            _color,
                        )
                    });
                    (unsafe {
                        let _sx: i32 = self.DrawX;
                        let _sy: i32 = ((self.DrawY)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32));
                        let _dx: i32 = (((self.DrawX)
                            + (unsafe { min_4(((width) + (1)), self.Width) }))
                            - (1));
                        let _dy: i32 = ((self.DrawY)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32));
                        GraphicViewPortClass::Draw_Line(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_1,
                            ))),
                            _sx,
                            _sy,
                            _dx,
                            _dy,
                            12_u8,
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
    }
    unsafe fn AI(&mut self, key: *mut KeyNumType, x: i32, y: i32) {
        if ((!((unsafe {
            CDTimerClass_SystemTimerClass_::to_u32(&raw const self.CountDownTimer)
        }) != 0))
            && (!(self.IsRight != 0)))
            && (((x) != (self.X)) || ((y) != (self.Y)))
        {
            (unsafe {
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false)
            });
        }
        if (((unsafe { CDTimerClass_SystemTimerClass_::to_u32(&raw const self.CountDownTimer) })
            != 0)
            && (!(!(*std::cell::LazyCell::force_mut(&mut *&raw mut HelpText_5)).is_null())))
            && ((self.Text) != (0))
        {
            if (!(self.IsRight != 0)) && (((self.X) != (x)) || ((self.Y) != (y))) {
                self.X = x;
                self.Y = y;
                (unsafe {
                    CDTimerClass_SystemTimerClass_::operator_assign_2(
                        &raw mut self.CountDownTimer,
                        (HelpClass_HelpClassEnum_HELP_DELAY as u32),
                    )
                });
                (unsafe {
                    HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false)
                });
            } else {
                (unsafe {
                    let _text: i32 = self.Text;
                    HelpClass::Set_Text((self as *mut HelpClass), _text)
                });
            }
        }
        (unsafe { TabClass::AI((self as *mut HelpClass), key, x, y) });
    }
    unsafe fn Scroll_Map(&mut self, facing: DirType, distance: *mut i32, really: bool) -> bool {
        if really {
            (unsafe {
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false)
            });
        }
        return (unsafe {
            TabClass::Scroll_Map((self as *mut HelpClass), facing, distance, really)
        });
    }
    unsafe fn Set_Tactical_Position(&mut self, coord: u32) {
        if ((self.TacticalCoord) != (coord)) {
            (unsafe {
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false)
            });
        }
        (unsafe { TabClass::Set_Tactical_Position((self as *mut HelpClass), coord) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const OverlapList_6);
    std::cell::LazyCell::force(&*&raw const HelpText_5);
}

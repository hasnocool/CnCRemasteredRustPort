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
pub struct CountDownTimerClass {}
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
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i32,
    pub TacLeptonHeight: i32,
    pub Credits: CreditClass,
    pub IsToRedraw: u32,
    pub Eva_Width: i32,
    pub Tab_Height: i32,
}
pub unsafe fn Lepton_To_Pixel_3(mut lepton: i32) -> i32 {
    return (((((lepton) * (24)) + ((256) / (2)))
        - (if ((lepton) < (0)) { ((256) - (1)) } else { 0 }))
        / (256));
}
pub unsafe fn MIN_4(mut a: i32, mut b: i32) -> i32 {
    return if ((a) < (b)) { a } else { b };
}
pub type HelpClass_HelpClassEnum = u32;
pub const HelpClass_HelpClassEnum_HELP_DELAY: HelpClass_HelpClassEnum = 60;
pub const HelpClass_HelpClassEnum_Y_OFFSET: HelpClass_HelpClassEnum = 0;
pub const HelpClass_HelpClassEnum_X_OFFSET: HelpClass_HelpClassEnum = 10;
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
}
impl DefaultConstructibleUnsafe for HelpClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).HelpX).write(0_i32);
        (&raw mut (*this).HelpY).write(0_i32);
        (&raw mut (*this).HelpWidth).write(0_i32);
        (&raw mut (*this).IsRight).write(0_u32);
        (&raw mut (*this).Cost).write(0_i32);
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).DrawX).write(0_i32);
        (&raw mut (*this).DrawY).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Text).write(0_i32);
        (&raw mut (*this).Color).write(0_i32);
        (*this).X = 0;
        (*this).Y = 0;
        (*this).Width = 0;
        (*this).Text = 0;
        (*this).Color = 14;
        (unsafe {
            CountDownTimerClass::Set(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
                0,
                1,
            )
        });
        (*this).IsRight = (false as u32);
        (*this).Cost = 0;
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
static mut OverlapList_7: std::cell::LazyCell<[i16; 30]> = std::cell::LazyCell::new(|| unsafe {
    [
        32767_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16,
        0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16,
        0_i16, 0_i16, 0_i16, 0_i16, 0_i16,
    ]
});
static mut HelpText_5: std::cell::LazyCell<*const libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
static mut CountDownTimer_6: std::cell::LazyCell<CountDownTimerClass> =
    std::cell::LazyCell::new(|| unsafe { <CountDownTimerClass>::default() });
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
                CountDownTimerClass::Time(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
                )
            }) != 0)
        {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapList_7))[(0) as usize]) =
                32767_i16;
        }
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapList_7)).as_mut_ptr())
            .cast_const();
    }
}
impl HelpClass {
    unsafe fn AI(&mut self, key: *mut KeyNumType, x: i32, y: i32) {
        if ((!((unsafe {
            CountDownTimerClass::Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
            )
        }) != 0))
            && (!(self.IsRight != 0)))
            && (((x) != (self.X)) || ((y) != (self.Y)))
        {
            (unsafe {
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false, 0)
            });
        }
        if (((unsafe {
            CountDownTimerClass::Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
            )
        }) != 0)
            && (!(!(*std::cell::LazyCell::force_mut(&mut *&raw mut HelpText_5)).is_null())))
            && ((self.Text) != (0))
        {
            if (!(self.IsRight != 0)) && (((self.X) != (x)) || ((self.Y) != (y))) {
                self.X = x;
                self.Y = y;
                (unsafe {
                    CountDownTimerClass::Start(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
                    )
                });
                (unsafe {
                    CountDownTimerClass::Set(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
                        (HelpClass_HelpClassEnum_HELP_DELAY as i32),
                        1,
                    )
                });
                (unsafe { HelpClass::Set_Text((self as *mut HelpClass), 0) });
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
        mut cost: i32,
    ) {
        if ((text) != ((*this).Text)) {
            if (((*this).Text) != (0)) {
                (unsafe {
                    let _cell: i16 = (unsafe { Coord_Cell_12((*this).TacticalCoord) });
                    TabClass::Refresh_Cells(
                        this,
                        _cell,
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapList_7))
                            [(0) as usize] as *mut i16)
                            .cast_const(),
                    )
                });
            }
            (*this).X = x;
            if ((x) == (-1_i32)) {
                (*this).X = (unsafe { Get_Mouse_X_13() });
            }
            (*this).Y = y;
            if ((y) == (-1_i32)) {
                (*this).Y = (unsafe { Get_Mouse_Y_14() });
            }
            (*this).IsRight = ((((y) != (-1_i32)) || ((x) != (-1_i32))) as u32);
            if quick {
                (unsafe {
                    CountDownTimerClass::Set(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
                        1,
                        1,
                    )
                });
            } else {
                (unsafe {
                    CountDownTimerClass::Set(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
                        (HelpClass_HelpClassEnum_HELP_DELAY as i32),
                        1,
                    )
                });
            }
            (*this).Color = color;
            (*this).Text = text;
            (*this).Cost = cost;
        }
    }
}
impl HelpClass {
    unsafe fn Draw_It(&mut self, forced: bool) {
        (unsafe { TabClass::Draw_It((self as *mut HelpClass), forced) });
        if ((self.Text) != (0))
            && ((forced)
                || (!((unsafe {
                    CountDownTimerClass::Time(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
                    )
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
                    Fancy_Text_Print_8(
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
                        sprintf_9(
                            buffer.as_mut_ptr(),
                            c"$%d".as_ptr(),
                            Box::new([(self.Cost).into()]),
                        )
                    });
                    let width: i32 =
                        ((unsafe { String_Pixel_Width_10((buffer.as_mut_ptr()).cast_const()) })
                            as i32);
                    (unsafe {
                        let _x: u32 = (self.DrawX as u32);
                        let _y: u32 = (((self.DrawY)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32)) as u32);
                        let _fore: u32 = (self.Color as u32);
                        Fancy_Text_Print_11(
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
                            + (unsafe { MIN_4(((width) + (1)), self.Width) }))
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
                Fancy_Text_Print_8(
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
                ((unsafe { String_Pixel_Width_10((unsafe { Text_String_15((*this).Text) })) })
                    as i32);
            if ((*this).IsRight != 0) {
                (*this).DrawX = (((*this).X) - ((*this).Width));
                (*this).DrawY = (*this).Y;
            } else {
                let mut right: i32 = ((((*this).TacPixelX)
                    + (unsafe { Lepton_To_Pixel_3((*this).TacLeptonWidth) }))
                    - (3));
                let mut bottom: i32 = ((((*this).TacPixelY)
                    + (unsafe { Lepton_To_Pixel_3((*this).TacLeptonHeight) }))
                    - (1));
                (*this).DrawX = (((*this).X) + (HelpClass_HelpClassEnum_X_OFFSET as i32));
                (*this).DrawY = (((*this).Y) + (HelpClass_HelpClassEnum_Y_OFFSET as i32));
                if ((((*this).DrawX) + ((*this).Width)) > (right)) {
                    (*this).DrawX -= ((((*this).DrawX) + ((*this).Width)) - (right));
                }
                if ((((*this).DrawY)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2)) as i32))
                    > (bottom))
                {
                    (*this).DrawY -= ((((*this).DrawY)
                        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2)) as i32))
                        - (bottom));
                }
                if (((*this).DrawX) < (((*this).TacPixelX) + (1))) {
                    (*this).DrawX = (((*this).TacPixelX) + (1));
                }
                if (((*this).DrawY) < (((*this).TacPixelY) + (1))) {
                    (*this).DrawY = (((*this).TacPixelY) + (1));
                }
            }
            let mut lines: i32 = if (((*this).Cost) != 0) { 2 } else { 1 };
            {
                let mut __tmp_0 = {
                    ((unsafe {
                        let _text: *const libc::c_char = (unsafe { Text_String_15((*this).Text) });
                        let _x: i32 = (((*this).DrawX) - (1));
                        let _y: i32 = (*this).DrawY;
                        TabClass::Text_Overlap_List(this, _text, _x, _y, lines)
                    }) as *const ::libc::c_void)
                };
                if ::std::mem::size_of::<[i16; 30]>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_0,
                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapList_7))
                            .as_mut_ptr() as *mut ::libc::c_void),
                        ::std::mem::size_of::<[i16; 30]>(),
                    )
                }
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut OverlapList_7)).as_mut_ptr()
                    as *mut ::libc::c_void)
            };
        }
    }
}
impl HelpClass {
    unsafe fn Scroll_Map(&mut self, facing: DirType, distance: *mut i32, really: bool) -> bool {
        if really {
            (unsafe {
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false, 0)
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
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false, 0)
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
        if ((self.Text) != (0))
            && ((forced)
                || (!((unsafe {
                    CountDownTimerClass::Time(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
                    )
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
                    Fancy_Text_Print_8(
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
                        sprintf_9(
                            buffer.as_mut_ptr(),
                            c"$%d".as_ptr(),
                            Box::new([(self.Cost).into()]),
                        )
                    });
                    let width: i32 =
                        ((unsafe { String_Pixel_Width_10((buffer.as_mut_ptr()).cast_const()) })
                            as i32);
                    (unsafe {
                        let _x: u32 = (self.DrawX as u32);
                        let _y: u32 = (((self.DrawY)
                            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut FontHeight_2))
                                as i32)) as u32);
                        let _fore: u32 = (self.Color as u32);
                        Fancy_Text_Print_11(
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
                            + (unsafe { MIN_4(((width) + (1)), self.Width) }))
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
            CountDownTimerClass::Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
            )
        }) != 0))
            && (!(self.IsRight != 0)))
            && (((x) != (self.X)) || ((y) != (self.Y)))
        {
            (unsafe {
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false, 0)
            });
        }
        if (((unsafe {
            CountDownTimerClass::Time(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
            )
        }) != 0)
            && (!(!(*std::cell::LazyCell::force_mut(&mut *&raw mut HelpText_5)).is_null())))
            && ((self.Text) != (0))
        {
            if (!(self.IsRight != 0)) && (((self.X) != (x)) || ((self.Y) != (y))) {
                self.X = x;
                self.Y = y;
                (unsafe {
                    CountDownTimerClass::Start(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
                    )
                });
                (unsafe {
                    CountDownTimerClass::Set(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CountDownTimer_6)),
                        (HelpClass_HelpClassEnum_HELP_DELAY as i32),
                        1,
                    )
                });
                (unsafe { HelpClass::Set_Text((self as *mut HelpClass), 0) });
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
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false, 0)
            });
        }
        return (unsafe {
            TabClass::Scroll_Map((self as *mut HelpClass), facing, distance, really)
        });
    }
    unsafe fn Set_Tactical_Position(&mut self, coord: u32) {
        if ((self.TacticalCoord) != (coord)) {
            (unsafe {
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false, 0)
            });
        }
        (unsafe { TabClass::Set_Tactical_Position((self as *mut HelpClass), coord) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const OverlapList_7);
    std::cell::LazyCell::force(&*&raw const HelpText_5);
    std::cell::LazyCell::force(&*&raw const CountDownTimer_6);
}

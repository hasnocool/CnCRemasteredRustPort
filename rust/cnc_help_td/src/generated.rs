use std::ffi::{c_char, c_void};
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
#[derive(Copy, Clone, Default)]
pub struct CountDownTimerClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CreditClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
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
#[derive(Copy, Clone)]
pub struct HelpClass {
    pub TacticalCoord: u32,
    pub TacPixelX: i32,
    pub TacPixelY: i32,
    pub TacLeptonWidth: i32,
    pub TacLeptonHeight: i32,
    pub Credits: CreditClass,
    pub IsToRedraw: u32,
    pub Eva_Width: i32,
    pub Tab_Height: i32,

    pub HelpX: i32,
    pub HelpY: i32,
    pub HelpWidth: i32,
    pub IsRight: u32,
    pub Cost: i32,
    pub X: i32,
    pub Y: i32,
    pub DrawX: i32,
    pub DrawY: i32,
    pub Width: i32,
    pub Text: i32,
    pub Color: i32,
}
impl Default for HelpClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HelpClass = std::mem::zeroed();
                // `HelpClass::HelpClass` (`HELP.CPP:83-93`): the
                // foreground starts at LTGREY and the pop-up timer at 0.
                __v.Color = 14;
                crate::rec_timer_set(0, 1);
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OverlapList_7_SyncCell<T>(T);
impl<T> std::ops::Deref for OverlapList_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OverlapList_7_SyncCell<T> {}
unsafe impl<T> Send for OverlapList_7_SyncCell<T> {}

unsafe fn __static_init_OverlapList_7() -> OverlapList_7_SyncCell<[i16; 30]> {
    OverlapList_7_SyncCell(unsafe { 
    [
        32767_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16,
        0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16, 0_i16,
        0_i16, 0_i16, 0_i16, 0_i16, 0_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static OverlapList_7: std::sync::OnceLock<OverlapList_7_SyncCell<[i16; 30]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OverlapList_7_get() -> &'static [i16; 30] {
    &OverlapList_7.get_or_init(|| unsafe { __static_init_OverlapList_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OverlapList_7_get_mut() -> &'static mut [i16; 30] {
    let cell = OverlapList_7.get_or_init(|| unsafe { __static_init_OverlapList_7() });
    &mut (*(cell as *const OverlapList_7_SyncCell<[i16; 30]> as *mut OverlapList_7_SyncCell<[i16; 30]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HelpText_5_SyncCell<T>(T);
impl<T> std::ops::Deref for HelpText_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HelpText_5_SyncCell<T> {}
unsafe impl<T> Send for HelpText_5_SyncCell<T> {}

unsafe fn __static_init_HelpText_5() -> HelpText_5_SyncCell<*const c_char> {
    HelpText_5_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static HelpText_5: std::sync::OnceLock<HelpText_5_SyncCell<*const c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HelpText_5_get() -> &'static *const c_char {
    &HelpText_5.get_or_init(|| unsafe { __static_init_HelpText_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HelpText_5_get_mut() -> &'static mut *const c_char {
    let cell = HelpText_5.get_or_init(|| unsafe { __static_init_HelpText_5() });
    &mut (*(cell as *const HelpText_5_SyncCell<*const c_char> as *mut HelpText_5_SyncCell<*const c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CountDownTimer_6_SyncCell<T>(T);
impl<T> std::ops::Deref for CountDownTimer_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CountDownTimer_6_SyncCell<T> {}
unsafe impl<T> Send for CountDownTimer_6_SyncCell<T> {}

unsafe fn __static_init_CountDownTimer_6() -> CountDownTimer_6_SyncCell<CountDownTimerClass> {
    CountDownTimer_6_SyncCell(unsafe {  <CountDownTimerClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static CountDownTimer_6: std::sync::OnceLock<CountDownTimer_6_SyncCell<CountDownTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CountDownTimer_6_get() -> &'static CountDownTimerClass {
    &CountDownTimer_6.get_or_init(|| unsafe { __static_init_CountDownTimer_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CountDownTimer_6_get_mut() -> &'static mut CountDownTimerClass {
    let cell = CountDownTimer_6.get_or_init(|| unsafe { __static_init_CountDownTimer_6() });
    &mut (*(cell as *const CountDownTimer_6_SyncCell<CountDownTimerClass> as *mut CountDownTimer_6_SyncCell<CountDownTimerClass>)).0
}
impl HelpClass {
pub unsafe fn Init_Clear(&mut self) {
        (unsafe { crate::rec_base_init_clear() });
        (unsafe { HelpClass::Set_Text((self as *mut HelpClass), 0) });
    }
pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        if (((*this).Text) == (0))
            || ((unsafe {
                crate::rec_timer_time()
            }) != 0)
        {
            ((*OverlapList_7_get_mut())[(0) as usize]) =
                32767_i16;
        }
        return ((*OverlapList_7_get_mut()).as_mut_ptr())
            .cast_const();
    }
pub unsafe fn AI(&mut self, key: *mut KeyNumType, x: i32, y: i32) {
        if ((!((unsafe {
            crate::rec_timer_time()
        }) != 0))
            && (!(self.IsRight != 0)))
            && (((x) != (self.X)) || ((y) != (self.Y)))
        {
            (unsafe {
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false, 0)
            });
        }
        if (((unsafe {
            crate::rec_timer_time()
        }) != 0)
            && (!(!(*HelpText_5_get_mut()).is_null())))
            && ((self.Text) != (0))
        {
            if (!(self.IsRight != 0)) && (((self.X) != (x)) || ((self.Y) != (y))) {
                self.X = x;
                self.Y = y;
                (unsafe {
                    crate::rec_timer_start()
                });
                (unsafe {
                    crate::rec_timer_set((HelpClass_HelpClassEnum_HELP_DELAY as i32), 1)
                });
                (unsafe { HelpClass::Set_Text((self as *mut HelpClass), 0) });
            } else {
                (unsafe {
                    let _text: i32 = self.Text;
                    HelpClass::Set_Text((self as *mut HelpClass), _text)
                });
            }
        }
        (unsafe { crate::rec_base_ai(*key, x, y) });
    }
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
                    let _cell: i16 = (unsafe { crate::coord_cell((*this).TacticalCoord) });
                    crate::rec_refresh_cells(_cell, (&mut (*OverlapList_7_get_mut())
                            [(0) as usize] as *mut i16)
                            .cast_const())
                });
            }
            (*this).X = x;
            if ((x) == (-1_i32)) {
                (*this).X = (unsafe { crate::rec_mouse_x() });
            }
            (*this).Y = y;
            if ((y) == (-1_i32)) {
                (*this).Y = (unsafe { crate::rec_mouse_y() });
            }
            (*this).IsRight = ((((y) != (-1_i32)) || ((x) != (-1_i32))) as u32);
            if quick {
                (unsafe {
                    crate::rec_timer_set(1, 1)
                });
            } else {
                (unsafe {
                    crate::rec_timer_set((HelpClass_HelpClassEnum_HELP_DELAY as i32), 1)
                });
            }
            (*this).Color = color;
            (*this).Text = text;
            (*this).Cost = cost;
        }
    }
pub unsafe fn Draw_It(&mut self, forced: bool) {
        (unsafe { crate::rec_base_draw_it(forced) });
        if ((self.Text) != (0))
            && ((forced)
                || (!((unsafe {
                    crate::rec_timer_time()
                }) != 0)))
        {
            if (unsafe {
                crate::rec_lock()
            }) {
                (unsafe {
                    let _text: i32 = self.Text;
                    let _x: u32 = (self.DrawX as u32);
                    let _y: u32 = (self.DrawY as u32);
                    let _fore: u32 = (self.Color as u32);
                    crate::rec_fancy_text_number(_text, _x, _y, _fore, 12_u32, (unsafe {
                            operator_bitor_0(TextPrintType_TPF_MAP, TextPrintType_TPF_NOSHADOW)
                        }))
                });
                (unsafe {
                    let _sx: i32 = ((self.DrawX) - (1));
                    let _sy: i32 = ((self.DrawY) - (1));
                    let _dx: i32 = (((self.DrawX) + (self.Width)) + (1));
                    let _dy: i32 = ((self.DrawY)
                        + (crate::font_height()));
                    let _color: u8 = (self.Color as u8);
                    crate::rec_draw_rect(_sx, _sy, _dx, _dy, _color)
                });
                if (self.Cost != 0) {
                    let mut buffer: [c_char; 15] = [(0 as c_char); 15];
                    (unsafe {
                        cnc_sprintf(
                            buffer.as_mut_ptr(),
                            c"$%d".as_ptr(),
                            Box::new([(self.Cost).into()]),
                        )
                    });
                    let width: i32 =
                        ((unsafe { crate::rec_string_pixel_width((buffer.as_mut_ptr()).cast_const()) })
                            as i32);
                    (unsafe {
                        let _x: u32 = (self.DrawX as u32);
                        let _y: u32 = (((self.DrawY)
                            + (crate::font_height())) as u32);
                        let _fore: u32 = (self.Color as u32);
                        crate::rec_fancy_text_string((buffer.as_mut_ptr()).cast_const(), _x, _y, _fore, 12_u32, (unsafe {
                                operator_bitor_0(TextPrintType_TPF_MAP, TextPrintType_TPF_NOSHADOW)
                            }))
                    });
                    (unsafe {
                        let _sx: i32 = ((self.DrawX) - (1));
                        let _sy: i32 = ((self.DrawY)
                            + (crate::font_height()));
                        let _dx: i32 = (((self.DrawX) + (width)) + (1));
                        let _dy: i32 = ((((self.DrawY)
                            + (crate::font_height()))
                            + (crate::font_height()))
                            - (1));
                        let _color: u8 = (self.Color as u8);
                        crate::rec_draw_rect(_sx, _sy, _dx, _dy, _color)
                    });
                    (unsafe {
                        let _sx: i32 = self.DrawX;
                        let _sy: i32 = ((self.DrawY)
                            + (crate::font_height()));
                        let _dx: i32 = (((self.DrawX)
                            + (unsafe { MIN_4(((width) + (1)), self.Width) }))
                            - (1));
                        let _dy: i32 = ((self.DrawY)
                            + (crate::font_height()));
                        crate::rec_draw_line(_sx, _sy, _dx, _dy, 12_u8)
                    });
                }
                (unsafe {
                    crate::rec_unlock()
                });
            }
        }
    }
pub unsafe fn Set_Text(this: *mut Self, mut text: i32) {
        if ((text) != (0)) {
            (*this).Text = text;
            (unsafe {
                crate::rec_fancy_text_number(0, 0_u32, 0_u32, 0_u32, 0_u32, (unsafe {
                        operator_bitor_0(TextPrintType_TPF_MAP, TextPrintType_TPF_NOSHADOW)
                    }))
            });
            (*this).Width =
                ((unsafe { crate::rec_string_pixel_width((unsafe { crate::rec_text_string((*this).Text) })) })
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
                    + (crate::font_height()))
                    > (bottom))
                {
                    (*this).DrawY -= ((((*this).DrawY)
                        + (crate::font_height()))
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
                        let _text: *const c_char = (unsafe { crate::rec_text_string((*this).Text) });
                        let _x: i32 = (((*this).DrawX) - (1));
                        let _y: i32 = (*this).DrawY;
                        crate::rec_text_overlap_list(_text, _x, _y, lines)
                    }) as *const c_void)
                };
                if ::std::mem::size_of::<[i16; 30]>() != 0 {
                    ::std::ptr::copy_nonoverlapping(
                        __tmp_0,
                        ((*OverlapList_7_get_mut())
                            .as_mut_ptr() as *mut c_void),
                        ::std::mem::size_of::<[i16; 30]>(),
                    )
                }
                ((*OverlapList_7_get_mut()).as_mut_ptr()
                    as *mut c_void)
            };
        }
    }
pub unsafe fn Scroll_Map(&mut self, facing: DirType, distance: *mut i32, really: bool) -> bool {
        if really {
            (unsafe {
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false, 0)
            });
        }
        return (unsafe {
            crate::rec_base_scroll_map(facing as i32, *distance, really)
        });
    }
pub unsafe fn Set_Cost(this: *mut Self, mut cost: i32) {
        (*this).Cost = cost;
    }
pub unsafe fn Set_Tactical_Position(&mut self, coord: u32) {
        if ((self.TacticalCoord) != (coord)) {
            (unsafe {
                HelpClass::Help_Text((self as *mut HelpClass), 0, -1_i32, -1_i32, 14, false, 0)
            });
        }
        (unsafe { crate::rec_base_set_tactical_position(coord) });
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *OverlapList_7_get();
    *HelpText_5_get();
    *CountDownTimer_6_get();
}

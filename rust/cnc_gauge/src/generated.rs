pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub type ColorType = u32;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RemapControlType {
    pub Bright: u8,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_0_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_0_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_0_SyncCell<T> {}

unsafe fn __static_init_PRECISION_0() -> PRECISION_0_SyncCell<u32> {
    PRECISION_0_SyncCell(unsafe {  (((1) << (16)) as u32) 
    })
}

/// The static, initialised exactly once.
pub static PRECISION_0: std::sync::OnceLock<PRECISION_0_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_0_get() -> &'static u32 {
    &PRECISION_0.get_or_init(|| unsafe { __static_init_PRECISION_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_0_get_mut() -> &'static mut u32 {
    let cell = PRECISION_0.get_or_init(|| unsafe { __static_init_PRECISION_0() });
    &mut (*(cell as *const PRECISION_0_SyncCell<u32> as *mut PRECISION_0_SyncCell<u32>)).0
}
pub unsafe fn operator_mul_1(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_0: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(unsafe {
                    fixed::operator_mul(
                        &(*{
                            fixed::construct_1(&raw mut __tmp_0, lvalue);
                            &mut __tmp_0
                        }),
                        rvalue,
                    )
                }),
            )
        }) as i32)
    };
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fixed {
    Raw: u32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write(((value as u32) << (16)));
    }
    pub unsafe fn construct_2(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Raw).write(0_u32);
        if ((denominator) == (0)) {
            (*this).Raw = 0_u32;
        } else {
            (*this).Raw = ((((numerator as u64).wrapping_mul(
                ((*PRECISION_0_get_mut()) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*PRECISION_0_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_0_get_mut()) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        let mut result: fixed = std::mem::zeroed();
        result.Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*PRECISION_0_get_mut()) as u64)))
            as u32);
        return (result);
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
pub unsafe fn Bound_4(mut original: i32, mut minval: i32, mut maxval: i32) -> i32 {
    if ((minval) >= (maxval)) {
        let mut temp: i32 = minval;
        minval = maxval;
        maxval = temp;
    }
    if ((original) < (minval)) {
        return (minval);
    }
    if ((original) > (maxval)) {
        return (maxval);
    }
    return (original);
}
#[repr(C)]
#[derive(Clone)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
}
impl GadgetClass {
pub unsafe fn construct(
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
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((1) | (4)) as u32);
        }
    }
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (*ColorScheme_6_get_mut());
    }
unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
unsafe fn Action(&mut self, mut flags: u32, _a1: *mut i32) -> i32 {
        if (flags != 0) {
            self.IsToRepaint = (true as u32);
            (unsafe { self.Sticky_Process(flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
unsafe fn Sticky_Process(&mut self, mut flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (1_u32)) != 0) {
            (*StuckOn_5_get_mut()) =
                (self as *mut GadgetClass);
        }
        if ((*StuckOn_5_get_mut())
            == (self as *mut GadgetClass))
            && (((flags) & (4_u32)) != 0)
        {
            (*StuckOn_5_get_mut()) = std::ptr::null_mut();
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ControlClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,

    pub ID: u32,
    pub Peer: *mut GadgetClass,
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
        GadgetClass::construct(this as *mut ControlClass as *mut GadgetClass, x, y, w, h, flags, sticky);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
        (*this).ID = id;
        (*this).Peer = std::ptr::null_mut();
    }
unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        return (unsafe { GadgetClass::Draw_Me(&mut *(self as *mut ControlClass as *mut GadgetClass), forced) });
    }
unsafe fn Action(&mut self, mut flags: u32, key: *mut i32) -> i32 {
        if (flags != 0) {
            if (self.ID != 0) {
                (*key) = (((self.ID) | (32768_u32)) as i32);
            } else {
                (*key) = 0;
            }
        }
        return (unsafe { GadgetClass::Action(&mut *(self as *mut ControlClass as *mut GadgetClass), flags, key) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GaugeClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,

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
        ControlClass::construct(this as *mut GaugeClass as *mut ControlClass,
            id, x, y, w, h, 7_u32, 1);
        (&raw mut (*this).IsColorized).write(0_u32);
        (&raw mut (*this).HasThumb).write(0_u32);
        (&raw mut (*this).IsHorizontal).write(0_u32);
        (&raw mut (*this).MaxValue).write(0_i32);
        (&raw mut (*this).CurValue).write(0_i32);
        (&raw mut (*this).ClickDiff).write(0_i32);
        (unsafe { (*this).Set_Maximum(255) });
        (unsafe { (*this).Set_Value(0) });
        (*this).HasThumb = (true as u32);
        (*this).IsHorizontal = (((w) > (h)) as u32);
        (*this).IsColorized = (true as u32);
        (*this).ClickDiff = 0;
    }
pub unsafe fn Set_Maximum(&mut self, mut value: i32) -> i32 {
        if ((value) != (self.MaxValue)) {
            self.MaxValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut GaugeClass as *mut GadgetClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Set_Value(&mut self, mut value: i32) -> i32 {
        value = (unsafe { Bound_4(value, 0, self.MaxValue) });
        if ((value) != (self.CurValue)) {
            self.CurValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut GaugeClass as *mut GadgetClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Pixel_To_Value(&mut self, mut pixel: i32) -> i32 {
        let mut maximum: i32 = 0_i32;
        if (self.IsHorizontal != 0) {
            pixel -= ((self.X) + (1));
            maximum = self.Width;
        } else {
            pixel -= ((self.Y) + (1));
            maximum = self.Height;
        }
        maximum -= 2;
        pixel = (unsafe { Bound_4(pixel, 0, maximum) });
        return (unsafe {
            let _lvalue: i32 = self.MaxValue;
            let mut _rvalue: fixed = std::mem::zeroed();
            fixed::construct_2(&raw mut _rvalue, pixel, maximum);
            operator_mul_1(_lvalue, &mut _rvalue)
        });
    }
pub unsafe fn Value_To_Pixel(&mut self, mut value: i32) -> i32 {
        let mut maximum: i32 = 0_i32;
        let mut start: i32 = 0_i32;
        if (self.IsHorizontal != 0) {
            maximum = self.Width;
            start = self.X;
        } else {
            maximum = self.Height;
            start = self.Y;
        }
        maximum -= 2;
        return ((start)
            + (unsafe {
                let _lvalue: i32 = maximum;
                let mut _rvalue: fixed = std::mem::zeroed();
                fixed::construct_2(&raw mut _rvalue, value, self.MaxValue);
                operator_mul_1(_lvalue, &mut _rvalue)
            }));
    }
pub unsafe fn Draw_Thumb(&mut self) {
        let mut x: i32 = (unsafe {
            let _value: i32 = self.CurValue;
            self.Value_To_Pixel(_value)
        });
        if (((x) + (4))
            > (unsafe {
                let _value: i32 = self.MaxValue;
                self.Value_To_Pixel(_value)
            }))
        {
            x = ((unsafe {
                let _value: i32 = self.MaxValue;
                self.Value_To_Pixel(_value)
            }) - (2));
        }
        if ((x) < (self.X)) {
            x = self.X;
        }
        if (self.IsHorizontal != 0) {
            (unsafe {
                let _y: i32 = self.Y;
                let _h: i32 = self.Height;
                Draw_Box_8(x, _y, 4, _h, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
        } else {
            (unsafe {
                let _x: i32 = self.X;
                let _w: i32 = self.Width;
                Draw_Box_8(_x, x, _w, 4, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
        }
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { ControlClass::Draw_Me(&mut *(self as *mut GaugeClass as *mut ControlClass), forced) }) != 0) {
            if ((*LogicPage_2_get_mut())
                == (&raw mut (*SeenBuff_3_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_7(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                Draw_Box_8(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_DOWN, true)
            });
            if (self.IsColorized != 0) {
                let middle: i32 = (unsafe {
                    let _value: i32 = self.CurValue;
                    self.Value_To_Pixel(_value)
                });
                let color: i32 = ((*(unsafe { GadgetClass::Get_Color_Scheme() })).Bright as i32);
                if (self.IsHorizontal != 0) {
                    if ((middle) >= ((self.X) + (1))) {
                        (unsafe {
                            let _sx: i32 = ((self.X) + (1));
                            let _sy: i32 = ((self.Y) + (1));
                            let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*LogicPage_2_get_mut())),
                                _sx,
                                _sy,
                                middle,
                                _dy,
                                (color as u8),
                            )
                        });
                    }
                } else {
                    if ((middle) >= ((self.Y) + (1))) {
                        (unsafe {
                            let _sx: i32 = ((self.X) + (1));
                            let _sy: i32 = ((self.Y) + (1));
                            let _dx: i32 = (((self.X) + (self.Width)) - (2));
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*LogicPage_2_get_mut())),
                                _sx,
                                _sy,
                                _dx,
                                middle,
                                (color as u8),
                            )
                        });
                    }
                }
            }
            if (self.HasThumb != 0) {
                (unsafe { self.Draw_Thumb() });
            }
            if ((*LogicPage_2_get_mut())
                == (&raw mut (*SeenBuff_3_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_9() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Get_Value(&self) -> i32 {
        return (self.CurValue);
    }
pub unsafe fn Use_Thumb(&mut self, mut value: i32) {
        self.HasThumb = (if (value != 0) { true } else { false } as u32);
    }
pub unsafe fn Thumb_Pixels(&mut self) -> i32 {
        return (4);
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut i32) -> i32 {
        if !(self.HasThumb != 0) {
            return ((false) as i32);
        }
        (unsafe { GadgetClass::Sticky_Process(&mut *(self as *mut GaugeClass as *mut GadgetClass), flags) });
        if (((flags) & (1_u32)) != 0)
            || ((((flags) & (2_u32)) != 0)
                && ((*StuckOn_5_get_mut())
                    == (self as *mut GaugeClass as *mut GadgetClass)))
        {
            if (((flags) & (1_u32)) != 0) {
                let curpix: i32 = (unsafe {
                    let _value: i32 = self.CurValue;
                    self.Value_To_Pixel(_value)
                });
                let clickpix: i32 = (if (self.IsHorizontal != 0) {
                    (unsafe { Get_Mouse_X_10() })
                } else {
                    (unsafe { Get_Mouse_Y_11() })
                });
                if ((clickpix) > (curpix))
                    && (((clickpix) - (curpix)) < (unsafe { self.Thumb_Pixels() }))
                {
                    self.ClickDiff = ((clickpix) - (curpix));
                } else {
                    self.ClickDiff = 0;
                }
                let mut testval: i32 = (unsafe {
                    let _pixel: i32 = if (self.IsHorizontal != 0) {
                        ((unsafe { Get_Mouse_X_10() }) - (self.ClickDiff))
                    } else {
                        ((unsafe { Get_Mouse_Y_11() }) - (self.ClickDiff))
                    };
                    self.Pixel_To_Value(_pixel)
                });
                'loop_: while ((testval) < (self.CurValue)) && ((self.ClickDiff) > (0)) {
                    self.ClickDiff.postfix_dec();
                    testval = (unsafe {
                        let _pixel: i32 = if (self.IsHorizontal != 0) {
                            ((unsafe { Get_Mouse_X_10() }) - (self.ClickDiff))
                        } else {
                            ((unsafe { Get_Mouse_Y_11() }) - (self.ClickDiff))
                        };
                        self.Pixel_To_Value(_pixel)
                    });
                }
            }
            if !((unsafe {
                let _value: i32 = (unsafe {
                    let _pixel: i32 = if (self.IsHorizontal != 0) {
                        ((unsafe { Get_Mouse_X_10() }) - (self.ClickDiff))
                    } else {
                        ((unsafe { Get_Mouse_Y_11() }) - (self.ClickDiff))
                    };
                    self.Pixel_To_Value(_pixel)
                });
                self.Set_Value(_value)
            }) != 0)
            {
                flags &= (!(((2) | (4)) | (1)) as u32);
                (unsafe { ControlClass::Action(&mut *(self as *mut GaugeClass as *mut ControlClass), 0_u32, key) });
                (*key) = 0;
                return ((true) as i32);
            }
        } else {
            flags &= (!2 as u32);
        }
        return (unsafe { ControlClass::Action(&mut *(self as *mut GaugeClass as *mut ControlClass), flags, key) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TriColorGaugeClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub ID: u32,
    pub Peer: *mut GadgetClass,
    pub IsColorized: u32,
    pub HasThumb: u32,
    pub IsHorizontal: u32,
    pub MaxValue: i32,
    pub CurValue: i32,
    pub ClickDiff: i32,

    pub RedLimit: i32,
    pub YellowLimit: i32,
}
impl TriColorGaugeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        GaugeClass::construct(this as *mut TriColorGaugeClass as *mut GaugeClass, id, x, y, w, h);
        (&raw mut (*this).RedLimit).write(0_i32);
        (&raw mut (*this).YellowLimit).write(0_i32);
        (*this).RedLimit = 0;
        (*this).YellowLimit = 0;
    }
pub unsafe fn Set_Red_Limit(&mut self, mut value: i32) -> i32 {
        if ((value) >= (0)) && ((value) < (self.MaxValue)) {
            self.RedLimit = value;
            (unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut TriColorGaugeClass as *mut GadgetClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Set_Yellow_Limit(&mut self, mut value: i32) -> i32 {
        if ((value) >= (0)) && ((value) < (self.MaxValue)) {
            self.YellowLimit = value;
            (unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut TriColorGaugeClass as *mut GadgetClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { ControlClass::Draw_Me(&mut *(self as *mut TriColorGaugeClass as *mut ControlClass), forced) }) != 0) {
            if ((*LogicPage_2_get_mut())
                == (&raw mut (*SeenBuff_3_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_7(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                let _up: BoxStyleEnum = (if (self.IsDisabled != 0) {
                    BoxStyleEnum_BOXSTYLE_RAISED
                } else {
                    BoxStyleEnum_BOXSTYLE_DOWN
                });
                Draw_Box_8(_x, _y, _w, _h, _up, true)
            });
            let red: i32 = (unsafe {
                let _value: i32 = self.RedLimit;
                GaugeClass::Value_To_Pixel(&mut *(self as *mut TriColorGaugeClass as *mut GaugeClass), _value)
            });
            let yellow: i32 = (unsafe {
                let _value: i32 = self.YellowLimit;
                GaugeClass::Value_To_Pixel(&mut *(self as *mut TriColorGaugeClass as *mut GaugeClass), _value)
            });
            let middle: i32 = (unsafe {
                let _value: i32 = self.CurValue;
                GaugeClass::Value_To_Pixel(&mut *(self as *mut TriColorGaugeClass as *mut GaugeClass), _value)
            });
            if ((self.CurValue) <= (self.RedLimit)) {
                if (self.IsHorizontal != 0) {
                    (unsafe {
                        let _sx: i32 = ((self.X) + (1));
                        let _sy: i32 = ((self.Y) + (1));
                        let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_2_get_mut())),
                            _sx,
                            _sy,
                            middle,
                            _dy,
                            (ColorType_PINK as u8),
                        )
                    });
                } else {
                    (unsafe {
                        let _sx: i32 = ((self.X) + (1));
                        let _sy: i32 = ((self.Y) + (1));
                        let _dx: i32 = (((self.X) + (self.Width)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_2_get_mut())),
                            _sx,
                            _sy,
                            _dx,
                            middle,
                            (ColorType_PINK as u8),
                        )
                    });
                }
            } else if ((self.CurValue) > (self.RedLimit)) && ((self.CurValue) <= (self.YellowLimit))
            {
                if (self.IsHorizontal != 0) {
                    (unsafe {
                        let _sx: i32 = ((self.X) + (1));
                        let _sy: i32 = ((self.Y) + (1));
                        let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_2_get_mut())),
                            _sx,
                            _sy,
                            red,
                            _dy,
                            (ColorType_PINK as u8),
                        )
                    });
                    (unsafe {
                        let _sy: i32 = ((self.Y) + (1));
                        let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_2_get_mut())),
                            red,
                            _sy,
                            middle,
                            _dy,
                            (ColorType_YELLOW as u8),
                        )
                    });
                } else {
                    (unsafe {
                        let _sx: i32 = ((self.X) + (1));
                        let _sy: i32 = ((self.Y) + (1));
                        let _dx: i32 = (((self.X) + (self.Width)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_2_get_mut())),
                            _sx,
                            _sy,
                            _dx,
                            red,
                            (ColorType_PINK as u8),
                        )
                    });
                    (unsafe {
                        let _sx: i32 = ((self.X) + (1));
                        let _dx: i32 = (((self.X) + (self.Width)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_2_get_mut())),
                            _sx,
                            red,
                            _dx,
                            middle,
                            (ColorType_YELLOW as u8),
                        )
                    });
                }
            } else if ((self.CurValue) > (self.YellowLimit)) && ((self.CurValue) <= (self.MaxValue))
            {
                if (self.IsHorizontal != 0) {
                    (unsafe {
                        let _sx: i32 = ((self.X) + (1));
                        let _sy: i32 = ((self.Y) + (1));
                        let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_2_get_mut())),
                            _sx,
                            _sy,
                            red,
                            _dy,
                            (ColorType_PINK as u8),
                        )
                    });
                    (unsafe {
                        let _sy: i32 = ((self.Y) + (1));
                        let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_2_get_mut())),
                            red,
                            _sy,
                            yellow,
                            _dy,
                            (ColorType_YELLOW as u8),
                        )
                    });
                    (unsafe {
                        let _sy: i32 = ((self.Y) + (1));
                        let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_2_get_mut())),
                            yellow,
                            _sy,
                            middle,
                            _dy,
                            (ColorType_GREEN as u8),
                        )
                    });
                } else {
                    (unsafe {
                        let _sx: i32 = ((self.X) + (1));
                        let _sy: i32 = ((self.Y) + (1));
                        let _dx: i32 = (((self.X) + (self.Width)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_2_get_mut())),
                            _sx,
                            _sy,
                            _dx,
                            red,
                            (ColorType_PINK as u8),
                        )
                    });
                    (unsafe {
                        let _sx: i32 = ((self.X) + (1));
                        let _dx: i32 = (((self.X) + (self.Width)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_2_get_mut())),
                            _sx,
                            red,
                            _dx,
                            yellow,
                            (ColorType_YELLOW as u8),
                        )
                    });
                    (unsafe {
                        let _sx: i32 = ((self.X) + (1));
                        let _dx: i32 = (((self.X) + (self.Width)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*LogicPage_2_get_mut())),
                            _sx,
                            yellow,
                            _dx,
                            middle,
                            (ColorType_GREEN as u8),
                        )
                    });
                }
            }
            if (self.HasThumb != 0) {
                (unsafe { GaugeClass::Draw_Thumb(&mut *(self as *mut TriColorGaugeClass as *mut GaugeClass)) });
            }
            if ((*LogicPage_2_get_mut())
                == (&raw mut (*SeenBuff_3_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_9() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StuckOn_5_SyncCell<T>(T);
impl<T> std::ops::Deref for StuckOn_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StuckOn_5_SyncCell<T> {}
unsafe impl<T> Send for StuckOn_5_SyncCell<T> {}

unsafe fn __static_init_StuckOn_5() -> StuckOn_5_SyncCell<*mut GadgetClass> {
    StuckOn_5_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static StuckOn_5: std::sync::OnceLock<StuckOn_5_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_5_get() -> &'static *mut GadgetClass {
    &StuckOn_5.get_or_init(|| unsafe { __static_init_StuckOn_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_5_get_mut() -> &'static mut *mut GadgetClass {
    let cell = StuckOn_5.get_or_init(|| unsafe { __static_init_StuckOn_5() });
    &mut (*(cell as *const StuckOn_5_SyncCell<*mut GadgetClass> as *mut StuckOn_5_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scheme_12_SyncCell<T>(T);
impl<T> std::ops::Deref for Scheme_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scheme_12_SyncCell<T> {}
unsafe impl<T> Send for Scheme_12_SyncCell<T> {}

unsafe fn __static_init_Scheme_12() -> Scheme_12_SyncCell<RemapControlType> {
    Scheme_12_SyncCell(unsafe {  <RemapControlType>::default() 
    })
}

/// The static, initialised exactly once.
pub static Scheme_12: std::sync::OnceLock<Scheme_12_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scheme_12_get() -> &'static RemapControlType {
    &Scheme_12.get_or_init(|| unsafe { __static_init_Scheme_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scheme_12_get_mut() -> &'static mut RemapControlType {
    let cell = Scheme_12.get_or_init(|| unsafe { __static_init_Scheme_12() });
    &mut (*(cell as *const Scheme_12_SyncCell<RemapControlType> as *mut Scheme_12_SyncCell<RemapControlType>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ColorScheme_6_SyncCell<T>(T);
impl<T> std::ops::Deref for ColorScheme_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ColorScheme_6_SyncCell<T> {}
unsafe impl<T> Send for ColorScheme_6_SyncCell<T> {}

unsafe fn __static_init_ColorScheme_6() -> ColorScheme_6_SyncCell<*mut RemapControlType> {
    ColorScheme_6_SyncCell(unsafe { 
        (&raw mut (*Scheme_12_get_mut())
            as *mut RemapControlType)
    
    })
}

/// The static, initialised exactly once.
pub static ColorScheme_6: std::sync::OnceLock<ColorScheme_6_SyncCell<*mut RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ColorScheme_6_get() -> &'static *mut RemapControlType {
    &ColorScheme_6.get_or_init(|| unsafe { __static_init_ColorScheme_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ColorScheme_6_get_mut() -> &'static mut *mut RemapControlType {
    let cell = ColorScheme_6.get_or_init(|| unsafe { __static_init_ColorScheme_6() });
    &mut (*(cell as *const ColorScheme_6_SyncCell<*mut RemapControlType> as *mut ColorScheme_6_SyncCell<*mut RemapControlType>)).0
}
pub unsafe fn CNC_Gauge_Color_Set_13(mut bright: i32) {
    (*Scheme_12_get_mut()).Bright = (bright as u8);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_3_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_3_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_3_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_3() -> SeenBuff_3_SyncCell<GraphicViewPortClass> {
    SeenBuff_3_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_3: std::sync::OnceLock<SeenBuff_3_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_3_get() -> &'static GraphicViewPortClass {
    &SeenBuff_3.get_or_init(|| unsafe { __static_init_SeenBuff_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_3_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_3.get_or_init(|| unsafe { __static_init_SeenBuff_3() });
    &mut (*(cell as *const SeenBuff_3_SyncCell<GraphicViewPortClass> as *mut SeenBuff_3_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OtherPage_14_SyncCell<T>(T);
impl<T> std::ops::Deref for OtherPage_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OtherPage_14_SyncCell<T> {}
unsafe impl<T> Send for OtherPage_14_SyncCell<T> {}

unsafe fn __static_init_OtherPage_14() -> OtherPage_14_SyncCell<GraphicViewPortClass> {
    OtherPage_14_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static OtherPage_14: std::sync::OnceLock<OtherPage_14_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_14_get() -> &'static GraphicViewPortClass {
    &OtherPage_14.get_or_init(|| unsafe { __static_init_OtherPage_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_14_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = OtherPage_14.get_or_init(|| unsafe { __static_init_OtherPage_14() });
    &mut (*(cell as *const OtherPage_14_SyncCell<GraphicViewPortClass> as *mut OtherPage_14_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_2_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_2_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_2_SyncCell<T> {}

unsafe fn __static_init_LogicPage_2() -> LogicPage_2_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_2_SyncCell(unsafe { 
        (&raw mut (*SeenBuff_3_get_mut())
            as *mut GraphicViewPortClass)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_2: std::sync::OnceLock<LogicPage_2_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_2_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_2.get_or_init(|| unsafe { __static_init_LogicPage_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_2_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_2.get_or_init(|| unsafe { __static_init_LogicPage_2() });
    &mut (*(cell as *const LogicPage_2_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_2_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Gauge_MouseX_15_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Gauge_MouseX_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Gauge_MouseX_15_SyncCell<T> {}
unsafe impl<T> Send for CNC_Gauge_MouseX_15_SyncCell<T> {}

unsafe fn __static_init_CNC_Gauge_MouseX_15() -> CNC_Gauge_MouseX_15_SyncCell<i32> {
    CNC_Gauge_MouseX_15_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CNC_Gauge_MouseX_15: std::sync::OnceLock<CNC_Gauge_MouseX_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Gauge_MouseX_15_get() -> &'static i32 {
    &CNC_Gauge_MouseX_15.get_or_init(|| unsafe { __static_init_CNC_Gauge_MouseX_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Gauge_MouseX_15_get_mut() -> &'static mut i32 {
    let cell = CNC_Gauge_MouseX_15.get_or_init(|| unsafe { __static_init_CNC_Gauge_MouseX_15() });
    &mut (*(cell as *const CNC_Gauge_MouseX_15_SyncCell<i32> as *mut CNC_Gauge_MouseX_15_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Gauge_MouseY_16_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Gauge_MouseY_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Gauge_MouseY_16_SyncCell<T> {}
unsafe impl<T> Send for CNC_Gauge_MouseY_16_SyncCell<T> {}

unsafe fn __static_init_CNC_Gauge_MouseY_16() -> CNC_Gauge_MouseY_16_SyncCell<i32> {
    CNC_Gauge_MouseY_16_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CNC_Gauge_MouseY_16: std::sync::OnceLock<CNC_Gauge_MouseY_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Gauge_MouseY_16_get() -> &'static i32 {
    &CNC_Gauge_MouseY_16.get_or_init(|| unsafe { __static_init_CNC_Gauge_MouseY_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Gauge_MouseY_16_get_mut() -> &'static mut i32 {
    let cell = CNC_Gauge_MouseY_16.get_or_init(|| unsafe { __static_init_CNC_Gauge_MouseY_16() });
    &mut (*(cell as *const CNC_Gauge_MouseY_16_SyncCell<i32> as *mut CNC_Gauge_MouseY_16_SyncCell<i32>)).0
}
pub unsafe fn Get_Mouse_X_10() -> i32 {
    return (*CNC_Gauge_MouseX_15_get_mut());
}
pub unsafe fn Get_Mouse_Y_11() -> i32 {
    return (*CNC_Gauge_MouseY_16_get_mut());
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_Gauge_Record {
    pub HideCalls: i32,
    pub ShowCalls: i32,
    pub BoxCalls: i32,
    pub BoxX: [i32; 8],
    pub BoxY: [i32; 8],
    pub BoxW: [i32; 8],
    pub BoxH: [i32; 8],
    pub BoxStyle: [i32; 8],
    pub BoxFilled: [i32; 8],
    pub FillCalls: i32,
    pub FillX1: [i32; 8],
    pub FillY1: [i32; 8],
    pub FillX2: [i32; 8],
    pub FillY2: [i32; 8],
    pub FillColor: [i32; 8],
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Record_17_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_17_SyncCell<T> {}
unsafe impl<T> Send for Record_17_SyncCell<T> {}

unsafe fn __static_init_Record_17() -> Record_17_SyncCell<CNC_Gauge_Record> {
    Record_17_SyncCell(unsafe {  <CNC_Gauge_Record>::default() 
    })
}

/// The static, initialised exactly once.
pub static Record_17: std::sync::OnceLock<Record_17_SyncCell<CNC_Gauge_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_17_get() -> &'static CNC_Gauge_Record {
    &Record_17.get_or_init(|| unsafe { __static_init_Record_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_17_get_mut() -> &'static mut CNC_Gauge_Record {
    let cell = Record_17.get_or_init(|| unsafe { __static_init_Record_17() });
    &mut (*(cell as *const Record_17_SyncCell<CNC_Gauge_Record> as *mut Record_17_SyncCell<CNC_Gauge_Record>)).0
}
pub unsafe fn Conditional_Hide_Mouse_7(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    (*Record_17_get_mut())
        .HideCalls
        .postfix_inc();
}
pub unsafe fn Conditional_Show_Mouse_9() {
    (*Record_17_get_mut())
        .ShowCalls
        .postfix_inc();
}
pub unsafe fn Draw_Box_8(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut up: BoxStyleEnum,
    mut filled: bool,
) {
    let mut i: i32 = (*Record_17_get_mut()).BoxCalls;
    if ((i) < (8)) {
        (*Record_17_get_mut()).BoxX[(i) as usize] = x;
        (*Record_17_get_mut()).BoxY[(i) as usize] = y;
        (*Record_17_get_mut()).BoxW[(i) as usize] = w;
        (*Record_17_get_mut()).BoxH[(i) as usize] = h;
        (*Record_17_get_mut()).BoxStyle[(i) as usize] =
            (up as i32);
        (*Record_17_get_mut()).BoxFilled[(i) as usize] =
            if filled { 1 } else { 0 };
    }
    (*Record_17_get_mut())
        .BoxCalls
        .postfix_inc();
}
impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(
        this: *mut Self,
        mut sx: i32,
        mut sy: i32,
        mut dx: i32,
        mut dy: i32,
        mut color: u8,
    ) {
        let mut i: i32 = (*Record_17_get_mut()).FillCalls;
        if ((i) < (8)) {
            (*Record_17_get_mut()).FillX1[(i) as usize] = sx;
            (*Record_17_get_mut()).FillY1[(i) as usize] = sy;
            (*Record_17_get_mut()).FillX2[(i) as usize] = dx;
            (*Record_17_get_mut()).FillY2[(i) as usize] = dy;
            (*Record_17_get_mut()).FillColor[(i) as usize] =
                (color as i32);
        }
        (*Record_17_get_mut())
            .FillCalls
            .postfix_inc();
    }
}
pub unsafe fn CNC_Gauge_Record_Get_18() -> *const CNC_Gauge_Record {
    return (&raw mut (*Record_17_get_mut())
        as *mut CNC_Gauge_Record)
        .cast_const();
}
pub unsafe fn CNC_Gauge_Record_Reset_19() {
    (*Record_17_get_mut()) = <CNC_Gauge_Record>::default();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*Record_17_get_mut()).BoxX[(i) as usize] =
                    -1_i32;
                (*Record_17_get_mut()).BoxY[(i) as usize] =
                    -1_i32;
                (*Record_17_get_mut()).BoxW[(i) as usize] =
                    -1_i32;
                (*Record_17_get_mut()).BoxH[(i) as usize] =
                    -1_i32;
                (*Record_17_get_mut()).BoxStyle
                    [(i) as usize] = -1_i32;
                (*Record_17_get_mut()).BoxFilled
                    [(i) as usize] = -1_i32;
                (*Record_17_get_mut()).FillX1[(i) as usize] =
                    -1_i32;
                (*Record_17_get_mut()).FillY1[(i) as usize] =
                    -1_i32;
                (*Record_17_get_mut()).FillX2[(i) as usize] =
                    -1_i32;
                (*Record_17_get_mut()).FillY2[(i) as usize] =
                    -1_i32;
                (*Record_17_get_mut()).FillColor
                    [(i) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CNC_Gauge_Mouse_Set_20(mut x: i32, mut y: i32) {
    (*CNC_Gauge_MouseX_15_get_mut()) = x;
    (*CNC_Gauge_MouseY_16_get_mut()) = y;
}
pub unsafe fn CNC_Gauge_Logic_Page_Set_21(mut seen: i32) {
    (*LogicPage_2_get_mut()) = if (seen != 0) {
        (&raw mut (*SeenBuff_3_get_mut())
            as *mut GraphicViewPortClass)
    } else {
        (&raw mut (*OtherPage_14_get_mut())
            as *mut GraphicViewPortClass)
    };
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_0_get();
    *StuckOn_5_get();
    *Scheme_12_get();
    *ColorScheme_6_get();
    *SeenBuff_3_get();
    *OtherPage_14_get();
    *LogicPage_2_get();
    *CNC_Gauge_MouseX_15_get();
    *CNC_Gauge_MouseY_16_get();
    *Record_17_get();
}

// ---------------------------------------------------------------------------
// Stable names for the lowered closure state. cpp2rust numbers globals and
// free functions per translation unit; the crate wrapper must not depend on
// those numbers. The state is the recorder `gaugestub.cpp` fills, the cursor
// `Get_Mouse_X`/`Get_Mouse_Y` read, the `LogicPage == &SeenBuff` test and the
// color scheme `Draw_Me` reads.
// ---------------------------------------------------------------------------

pub unsafe fn gauge_record_get() -> *const CNC_Gauge_Record {
    CNC_Gauge_Record_Get_18() as *const CNC_Gauge_Record
}

pub unsafe fn gauge_record_reset() {
    CNC_Gauge_Record_Reset_19();
}

pub unsafe fn gauge_mouse_set(x: i32, y: i32) {
    CNC_Gauge_Mouse_Set_20(x, y);
}

pub unsafe fn gauge_logic_page_set(seen: bool) {
    CNC_Gauge_Logic_Page_Set_21(seen as i32);
}

pub unsafe fn gauge_color_set(bright: i32) {
    CNC_Gauge_Color_Set_13(bright);
}

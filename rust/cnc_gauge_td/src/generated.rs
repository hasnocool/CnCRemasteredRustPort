pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DOWN: BoxStyleEnum = 6;
pub const BoxStyleEnum_BOXSTYLE_GREEN_RAISED: BoxStyleEnum = 7;
pub type ColorType = u32;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
pub unsafe fn Bound_2(mut original: i32, mut minval: i32, mut maxval: i32) -> i32 {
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
pub unsafe fn Cardinal_To_Fixed_3(mut base: u32, mut cardinal: u32) -> u32 {
    if ((base) == (0_u32)) {
        return (65535_u32);
    }
    return (((cardinal) << (8)).wrapping_div(base));
}
pub unsafe fn Fixed_To_Cardinal_4(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base as u32).wrapping_mul((fixed as u32));
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return (65535_u32);
    }
    return (((product) >> (8)) as u32);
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
        value = (unsafe { Bound_2(value, 0, self.MaxValue) });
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
        pixel = (unsafe { Bound_2(pixel, 0, maximum) });
        return ((unsafe {
            Fixed_To_Cardinal_4(
                (self.MaxValue as u32),
                (unsafe { Cardinal_To_Fixed_3((maximum as u32), (pixel as u32)) }),
            )
        }) as i32);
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
        return (((start as u32).wrapping_add(
            (unsafe {
                Fixed_To_Cardinal_4(
                    (maximum as u32),
                    (unsafe { Cardinal_To_Fixed_3((self.MaxValue as u32), (value as u32)) }),
                )
            }),
        )) as i32);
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
        if (self.IsHorizontal != 0) {
            (unsafe {
                let _y: i32 = self.Y;
                let _h: i32 = self.Height;
                Draw_Box_7(x, _y, 4, _h, BoxStyleEnum_BOXSTYLE_GREEN_RAISED, true)
            });
        } else {
            (unsafe {
                let _x: i32 = self.X;
                let _w: i32 = self.Width;
                Draw_Box_7(_x, x, _w, 4, BoxStyleEnum_BOXSTYLE_GREEN_RAISED, true)
            });
        }
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { ControlClass::Draw_Me(&mut *(self as *mut GaugeClass as *mut ControlClass), forced) }) != 0) {
            if ((*LogicPage_0_get_mut())
                == (&raw mut (*SeenBuff_1_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_6(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                Draw_Box_7(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_GREEN_DOWN, true)
            });
            if (self.IsColorized != 0) {
                let middle: i32 = (unsafe {
                    let _value: i32 = self.CurValue;
                    self.Value_To_Pixel(_value)
                });
                let color: i32 = 167;
                if (self.IsHorizontal != 0) {
                    if ((middle) >= ((self.X) + (1))) {
                        (unsafe {
                            let _sx: i32 = ((self.X) + (1));
                            let _sy: i32 = ((self.Y) + (1));
                            let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                            GraphicViewPortClass::Fill_Rect(
                                &raw mut (*(*LogicPage_0_get_mut())),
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
                                &raw mut (*(*LogicPage_0_get_mut())),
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
            if ((*LogicPage_0_get_mut())
                == (&raw mut (*SeenBuff_1_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_8() });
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
        return (8);
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut i32) -> i32 {
        if !(self.HasThumb != 0) {
            (*key) = 0;
            return ((true) as i32);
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
                    (unsafe { Get_Mouse_X_9() })
                } else {
                    (unsafe { Get_Mouse_Y_10() })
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
                        ((unsafe { Get_Mouse_X_9() }) - (self.ClickDiff))
                    } else {
                        ((unsafe { Get_Mouse_Y_10() }) - (self.ClickDiff))
                    };
                    self.Pixel_To_Value(_pixel)
                });
                'loop_: while ((testval) < (self.CurValue)) && ((self.ClickDiff) > (0)) {
                    self.ClickDiff.postfix_dec();
                    testval = (unsafe {
                        let _pixel: i32 = if (self.IsHorizontal != 0) {
                            ((unsafe { Get_Mouse_X_9() }) - (self.ClickDiff))
                        } else {
                            ((unsafe { Get_Mouse_Y_10() }) - (self.ClickDiff))
                        };
                        self.Pixel_To_Value(_pixel)
                    });
                }
            }
            if !((unsafe {
                let _value: i32 = (unsafe {
                    let _pixel: i32 = if (self.IsHorizontal != 0) {
                        ((unsafe { Get_Mouse_X_9() }) - (self.ClickDiff))
                    } else {
                        ((unsafe { Get_Mouse_Y_10() }) - (self.ClickDiff))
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
            if ((*LogicPage_0_get_mut())
                == (&raw mut (*SeenBuff_1_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_6(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                let _up: BoxStyleEnum = (if (self.IsDisabled != 0) {
                    BoxStyleEnum_BOXSTYLE_GREEN_RAISED
                } else {
                    BoxStyleEnum_BOXSTYLE_GREEN_DOWN
                });
                Draw_Box_7(_x, _y, _w, _h, _up, true)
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
                            &raw mut (*(*LogicPage_0_get_mut())),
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
                            &raw mut (*(*LogicPage_0_get_mut())),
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
                            &raw mut (*(*LogicPage_0_get_mut())),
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
                            &raw mut (*(*LogicPage_0_get_mut())),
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
                            &raw mut (*(*LogicPage_0_get_mut())),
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
                            &raw mut (*(*LogicPage_0_get_mut())),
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
                            &raw mut (*(*LogicPage_0_get_mut())),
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
                            &raw mut (*(*LogicPage_0_get_mut())),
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
                            &raw mut (*(*LogicPage_0_get_mut())),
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
                            &raw mut (*(*LogicPage_0_get_mut())),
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
                            &raw mut (*(*LogicPage_0_get_mut())),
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
                            &raw mut (*(*LogicPage_0_get_mut())),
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
            if ((*LogicPage_0_get_mut())
                == (&raw mut (*SeenBuff_1_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_8() });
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
struct SeenBuff_1_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_1_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_1_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_1() -> SeenBuff_1_SyncCell<GraphicViewPortClass> {
    SeenBuff_1_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_1: std::sync::OnceLock<SeenBuff_1_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_1_get() -> &'static GraphicViewPortClass {
    &SeenBuff_1.get_or_init(|| unsafe { __static_init_SeenBuff_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_1_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_1.get_or_init(|| unsafe { __static_init_SeenBuff_1() });
    &mut (*(cell as *const SeenBuff_1_SyncCell<GraphicViewPortClass> as *mut SeenBuff_1_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OtherPage_11_SyncCell<T>(T);
impl<T> std::ops::Deref for OtherPage_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OtherPage_11_SyncCell<T> {}
unsafe impl<T> Send for OtherPage_11_SyncCell<T> {}

unsafe fn __static_init_OtherPage_11() -> OtherPage_11_SyncCell<GraphicViewPortClass> {
    OtherPage_11_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static OtherPage_11: std::sync::OnceLock<OtherPage_11_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_11_get() -> &'static GraphicViewPortClass {
    &OtherPage_11.get_or_init(|| unsafe { __static_init_OtherPage_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_11_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = OtherPage_11.get_or_init(|| unsafe { __static_init_OtherPage_11() });
    &mut (*(cell as *const OtherPage_11_SyncCell<GraphicViewPortClass> as *mut OtherPage_11_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LogicPage_0_SyncCell<T>(T);
impl<T> std::ops::Deref for LogicPage_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LogicPage_0_SyncCell<T> {}
unsafe impl<T> Send for LogicPage_0_SyncCell<T> {}

unsafe fn __static_init_LogicPage_0() -> LogicPage_0_SyncCell<*mut GraphicViewPortClass> {
    LogicPage_0_SyncCell(unsafe { 
        (&raw mut (*SeenBuff_1_get_mut())
            as *mut GraphicViewPortClass)
    
    })
}

/// The static, initialised exactly once.
pub static LogicPage_0: std::sync::OnceLock<LogicPage_0_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_0_get() -> &'static *mut GraphicViewPortClass {
    &LogicPage_0.get_or_init(|| unsafe { __static_init_LogicPage_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LogicPage_0_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LogicPage_0.get_or_init(|| unsafe { __static_init_LogicPage_0() });
    &mut (*(cell as *const LogicPage_0_SyncCell<*mut GraphicViewPortClass> as *mut LogicPage_0_SyncCell<*mut GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Gauge_MouseX_12_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Gauge_MouseX_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Gauge_MouseX_12_SyncCell<T> {}
unsafe impl<T> Send for CNC_Gauge_MouseX_12_SyncCell<T> {}

unsafe fn __static_init_CNC_Gauge_MouseX_12() -> CNC_Gauge_MouseX_12_SyncCell<i32> {
    CNC_Gauge_MouseX_12_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CNC_Gauge_MouseX_12: std::sync::OnceLock<CNC_Gauge_MouseX_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Gauge_MouseX_12_get() -> &'static i32 {
    &CNC_Gauge_MouseX_12.get_or_init(|| unsafe { __static_init_CNC_Gauge_MouseX_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Gauge_MouseX_12_get_mut() -> &'static mut i32 {
    let cell = CNC_Gauge_MouseX_12.get_or_init(|| unsafe { __static_init_CNC_Gauge_MouseX_12() });
    &mut (*(cell as *const CNC_Gauge_MouseX_12_SyncCell<i32> as *mut CNC_Gauge_MouseX_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Gauge_MouseY_13_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Gauge_MouseY_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Gauge_MouseY_13_SyncCell<T> {}
unsafe impl<T> Send for CNC_Gauge_MouseY_13_SyncCell<T> {}

unsafe fn __static_init_CNC_Gauge_MouseY_13() -> CNC_Gauge_MouseY_13_SyncCell<i32> {
    CNC_Gauge_MouseY_13_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CNC_Gauge_MouseY_13: std::sync::OnceLock<CNC_Gauge_MouseY_13_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Gauge_MouseY_13_get() -> &'static i32 {
    &CNC_Gauge_MouseY_13.get_or_init(|| unsafe { __static_init_CNC_Gauge_MouseY_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Gauge_MouseY_13_get_mut() -> &'static mut i32 {
    let cell = CNC_Gauge_MouseY_13.get_or_init(|| unsafe { __static_init_CNC_Gauge_MouseY_13() });
    &mut (*(cell as *const CNC_Gauge_MouseY_13_SyncCell<i32> as *mut CNC_Gauge_MouseY_13_SyncCell<i32>)).0
}
pub unsafe fn Get_Mouse_X_9() -> i32 {
    return (*CNC_Gauge_MouseX_12_get_mut());
}
pub unsafe fn Get_Mouse_Y_10() -> i32 {
    return (*CNC_Gauge_MouseY_13_get_mut());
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
struct Record_14_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_14_SyncCell<T> {}
unsafe impl<T> Send for Record_14_SyncCell<T> {}

unsafe fn __static_init_Record_14() -> Record_14_SyncCell<CNC_Gauge_Record> {
    Record_14_SyncCell(unsafe {  <CNC_Gauge_Record>::default() 
    })
}

/// The static, initialised exactly once.
pub static Record_14: std::sync::OnceLock<Record_14_SyncCell<CNC_Gauge_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_14_get() -> &'static CNC_Gauge_Record {
    &Record_14.get_or_init(|| unsafe { __static_init_Record_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_14_get_mut() -> &'static mut CNC_Gauge_Record {
    let cell = Record_14.get_or_init(|| unsafe { __static_init_Record_14() });
    &mut (*(cell as *const Record_14_SyncCell<CNC_Gauge_Record> as *mut Record_14_SyncCell<CNC_Gauge_Record>)).0
}
pub unsafe fn Conditional_Hide_Mouse_6(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    (*Record_14_get_mut())
        .HideCalls
        .postfix_inc();
}
pub unsafe fn Conditional_Show_Mouse_8() {
    (*Record_14_get_mut())
        .ShowCalls
        .postfix_inc();
}
pub unsafe fn Draw_Box_7(
    mut x: i32,
    mut y: i32,
    mut w: i32,
    mut h: i32,
    mut up: BoxStyleEnum,
    mut filled: bool,
) {
    let mut i: i32 = (*Record_14_get_mut()).BoxCalls;
    if ((i) < (8)) {
        (*Record_14_get_mut()).BoxX[(i) as usize] = x;
        (*Record_14_get_mut()).BoxY[(i) as usize] = y;
        (*Record_14_get_mut()).BoxW[(i) as usize] = w;
        (*Record_14_get_mut()).BoxH[(i) as usize] = h;
        (*Record_14_get_mut()).BoxStyle[(i) as usize] =
            (up as i32);
        (*Record_14_get_mut()).BoxFilled[(i) as usize] =
            if filled { 1 } else { 0 };
    }
    (*Record_14_get_mut())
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
        let mut i: i32 = (*Record_14_get_mut()).FillCalls;
        if ((i) < (8)) {
            (*Record_14_get_mut()).FillX1[(i) as usize] = sx;
            (*Record_14_get_mut()).FillY1[(i) as usize] = sy;
            (*Record_14_get_mut()).FillX2[(i) as usize] = dx;
            (*Record_14_get_mut()).FillY2[(i) as usize] = dy;
            (*Record_14_get_mut()).FillColor[(i) as usize] =
                (color as i32);
        }
        (*Record_14_get_mut())
            .FillCalls
            .postfix_inc();
    }
}
pub unsafe fn CNC_Gauge_Record_Get_15() -> *const CNC_Gauge_Record {
    return (&raw mut (*Record_14_get_mut())
        as *mut CNC_Gauge_Record)
        .cast_const();
}
pub unsafe fn CNC_Gauge_Record_Reset_16() {
    (*Record_14_get_mut()) = <CNC_Gauge_Record>::default();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*Record_14_get_mut()).BoxX[(i) as usize] =
                    -1_i32;
                (*Record_14_get_mut()).BoxY[(i) as usize] =
                    -1_i32;
                (*Record_14_get_mut()).BoxW[(i) as usize] =
                    -1_i32;
                (*Record_14_get_mut()).BoxH[(i) as usize] =
                    -1_i32;
                (*Record_14_get_mut()).BoxStyle
                    [(i) as usize] = -1_i32;
                (*Record_14_get_mut()).BoxFilled
                    [(i) as usize] = -1_i32;
                (*Record_14_get_mut()).FillX1[(i) as usize] =
                    -1_i32;
                (*Record_14_get_mut()).FillY1[(i) as usize] =
                    -1_i32;
                (*Record_14_get_mut()).FillX2[(i) as usize] =
                    -1_i32;
                (*Record_14_get_mut()).FillY2[(i) as usize] =
                    -1_i32;
                (*Record_14_get_mut()).FillColor
                    [(i) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CNC_Gauge_Mouse_Set_17(mut x: i32, mut y: i32) {
    (*CNC_Gauge_MouseX_12_get_mut()) = x;
    (*CNC_Gauge_MouseY_13_get_mut()) = y;
}
pub unsafe fn CNC_Gauge_Logic_Page_Set_18(mut seen: i32) {
    (*LogicPage_0_get_mut()) = if (seen != 0) {
        (&raw mut (*SeenBuff_1_get_mut())
            as *mut GraphicViewPortClass)
    } else {
        (&raw mut (*OtherPage_11_get_mut())
            as *mut GraphicViewPortClass)
    };
}

pub unsafe fn __cpp2rust_init_globals() {
    *StuckOn_5_get();
    *SeenBuff_1_get();
    *OtherPage_11_get();
    *LogicPage_0_get();
    *CNC_Gauge_MouseX_12_get();
    *CNC_Gauge_MouseY_13_get();
    *Record_14_get();
}

// ---------------------------------------------------------------------------
// Stable names for the lowered closure state. cpp2rust numbers globals and
// free functions per translation unit; the crate wrapper must not depend on
// those numbers. The state is the recorder `gaugestub.cpp` fills, the cursor
// `Get_Mouse_X`/`Get_Mouse_Y` read, and the `LogicPage == &SeenBuff` test.
// ---------------------------------------------------------------------------

pub unsafe fn gauge_record_get() -> *const CNC_Gauge_Record {
    CNC_Gauge_Record_Get_15() as *const CNC_Gauge_Record
}

pub unsafe fn gauge_record_reset() {
    CNC_Gauge_Record_Reset_16();
}

pub unsafe fn gauge_mouse_set(x: i32, y: i32) {
    CNC_Gauge_Mouse_Set_17(x, y);
}

pub unsafe fn gauge_logic_page_set(seen: bool) {
    CNC_Gauge_Logic_Page_Set_18(seen as i32);
}

use std::ffi::{c_char, c_void};
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DOWN: BoxStyleEnum = 6;
pub const BoxStyleEnum_BOXSTYLE_GREEN_RAISED: BoxStyleEnum = 7;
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
unsafe fn Add(&mut self, object: *mut ControlClass) {
        let mut i: i32 = (*Record_16_get_mut()).AddCalls;
        if ((i) < (4)) {
            (*Record_16_get_mut()).AddX[(i) as usize] = self.X;
            (*Record_16_get_mut()).AddFromID[(i) as usize] =
                ((*object).ID as i32);
        }
        (*Record_16_get_mut())
            .AddCalls
            .postfix_inc();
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
unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass) {
        self.Peer = (gadget);
        (unsafe {
            let _id: u32 = self.ID;
            let _x: i32 = self.X;
            CNC_Slider_Make_Peer_6(_id, _x)
        });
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
unsafe fn Set_Maximum(&mut self, mut value: i32) -> i32 {
        if ((value) != (self.MaxValue)) {
            self.MaxValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut GaugeClass as *mut GadgetClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
unsafe fn Set_Value(&mut self, mut value: i32) -> i32 {
        value = (unsafe { Bound_2(value, 0, self.MaxValue) });
        if ((value) != (self.CurValue)) {
            self.CurValue = value;
            (unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut GaugeClass as *mut GadgetClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
unsafe fn Pixel_To_Value(&mut self, mut pixel: i32) -> i32 {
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
unsafe fn Value_To_Pixel(&mut self, mut value: i32) -> i32 {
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
unsafe fn Draw_Thumb(&mut self) {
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
                Draw_Box_8(x, _y, 4, _h, BoxStyleEnum_BOXSTYLE_GREEN_RAISED, true)
            });
        } else {
            (unsafe {
                let _x: i32 = self.X;
                let _w: i32 = self.Width;
                Draw_Box_8(_x, x, _w, 4, BoxStyleEnum_BOXSTYLE_GREEN_RAISED, true)
            });
        }
    }
unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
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
                    Conditional_Hide_Mouse_7(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                Draw_Box_8(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_GREEN_DOWN, true)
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
                (unsafe { SliderClass::Draw_Thumb(&mut *(self as *mut GaugeClass as *mut SliderClass)) });
            }
            if ((*LogicPage_0_get_mut())
                == (&raw mut (*SeenBuff_1_get_mut())
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_9() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
unsafe fn Get_Value(&self) -> i32 {
        return (self.CurValue);
    }
unsafe fn Thumb_Pixels(&mut self) -> i32 {
        return (8);
    }
unsafe fn Action(&mut self, mut flags: u32, key: *mut i32) -> i32 {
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
                    (unsafe { Get_Mouse_X_10() })
                } else {
                    (unsafe { Get_Mouse_Y_11() })
                });
                if ((clickpix) > (curpix))
                    && (((clickpix) - (curpix)) < (unsafe { SliderClass::Thumb_Pixels(&mut *(self as *mut GaugeClass as *mut SliderClass)) }))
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
                SliderClass::Set_Value(&mut *(self as *mut GaugeClass as *mut SliderClass), _value)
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
#[derive(Clone)]
pub struct ShapeButtonClass {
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
    pub ShapeData: *const c_void,
}
impl ShapeButtonClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut shape: *const c_void,
        mut x: i32,
        mut y: i32,
    ) {
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (*this).ShapeData = shape;
        ControlClass::construct(this as *mut ShapeButtonClass as *mut ControlClass,
            id, x, y, 0, 0, 5_u32, 1);
        (unsafe { CNC_Slider_Gadget_Built_12(id, shape, x, y) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MixFileClass {}
#[repr(C)]
#[derive(Clone)]
pub struct SliderClass {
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

    pub PlusGadget: *mut ShapeButtonClass,
    pub MinusGadget: *mut ShapeButtonClass,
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
        GaugeClass::construct(this as *mut SliderClass as *mut GaugeClass, id, x, y, w, h);
        (&raw mut (*this).PlusGadget).write(std::ptr::null_mut());
        (&raw mut (*this).MinusGadget).write(std::ptr::null_mut());
        (&raw mut (*this).BelongToList).write(0_u32);
        (&raw mut (*this).Thumb).write(0_i32);
        (&raw mut (*this).ThumbSize).write(0_i32);
        (&raw mut (*this).ThumbStart).write(0_i32);
        (*this).BelongToList = (if (belong_to_list != 0) { true } else { false } as u32);
        (*this).PlusGadget = std::ptr::null_mut();
        (*this).MinusGadget = std::ptr::null_mut();
        if !((*this).BelongToList != 0) {
            (*this).PlusGadget = {
                let __p: *mut ShapeButtonClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                ShapeButtonClass::construct(
                    __p,
                    id,
                    (unsafe { MixFileClass::Retrieve(c"BTN-PLUS.SHP".as_ptr()) }),
                    ((((*this).X) + ((*this).Width)) + (2)),
                    (*this).Y,
                );
                __p
            };
            (*this).MinusGadget = {
                let __p: *mut ShapeButtonClass =
                    Box::leak(Box::new(std::mem::zeroed()));
                ShapeButtonClass::construct(
                    __p,
                    id,
                    (unsafe { MixFileClass::Retrieve(c"BTN-MINS.SHP".as_ptr()) }),
                    (((*this).X) - (6)),
                    (*this).Y,
                );
                __p
            };
            if !((*this).PlusGadget).is_null() {
                (unsafe {
                    let _gadget: *mut GadgetClass = &mut (*this) as *mut SliderClass as *mut GadgetClass;
                    ControlClass::Make_Peer(&mut *((*this).PlusGadget as *mut ShapeButtonClass as *mut ControlClass), _gadget)
                });
                (unsafe {
                    let _object: *mut ControlClass = &mut (*this) as *mut SliderClass as *mut ControlClass;
                    GadgetClass::Add(&mut *((*this).PlusGadget as *mut ShapeButtonClass as *mut GadgetClass), _object)
                });
                (unsafe { GadgetClass::Flag_To_Redraw(&mut *((*this).PlusGadget as *mut ShapeButtonClass as *mut GadgetClass)) });
            }
            if !((*this).MinusGadget).is_null() {
                (unsafe {
                    let _gadget: *mut GadgetClass = &mut (*this) as *mut SliderClass as *mut GadgetClass;
                    ControlClass::Make_Peer(&mut *((*this).MinusGadget as *mut ShapeButtonClass as *mut ControlClass), _gadget)
                });
                (unsafe {
                    let _object: *mut ControlClass = &mut (*this) as *mut SliderClass as *mut ControlClass;
                    GadgetClass::Add(&mut *((*this).MinusGadget as *mut ShapeButtonClass as *mut GadgetClass), _object)
                });
                (unsafe { GadgetClass::Flag_To_Redraw(&mut *((*this).MinusGadget as *mut ShapeButtonClass as *mut GadgetClass)) });
            }
        }
        (unsafe { (*this).Set_Thumb_Size(1) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
        (*this).IsColorized = 0_u32;
    }
pub unsafe fn Set_Thumb_Size(&mut self, mut value: i32) {
        self.Thumb = (if ((value) < (self.MaxValue)) {
            (value)
        } else {
            (self.MaxValue)
        });
        self.Thumb = (if ((self.Thumb) > (1)) {
            (self.Thumb)
        } else {
            (1)
        });
        (unsafe { GadgetClass::Flag_To_Redraw(&mut *(self as *mut SliderClass as *mut GadgetClass)) });
        (unsafe { SliderClass::Recalc_Thumb((self as *mut SliderClass)) });
    }
pub unsafe fn Recalc_Thumb(this: *mut Self) {
        let mut length: i32 = if ((*this).IsHorizontal != 0) {
            (*this).Width
        } else {
            (*this).Height
        };
        let mut size: i32 = ((unsafe {
            Fixed_To_Cardinal_4(
                (length as u32),
                (unsafe {
                    let _base: u32 = ((*this).MaxValue as u32);
                    let _cardinal: u32 = ((*this).Thumb as u32);
                    Cardinal_To_Fixed_3(_base, _cardinal)
                }),
            )
        }) as i32);
        (*this).ThumbSize = (if ((size) > (4)) { (size) } else { (4) });
        let mut start: i32 = ((unsafe {
            Fixed_To_Cardinal_4(
                (length as u32),
                (unsafe {
                    let _base: u32 = ((*this).MaxValue as u32);
                    let _cardinal: u32 = ((*this).CurValue as u32);
                    Cardinal_To_Fixed_3(_base, _cardinal)
                }),
            )
        }) as i32);
        (*this).ThumbStart = (if ((start) < ((length) - ((*this).ThumbSize))) {
            (start)
        } else {
            ((length) - ((*this).ThumbSize))
        });
    }
pub unsafe fn Bump(&mut self, up: i32) -> i32 {
        if (up != 0) {
            return (unsafe {
                let _value: i32 = ((self.CurValue) - (self.Thumb));
                self.Set_Value(_value)
            });
        }
        return (unsafe {
            let _value: i32 = ((self.CurValue) + (self.Thumb));
            self.Set_Value(_value)
        });
    }
pub unsafe fn Step(&mut self, up: i32) -> i32 {
        if (up != 0) {
            return (unsafe {
                let _value: i32 = ((self.CurValue) - (1));
                self.Set_Value(_value)
            });
        }
        return (unsafe {
            let _value: i32 = ((self.CurValue) + (1));
            self.Set_Value(_value)
        });
    }
pub unsafe fn Peer_To_Peer(&mut self, mut flags: u32, _a1: *mut i32, whom: *mut ControlClass) {
        if (((flags) & (4_u32)) != 0) {
            if ((whom) == ((self.PlusGadget) as *mut ShapeButtonClass as *mut ControlClass)) {
                (unsafe { self.Step((false as i32)) });
            }
            if ((whom) == ((self.MinusGadget) as *mut ShapeButtonClass as *mut ControlClass)) {
                (unsafe { self.Step((true as i32)) });
            }
        }
    }
pub unsafe fn Set_Maximum(&mut self, mut value: i32) -> i32 {
        if ((unsafe { GaugeClass::Set_Maximum(&mut *(self as *mut SliderClass as *mut GaugeClass), value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb((self as *mut SliderClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Set_Value(&mut self, mut value: i32) -> i32 {
        value = (if ((value) < ((self.MaxValue) - (self.Thumb))) {
            (value)
        } else {
            ((self.MaxValue) - (self.Thumb))
        });
        if ((unsafe { GaugeClass::Set_Value(&mut *(self as *mut SliderClass as *mut GaugeClass), value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb((self as *mut SliderClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (self.BelongToList != 0) {
            if ((unsafe { ControlClass::Draw_Me(&mut *(self as *mut SliderClass as *mut ControlClass), forced) }) != 0) {
                if ((*LogicPage_0_get_mut())
                    == (&raw mut (*SeenBuff_1_get_mut())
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
                    Draw_Box_8(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_GREEN_DOWN, true)
                });
                (unsafe { self.Draw_Thumb() });
                if ((*LogicPage_0_get_mut())
                    == (&raw mut (*SeenBuff_1_get_mut())
                        as *mut GraphicViewPortClass))
                {
                    (unsafe { Conditional_Show_Mouse_9() });
                }
                return ((true) as i32);
            }
        }
        return (unsafe { GaugeClass::Draw_Me(&mut *(self as *mut SliderClass as *mut GaugeClass), forced) });
    }
pub unsafe fn Thumb_Pixels(&mut self) -> i32 {
        return (self.ThumbSize);
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut i32) -> i32 {
        if (((flags) & (1_u32)) != 0) {
            let mut mouse: i32 = 0_i32;
            let mut edge: i32 = 0_i32;
            if (self.IsHorizontal != 0) {
                mouse = (unsafe { Get_Mouse_X_10() });
                edge = self.X;
            } else {
                mouse = (unsafe { Get_Mouse_Y_11() });
                edge = self.Y;
            }
            edge += 1;
            if ((mouse) < ((edge) + (self.ThumbStart))) {
                (unsafe { self.Bump((true as i32)) });
                (unsafe { GaugeClass::Action(&mut *(self as *mut SliderClass as *mut GaugeClass), 0_u32, key) });
                (*key) = 0;
                return ((true) as i32);
            } else {
                if ((mouse) > (((edge) + (self.ThumbStart)) + (self.ThumbSize))) {
                    (unsafe { self.Bump((false as i32)) });
                    (unsafe { GaugeClass::Action(&mut *(self as *mut SliderClass as *mut GaugeClass), 0_u32, key) });
                    (*key) = 0;
                    return ((true) as i32);
                } else {
                    (unsafe { GaugeClass::Action(&mut *(self as *mut SliderClass as *mut GaugeClass), flags, key) });
                    (*key) = 0;
                    return ((true) as i32);
                }
            }
        }
        return (unsafe { GaugeClass::Action(&mut *(self as *mut SliderClass as *mut GaugeClass), flags, key) });
    }
pub unsafe fn Draw_Thumb(&mut self) {
        if (self.IsHorizontal != 0) {
            (unsafe {
                let _x: i32 = ((self.X) + (self.ThumbStart));
                let _y: i32 = self.Y;
                let _w: i32 = self.ThumbSize;
                let _h: i32 = self.Height;
                Draw_Box_8(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_GREEN_RAISED, true)
            });
        } else {
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = ((self.Y) + (self.ThumbStart));
                let _w: i32 = self.Width;
                let _h: i32 = self.ThumbSize;
                Draw_Box_8(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_GREEN_RAISED, true)
            });
        }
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
struct OtherPage_13_SyncCell<T>(T);
impl<T> std::ops::Deref for OtherPage_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OtherPage_13_SyncCell<T> {}
unsafe impl<T> Send for OtherPage_13_SyncCell<T> {}

unsafe fn __static_init_OtherPage_13() -> OtherPage_13_SyncCell<GraphicViewPortClass> {
    OtherPage_13_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static OtherPage_13: std::sync::OnceLock<OtherPage_13_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_13_get() -> &'static GraphicViewPortClass {
    &OtherPage_13.get_or_init(|| unsafe { __static_init_OtherPage_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OtherPage_13_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = OtherPage_13.get_or_init(|| unsafe { __static_init_OtherPage_13() });
    &mut (*(cell as *const OtherPage_13_SyncCell<GraphicViewPortClass> as *mut OtherPage_13_SyncCell<GraphicViewPortClass>)).0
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
struct CNC_Slider_MouseX_14_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Slider_MouseX_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Slider_MouseX_14_SyncCell<T> {}
unsafe impl<T> Send for CNC_Slider_MouseX_14_SyncCell<T> {}

unsafe fn __static_init_CNC_Slider_MouseX_14() -> CNC_Slider_MouseX_14_SyncCell<i32> {
    CNC_Slider_MouseX_14_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CNC_Slider_MouseX_14: std::sync::OnceLock<CNC_Slider_MouseX_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Slider_MouseX_14_get() -> &'static i32 {
    &CNC_Slider_MouseX_14.get_or_init(|| unsafe { __static_init_CNC_Slider_MouseX_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Slider_MouseX_14_get_mut() -> &'static mut i32 {
    let cell = CNC_Slider_MouseX_14.get_or_init(|| unsafe { __static_init_CNC_Slider_MouseX_14() });
    &mut (*(cell as *const CNC_Slider_MouseX_14_SyncCell<i32> as *mut CNC_Slider_MouseX_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Slider_MouseY_15_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Slider_MouseY_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Slider_MouseY_15_SyncCell<T> {}
unsafe impl<T> Send for CNC_Slider_MouseY_15_SyncCell<T> {}

unsafe fn __static_init_CNC_Slider_MouseY_15() -> CNC_Slider_MouseY_15_SyncCell<i32> {
    CNC_Slider_MouseY_15_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static CNC_Slider_MouseY_15: std::sync::OnceLock<CNC_Slider_MouseY_15_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Slider_MouseY_15_get() -> &'static i32 {
    &CNC_Slider_MouseY_15.get_or_init(|| unsafe { __static_init_CNC_Slider_MouseY_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Slider_MouseY_15_get_mut() -> &'static mut i32 {
    let cell = CNC_Slider_MouseY_15.get_or_init(|| unsafe { __static_init_CNC_Slider_MouseY_15() });
    &mut (*(cell as *const CNC_Slider_MouseY_15_SyncCell<i32> as *mut CNC_Slider_MouseY_15_SyncCell<i32>)).0
}
pub unsafe fn Get_Mouse_X_10() -> i32 {
    return (*CNC_Slider_MouseX_14_get_mut());
}
pub unsafe fn Get_Mouse_Y_11() -> i32 {
    return (*CNC_Slider_MouseY_15_get_mut());
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_Slider_Record {
    pub RetrieveCalls: i32,
    pub RetrieveName: [i32; 4],
    pub GadgetCalls: i32,
    pub GadgetID: [i32; 4],
    pub GadgetX: [i32; 4],
    pub GadgetY: [i32; 4],
    pub GadgetHasShape: [i32; 4],
    pub AddCalls: i32,
    pub AddX: [i32; 4],
    pub AddFromID: [i32; 4],
    pub MakePeerCalls: i32,
    pub MakePeerID: [i32; 4],
    pub MakePeerX: [i32; 4],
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
    pub FillX1: [i32; 4],
    pub FillY1: [i32; 4],
    pub FillX2: [i32; 4],
    pub FillY2: [i32; 4],
    pub FillColor: [i32; 4],
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Record_16_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_16_SyncCell<T> {}
unsafe impl<T> Send for Record_16_SyncCell<T> {}

unsafe fn __static_init_Record_16() -> Record_16_SyncCell<CNC_Slider_Record> {
    Record_16_SyncCell(unsafe {  <CNC_Slider_Record>::default() 
    })
}

/// The static, initialised exactly once.
pub static Record_16: std::sync::OnceLock<Record_16_SyncCell<CNC_Slider_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_16_get() -> &'static CNC_Slider_Record {
    &Record_16.get_or_init(|| unsafe { __static_init_Record_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_16_get_mut() -> &'static mut CNC_Slider_Record {
    let cell = Record_16.get_or_init(|| unsafe { __static_init_Record_16() });
    &mut (*(cell as *const Record_16_SyncCell<CNC_Slider_Record> as *mut Record_16_SyncCell<CNC_Slider_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PlusShapeTag_17_SyncCell<T>(T);
impl<T> std::ops::Deref for PlusShapeTag_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PlusShapeTag_17_SyncCell<T> {}
unsafe impl<T> Send for PlusShapeTag_17_SyncCell<T> {}

unsafe fn __static_init_PlusShapeTag_17() -> PlusShapeTag_17_SyncCell<c_char> {
    PlusShapeTag_17_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static PlusShapeTag_17: std::sync::OnceLock<PlusShapeTag_17_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PlusShapeTag_17_get() -> &'static c_char {
    &PlusShapeTag_17.get_or_init(|| unsafe { __static_init_PlusShapeTag_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PlusShapeTag_17_get_mut() -> &'static mut c_char {
    let cell = PlusShapeTag_17.get_or_init(|| unsafe { __static_init_PlusShapeTag_17() });
    &mut (*(cell as *const PlusShapeTag_17_SyncCell<c_char> as *mut PlusShapeTag_17_SyncCell<c_char>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MinusShapeTag_18_SyncCell<T>(T);
impl<T> std::ops::Deref for MinusShapeTag_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MinusShapeTag_18_SyncCell<T> {}
unsafe impl<T> Send for MinusShapeTag_18_SyncCell<T> {}

unsafe fn __static_init_MinusShapeTag_18() -> MinusShapeTag_18_SyncCell<c_char> {
    MinusShapeTag_18_SyncCell(unsafe {  (0 as c_char) 
    })
}

/// The static, initialised exactly once.
pub static MinusShapeTag_18: std::sync::OnceLock<MinusShapeTag_18_SyncCell<c_char>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MinusShapeTag_18_get() -> &'static c_char {
    &MinusShapeTag_18.get_or_init(|| unsafe { __static_init_MinusShapeTag_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MinusShapeTag_18_get_mut() -> &'static mut c_char {
    let cell = MinusShapeTag_18.get_or_init(|| unsafe { __static_init_MinusShapeTag_18() });
    &mut (*(cell as *const MinusShapeTag_18_SyncCell<c_char> as *mut MinusShapeTag_18_SyncCell<c_char>)).0
}
pub unsafe fn CNC_Slider_Strcmp_19(
    mut left: *const c_char,
    mut right: *const c_char,
) -> i32 {
    'loop_: while ((*left) != 0) && (((*left) as i32) == ((*right) as i32)) {
        left.postfix_inc();
        right.postfix_inc();
    }
    return ((((*left) as u8) as i32) - (((*right) as u8) as i32));
}
impl MixFileClass {
    pub unsafe fn Retrieve(mut name: *const c_char) -> *const c_void {
        let mut i: i32 = (*Record_16_get_mut()).RetrieveCalls;
        if ((i) < (4)) {
            (*Record_16_get_mut()).RetrieveName
                [(i) as usize] = if ((!(name).is_null())
                && ((unsafe { CNC_Slider_Strcmp_19(name, c"BTN-PLUS.SHP".as_ptr()) }) == (0)))
            {
                1
            } else {
                if ((!(name).is_null())
                    && ((unsafe { CNC_Slider_Strcmp_19(name, c"BTN-MINS.SHP".as_ptr()) }) == (0)))
                {
                    2
                } else {
                    0
                }
            };
        }
        (*Record_16_get_mut())
            .RetrieveCalls
            .postfix_inc();
        return if ((!(name).is_null())
            && (((*name.offset((4) as isize)) as i32) == (('P' as c_char) as i32)))
        {
            ((&raw mut (*PlusShapeTag_17_get_mut())
                as *mut c_char) as *const c_void)
        } else {
            ((&raw mut (*MinusShapeTag_18_get_mut())
                as *mut c_char) as *const c_void)
        };
    }
}
pub unsafe fn CNC_Slider_Gadget_Built_12(
    mut id: u32,
    mut shape: *const c_void,
    mut x: i32,
    mut y: i32,
) {
    let mut i: i32 = (*Record_16_get_mut()).GadgetCalls;
    if ((i) < (4)) {
        (*Record_16_get_mut()).GadgetID[(i) as usize] =
            (id as i32);
        (*Record_16_get_mut()).GadgetX[(i) as usize] = x;
        (*Record_16_get_mut()).GadgetY[(i) as usize] = y;
        (*Record_16_get_mut()).GadgetHasShape[(i) as usize] =
            if !(shape).is_null() { 1 } else { 0 };
    }
    (*Record_16_get_mut())
        .GadgetCalls
        .postfix_inc();
}
pub unsafe fn CNC_Slider_Make_Peer_6(mut id: u32, mut x: i32) {
    let mut i: i32 = (*Record_16_get_mut()).MakePeerCalls;
    if ((i) < (4)) {
        (*Record_16_get_mut()).MakePeerID[(i) as usize] =
            (id as i32);
        (*Record_16_get_mut()).MakePeerX[(i) as usize] = x;
    }
    (*Record_16_get_mut())
        .MakePeerCalls
        .postfix_inc();
}

pub unsafe fn Conditional_Hide_Mouse_7(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    (*Record_16_get_mut())
        .HideCalls
        .postfix_inc();
}
pub unsafe fn Conditional_Show_Mouse_9() {
    (*Record_16_get_mut())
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
    let mut i: i32 = (*Record_16_get_mut()).BoxCalls;
    if ((i) < (8)) {
        (*Record_16_get_mut()).BoxX[(i) as usize] = x;
        (*Record_16_get_mut()).BoxY[(i) as usize] = y;
        (*Record_16_get_mut()).BoxW[(i) as usize] = w;
        (*Record_16_get_mut()).BoxH[(i) as usize] = h;
        (*Record_16_get_mut()).BoxStyle[(i) as usize] =
            (up as i32);
        (*Record_16_get_mut()).BoxFilled[(i) as usize] =
            if filled { 1 } else { 0 };
    }
    (*Record_16_get_mut())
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
        let mut i: i32 = (*Record_16_get_mut()).FillCalls;
        if ((i) < (4)) {
            (*Record_16_get_mut()).FillX1[(i) as usize] = sx;
            (*Record_16_get_mut()).FillY1[(i) as usize] = sy;
            (*Record_16_get_mut()).FillX2[(i) as usize] = dx;
            (*Record_16_get_mut()).FillY2[(i) as usize] = dy;
            (*Record_16_get_mut()).FillColor[(i) as usize] =
                (color as i32);
        }
        (*Record_16_get_mut())
            .FillCalls
            .postfix_inc();
    }
}
pub unsafe fn CNC_Slider_Record_Get_20() -> *const CNC_Slider_Record {
    return (&raw mut (*Record_16_get_mut())
        as *mut CNC_Slider_Record)
        .cast_const();
}
pub unsafe fn CNC_Slider_Record_Reset_21() {
    (*Record_16_get_mut()) = <CNC_Slider_Record>::default();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*Record_16_get_mut()).RetrieveName
                    [(i) as usize] = -1_i32;
                (*Record_16_get_mut()).GadgetID
                    [(i) as usize] = -1_i32;
                (*Record_16_get_mut()).GadgetX[(i) as usize] =
                    -1_i32;
                (*Record_16_get_mut()).GadgetY[(i) as usize] =
                    -1_i32;
                (*Record_16_get_mut()).GadgetHasShape
                    [(i) as usize] = -1_i32;
                (*Record_16_get_mut()).AddX[(i) as usize] =
                    -1_i32;
                (*Record_16_get_mut()).AddFromID
                    [(i) as usize] = -1_i32;
                (*Record_16_get_mut()).MakePeerID
                    [(i) as usize] = -1_i32;
                (*Record_16_get_mut()).MakePeerX
                    [(i) as usize] = -1_i32;
                (*Record_16_get_mut()).FillX1[(i) as usize] =
                    -1_i32;
                (*Record_16_get_mut()).FillY1[(i) as usize] =
                    -1_i32;
                (*Record_16_get_mut()).FillX2[(i) as usize] =
                    -1_i32;
                (*Record_16_get_mut()).FillY2[(i) as usize] =
                    -1_i32;
                (*Record_16_get_mut()).FillColor
                    [(i) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*Record_16_get_mut()).BoxX[(i) as usize] =
                    -1_i32;
                (*Record_16_get_mut()).BoxY[(i) as usize] =
                    -1_i32;
                (*Record_16_get_mut()).BoxW[(i) as usize] =
                    -1_i32;
                (*Record_16_get_mut()).BoxH[(i) as usize] =
                    -1_i32;
                (*Record_16_get_mut()).BoxStyle
                    [(i) as usize] = -1_i32;
                (*Record_16_get_mut()).BoxFilled
                    [(i) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CNC_Slider_Mouse_Set_22(mut x: i32, mut y: i32) {
    (*CNC_Slider_MouseX_14_get_mut()) = x;
    (*CNC_Slider_MouseY_15_get_mut()) = y;
}
pub unsafe fn CNC_Slider_Logic_Page_Set_23(mut seen: i32) {
    (*LogicPage_0_get_mut()) = if (seen != 0) {
        (&raw mut (*SeenBuff_1_get_mut())
            as *mut GraphicViewPortClass)
    } else {
        (&raw mut (*OtherPage_13_get_mut())
            as *mut GraphicViewPortClass)
    };
}

pub unsafe fn __cpp2rust_init_globals() {
    *StuckOn_5_get();
    *SeenBuff_1_get();
    *OtherPage_13_get();
    *LogicPage_0_get();
    *CNC_Slider_MouseX_14_get();
    *CNC_Slider_MouseY_15_get();
    *Record_16_get();
    *PlusShapeTag_17_get();
    *MinusShapeTag_18_get();
}

// ---------------------------------------------------------------------------
// Stable names for the lowered closure state. cpp2rust numbers globals and
// free functions per translation unit; the crate wrapper must not depend on
// those numbers. The state is the recorder `sliderstub.cpp` fills, the cursor
// `Get_Mouse_X`/`Get_Mouse_Y` read, and the `LogicPage == &SeenBuff` test.
// ---------------------------------------------------------------------------

pub unsafe fn slider_record_get() -> *const CNC_Slider_Record {
    CNC_Slider_Record_Get_20() as *const CNC_Slider_Record
}

pub unsafe fn slider_record_reset() {
    CNC_Slider_Record_Reset_21();
}

pub unsafe fn slider_mouse_set(x: i32, y: i32) {
    CNC_Slider_Mouse_Set_22(x, y);
}

pub unsafe fn slider_logic_page_set(seen: bool) {
    CNC_Slider_Logic_Page_Set_23(seen as i32);
}

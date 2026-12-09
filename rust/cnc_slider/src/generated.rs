use std::ffi::{c_char, c_void};
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
pub type anon_0 = u32;
pub const anon_0_LEFTPRESS: anon_0 = 1;
pub const anon_0_LEFTHELD: anon_0 = 2;
pub const anon_0_LEFTRELEASE: anon_0 = 4;
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RemapControlType {
    pub Bright: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PRECISION_1_SyncCell<T>(T);
impl<T> std::ops::Deref for PRECISION_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PRECISION_1_SyncCell<T> {}
unsafe impl<T> Send for PRECISION_1_SyncCell<T> {}

unsafe fn __static_init_PRECISION_1() -> PRECISION_1_SyncCell<u32> {
    PRECISION_1_SyncCell(unsafe {  (((1) << (16)) as u32) 
    })
}

/// The static, initialised exactly once.
pub static PRECISION_1: std::sync::OnceLock<PRECISION_1_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_1_get() -> &'static u32 {
    &PRECISION_1.get_or_init(|| unsafe { __static_init_PRECISION_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PRECISION_1_get_mut() -> &'static mut u32 {
    let cell = PRECISION_1.get_or_init(|| unsafe { __static_init_PRECISION_1() });
    &mut (*(cell as *const PRECISION_1_SyncCell<u32> as *mut PRECISION_1_SyncCell<u32>)).0
}
pub unsafe fn operator_mul_2(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_1: fixed = std::mem::zeroed();
        let mut __tmp_0: fixed = std::mem::zeroed();
        ((unsafe {
            fixed::to_u32(
                &(*{
                    (unsafe {
                        fixed::operator_mul(
                            &(*{
                                fixed::construct_1(&raw mut __tmp_1, lvalue);
                                &mut __tmp_1
                            }),
                            &raw mut __tmp_0,
                            rvalue,
                        )
                    });
                    &mut __tmp_0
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
    pub unsafe fn construct_2(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Raw).write(if ((denominator) == (0)) {
            0_u32
        } else {
            ((((numerator as u64).wrapping_mul(
                ((*PRECISION_1_get_mut()) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32)
        });
    }
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write((((value as u16) as u32) << (16)));
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*PRECISION_1_get_mut()) >> (1)) as u64),
        ))
        .wrapping_div(((*PRECISION_1_get_mut()) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*PRECISION_1_get_mut()) as u64)))
            as u32);
        return &mut (*this);
    }
    pub unsafe fn operator_mul(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_2: fixed = std::mem::zeroed();
            std::ptr::write(__return, *(unsafe {
                    fixed::operator_mul_assign(
                        &mut (*{
                            std::ptr::copy(this, &raw mut __tmp_2, 1);;
                            &mut __tmp_2
                        }),
                        rvalue,
                    )
                }));
        };
        return;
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
pub unsafe fn min_3(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) < (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn max_4(mut value1: i32, mut value2: i32) -> i32 {
    if ((value1) > (value2)) {
        return (value1);
    }
    return (value2);
}
pub unsafe fn Bound_5(mut original: i32, mut minval: i32, mut maxval: i32) -> i32 {
    if ((original) < (minval)) {
        original = minval;
    }
    if ((original) > (maxval)) {
        original = maxval;
    }
    return (original);
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        let mut hash: u32 = 2166136261_u32;
        'loop_: while ((*filename) != 0) {
            hash ^= (((*filename) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
            filename.postfix_inc();
        }
        return ((((hash) | (1_u32)) as usize) as *const c_void);
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ControlClass {}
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
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).IsColorized).write(0_u32);
        (&raw mut (*this).HasThumb).write(0_u32);
        (&raw mut (*this).IsHorizontal).write(0_u32);
        (&raw mut (*this).MaxValue).write(0_i32);
        (&raw mut (*this).CurValue).write(0_i32);
        (&raw mut (*this).ClickDiff).write(0_i32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = ((((anon_0_LEFTHELD as i32) | (anon_0_LEFTPRESS as i32))
            | (anon_0_LEFTRELEASE as i32)) as u32);
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (true as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((anon_0_LEFTPRESS as i32) | (anon_0_LEFTRELEASE as i32)) as u32);
        }
        (*this).ID = id;
        (unsafe { (*this).Set_Maximum(255) });
        (unsafe { (*this).Set_Value(0) });
        (*this).HasThumb = (true as u32);
        (*this).IsHorizontal = (((w) > (h)) as u32);
        (*this).IsColorized = (true as u32);
        (*this).ClickDiff = 0;
    }
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return crate::slider_color_scheme();
    }
pub unsafe fn Gadget_Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        if (forced != 0) || ((*this).IsToRepaint != 0) {
            (*this).IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Gadget_Action(this: *mut Self, mut flags: u32, _a1: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            (*this).IsToRepaint = (true as u32);
            (unsafe { GaugeClass::Sticky_Process(this, flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
pub unsafe fn Sticky_Process(this: *mut Self, mut flags: u32) {
        if ((*this).IsSticky != 0) && (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            (*crate::slider_stuck_on_ptr()) = this;
        }
        if ((*crate::slider_stuck_on_ptr()) == (this))
            && (((flags) & (anon_0_LEFTRELEASE as u32)) != 0)
        {
            (*crate::slider_stuck_on_ptr()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Control_Action(this: *mut Self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            if ((*this).ID != 0) {
                (*key) = ((((*this).ID) | (KeyNumType_KN_BUTTON as u32)) as KeyNumType);
            } else {
                (*key) = KeyNumType_KN_NONE;
            }
        }
        return (unsafe { GaugeClass::Gadget_Action(this, flags, key) });
    }
unsafe fn Set_Maximum(&mut self, mut value: i32) -> i32 {
        if ((value) != (self.MaxValue)) {
            self.MaxValue = value;
            (unsafe { GaugeClass::Flag_To_Redraw((self as *mut GaugeClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
unsafe fn Set_Value(&mut self, mut value: i32) -> i32 {
        value = (unsafe { Bound_5(value, 0, self.MaxValue) });
        if ((value) != (self.CurValue)) {
            self.CurValue = value;
            (unsafe { GaugeClass::Flag_To_Redraw((self as *mut GaugeClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Pixel_To_Value(this: *mut Self, mut pixel: i32) -> i32 {
        let mut maximum: i32 = 0_i32;
        if ((*this).IsHorizontal != 0) {
            pixel -= (((*this).X) + (1));
            maximum = (*this).Width;
        } else {
            pixel -= (((*this).Y) + (1));
            maximum = (*this).Height;
        }
        maximum -= 2;
        pixel = (unsafe { Bound_5(pixel, 0, maximum) });
        return (unsafe {
            let _lvalue: i32 = (*this).MaxValue;
            let mut _rvalue: fixed = std::mem::zeroed();
            fixed::construct_2(&raw mut _rvalue, pixel, maximum);
            operator_mul_2(_lvalue, &mut _rvalue)
        });
    }
pub unsafe fn Value_To_Pixel(this: *mut Self, mut value: i32) -> i32 {
        let mut maximum: i32 = 0_i32;
        let mut start: i32 = 0_i32;
        if ((*this).IsHorizontal != 0) {
            maximum = (*this).Width;
            start = (*this).X;
        } else {
            maximum = (*this).Height;
            start = (*this).Y;
        }
        maximum -= 2;
        return ((start)
            + (unsafe {
                let _lvalue: i32 = maximum;
                let mut _rvalue: fixed = std::mem::zeroed();
                fixed::construct_2(&raw mut _rvalue, value, (*this).MaxValue);
                operator_mul_2(_lvalue, &mut _rvalue)
            }));
    }
unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { ControlClass::Draw_Me((self as *mut GaugeClass as *mut ControlClass), forced) }) != 0) {
            if (crate::slider_logic_page()
                == crate::slider_seen_buff())
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    crate::rec_hide_mouse(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                crate::rec_draw_box(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_DOWN, true)
            });
            if (self.IsColorized != 0) {
                let middle: i32 = (unsafe {
                    let _value: i32 = self.CurValue;
                    GaugeClass::Value_To_Pixel((self as *mut GaugeClass), _value)
                });
                let color: i32 = (*(unsafe { GaugeClass::Get_Color_Scheme() })).Bright;
                if (self.IsHorizontal != 0) {
                    if ((middle) >= ((self.X) + (1))) {
                        (unsafe {
                            let _sx: i32 = ((self.X) + (1));
                            let _sy: i32 = ((self.Y) + (1));
                            let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                            GraphicViewPortClass::Fill_Rect(
                                crate::slider_logic_page(),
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
                                crate::slider_logic_page(),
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
            if (crate::slider_logic_page()
                == crate::slider_seen_buff())
            {
                (unsafe { crate::rec_show_mouse() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        if !(self.HasThumb != 0) {
            return ((false) as i32);
        }
        (unsafe { GaugeClass::Sticky_Process((self as *mut GaugeClass), flags) });
        if (((flags) & (anon_0_LEFTPRESS as u32)) != 0)
            || ((((flags) & (anon_0_LEFTHELD as u32)) != 0)
                && ((*crate::slider_stuck_on_ptr())
                    == (self as *mut GaugeClass)))
        {
            if (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
                let curpix: i32 = (unsafe {
                    let _value: i32 = self.CurValue;
                    GaugeClass::Value_To_Pixel((self as *mut GaugeClass), _value)
                });
                let clickpix: i32 = (if (self.IsHorizontal != 0) {
                    (unsafe { crate::mouse_x() })
                } else {
                    (unsafe { crate::mouse_y() })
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
                        ((unsafe { crate::mouse_x() }) - (self.ClickDiff))
                    } else {
                        ((unsafe { crate::mouse_y() }) - (self.ClickDiff))
                    };
                    GaugeClass::Pixel_To_Value((self as *mut GaugeClass), _pixel)
                });
                'loop_: while ((testval) < (self.CurValue)) && ((self.ClickDiff) > (0)) {
                    self.ClickDiff.postfix_dec();
                    testval = (unsafe {
                        let _pixel: i32 = if (self.IsHorizontal != 0) {
                            ((unsafe { crate::mouse_x() }) - (self.ClickDiff))
                        } else {
                            ((unsafe { crate::mouse_y() }) - (self.ClickDiff))
                        };
                        GaugeClass::Pixel_To_Value((self as *mut GaugeClass), _pixel)
                    });
                }
            }
            if !((unsafe {
                let _value: i32 = (unsafe {
                    let _pixel: i32 = if (self.IsHorizontal != 0) {
                        ((unsafe { crate::mouse_x() }) - (self.ClickDiff))
                    } else {
                        ((unsafe { crate::mouse_y() }) - (self.ClickDiff))
                    };
                    GaugeClass::Pixel_To_Value((self as *mut GaugeClass), _pixel)
                });
                SliderClass::Set_Value(&mut *(self as *mut GaugeClass as *mut SliderClass), _value)
            }) != 0)
            {
                flags &= (!(((anon_0_LEFTHELD as i32) | (anon_0_LEFTRELEASE as i32))
                    | (anon_0_LEFTPRESS as i32)) as u32);
                (unsafe { GaugeClass::Control_Action((self as *mut GaugeClass), 0_u32, key) });
                (*key) = KeyNumType_KN_NONE;
                return ((true) as i32);
            }
        } else {
            flags &= (!(anon_0_LEFTHELD as i32) as u32);
        }
        return (unsafe { GaugeClass::Control_Action((self as *mut GaugeClass), flags, key) });
    }
unsafe fn Draw_Thumb(&mut self) {
        let mut x: i32 = (unsafe {
            let _value: i32 = self.CurValue;
            GaugeClass::Value_To_Pixel((self as *mut GaugeClass), _value)
        });
        if (((x) + (4))
            > (unsafe {
                let _value: i32 = self.MaxValue;
                GaugeClass::Value_To_Pixel((self as *mut GaugeClass), _value)
            }))
        {
            x = ((unsafe {
                let _value: i32 = self.MaxValue;
                GaugeClass::Value_To_Pixel((self as *mut GaugeClass), _value)
            }) - (2));
        }
        if ((x) < (self.X)) {
            x = self.X;
        }
        if (self.IsHorizontal != 0) {
            (unsafe {
                let _y: i32 = self.Y;
                let _h: i32 = self.Height;
                crate::rec_draw_box(x, _y, 4, _h, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
        } else {
            (unsafe {
                let _x: i32 = self.X;
                let _w: i32 = self.Width;
                crate::rec_draw_box(_x, x, _w, 4, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
        }
    }
unsafe fn Get_Value(&self) -> i32 {
        return (self.CurValue);
    }
unsafe fn Use_Thumb(&mut self, mut value: i32) {
        self.HasThumb = (if (value != 0) { true } else { false } as u32);
    }
unsafe fn Thumb_Pixels(&mut self) -> i32 {
        return 4;
    }
}
impl ControlClass {
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        return (unsafe {
            GaugeClass::Gadget_Draw_Me(&raw mut (*(this as *mut GaugeClass)), forced)
        });
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ShapeButtonClass {
    pub ID: u32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub ShapeData: *const c_void,
    pub PeerCount: i32,
    pub AddCount: i32,
    pub RedrawCount: i32,
}
impl ShapeButtonClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut shape: *const c_void,
        mut x: i32,
        mut y: i32,
    ) {
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (&raw mut (*this).PeerCount).write(0_i32);
        (&raw mut (*this).AddCount).write(0_i32);
        (&raw mut (*this).RedrawCount).write(0_i32);
        (*this).ID = id;
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).ShapeData = shape;
        (*this).PeerCount = 0;
        (*this).AddCount = 0;
        (*this).RedrawCount = 0;
    }
pub unsafe fn Make_Peer(this: *mut Self, _a0: *mut ControlClass) {
        (*this).PeerCount.postfix_inc();
    }
pub unsafe fn Add(this: *mut Self, _a0: *mut ControlClass) -> *mut ShapeButtonClass {
        (*this).AddCount.postfix_inc();
        return &mut (*this);
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).RedrawCount.postfix_inc();
    }
}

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
        // `SliderClass::SliderClass(...) : GaugeClass(id, x, y, w, h)`,
        // restored: cpp2rust drops the base initialiser.
        (unsafe {
            GaugeClass::construct(this as *mut SliderClass as *mut GaugeClass,
                                  id, x, y, w, h)
        });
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
                    (unsafe { MFCD::Retrieve(c"BTN-PLUS.SHP".as_ptr()) }),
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
                    (unsafe { MFCD::Retrieve(c"BTN-MINS.SHP".as_ptr()) }),
                    (((*this).X) - (6)),
                    (*this).Y,
                );
                __p
            };
            if !((*this).PlusGadget).is_null() {
                (unsafe {
                    let _arg0: *mut ControlClass = &mut *(this as *mut SliderClass as *mut ControlClass);
                    ShapeButtonClass::Make_Peer(&raw mut (*(*this).PlusGadget), _arg0)
                });
                (unsafe {
                    let _arg0: *mut ControlClass = &mut *(this as *mut SliderClass as *mut ControlClass);
                    ShapeButtonClass::Add(&raw mut (*(*this).PlusGadget), _arg0)
                });
                (unsafe { ShapeButtonClass::Flag_To_Redraw(&raw mut (*(*this).PlusGadget)) });
            }
            if !((*this).MinusGadget).is_null() {
                (unsafe {
                    let _arg0: *mut ControlClass = &mut *(this as *mut SliderClass as *mut ControlClass);
                    ShapeButtonClass::Make_Peer(&raw mut (*(*this).MinusGadget), _arg0)
                });
                (unsafe {
                    let _arg0: *mut ControlClass = &mut *(this as *mut SliderClass as *mut ControlClass);
                    ShapeButtonClass::Add(&raw mut (*(*this).MinusGadget), _arg0)
                });
                (unsafe { ShapeButtonClass::Flag_To_Redraw(&raw mut (*(*this).MinusGadget)) });
            }
        }
        (unsafe { (*this).Set_Thumb_Size(1) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
        (*this).IsColorized = 0_u32;
    }
pub unsafe fn Set_Thumb_Size(&mut self, mut value: i32) {
        self.Thumb = (unsafe { min_3(value, self.MaxValue) });
        self.Thumb = (unsafe { max_4(self.Thumb, 1) });
        (unsafe { GaugeClass::Flag_To_Redraw((self as *mut SliderClass as *mut GaugeClass)) });
        (unsafe { SliderClass::Recalc_Thumb((self as *mut SliderClass)) });
    }
pub unsafe fn Recalc_Thumb(this: *mut Self) {
        let mut length: i32 = if ((*this).IsHorizontal != 0) {
            (*this).Width
        } else {
            (*this).Height
        };
        let mut size: i32 = (unsafe {
            let _lvalue: i32 = length;
            let mut _rvalue: fixed = std::mem::zeroed();
            fixed::construct_2(&raw mut _rvalue, (*this).Thumb, (*this).MaxValue);
            operator_mul_2(_lvalue, &mut _rvalue)
        });
        (*this).ThumbSize = (unsafe { max_4(size, 4) });
        let mut start: i32 = (unsafe {
            let _lvalue: i32 = length;
            let mut _rvalue: fixed = std::mem::zeroed();
            fixed::construct_2(&raw mut _rvalue, (*this).CurValue, (*this).MaxValue);
            operator_mul_2(_lvalue, &mut _rvalue)
        });
        (*this).ThumbStart = (unsafe { min_3(start, ((length) - ((*this).ThumbSize))) });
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
pub unsafe fn Peer_To_Peer(&mut self, mut flags: u32, _a1: *mut KeyNumType, whom: *mut ControlClass) {
        if (((flags) & (anon_0_LEFTRELEASE as u32)) != 0) {
            if ((whom) == (self.PlusGadget as *mut ControlClass)) {
                (unsafe { self.Step((false as i32)) });
            }
            if ((whom) == (self.MinusGadget as *mut ControlClass)) {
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
        value = (unsafe { min_3(value, ((self.MaxValue) - (self.Thumb))) });
        if ((unsafe { GaugeClass::Set_Value(&mut *(self as *mut SliderClass as *mut GaugeClass), value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb((self as *mut SliderClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (self.BelongToList != 0) {
            if ((unsafe { ControlClass::Draw_Me((self as *mut SliderClass as *mut ControlClass), forced) }) != 0) {
                if (crate::slider_logic_page()
                    == crate::slider_seen_buff())
                {
                    (unsafe {
                        let _x1: i32 = self.X;
                        let _y1: i32 = self.Y;
                        let _x2: i32 = ((self.X) + (self.Width));
                        let _y2: i32 = ((self.Y) + (self.Height));
                        crate::rec_hide_mouse(_x1, _y1, _x2, _y2)
                    });
                }
                (unsafe {
                    let _x: i32 = self.X;
                    let _y: i32 = self.Y;
                    let _w: i32 = self.Width;
                    let _h: i32 = self.Height;
                    crate::rec_draw_box(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_DOWN, true)
                });
                (unsafe { self.Draw_Thumb() });
                if (crate::slider_logic_page()
                    == crate::slider_seen_buff())
                {
                    (unsafe { crate::rec_show_mouse() });
                }
                return ((true) as i32);
            }
        }
        return (unsafe { GaugeClass::Draw_Me(&mut *(self as *mut SliderClass as *mut GaugeClass), forced) });
    }
pub unsafe fn Thumb_Pixels(&mut self) -> i32 {
        return (self.ThumbSize);
    }
pub unsafe fn Action(&mut self, mut flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            let mut mouse: i32 = 0_i32;
            let mut edge: i32 = 0_i32;
            if (self.IsHorizontal != 0) {
                mouse = (unsafe { crate::mouse_x() });
                edge = self.X;
            } else {
                mouse = (unsafe { crate::mouse_y() });
                edge = self.Y;
            }
            edge += 1;
            if ((mouse) < ((edge) + (self.ThumbStart))) {
                (unsafe { self.Bump((true as i32)) });
                (unsafe { GaugeClass::Action(&mut *(self as *mut SliderClass as *mut GaugeClass), 0_u32, key) });
                (*key) = KeyNumType_KN_NONE;
                return ((true) as i32);
            } else {
                if ((mouse) > (((edge) + (self.ThumbStart)) + (self.ThumbSize))) {
                    (unsafe { self.Bump((false as i32)) });
                    (unsafe { GaugeClass::Action(&mut *(self as *mut SliderClass as *mut GaugeClass), 0_u32, key) });
                    (*key) = KeyNumType_KN_NONE;
                    return ((true) as i32);
                } else {
                    (unsafe { GaugeClass::Action(&mut *(self as *mut SliderClass as *mut GaugeClass), flags, key) });
                    (*key) = KeyNumType_KN_NONE;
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
                crate::rec_draw_box(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
        } else {
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = ((self.Y) + (self.ThumbStart));
                let _w: i32 = self.Width;
                let _h: i32 = self.ThumbSize;
                crate::rec_draw_box(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *PRECISION_1_get();
}


// ---------------------------------------------------------------------------
// The display and input closure the slider is driven through. The addresses
// and arguments are the shipped ones; the calls are routed onto the crate's
// recorders, the way `dial8stub.h` routes its display.
// ---------------------------------------------------------------------------

impl GraphicViewPortClass {
    pub unsafe fn Fill_Rect(
        _this: *mut Self,
        sx: i32,
        sy: i32,
        dx: i32,
        dy: i32,
        color: u8,
    ) {
        crate::rec_fill_rect(sx, sy, dx, dy, color);
    }
}

/// The shipped `SliderClass::~SliderClass` destructor
/// (`SLIDER.CPP:117-130`). cpp2rust emitted it inside
/// `DestructibleUnsafe::destroy`, which the normaliser drops.
pub unsafe fn destroy_0(this: *mut SliderClass) {
    if !((*this).PlusGadget).is_null() {
        let __p = (*this).PlusGadget;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
        (*this).PlusGadget = std::ptr::null_mut();
    }
    if !((*this).MinusGadget).is_null() {
        let __p = (*this).MinusGadget;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
        (*this).MinusGadget = std::ptr::null_mut();
    }
}

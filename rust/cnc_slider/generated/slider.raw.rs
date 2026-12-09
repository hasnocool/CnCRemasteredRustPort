extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
    pub Bright: i32,
}
static mut PRECISION_1: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
pub unsafe fn operator_mul_2(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_1: fixed = <fixed>::zero_init();
        let mut __tmp_0: fixed = <fixed>::zero_init();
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
        (&raw mut (*this).Raw).write(if ((denominator) == (0)) {
            0_u32
        } else {
            ((((numerator as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32)
        });
    }
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Raw).write((((value as u16) as u32) << (16)));
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_1)) as u64)))
            as u32);
        return &mut (*this);
    }
    pub unsafe fn operator_mul(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_2: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_mul_assign(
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
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        let mut hash: u32 = 2166136261_u32;
        'loop_: while ((*filename) != 0) {
            hash ^= (((*filename) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
            filename.postfix_inc();
        }
        return ((((hash) | (1_u32)) as usize) as *const ::libc::c_void);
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
pub struct ControlClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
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
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_9));
    }
}
impl ControlClass {
    pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        return (unsafe {
            GaugeClass::Gadget_Draw_Me(&raw mut (*(this as *mut GaugeClass)), forced)
        });
    }
}
impl GaugeClass {}
impl GaugeClass {
    pub unsafe fn Gadget_Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        if (forced != 0) || ((*this).IsToRepaint != 0) {
            (*this).IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GaugeClass {
    pub unsafe fn Gadget_Action(this: *mut Self, mut flags: u32, _a1: *mut KeyNumType) -> i32 {
        if (flags != 0) {
            (*this).IsToRepaint = (true as u32);
            (unsafe { GaugeClass::Sticky_Process(this, flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GaugeClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
}
impl GaugeClass {
    pub unsafe fn Sticky_Process(this: *mut Self, mut flags: u32) {
        if ((*this).IsSticky != 0) && (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_8)) = this;
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_8)) == (this))
            && (((flags) & (anon_0_LEFTRELEASE as u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_8)) = std::ptr::null_mut();
        }
    }
}
impl GaugeClass {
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
}
impl GaugeClass {
    unsafe fn Set_Maximum(&mut self, value: i32) -> i32 {
        if ((value) != (self.MaxValue)) {
            self.MaxValue = value;
            (unsafe { GaugeClass::Flag_To_Redraw((self as *mut GaugeClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GaugeClass {
    unsafe fn Set_Value(&mut self, value: i32) -> i32 {
        value = (unsafe { Bound_5(value, 0, self.MaxValue) });
        if ((value) != (self.CurValue)) {
            self.CurValue = value;
            (unsafe { GaugeClass::Flag_To_Redraw((self as *mut GaugeClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GaugeClass {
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
            let mut _rvalue: fixed = <fixed>::zero_init();
            fixed::construct_2(&raw mut _rvalue, pixel, maximum);
            operator_mul_2(_lvalue, &mut _rvalue)
        });
    }
}
impl GaugeClass {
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
                let mut _rvalue: fixed = <fixed>::zero_init();
                fixed::construct_2(&raw mut _rvalue, value, (*this).MaxValue);
                operator_mul_2(_lvalue, &mut _rvalue)
            }));
    }
}
impl GaugeClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { ControlClass::Draw_Me((self as *mut GaugeClass), forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_6))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_10(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                Draw_Box_11(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_DOWN, true)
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
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_6,
                                ))),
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
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_6,
                                ))),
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
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_6))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_12() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GaugeClass {
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if !(self.HasThumb != 0) {
            return ((false) as i32);
        }
        (unsafe { GaugeClass::Sticky_Process((self as *mut GaugeClass), flags) });
        if (((flags) & (anon_0_LEFTPRESS as u32)) != 0)
            || ((((flags) & (anon_0_LEFTHELD as u32)) != 0)
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_8))
                    == (self as *mut GaugeClass)))
        {
            if (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
                let curpix: i32 = (unsafe {
                    let _value: i32 = self.CurValue;
                    GaugeClass::Value_To_Pixel((self as *mut GaugeClass), _value)
                });
                let clickpix: i32 = (if (self.IsHorizontal != 0) {
                    (unsafe { Get_Mouse_X_13() })
                } else {
                    (unsafe { Get_Mouse_Y_14() })
                });
                if ((clickpix) > (curpix))
                    && (((clickpix) - (curpix)) < (unsafe { self.Thumb_Pixels() }))
                {
                    self.ClickDiff = ((clickpix) - (curpix));
                } else {
                    self.ClickDiff = 0;
                }
                let testval: i32 = (unsafe {
                    let _pixel: i32 = if (self.IsHorizontal != 0) {
                        ((unsafe { Get_Mouse_X_13() }) - (self.ClickDiff))
                    } else {
                        ((unsafe { Get_Mouse_Y_14() }) - (self.ClickDiff))
                    };
                    GaugeClass::Pixel_To_Value((self as *mut GaugeClass), _pixel)
                });
                'loop_: while ((testval) < (self.CurValue)) && ((self.ClickDiff) > (0)) {
                    self.ClickDiff.postfix_dec();
                    testval = (unsafe {
                        let _pixel: i32 = if (self.IsHorizontal != 0) {
                            ((unsafe { Get_Mouse_X_13() }) - (self.ClickDiff))
                        } else {
                            ((unsafe { Get_Mouse_Y_14() }) - (self.ClickDiff))
                        };
                        GaugeClass::Pixel_To_Value((self as *mut GaugeClass), _pixel)
                    });
                }
            }
            if !((unsafe {
                let _value: i32 = (unsafe {
                    let _pixel: i32 = if (self.IsHorizontal != 0) {
                        ((unsafe { Get_Mouse_X_13() }) - (self.ClickDiff))
                    } else {
                        ((unsafe { Get_Mouse_Y_14() }) - (self.ClickDiff))
                    };
                    GaugeClass::Pixel_To_Value((self as *mut GaugeClass), _pixel)
                });
                self.Set_Value(_value)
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
}
impl GaugeClass {
    unsafe fn Draw_Thumb(&mut self) {
        let x: i32 = (unsafe {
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
                Draw_Box_11(x, _y, 4, _h, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
        } else {
            (unsafe {
                let _x: i32 = self.X;
                let _w: i32 = self.Width;
                Draw_Box_11(_x, x, _w, 4, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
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
pub struct ShapeButtonClass {
    pub ID: u32,
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub ShapeData: *const ::libc::c_void,
    pub PeerCount: i32,
    pub AddCount: i32,
    pub RedrawCount: i32,
}
impl ShapeButtonClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut shape: *const ::libc::c_void,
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
}
impl ShapeButtonClass {}
impl ShapeButtonClass {
    pub unsafe fn Make_Peer(this: *mut Self, _a0: *mut ControlClass) {
        (*this).PeerCount.postfix_inc();
    }
}
impl ShapeButtonClass {
    pub unsafe fn Add(this: *mut Self, _a0: *mut ControlClass) -> *mut ShapeButtonClass {
        (*this).AddCount.postfix_inc();
        return &mut (*this);
    }
}
impl ShapeButtonClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).RedrawCount.postfix_inc();
    }
}
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct SliderClass {
    PlusGadget: *mut ShapeButtonClass,
    MinusGadget: *mut ShapeButtonClass,
    BelongToList: u32,
    Thumb: i32,
    ThumbSize: i32,
    ThumbStart: i32,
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
                    Box::leak(Box::new(<ShapeButtonClass>::zero_init()));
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
                    Box::leak(Box::new(<ShapeButtonClass>::zero_init()));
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
                    let _arg0: *mut ControlClass = &mut (*this);
                    ShapeButtonClass::Make_Peer(&raw mut (*(*this).PlusGadget), _arg0)
                });
                (unsafe {
                    let _arg0: *mut ControlClass = &mut (*this);
                    ShapeButtonClass::Add(&raw mut (*(*this).PlusGadget), _arg0)
                });
                (unsafe { ShapeButtonClass::Flag_To_Redraw(&raw mut (*(*this).PlusGadget)) });
            }
            if !((*this).MinusGadget).is_null() {
                (unsafe {
                    let _arg0: *mut ControlClass = &mut (*this);
                    ShapeButtonClass::Make_Peer(&raw mut (*(*this).MinusGadget), _arg0)
                });
                (unsafe {
                    let _arg0: *mut ControlClass = &mut (*this);
                    ShapeButtonClass::Add(&raw mut (*(*this).MinusGadget), _arg0)
                });
                (unsafe { ShapeButtonClass::Flag_To_Redraw(&raw mut (*(*this).MinusGadget)) });
            }
        }
        (unsafe { (*this).Set_Thumb_Size(1) });
        (unsafe { SliderClass::Recalc_Thumb(this) });
        (*this).IsColorized = 0_u32;
    }
}
impl SliderClass {}
impl DestructibleUnsafe for SliderClass {
    unsafe fn destroy(this: *mut Self) {
        if !((*this).PlusGadget).is_null() {
            {
                let __p = (*this).PlusGadget;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).PlusGadget = std::ptr::null_mut();
        }
        if !((*this).MinusGadget).is_null() {
            {
                let __p = (*this).MinusGadget;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).MinusGadget = std::ptr::null_mut();
        }
    }
}
impl SliderClass {
    unsafe fn Set_Thumb_Size(&mut self, value: i32) {
        self.Thumb = (unsafe { min_3(value, self.MaxValue) });
        self.Thumb = (unsafe { max_4(self.Thumb, 1) });
        (unsafe { GaugeClass::Flag_To_Redraw((self as *mut SliderClass)) });
        (unsafe { SliderClass::Recalc_Thumb((self as *mut SliderClass)) });
    }
}
impl SliderClass {
    unsafe fn Recalc_Thumb(this: *mut Self) {
        let mut length: i32 = if ((*this).IsHorizontal != 0) {
            (*this).Width
        } else {
            (*this).Height
        };
        let mut size: i32 = (unsafe {
            let _lvalue: i32 = length;
            let mut _rvalue: fixed = <fixed>::zero_init();
            fixed::construct_2(&raw mut _rvalue, (*this).Thumb, (*this).MaxValue);
            operator_mul_2(_lvalue, &mut _rvalue)
        });
        (*this).ThumbSize = (unsafe { max_4(size, 4) });
        let mut start: i32 = (unsafe {
            let _lvalue: i32 = length;
            let mut _rvalue: fixed = <fixed>::zero_init();
            fixed::construct_2(&raw mut _rvalue, (*this).CurValue, (*this).MaxValue);
            operator_mul_2(_lvalue, &mut _rvalue)
        });
        (*this).ThumbStart = (unsafe { min_3(start, ((length) - ((*this).ThumbSize))) });
    }
}
impl SliderClass {
    unsafe fn Bump(&mut self, up: i32) -> i32 {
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
}
impl SliderClass {
    unsafe fn Step(&mut self, up: i32) -> i32 {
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
}
impl SliderClass {
    unsafe fn Peer_To_Peer(&mut self, flags: u32, _a1: *mut KeyNumType, whom: *mut ControlClass) {
        if (((flags) & (anon_0_LEFTRELEASE as u32)) != 0) {
            if ((whom) == (self.PlusGadget)) {
                (unsafe { self.Step((false as i32)) });
            }
            if ((whom) == (self.MinusGadget)) {
                (unsafe { self.Step((true as i32)) });
            }
        }
    }
}
unsafe impl ControlClass for GaugeClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { ControlClass::Draw_Me((self as *mut GaugeClass), forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_6))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                    as *mut GraphicViewPortClass))
            {
                (unsafe {
                    let _x1: i32 = self.X;
                    let _y1: i32 = self.Y;
                    let _x2: i32 = ((self.X) + (self.Width));
                    let _y2: i32 = ((self.Y) + (self.Height));
                    Conditional_Hide_Mouse_10(_x1, _y1, _x2, _y2)
                });
            }
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = self.Y;
                let _w: i32 = self.Width;
                let _h: i32 = self.Height;
                Draw_Box_11(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_DOWN, true)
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
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_6,
                                ))),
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
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_6,
                                ))),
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
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_6))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_12() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Maximum(&mut self, value: i32) -> i32 {
        if ((value) != (self.MaxValue)) {
            self.MaxValue = value;
            (unsafe { GaugeClass::Flag_To_Redraw((self as *mut GaugeClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Value(&mut self, value: i32) -> i32 {
        value = (unsafe { Bound_5(value, 0, self.MaxValue) });
        if ((value) != (self.CurValue)) {
            self.CurValue = value;
            (unsafe { GaugeClass::Flag_To_Redraw((self as *mut GaugeClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Get_Value(&self) -> i32 {
        return (self.CurValue);
    }
    unsafe fn Use_Thumb(&mut self, value: i32) {
        self.HasThumb = (if (value != 0) { true } else { false } as u32);
    }
    unsafe fn Thumb_Pixels(&mut self) -> i32 {
        return 4;
    }
    unsafe fn Draw_Thumb(&mut self) {
        let x: i32 = (unsafe {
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
                Draw_Box_11(x, _y, 4, _h, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
        } else {
            (unsafe {
                let _x: i32 = self.X;
                let _w: i32 = self.Width;
                Draw_Box_11(_x, x, _w, 4, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
        }
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if !(self.HasThumb != 0) {
            return ((false) as i32);
        }
        (unsafe { GaugeClass::Sticky_Process((self as *mut GaugeClass), flags) });
        if (((flags) & (anon_0_LEFTPRESS as u32)) != 0)
            || ((((flags) & (anon_0_LEFTHELD as u32)) != 0)
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_8))
                    == (self as *mut GaugeClass)))
        {
            if (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
                let curpix: i32 = (unsafe {
                    let _value: i32 = self.CurValue;
                    GaugeClass::Value_To_Pixel((self as *mut GaugeClass), _value)
                });
                let clickpix: i32 = (if (self.IsHorizontal != 0) {
                    (unsafe { Get_Mouse_X_13() })
                } else {
                    (unsafe { Get_Mouse_Y_14() })
                });
                if ((clickpix) > (curpix))
                    && (((clickpix) - (curpix)) < (unsafe { self.Thumb_Pixels() }))
                {
                    self.ClickDiff = ((clickpix) - (curpix));
                } else {
                    self.ClickDiff = 0;
                }
                let testval: i32 = (unsafe {
                    let _pixel: i32 = if (self.IsHorizontal != 0) {
                        ((unsafe { Get_Mouse_X_13() }) - (self.ClickDiff))
                    } else {
                        ((unsafe { Get_Mouse_Y_14() }) - (self.ClickDiff))
                    };
                    GaugeClass::Pixel_To_Value((self as *mut GaugeClass), _pixel)
                });
                'loop_: while ((testval) < (self.CurValue)) && ((self.ClickDiff) > (0)) {
                    self.ClickDiff.postfix_dec();
                    testval = (unsafe {
                        let _pixel: i32 = if (self.IsHorizontal != 0) {
                            ((unsafe { Get_Mouse_X_13() }) - (self.ClickDiff))
                        } else {
                            ((unsafe { Get_Mouse_Y_14() }) - (self.ClickDiff))
                        };
                        GaugeClass::Pixel_To_Value((self as *mut GaugeClass), _pixel)
                    });
                }
            }
            if !((unsafe {
                let _value: i32 = (unsafe {
                    let _pixel: i32 = if (self.IsHorizontal != 0) {
                        ((unsafe { Get_Mouse_X_13() }) - (self.ClickDiff))
                    } else {
                        ((unsafe { Get_Mouse_Y_14() }) - (self.ClickDiff))
                    };
                    GaugeClass::Pixel_To_Value((self as *mut GaugeClass), _pixel)
                });
                self.Set_Value(_value)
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
}
unsafe impl GaugeClass for SliderClass {
    unsafe fn Set_Thumb_Size(&mut self, value: i32) {
        self.Thumb = (unsafe { min_3(value, self.MaxValue) });
        self.Thumb = (unsafe { max_4(self.Thumb, 1) });
        (unsafe { GaugeClass::Flag_To_Redraw((self as *mut SliderClass)) });
        (unsafe { SliderClass::Recalc_Thumb((self as *mut SliderClass)) });
    }
    unsafe fn Set_Maximum(&mut self, value: i32) -> i32 {
        if ((unsafe { self.Set_Maximum(value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb((self as *mut SliderClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Value(&mut self, value: i32) -> i32 {
        value = (unsafe { min_3(value, ((self.MaxValue) - (self.Thumb))) });
        if ((unsafe { self.Set_Value(value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb((self as *mut SliderClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Bump(&mut self, up: i32) -> i32 {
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
    unsafe fn Step(&mut self, up: i32) -> i32 {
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
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (self.BelongToList != 0) {
            if ((unsafe { ControlClass::Draw_Me((self as *mut SliderClass), forced) }) != 0) {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_6))
                    == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                        as *mut GraphicViewPortClass))
                {
                    (unsafe {
                        let _x1: i32 = self.X;
                        let _y1: i32 = self.Y;
                        let _x2: i32 = ((self.X) + (self.Width));
                        let _y2: i32 = ((self.Y) + (self.Height));
                        Conditional_Hide_Mouse_10(_x1, _y1, _x2, _y2)
                    });
                }
                (unsafe {
                    let _x: i32 = self.X;
                    let _y: i32 = self.Y;
                    let _w: i32 = self.Width;
                    let _h: i32 = self.Height;
                    Draw_Box_11(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_DOWN, true)
                });
                (unsafe { self.Draw_Thumb() });
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_6))
                    == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                        as *mut GraphicViewPortClass))
                {
                    (unsafe { Conditional_Show_Mouse_12() });
                }
                return ((true) as i32);
            }
        }
        return (unsafe { self.Draw_Me(forced) });
    }
    unsafe fn Peer_To_Peer(&mut self, flags: u32, _a1: *mut KeyNumType, whom: *mut ControlClass) {
        if (((flags) & (anon_0_LEFTRELEASE as u32)) != 0) {
            if ((whom) == (self.PlusGadget)) {
                (unsafe { self.Step((false as i32)) });
            }
            if ((whom) == (self.MinusGadget)) {
                (unsafe { self.Step((true as i32)) });
            }
        }
    }
    unsafe fn Thumb_Pixels(&mut self) -> i32 {
        return (self.ThumbSize);
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            let mouse: i32 = 0_i32;
            let edge: i32 = 0_i32;
            if (self.IsHorizontal != 0) {
                mouse = (unsafe { Get_Mouse_X_13() });
                edge = self.X;
            } else {
                mouse = (unsafe { Get_Mouse_Y_14() });
                edge = self.Y;
            }
            edge += 1;
            if ((mouse) < ((edge) + (self.ThumbStart))) {
                (unsafe { self.Bump((true as i32)) });
                (unsafe { self.Action(0_u32, key) });
                (*key) = KeyNumType_KN_NONE;
                return ((true) as i32);
            } else {
                if ((mouse) > (((edge) + (self.ThumbStart)) + (self.ThumbSize))) {
                    (unsafe { self.Bump((false as i32)) });
                    (unsafe { self.Action(0_u32, key) });
                    (*key) = KeyNumType_KN_NONE;
                    return ((true) as i32);
                } else {
                    (unsafe { self.Action(flags, key) });
                    (*key) = KeyNumType_KN_NONE;
                    return ((true) as i32);
                }
            }
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Draw_Thumb(&mut self) {
        if (self.IsHorizontal != 0) {
            (unsafe {
                let _x: i32 = ((self.X) + (self.ThumbStart));
                let _y: i32 = self.Y;
                let _w: i32 = self.ThumbSize;
                let _h: i32 = self.Height;
                Draw_Box_11(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
        } else {
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = ((self.Y) + (self.ThumbStart));
                let _w: i32 = self.Width;
                let _h: i32 = self.ThumbSize;
                Draw_Box_11(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
        }
    }
    unsafe fn Set_Maximum(&mut self, value: i32) -> i32 {
        if ((unsafe { self.Set_Maximum(value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb((self as *mut SliderClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Value(&mut self, value: i32) -> i32 {
        value = (unsafe { min_3(value, ((self.MaxValue) - (self.Thumb))) });
        if ((unsafe { self.Set_Value(value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb((self as *mut SliderClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut KeyNumType) -> i32 {
        if (((flags) & (anon_0_LEFTPRESS as u32)) != 0) {
            let mouse: i32 = 0_i32;
            let edge: i32 = 0_i32;
            if (self.IsHorizontal != 0) {
                mouse = (unsafe { Get_Mouse_X_13() });
                edge = self.X;
            } else {
                mouse = (unsafe { Get_Mouse_Y_14() });
                edge = self.Y;
            }
            edge += 1;
            if ((mouse) < ((edge) + (self.ThumbStart))) {
                (unsafe { self.Bump((true as i32)) });
                (unsafe { self.Action(0_u32, key) });
                (*key) = KeyNumType_KN_NONE;
                return ((true) as i32);
            } else {
                if ((mouse) > (((edge) + (self.ThumbStart)) + (self.ThumbSize))) {
                    (unsafe { self.Bump((false as i32)) });
                    (unsafe { self.Action(0_u32, key) });
                    (*key) = KeyNumType_KN_NONE;
                    return ((true) as i32);
                } else {
                    (unsafe { self.Action(flags, key) });
                    (*key) = KeyNumType_KN_NONE;
                    return ((true) as i32);
                }
            }
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Draw_Thumb(&mut self) {
        if (self.IsHorizontal != 0) {
            (unsafe {
                let _x: i32 = ((self.X) + (self.ThumbStart));
                let _y: i32 = self.Y;
                let _w: i32 = self.ThumbSize;
                let _h: i32 = self.Height;
                Draw_Box_11(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
        } else {
            (unsafe {
                let _x: i32 = self.X;
                let _y: i32 = ((self.Y) + (self.ThumbStart));
                let _w: i32 = self.Width;
                let _h: i32 = self.ThumbSize;
                Draw_Box_11(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_RAISED, true)
            });
        }
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (self.BelongToList != 0) {
            if ((unsafe { ControlClass::Draw_Me((self as *mut SliderClass), forced) }) != 0) {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_6))
                    == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                        as *mut GraphicViewPortClass))
                {
                    (unsafe {
                        let _x1: i32 = self.X;
                        let _y1: i32 = self.Y;
                        let _x2: i32 = ((self.X) + (self.Width));
                        let _y2: i32 = ((self.Y) + (self.Height));
                        Conditional_Hide_Mouse_10(_x1, _y1, _x2, _y2)
                    });
                }
                (unsafe {
                    let _x: i32 = self.X;
                    let _y: i32 = self.Y;
                    let _w: i32 = self.Width;
                    let _h: i32 = self.Height;
                    Draw_Box_11(_x, _y, _w, _h, BoxStyleEnum_BOXSTYLE_DOWN, true)
                });
                (unsafe { self.Draw_Thumb() });
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_6))
                    == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_7))
                        as *mut GraphicViewPortClass))
                {
                    (unsafe { Conditional_Show_Mouse_12() });
                }
                return ((true) as i32);
            }
        }
        return (unsafe { self.Draw_Me(forced) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_1);
}

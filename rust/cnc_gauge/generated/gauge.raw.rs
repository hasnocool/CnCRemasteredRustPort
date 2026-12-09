extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub type ColorType = u32;
pub const ColorType_GREEN: ColorType = 3;
pub const ColorType_YELLOW: ColorType = 5;
pub const ColorType_PINK: ColorType = 6;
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
    pub Bright: u8,
}
static mut PRECISION_0: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
pub unsafe fn operator_mul_1(mut lvalue: i32, rvalue: *const fixed) -> i32 {
    return {
        let mut __tmp_0: fixed = <fixed>::zero_init();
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
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(i32, construct_1, value)]
#[cpp_into(u32, to_u32)]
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
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64)))
            as u32);
    }
    pub unsafe fn operator_mul(this: *const Self, rvalue: *const fixed) -> fixed {
        object_unsafe!(result, fixed);
        result.Raw = (((((*this).Raw as u64).wrapping_mul(((*rvalue).Raw as u64)))
            .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64)))
            as u32);
        return (result);
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Raw).write(0_u32);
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
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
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
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut ColorScheme_6));
    }
}
impl DestructibleUnsafe for GadgetClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl GadgetClass {}
impl GadgetClass {
    unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
}
impl GadgetClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GadgetClass {
    unsafe fn Action(&mut self, flags: u32, _a1: *mut i32) -> i32 {
        if (flags != 0) {
            self.IsToRepaint = (true as u32);
            (unsafe { self.Sticky_Process(flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GadgetClass {
    unsafe fn Sticky_Process(&mut self, flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (1_u32)) != 0) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_5)) =
                (self as *mut GadgetClass);
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_5))
            == (self as *mut GadgetClass))
            && (((flags) & (4_u32)) != 0)
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_5)) = std::ptr::null_mut();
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
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct ControlClass {
    pub ID: u32,
    Peer: *mut GadgetClass,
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
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
        (*this).ID = id;
        (*this).Peer = std::ptr::null_mut();
    }
}
impl ControlClass {}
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
    pub IsColorized: u32,
    HasThumb: u32,
    IsHorizontal: u32,
    MaxValue: i32,
    CurValue: i32,
    ClickDiff: i32,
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
        (unsafe { (*this).Set_Maximum(255) });
        (unsafe { (*this).Set_Value(0) });
        (*this).HasThumb = (true as u32);
        (*this).IsHorizontal = (((w) > (h)) as u32);
        (*this).IsColorized = (true as u32);
        (*this).ClickDiff = 0;
    }
}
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
pub struct TriColorGaugeClass {
    RedLimit: i32,
    YellowLimit: i32,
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
        (&raw mut (*this).RedLimit).write(0_i32);
        (&raw mut (*this).YellowLimit).write(0_i32);
        (*this).RedLimit = 0;
        (*this).YellowLimit = 0;
    }
}
impl GaugeClass {}
impl GaugeClass {
    unsafe fn Set_Maximum(&mut self, value: i32) -> i32 {
        if ((value) != (self.MaxValue)) {
            self.MaxValue = value;
            (unsafe { self.Flag_To_Redraw() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GaugeClass {
    unsafe fn Set_Value(&mut self, value: i32) -> i32 {
        value = (unsafe { Bound_4(value, 0, self.MaxValue) });
        if ((value) != (self.CurValue)) {
            self.CurValue = value;
            (unsafe { self.Flag_To_Redraw() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GaugeClass {
    unsafe fn Pixel_To_Value(&mut self, pixel: i32) -> i32 {
        let maximum: i32 = 0_i32;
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
            let mut _rvalue: fixed = <fixed>::zero_init();
            fixed::construct_2(&raw mut _rvalue, pixel, maximum);
            operator_mul_1(_lvalue, &mut _rvalue)
        });
    }
}
impl GaugeClass {
    unsafe fn Value_To_Pixel(&mut self, value: i32) -> i32 {
        let maximum: i32 = 0_i32;
        let start: i32 = 0_i32;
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
                let mut _rvalue: fixed = <fixed>::zero_init();
                fixed::construct_2(&raw mut _rvalue, value, self.MaxValue);
                operator_mul_1(_lvalue, &mut _rvalue)
            }));
    }
}
impl GaugeClass {
    unsafe fn Draw_Thumb(&mut self) {
        let x: i32 = (unsafe {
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
}
impl TriColorGaugeClass {}
impl TriColorGaugeClass {
    unsafe fn Set_Red_Limit(&mut self, value: i32) -> i32 {
        if ((value) >= (0)) && ((value) < (self.MaxValue)) {
            self.RedLimit = value;
            (unsafe { self.Flag_To_Redraw() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl TriColorGaugeClass {
    unsafe fn Set_Yellow_Limit(&mut self, value: i32) -> i32 {
        if ((value) >= (0)) && ((value) < (self.MaxValue)) {
            self.YellowLimit = value;
            (unsafe { self.Flag_To_Redraw() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
pub static mut StuckOn_5: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Scheme_12: std::cell::LazyCell<RemapControlType> =
    std::cell::LazyCell::new(|| unsafe { <RemapControlType>::default() });
pub static mut ColorScheme_6: std::cell::LazyCell<*mut RemapControlType> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scheme_12))
            as *mut RemapControlType)
    });
pub unsafe fn CNC_Gauge_Color_Set_13(mut bright: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scheme_12)).Bright = (bright as u8);
}
pub static mut SeenBuff_3: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut OtherPage_14: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut LogicPage_2: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
            as *mut GraphicViewPortClass)
    });
pub static mut CNC_Gauge_MouseX_15: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Gauge_MouseY_16: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Get_Mouse_X_10() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Gauge_MouseX_15));
}
pub unsafe fn Get_Mouse_Y_11() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Gauge_MouseY_16));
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
pub static mut Record_17: std::cell::LazyCell<CNC_Gauge_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Gauge_Record>::default() });
pub unsafe fn Conditional_Hide_Mouse_7(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
        .HideCalls
        .postfix_inc();
}
pub unsafe fn Conditional_Show_Mouse_9() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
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
    let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).BoxCalls;
    if ((i) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).BoxX[(i) as usize] = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).BoxY[(i) as usize] = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).BoxW[(i) as usize] = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).BoxH[(i) as usize] = h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).BoxStyle[(i) as usize] =
            (up as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).BoxFilled[(i) as usize] =
            if filled { 1 } else { 0 };
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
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
        let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).FillCalls;
        if ((i) < (8)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).FillX1[(i) as usize] = sx;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).FillY1[(i) as usize] = sy;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).FillX2[(i) as usize] = dx;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).FillY2[(i) as usize] = dy;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).FillColor[(i) as usize] =
                (color as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
            .FillCalls
            .postfix_inc();
    }
}
pub unsafe fn CNC_Gauge_Record_Get_18() -> *const CNC_Gauge_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17))
        as *mut CNC_Gauge_Record)
        .cast_const();
}
pub unsafe fn CNC_Gauge_Record_Reset_19() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)) = <CNC_Gauge_Record>::default();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).BoxX[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).BoxY[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).BoxW[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).BoxH[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).BoxStyle
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).BoxFilled
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).FillX1[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).FillY1[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).FillX2[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).FillY2[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_17)).FillColor
                    [(i) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CNC_Gauge_Mouse_Set_20(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Gauge_MouseX_15)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Gauge_MouseY_16)) = y;
}
pub unsafe fn CNC_Gauge_Logic_Page_Set_21(mut seen: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2)) = if (seen != 0) {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
            as *mut GraphicViewPortClass)
    } else {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OtherPage_14))
            as *mut GraphicViewPortClass)
    };
}
unsafe impl ControlClass for GaugeClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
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
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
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
                                    &mut *&raw mut LogicPage_2,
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
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_9() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Maximum(&mut self, value: i32) -> i32 {
        if ((value) != (self.MaxValue)) {
            self.MaxValue = value;
            (unsafe { self.Flag_To_Redraw() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Value(&mut self, value: i32) -> i32 {
        value = (unsafe { Bound_4(value, 0, self.MaxValue) });
        if ((value) != (self.CurValue)) {
            self.CurValue = value;
            (unsafe { self.Flag_To_Redraw() });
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
        return (4);
    }
    unsafe fn Draw_Thumb(&mut self) {
        let x: i32 = (unsafe {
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
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if !(self.HasThumb != 0) {
            return ((false) as i32);
        }
        (unsafe { self.Sticky_Process(flags) });
        if (((flags) & (1_u32)) != 0)
            || ((((flags) & (2_u32)) != 0)
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_5))
                    == (self as *mut GaugeClass)))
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
                let testval: i32 = (unsafe {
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
                (unsafe { self.Action(0_u32, key) });
                (*key) = 0;
                return ((true) as i32);
            }
        } else {
            flags &= (!2 as u32);
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Pixel_To_Value(&mut self, pixel: i32) -> i32 {
        let maximum: i32 = 0_i32;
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
            let mut _rvalue: fixed = <fixed>::zero_init();
            fixed::construct_2(&raw mut _rvalue, pixel, maximum);
            operator_mul_1(_lvalue, &mut _rvalue)
        });
    }
    unsafe fn Value_To_Pixel(&mut self, value: i32) -> i32 {
        let maximum: i32 = 0_i32;
        let start: i32 = 0_i32;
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
                let mut _rvalue: fixed = <fixed>::zero_init();
                fixed::construct_2(&raw mut _rvalue, value, self.MaxValue);
                operator_mul_1(_lvalue, &mut _rvalue)
            }));
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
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
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_2,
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
                                    &mut *&raw mut LogicPage_2,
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
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_9() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if !(self.HasThumb != 0) {
            return ((false) as i32);
        }
        (unsafe { self.Sticky_Process(flags) });
        if (((flags) & (1_u32)) != 0)
            || ((((flags) & (2_u32)) != 0)
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut StuckOn_5))
                    == (self as *mut GaugeClass)))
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
                let testval: i32 = (unsafe {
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
                (unsafe { self.Action(0_u32, key) });
                (*key) = 0;
                return ((true) as i32);
            }
        } else {
            flags &= (!2 as u32);
        }
        return (unsafe { self.Action(flags, key) });
    }
}
unsafe impl GadgetClass for ControlClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        return (unsafe { self.Draw_Me(forced) });
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if (flags != 0) {
            if (self.ID != 0) {
                (*key) = (((self.ID) | (32768_u32)) as i32);
            } else {
                (*key) = 0;
            }
        }
        return (unsafe { self.Action(flags, key) });
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        return (unsafe { self.Draw_Me(forced) });
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if (flags != 0) {
            if (self.ID != 0) {
                (*key) = (((self.ID) | (32768_u32)) as i32);
            } else {
                (*key) = 0;
            }
        }
        return (unsafe { self.Action(flags, key) });
    }
}
unsafe impl GaugeClass for TriColorGaugeClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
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
                self.Value_To_Pixel(_value)
            });
            let yellow: i32 = (unsafe {
                let _value: i32 = self.YellowLimit;
                self.Value_To_Pixel(_value)
            });
            let middle: i32 = (unsafe {
                let _value: i32 = self.CurValue;
                self.Value_To_Pixel(_value)
            });
            if ((self.CurValue) <= (self.RedLimit)) {
                if (self.IsHorizontal != 0) {
                    (unsafe {
                        let _sx: i32 = ((self.X) + (1));
                        let _sy: i32 = ((self.Y) + (1));
                        let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                (unsafe { self.Draw_Thumb() });
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_9() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Red_Limit(&mut self, value: i32) -> i32 {
        if ((value) >= (0)) && ((value) < (self.MaxValue)) {
            self.RedLimit = value;
            (unsafe { self.Flag_To_Redraw() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Yellow_Limit(&mut self, value: i32) -> i32 {
        if ((value) >= (0)) && ((value) < (self.MaxValue)) {
            self.YellowLimit = value;
            (unsafe { self.Flag_To_Redraw() });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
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
                self.Value_To_Pixel(_value)
            });
            let yellow: i32 = (unsafe {
                let _value: i32 = self.YellowLimit;
                self.Value_To_Pixel(_value)
            });
            let middle: i32 = (unsafe {
                let _value: i32 = self.CurValue;
                self.Value_To_Pixel(_value)
            });
            if ((self.CurValue) <= (self.RedLimit)) {
                if (self.IsHorizontal != 0) {
                    (unsafe {
                        let _sx: i32 = ((self.X) + (1));
                        let _sy: i32 = ((self.Y) + (1));
                        let _dy: i32 = (((self.Y) + (self.Height)) - (2));
                        GraphicViewPortClass::Fill_Rect(
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                            &raw mut (*(*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicPage_2,
                            ))),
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
                (unsafe { self.Draw_Thumb() });
            }
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_2))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3))
                    as *mut GraphicViewPortClass))
            {
                (unsafe { Conditional_Show_Mouse_9() });
            }
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_0);
    std::cell::LazyCell::force(&*&raw const StuckOn_5);
    std::cell::LazyCell::force(&*&raw const Scheme_12);
    std::cell::LazyCell::force(&*&raw const ColorScheme_6);
    std::cell::LazyCell::force(&*&raw const SeenBuff_3);
    std::cell::LazyCell::force(&*&raw const OtherPage_14);
    std::cell::LazyCell::force(&*&raw const LogicPage_2);
    std::cell::LazyCell::force(&*&raw const CNC_Gauge_MouseX_15);
    std::cell::LazyCell::force(&*&raw const CNC_Gauge_MouseY_16);
    std::cell::LazyCell::force(&*&raw const Record_17);
}

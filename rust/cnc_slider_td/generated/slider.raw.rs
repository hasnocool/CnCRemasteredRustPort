extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_GREEN_DOWN: BoxStyleEnum = 6;
pub const BoxStyleEnum_BOXSTYLE_GREEN_RAISED: BoxStyleEnum = 7;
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
impl ControlClass {
    unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass) {
        self.Peer = (gadget);
        (unsafe {
            let _id: u32 = self.ID;
            let _x: i32 = self.X;
            CNC_Slider_Make_Peer_6(_id, _x)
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
        value = (unsafe { Bound_2(value, 0, self.MaxValue) });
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
        pixel = (unsafe { Bound_2(pixel, 0, maximum) });
        return ((unsafe {
            Fixed_To_Cardinal_4(
                (self.MaxValue as u32),
                (unsafe { Cardinal_To_Fixed_3((maximum as u32), (pixel as u32)) }),
            )
        }) as i32);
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
        return (((start as u32).wrapping_add(
            (unsafe {
                Fixed_To_Cardinal_4(
                    (maximum as u32),
                    (unsafe { Cardinal_To_Fixed_3((self.MaxValue as u32), (value as u32)) }),
                )
            }),
        )) as i32);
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
}
#[repr(C)]
#[derive(
    Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DefaultConstructibleUnsafe, CopyableUnsafe,
)]
pub struct ShapeButtonClass {
    pub ShapeData: *const ::libc::c_void,
}
impl ShapeButtonClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut shape: *const ::libc::c_void,
        mut x: i32,
        mut y: i32,
    ) {
        (&raw mut (*this).ShapeData).write(std::ptr::null());
        (*this).ShapeData = shape;
        (unsafe { CNC_Slider_Gadget_Built_12(id, shape, x, y) });
    }
}
impl DestructibleUnsafe for ShapeButtonClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl ShapeButtonClass {}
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
pub struct MixFileClass {}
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
                    (unsafe { MixFileClass::Retrieve(c"BTN-PLUS.SHP".as_ptr()) }),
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
                    (unsafe { MixFileClass::Retrieve(c"BTN-MINS.SHP".as_ptr()) }),
                    (((*this).X) - (6)),
                    (*this).Y,
                );
                __p
            };
            if !((*this).PlusGadget).is_null() {
                (unsafe {
                    let _gadget: *mut GadgetClass = &mut (*this);
                    (*(*this).PlusGadget).Make_Peer(_gadget)
                });
                (unsafe {
                    let _object: *mut ControlClass = &mut (*this);
                    (*(*this).PlusGadget).Add(_object)
                });
                (unsafe { (*(*this).PlusGadget).Flag_To_Redraw() });
            }
            if !((*this).MinusGadget).is_null() {
                (unsafe {
                    let _gadget: *mut GadgetClass = &mut (*this);
                    (*(*this).MinusGadget).Make_Peer(_gadget)
                });
                (unsafe {
                    let _object: *mut ControlClass = &mut (*this);
                    (*(*this).MinusGadget).Add(_object)
                });
                (unsafe { (*(*this).MinusGadget).Flag_To_Redraw() });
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
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).PlusGadget = std::ptr::null_mut();
        }
        if !((*this).MinusGadget).is_null() {
            {
                let __p = (*this).MinusGadget;
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).MinusGadget = std::ptr::null_mut();
        }
    }
}
impl SliderClass {
    unsafe fn Set_Thumb_Size(&mut self, value: i32) {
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
        (unsafe { self.Flag_To_Redraw() });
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
    unsafe fn Peer_To_Peer(&mut self, flags: u32, _a1: *mut i32, whom: *mut ControlClass) {
        if (((flags) & (4_u32)) != 0) {
            if ((whom) == (self.PlusGadget)) {
                (unsafe { self.Step((false as i32)) });
            }
            if ((whom) == (self.MinusGadget)) {
                (unsafe { self.Step((true as i32)) });
            }
        }
    }
}
pub static mut StuckOn_5: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut SeenBuff_1: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut OtherPage_13: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut LogicPage_0: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
            as *mut GraphicViewPortClass)
    });
pub static mut CNC_Slider_MouseX_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut CNC_Slider_MouseY_15: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Get_Mouse_X_10() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Slider_MouseX_14));
}
pub unsafe fn Get_Mouse_Y_11() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Slider_MouseY_15));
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
pub static mut Record_16: std::cell::LazyCell<CNC_Slider_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_Slider_Record>::default() });
pub static mut PlusShapeTag_17: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub static mut MinusShapeTag_18: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { (0 as libc::c_char) });
pub unsafe fn CNC_Slider_Strcmp_19(
    mut left: *const libc::c_char,
    mut right: *const libc::c_char,
) -> i32 {
    'loop_: while ((*left) != 0) && (((*left) as i32) == ((*right) as i32)) {
        left.postfix_inc();
        right.postfix_inc();
    }
    return ((((*left) as u8) as i32) - (((*right) as u8) as i32));
}
impl MixFileClass {
    pub unsafe fn Retrieve(mut name: *const libc::c_char) -> *const ::libc::c_void {
        let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).RetrieveCalls;
        if ((i) < (4)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).RetrieveName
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16))
            .RetrieveCalls
            .postfix_inc();
        return if ((!(name).is_null())
            && (((*name.offset((4) as isize)) as i32) == (('P' as libc::c_char) as i32)))
        {
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PlusShapeTag_17))
                as *mut libc::c_char) as *const ::libc::c_void)
        } else {
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MinusShapeTag_18))
                as *mut libc::c_char) as *const ::libc::c_void)
        };
    }
}
pub unsafe fn CNC_Slider_Gadget_Built_12(
    mut id: u32,
    mut shape: *const ::libc::c_void,
    mut x: i32,
    mut y: i32,
) {
    let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).GadgetCalls;
    if ((i) < (4)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).GadgetID[(i) as usize] =
            (id as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).GadgetX[(i) as usize] = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).GadgetY[(i) as usize] = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).GadgetHasShape[(i) as usize] =
            if !(shape).is_null() { 1 } else { 0 };
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16))
        .GadgetCalls
        .postfix_inc();
}
pub unsafe fn CNC_Slider_Make_Peer_6(mut id: u32, mut x: i32) {
    let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).MakePeerCalls;
    if ((i) < (4)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).MakePeerID[(i) as usize] =
            (id as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).MakePeerX[(i) as usize] = x;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16))
        .MakePeerCalls
        .postfix_inc();
}
impl GadgetClass {
    unsafe fn Add(&mut self, object: *mut ControlClass) {
        let i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).AddCalls;
        if ((i) < (4)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).AddX[(i) as usize] = self.X;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).AddFromID[(i) as usize] =
                ((*object).ID as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16))
            .AddCalls
            .postfix_inc();
    }
}
pub unsafe fn Conditional_Hide_Mouse_7(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16))
        .HideCalls
        .postfix_inc();
}
pub unsafe fn Conditional_Show_Mouse_9() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16))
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
    let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).BoxCalls;
    if ((i) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).BoxX[(i) as usize] = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).BoxY[(i) as usize] = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).BoxW[(i) as usize] = w;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).BoxH[(i) as usize] = h;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).BoxStyle[(i) as usize] =
            (up as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).BoxFilled[(i) as usize] =
            if filled { 1 } else { 0 };
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16))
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
        let mut i: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).FillCalls;
        if ((i) < (4)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).FillX1[(i) as usize] = sx;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).FillY1[(i) as usize] = sy;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).FillX2[(i) as usize] = dx;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).FillY2[(i) as usize] = dy;
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).FillColor[(i) as usize] =
                (color as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16))
            .FillCalls
            .postfix_inc();
    }
}
pub unsafe fn CNC_Slider_Record_Get_20() -> *const CNC_Slider_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16))
        as *mut CNC_Slider_Record)
        .cast_const();
}
pub unsafe fn CNC_Slider_Record_Reset_21() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)) = <CNC_Slider_Record>::default();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).RetrieveName
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).GadgetID
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).GadgetX[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).GadgetY[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).GadgetHasShape
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).AddX[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).AddFromID
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).MakePeerID
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).MakePeerX
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).FillX1[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).FillY1[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).FillX2[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).FillY2[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).FillColor
                    [(i) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).BoxX[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).BoxY[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).BoxW[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).BoxH[(i) as usize] =
                    -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).BoxStyle
                    [(i) as usize] = -1_i32;
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Record_16)).BoxFilled
                    [(i) as usize] = -1_i32;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CNC_Slider_Mouse_Set_22(mut x: i32, mut y: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Slider_MouseX_14)) = x;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Slider_MouseY_15)) = y;
}
pub unsafe fn CNC_Slider_Logic_Page_Set_23(mut seen: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0)) = if (seen != 0) {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
            as *mut GraphicViewPortClass)
    } else {
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut OtherPage_13))
            as *mut GraphicViewPortClass)
    };
}
unsafe impl ControlClass for GaugeClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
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
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_0,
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
                                    &mut *&raw mut LogicPage_0,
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
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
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
        value = (unsafe { Bound_2(value, 0, self.MaxValue) });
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
    unsafe fn Thumb_Pixels(&mut self) -> i32 {
        return (8);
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
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if !(self.HasThumb != 0) {
            (*key) = 0;
            return ((true) as i32);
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
        pixel = (unsafe { Bound_2(pixel, 0, maximum) });
        return ((unsafe {
            Fixed_To_Cardinal_4(
                (self.MaxValue as u32),
                (unsafe { Cardinal_To_Fixed_3((maximum as u32), (pixel as u32)) }),
            )
        }) as i32);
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
        return (((start as u32).wrapping_add(
            (unsafe {
                Fixed_To_Cardinal_4(
                    (maximum as u32),
                    (unsafe { Cardinal_To_Fixed_3((self.MaxValue as u32), (value as u32)) }),
                )
            }),
        )) as i32);
    }
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if ((unsafe { self.Draw_Me(forced) }) != 0) {
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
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
                                &raw mut (*(*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut LogicPage_0,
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
                                    &mut *&raw mut LogicPage_0,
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
            if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))
                == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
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
            (*key) = 0;
            return ((true) as i32);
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
    unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass) {
        self.Peer = (gadget);
        (unsafe {
            let _id: u32 = self.ID;
            let _x: i32 = self.X;
            CNC_Slider_Make_Peer_6(_id, _x)
        });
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
unsafe impl GaugeClass for SliderClass {
    unsafe fn Set_Thumb_Size(&mut self, value: i32) {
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
        (unsafe { self.Flag_To_Redraw() });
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
        value = (if ((value) < ((self.MaxValue) - (self.Thumb))) {
            (value)
        } else {
            ((self.MaxValue) - (self.Thumb))
        });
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
            if ((unsafe { self.Draw_Me(forced) }) != 0) {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))
                    == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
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
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))
                    == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
                        as *mut GraphicViewPortClass))
                {
                    (unsafe { Conditional_Show_Mouse_9() });
                }
                return ((true) as i32);
            }
        }
        return (unsafe { self.Draw_Me(forced) });
    }
    unsafe fn Peer_To_Peer(&mut self, flags: u32, _a1: *mut i32, whom: *mut ControlClass) {
        if (((flags) & (4_u32)) != 0) {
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
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if (((flags) & (1_u32)) != 0) {
            let mouse: i32 = 0_i32;
            let edge: i32 = 0_i32;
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
                (unsafe { self.Action(0_u32, key) });
                (*key) = 0;
                return ((true) as i32);
            } else {
                if ((mouse) > (((edge) + (self.ThumbStart)) + (self.ThumbSize))) {
                    (unsafe { self.Bump((false as i32)) });
                    (unsafe { self.Action(0_u32, key) });
                    (*key) = 0;
                    return ((true) as i32);
                } else {
                    (unsafe { self.Action(flags, key) });
                    (*key) = 0;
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
    unsafe fn Set_Maximum(&mut self, value: i32) -> i32 {
        if ((unsafe { self.Set_Maximum(value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb((self as *mut SliderClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Set_Value(&mut self, value: i32) -> i32 {
        value = (if ((value) < ((self.MaxValue) - (self.Thumb))) {
            (value)
        } else {
            ((self.MaxValue) - (self.Thumb))
        });
        if ((unsafe { self.Set_Value(value) }) != 0) {
            (unsafe { SliderClass::Recalc_Thumb((self as *mut SliderClass)) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
    unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if (((flags) & (1_u32)) != 0) {
            let mouse: i32 = 0_i32;
            let edge: i32 = 0_i32;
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
                (unsafe { self.Action(0_u32, key) });
                (*key) = 0;
                return ((true) as i32);
            } else {
                if ((mouse) > (((edge) + (self.ThumbStart)) + (self.ThumbSize))) {
                    (unsafe { self.Bump((false as i32)) });
                    (unsafe { self.Action(0_u32, key) });
                    (*key) = 0;
                    return ((true) as i32);
                } else {
                    (unsafe { self.Action(flags, key) });
                    (*key) = 0;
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
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (self.BelongToList != 0) {
            if ((unsafe { self.Draw_Me(forced) }) != 0) {
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))
                    == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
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
                if ((*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_0))
                    == (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
                        as *mut GraphicViewPortClass))
                {
                    (unsafe { Conditional_Show_Mouse_9() });
                }
                return ((true) as i32);
            }
        }
        return (unsafe { self.Draw_Me(forced) });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StuckOn_5);
    std::cell::LazyCell::force(&*&raw const SeenBuff_1);
    std::cell::LazyCell::force(&*&raw const OtherPage_13);
    std::cell::LazyCell::force(&*&raw const LogicPage_0);
    std::cell::LazyCell::force(&*&raw const CNC_Slider_MouseX_14);
    std::cell::LazyCell::force(&*&raw const CNC_Slider_MouseY_15);
    std::cell::LazyCell::force(&*&raw const Record_16);
    std::cell::LazyCell::force(&*&raw const PlusShapeTag_17);
    std::cell::LazyCell::force(&*&raw const MinusShapeTag_18);
}

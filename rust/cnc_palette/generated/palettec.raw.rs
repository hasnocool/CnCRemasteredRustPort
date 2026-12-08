extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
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
pub struct BitmapClass {
    pub Width: i32,
    pub Height: i32,
    pub Data: *mut u8,
}
impl BitmapClass {
    pub unsafe fn construct(this: *mut Self, mut w: i32, mut h: i32, mut data: *mut u8) {
        (&raw mut (*this).Width).write(w);
        (&raw mut (*this).Height).write(h);
        (&raw mut (*this).Data).write(data);
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TPoint2D {
    pub x: i32,
    pub y: i32,
}
impl TPoint2D {
    pub unsafe fn construct_1(this: *mut Self, mut xx: i32, mut yy: i32) {
        (&raw mut (*this).x).write(xx);
        (&raw mut (*this).y).write(yy);
    }
}
impl DefaultConstructibleUnsafe for TPoint2D {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).x).write(0);
        (&raw mut (*this).y).write(0);
    }
}
impl Default for TPoint2D {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TPoint2D = <TPoint2D>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_0 = u32;
pub const anon_0_MAX_VALUE: anon_0 = 255;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
pub struct RGBClass {
    Red: u8,
    Green: u8,
    Blue: u8,
}
impl RGBClass {
    pub unsafe fn construct_1(this: *mut Self, mut red: u8, mut green: u8, mut blue: u8) {
        (&raw mut (*this).Red).write((((red as i32) >> (2)) as u8));
        (&raw mut (*this).Green).write((((green as i32) >> (2)) as u8));
        (&raw mut (*this).Blue).write((((blue as i32) >> (2)) as u8));
    }
    pub unsafe fn Red_Component(this: *const Self) -> i32 {
        return ((((*this).Red as i32) << (2)) | (((*this).Red as i32) >> (6)));
    }
    pub unsafe fn Green_Component(this: *const Self) -> i32 {
        return ((((*this).Green as i32) << (2)) | (((*this).Green as i32) >> (6)));
    }
    pub unsafe fn Blue_Component(this: *const Self) -> i32 {
        return ((((*this).Blue as i32) << (2)) | (((*this).Blue as i32) >> (6)));
    }
    unsafe fn Raw_Set(this: *const Self) {}
    unsafe fn Raw_Color_Prep(mut color: u8) {}
}
impl DefaultConstructibleUnsafe for RGBClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Red).write(0_u8);
        (&raw mut (*this).Green).write(0_u8);
        (&raw mut (*this).Blue).write(0_u8);
    }
}
impl CopyAssignableUnsafe for RGBClass {
    unsafe fn copy_assign(this: *mut Self, rgb: *const RGBClass) -> *mut RGBClass {
        if (((this).cast_const()) == (rgb)) {
            return &mut (*this);
        }
        (*this).Red = (*rgb).Red;
        (*this).Green = (*rgb).Green;
        (*this).Blue = (*rgb).Blue;
        return &mut (*this);
    }
}
impl Default for RGBClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RGBClass = <RGBClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_2 = u32;
pub const anon_2_COLOR_COUNT: anon_2 = 256;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[cpp_from(RGBClass, construct_1, ptr)]
pub struct PaletteClass {
    Palette: [RGBClass; 256],
}
impl PaletteClass {
    pub unsafe fn construct_1(this: *mut Self, rgb: *const RGBClass) {
        (&raw mut (*this).Palette).write(std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: RGBClass = <RGBClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_2_COLOR_COUNT as i32)) {
                'for_body: {
                    assign_unsafe!((*this).Palette[(index) as usize] = (*rgb));
                }
                index.postfix_inc();
            }
        }
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut index: u32) -> *mut RGBClass {
        return &mut ((*this).Palette
            [((index).wrapping_rem((anon_2_COLOR_COUNT as u32))) as usize]);
    }
    pub unsafe fn operator_index_4(this: *const Self, mut index: u32) -> *const RGBClass {
        return &((*this).Palette[((index).wrapping_rem((anon_2_COLOR_COUNT as u32))) as usize]);
    }
    pub unsafe fn operator_eq(this: *const Self, palette: *const PaletteClass) -> i32 {
        if ((this) == (palette)) {
            return ((true) as i32);
        }
        return ((({
            let sa = core::slice::from_raw_parts(
                ((&(*this).Palette[(0) as usize] as *const RGBClass) as *const ::libc::c_void)
                    as *const u8,
                ::std::mem::size_of::<[RGBClass; 256]>(),
            );
            let sb = core::slice::from_raw_parts(
                ((&(*palette).Palette[(0) as usize] as *const RGBClass) as *const ::libc::c_void)
                    as *const u8,
                ::std::mem::size_of::<[RGBClass; 256]>(),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) == (0)) as i32);
    }
    pub unsafe fn operator_ne(this: *const Self, palette: *const PaletteClass) -> i32 {
        return ((!((unsafe { PaletteClass::operator_eq(this, palette) }) != 0)) as i32);
    }
    pub unsafe fn Get_Data_8(this: *const Self) -> *const ::libc::c_void {
        return ((&(*this).Palette[(0) as usize] as *const RGBClass) as *const ::libc::c_void);
    }
    pub unsafe fn Get_Data_9(this: *mut Self) -> *mut ::libc::c_void {
        return ((&mut (*this).Palette[(0) as usize] as *mut RGBClass) as *mut ::libc::c_void);
    }
}
impl DefaultConstructibleUnsafe for PaletteClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Palette).write(std::array::from_fn::<_, 256, _>(|_| {
            let mut __v: RGBClass = <RGBClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
impl Default for PaletteClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PaletteClass = <PaletteClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut CurrentPalette_3: std::cell::LazyCell<*const PaletteClass> =
    std::cell::LazyCell::new(|| unsafe {
        &(*((&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_4))[(0) as usize]
            as *mut u8) as *mut u8 as *mut PaletteClass))
    });
impl PaletteClass {}
impl PaletteClass {
    pub unsafe fn operator_eq(this: *const Self, palette: *const PaletteClass) -> i32 {
        if ((this) == (palette)) {
            return ((true) as i32);
        }
        return ((({
            let sa = core::slice::from_raw_parts(
                ((&(*this).Palette[(0) as usize] as *const RGBClass) as *const ::libc::c_void)
                    as *const u8,
                ::std::mem::size_of::<[RGBClass; 256]>(),
            );
            let sb = core::slice::from_raw_parts(
                ((&(*palette).Palette[(0) as usize] as *const RGBClass) as *const ::libc::c_void)
                    as *const u8,
                ::std::mem::size_of::<[RGBClass; 256]>(),
            );
            let mut diff = 0_i32;
            for (x, y) in sa.iter().zip(sb.iter()) {
                if x != y {
                    diff = (*x as i32) - (*y as i32);
                    break;
                }
            }
            diff
        }) == (0)) as i32);
    }
}
impl CopyAssignableUnsafe for PaletteClass {
    unsafe fn copy_assign(this: *mut Self, palette: *const PaletteClass) -> *mut PaletteClass {
        if (((this).cast_const()) == (palette)) {
            return &mut (*this);
        }
        {
            let mut __tmp_0 =
                { ((&mut (*this).Palette[(0) as usize] as *mut RGBClass) as *mut ::libc::c_void) };
            let mut __tmp_1 = {
                ((&(*palette).Palette[(0) as usize] as *const RGBClass) as *const ::libc::c_void)
            };
            if ::std::mem::size_of::<[RGBClass; 256]>() != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_1,
                    __tmp_0,
                    ::std::mem::size_of::<[RGBClass; 256]>(),
                )
            }
            __tmp_0
        };
        return &mut (*this);
    }
}
impl PaletteClass {
    pub unsafe fn Adjust_10(this: *mut Self, mut ratio: i32) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_2_COLOR_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        RGBClass::Adjust(
                            &raw mut (*this).Palette[(index) as usize],
                            ratio,
                            &(*std::cell::LazyCell::force_mut(&mut *&raw mut BlackColor_1)),
                        )
                    });
                }
                index.postfix_inc();
            }
        }
    }
}
impl PaletteClass {
    pub unsafe fn Adjust_11(this: *mut Self, mut ratio: i32, palette: *const PaletteClass) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_2_COLOR_COUNT as i32)) {
                'for_body: {
                    (unsafe {
                        let _rgb: *const RGBClass = &(*(unsafe {
                            PaletteClass::operator_index_4(&raw const (*palette), (index as u32))
                        }));
                        RGBClass::Adjust(&raw mut (*this).Palette[(index) as usize], ratio, _rgb)
                    });
                }
                index.postfix_inc();
            }
        }
    }
}
impl PaletteClass {
    pub unsafe fn Partial_Adjust_12(this: *mut Self, mut ratio: i32, mut lut: *mut libc::c_char) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_2_COLOR_COUNT as i32)) {
                'for_body: {
                    if ((*lut.offset((index) as isize)) != 0) {
                        (unsafe {
                            RGBClass::Adjust(
                                &raw mut (*this).Palette[(index) as usize],
                                ratio,
                                &(*std::cell::LazyCell::force_mut(&mut *&raw mut BlackColor_1)),
                            )
                        });
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl PaletteClass {
    pub unsafe fn Partial_Adjust_13(
        this: *mut Self,
        mut ratio: i32,
        palette: *const PaletteClass,
        mut lut: *mut libc::c_char,
    ) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_2_COLOR_COUNT as i32)) {
                'for_body: {
                    if ((*lut.offset((index) as isize)) != 0) {
                        (unsafe {
                            let _rgb: *const RGBClass = &(*(unsafe {
                                PaletteClass::operator_index_4(
                                    &raw const (*palette),
                                    (index as u32),
                                )
                            }));
                            RGBClass::Adjust(
                                &raw mut (*this).Palette[(index) as usize],
                                ratio,
                                _rgb,
                            )
                        });
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl PaletteClass {
    pub unsafe fn Closest_Color(this: *const Self, rgb: *const RGBClass) -> i32 {
        let mut closest: i32 = 0;
        let mut value: i32 = -1_i32;
        let mut ptr: *const RGBClass = (&(*this).Palette[(0) as usize] as *const RGBClass);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_2_COLOR_COUNT as i32)) {
                'for_body: {
                    let mut difference: i32 =
                        (unsafe { RGBClass::Difference(&raw const (*rgb), &(*ptr.postfix_inc())) });
                    if ((value) == (-1_i32)) || ((difference) < (value)) {
                        value = difference;
                        closest = index;
                    }
                }
                index.postfix_inc();
            }
        }
        return (closest);
    }
}
pub type anon_6 = u32;
pub const anon_6_MAX_VALUE: anon_6 = 255;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HSVClass {
    Hue: u8,
    Saturation: u8,
    Value: u8,
}
impl HSVClass {
    pub unsafe fn construct_1(this: *mut Self, mut hue: u8, mut saturation: u8, mut value: u8) {
        (&raw mut (*this).Hue).write(hue);
        (&raw mut (*this).Saturation).write(saturation);
        (&raw mut (*this).Value).write(value);
    }
    pub unsafe fn Hue_Component(this: *const Self) -> i32 {
        return (((*this).Hue) as i32);
    }
    pub unsafe fn Saturation_Component(this: *const Self) -> i32 {
        return (((*this).Saturation) as i32);
    }
    pub unsafe fn Value_Component(this: *const Self) -> i32 {
        return (((*this).Value) as i32);
    }
}
impl DefaultConstructibleUnsafe for HSVClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Hue).write(0_u8);
        (&raw mut (*this).Saturation).write(0_u8);
        (&raw mut (*this).Value).write(0_u8);
    }
}
impl Default for HSVClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HSVClass = <HSVClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut BlackColor_1: std::cell::LazyCell<RGBClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: RGBClass = <RGBClass>::zero_init();
        RGBClass::construct_1(&raw mut __v, 0_u8, 0_u8, 0_u8);
        __v
    }
});
impl RGBClass {
    pub unsafe fn Adjust(this: *mut Self, mut ratio: i32, rgb: *const RGBClass) {
        ratio &= 255;
        let mut value: i32 = (((*rgb).Red as i32) - ((*this).Red as i32));
        (*this).Red = ((((*this).Red as i32) + (((value) * (ratio)) / (256))) as u8);
        value = (((*rgb).Green as i32) - ((*this).Green as i32));
        (*this).Green = ((((*this).Green as i32) + (((value) * (ratio)) / (256))) as u8);
        value = (((*rgb).Blue as i32) - ((*this).Blue as i32));
        (*this).Blue = ((((*this).Blue as i32) + (((value) * (ratio)) / (256))) as u8);
    }
}
impl RGBClass {
    pub unsafe fn Difference(this: *const Self, rgb: *const RGBClass) -> i32 {
        let mut r: i32 = (((*this).Red as i32) - ((*rgb).Red as i32));
        if ((r) < (0)) {
            r = -r;
        }
        let mut g: i32 = (((*this).Green as i32) - ((*rgb).Green as i32));
        if ((g) < (0)) {
            g = -g;
        }
        let mut b: i32 = (((*this).Blue as i32) - ((*rgb).Blue as i32));
        if ((b) < (0)) {
            b = -b;
        }
        return ((((r) * (r)) + ((g) * (g))) + ((b) * (b)));
    }
}
impl RGBClass {
    pub unsafe fn to_HSVClass_3(this: *const Self) -> HSVClass {
        let mut hue: i32 = 0_i32;
        let mut saturation: i32 = 0_i32;
        let mut value: i32 = 0_i32;
        let mut red: i32 = (unsafe { RGBClass::Red_Component(this) });
        let mut green: i32 = (unsafe { RGBClass::Green_Component(this) });
        let mut blue: i32 = (unsafe { RGBClass::Blue_Component(this) });
        hue = 0;
        value = if ((red) > (green)) { red } else { green };
        if ((blue) > (value)) {
            value = blue;
        }
        let mut white: i32 = if ((red) < (green)) { red } else { green };
        if ((blue) < (white)) {
            white = blue;
        }
        saturation = 0;
        if (value != 0) {
            saturation = ((((value) - (white)) * (255)) / (value));
        }
        if ((saturation) != (0)) {
            let mut tmp: u32 = (((value) - (white)) as u32);
            let mut r1: u32 = ((((value) - (red)) * (255)) as u32).wrapping_div(tmp);
            let mut g1: u32 = ((((value) - (green)) * (255)) as u32).wrapping_div(tmp);
            let mut b1: u32 = ((((value) - (blue)) * (255)) as u32).wrapping_div(tmp);
            if ((value) == (red)) {
                if ((white) == (green)) {
                    tmp = (((5) * (256)) as u32).wrapping_add(b1);
                } else {
                    tmp = (((1) * (256)) as u32).wrapping_sub(g1);
                }
            } else {
                if ((value) == (green)) {
                    if ((white) == (blue)) {
                        tmp = (((1) * (256)) as u32).wrapping_add(r1);
                    } else {
                        tmp = (((3) * (256)) as u32).wrapping_sub(b1);
                    }
                } else {
                    if ((white) == (red)) {
                        tmp = (((3) * (256)) as u32).wrapping_add(g1);
                    } else {
                        tmp = (((5) * (256)) as u32).wrapping_sub(r1);
                    }
                }
            }
            hue = (((tmp).wrapping_div(6_u32)) as i32);
        }
        return ({
            let mut __v: HSVClass = <HSVClass>::zero_init();
            HSVClass::construct_1(&raw mut __v, (hue as u8), (saturation as u8), (value as u8));
            __v
        });
    }
}
impl RGBClass {
    pub unsafe fn Set(this: *const Self, mut color: i32) {
        (unsafe { RGBClass::Raw_Color_Prep((color as u8)) });
        (unsafe { RGBClass::Raw_Set(this) });
        assign_unsafe!(
            (*(&raw const (*(unsafe {
                PaletteClass::operator_index_4(
                    &raw const (*(*std::cell::LazyCell::force_mut(
                        &mut *&raw mut CurrentPalette_3,
                    ))),
                    (color as u32),
                )
            })))
                .cast_mut()) = (*this)
        );
    }
}
impl WeaklyEqualityComparableWithUnsafe for PaletteClass {
    unsafe fn not_equal(this: *const Self, palette: *const Self) -> bool {
        ((PaletteClass::operator_ne(this, palette)) != 0)
    }
    unsafe fn equal(this: *const Self, palette: *const Self) -> bool {
        ((PaletteClass::operator_eq(this, palette)) != 0)
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const CurrentPalette_3);
    std::cell::LazyCell::force(&*&raw const BlackColor_1);
}

extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
static mut PRECISION_0: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (16)) as u32) });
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
pub struct anon_2 {
    pub Fraction: u16,
    pub Whole: u16,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union anon_1 {
    pub Raw: u32,
    pub Composite: anon_2,
}
impl Default for anon_1 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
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
    Data: anon_1,
}
impl fixed {
    pub unsafe fn construct_2(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Data).write(<anon_1>::default());
        if ((denominator) == (0)) {
            (*this).Data.Raw = 0_u32;
        } else {
            (*this).Data.Raw = ((((numerator as u64).wrapping_mul(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64),
            ))
            .wrapping_div((denominator as u64))) as u32);
        }
    }
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Data).write(<anon_1>::default());
        (*this).Data.Composite.Fraction = 0_u16;
        (*this).Data.Composite.Whole = (value as u16);
    }
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Data.Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64)))
            as u32);
    }
    pub unsafe fn operator_sub_assign(this: *mut Self, rvalue: *const fixed) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_sub((*rvalue).Data.Raw);
        return &mut (*this);
    }
    pub unsafe fn operator_mul_assign(this: *mut Self, mut rvalue: i32) -> *mut fixed {
        (*this).Data.Raw = ((*this).Data.Raw).wrapping_mul((rvalue as u32));
        return &mut (*this);
    }
    pub unsafe fn operator_mul(this: *const Self, __return: *mut fixed, mut rvalue: i32) {
        {
            let mut __tmp_0: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_mul_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_0, &(*this));
                            &mut __tmp_0
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_sub(this: *const Self, __return: *mut fixed, rvalue: *const fixed) {
        {
            let mut __tmp_1: fixed = <fixed>::zero_init();
            ConstructFromUnsafe::construct_from(
                __return,
                &(*(unsafe {
                    fixed::operator_sub_assign(
                        &mut (*{
                            ConstructFromUnsafe::construct_from(&raw mut __tmp_1, &(*this));
                            &mut __tmp_1
                        }),
                        rvalue,
                    )
                })),
            )
        };
        return;
    }
    pub unsafe fn operator_ge(this: *const Self, rvalue: *const fixed) -> bool {
        return (((*this).Data.Raw) >= ((*rvalue).Data.Raw));
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(<anon_1>::default());
    }
}
impl CopyConstructibleUnsafe for fixed {
    unsafe fn copy_constructor(this: *mut Self, rvalue: *const fixed) {
        (&raw mut (*this).Data).write(<anon_1>::default());
        (*this).Data.Raw = (*rvalue).Data.Raw;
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
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct ProgressBarClass {
    X: i32,
    Y: i32,
    Width: i32,
    Height: i32,
    BarColor: i32,
    BackColor: i32,
    BorderColor: i32,
    CurrentValue: fixed,
    LastDisplayCurrent: fixed,
    IsDrawn: u32,
}
impl ProgressBarClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut width: i32,
        mut height: i32,
        mut forecolor: i32,
        mut backcolor: i32,
        mut bordercolor: i32,
    ) {
        (&raw mut (*this).X).write(x);
        (&raw mut (*this).Y).write(y);
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
        (&raw mut (*this).BarColor).write(forecolor);
        (&raw mut (*this).BackColor).write(backcolor);
        (&raw mut (*this).BorderColor).write(bordercolor);
        fixed::construct_1(&raw mut (*this).CurrentValue, 0);
        fixed::construct_1(&raw mut (*this).LastDisplayCurrent, 0);
        (&raw mut (*this).IsDrawn).write((false as u32));
    }
    unsafe fn Is_Outlined(this: *const Self) -> bool {
        return (((*this).BorderColor) != (0));
    }
}
impl ProgressBarClass {}
impl ProgressBarClass {
    unsafe fn Is_Horizontal(this: *const Self) -> bool {
        if (((*this).Width) > ((*this).Height)) {
            return (true);
        }
        return (false);
    }
}
impl ProgressBarClass {
    pub unsafe fn Update(this: *mut Self, value: *mut fixed) -> bool {
        assign_unsafe!((*this).CurrentValue = (*value));
        if (!((*this).IsDrawn != 0))
            || ({
                let mut __tmp_2: fixed = <fixed>::zero_init();
                (unsafe {
                    let mut _rvalue: fixed = <fixed>::zero_init();
                    fixed::construct_2(&raw mut _rvalue, 1, 10);
                    fixed::operator_ge(
                        &(*{
                            (unsafe {
                                fixed::operator_sub(
                                    &raw const (*value),
                                    &raw mut __tmp_2,
                                    &(*this).LastDisplayCurrent,
                                )
                            });
                            &mut __tmp_2
                        }),
                        &mut _rvalue,
                    )
                })
            })
        {
            (unsafe { ProgressBarClass::Redraw((this).cast_const()) });
            return (true);
        }
        return (false);
    }
}
impl ProgressBarClass {
    unsafe fn Outline(this: *const Self) {
        if (unsafe { ProgressBarClass::Is_Outlined(this) }) {
            (unsafe {
                let _sx: i32 = (*this).X;
                let _sy: i32 = (*this).Y;
                let _dx: i32 = (((*this).X) + ((*this).Width));
                let _dy: i32 = (*this).Y;
                let _color: u8 = ((*this).BorderColor as u8);
                GraphicViewPortClass::Draw_Line(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_3))),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    _color,
                )
            });
            (unsafe {
                let _sx: i32 = (*this).X;
                let _sy: i32 = (*this).Y;
                let _dx: i32 = (*this).X;
                let _dy: i32 = (((*this).Y) + ((*this).Height));
                let _color: u8 = ((*this).BorderColor as u8);
                GraphicViewPortClass::Draw_Line(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_3))),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    _color,
                )
            });
            (unsafe {
                let _sx: i32 = (*this).X;
                let _sy: i32 = (((*this).Y) + ((*this).Height));
                let _dx: i32 = (*this).X;
                let _dy: i32 = (((*this).Y) + ((*this).Height));
                let _color: u8 = ((*this).BorderColor as u8);
                GraphicViewPortClass::Draw_Line(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_3))),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    _color,
                )
            });
            (unsafe {
                let _sx: i32 = (((*this).X) + ((*this).Width));
                let _sy: i32 = (*this).Y;
                let _dx: i32 = (((*this).X) + ((*this).Width));
                let _dy: i32 = (((*this).Y) + ((*this).Height));
                let _color: u8 = ((*this).BorderColor as u8);
                GraphicViewPortClass::Draw_Line(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_3))),
                    _sx,
                    _sy,
                    _dx,
                    _dy,
                    _color,
                )
            });
        }
    }
}
impl ProgressBarClass {
    pub unsafe fn Redraw(this: *const Self) {
        (unsafe { Hide_Mouse_4() });
        (unsafe { ProgressBarClass::Outline(this) });
        let mut x: i32 = (*this).X;
        let mut y: i32 = (*this).Y;
        let mut w: i32 = (*this).Width;
        let mut h: i32 = (*this).Height;
        if (unsafe { ProgressBarClass::Is_Outlined(this) }) {
            x += 1;
            y += 1;
            w -= 2;
            h -= 2;
        }
        let mut size: i32 = if (unsafe { ProgressBarClass::Is_Horizontal(this) }) {
            w
        } else {
            h
        };
        let mut fill: i32 = {
            let mut __tmp_3: fixed = <fixed>::zero_init();
            ((unsafe {
                fixed::to_u32(
                    &(*{
                        (unsafe {
                            fixed::operator_mul(
                                &raw const (*this).CurrentValue,
                                &raw mut __tmp_3,
                                size,
                            )
                        });
                        &mut __tmp_3
                    }),
                )
            }) as i32)
        };
        if ((fill) > (0)) {
            if (unsafe { ProgressBarClass::Is_Horizontal(this) }) {
                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = y;
                    let _dx: i32 = ((x) + (fill));
                    let _dy: i32 = ((y) + (h));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_3))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((*this).BarColor as u8),
                    )
                });
            } else {
                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = ((y) + (fill));
                    let _dx: i32 = ((x) + (w));
                    let _dy: i32 = ((y) + (h));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_3))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((*this).BarColor as u8),
                    )
                });
            }
        }
        if (((w) - (fill)) > (0)) {
            if (unsafe { ProgressBarClass::Is_Horizontal(this) }) {
                (unsafe {
                    let _sx: i32 = ((x) + (fill));
                    let _sy: i32 = y;
                    let _dx: i32 = ((x) + (w));
                    let _dy: i32 = ((y) + (h));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_3))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((*this).BackColor as u8),
                    )
                });
            } else {
                (unsafe {
                    let _sx: i32 = x;
                    let _sy: i32 = y;
                    let _dx: i32 = ((x) + (w));
                    let _dy: i32 = (((y) + (fill)) - (1));
                    GraphicViewPortClass::Fill_Rect(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut LogicPage_3))),
                        _sx,
                        _sy,
                        _dx,
                        _dy,
                        ((*this).BackColor as u8),
                    )
                });
            }
        }
        (unsafe { Show_Mouse_5() });
        let mut me: *mut ProgressBarClass = (this as *mut ProgressBarClass);
        assign_unsafe!((*me).LastDisplayCurrent = (*this).CurrentValue);
        (*me).IsDrawn = (true as u32);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_0);
}

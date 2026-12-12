extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type MPHType = u8;
pub const MPHType_MPH_IMMOBILE: MPHType = 0;
pub const MPHType_MPH_VERY_SLOW: MPHType = 5;
pub const MPHType_MPH_KINDA_SLOW: MPHType = 6;
pub const MPHType_MPH_SLOW: MPHType = 8;
pub const MPHType_MPH_SLOW_ISH: MPHType = 10;
pub const MPHType_MPH_MEDIUM_SLOW: MPHType = 12;
pub const MPHType_MPH_MEDIUM: MPHType = 18;
pub const MPHType_MPH_MEDIUM_FAST: MPHType = 30;
pub const MPHType_MPH_MEDIUM_FASTER: MPHType = 35;
pub const MPHType_MPH_FAST: MPHType = 40;
pub const MPHType_MPH_ROCKET: MPHType = 60;
pub const MPHType_MPH_VERY_FAST: MPHType = 100;
pub const MPHType_MPH_LIGHT_SPEED: MPHType = 255;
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
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_into(u32, to_u32)]
pub struct fixed {
    Data: anon_1,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut numerator: i32, mut denominator: i32) {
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
    pub unsafe fn to_u32(this: *const Self) -> u32 {
        return (((((*this).Data.Raw as u64).wrapping_add(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) >> (1)) as u64),
        ))
        .wrapping_div(((*std::cell::LazyCell::force_mut(&mut *&raw mut PRECISION_0)) as u64)))
            as u32);
    }
}
impl DefaultConstructibleUnsafe for fixed {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Data).write(<anon_1>::default());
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
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
pub type ImpactType = u8;
pub const ImpactType_IMPACT_NONE: ImpactType = 0;
pub const ImpactType_IMPACT_NORMAL: ImpactType = 1;
pub const ImpactType_IMPACT_EDGE: ImpactType = 2;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct FlyClass {
    SpeedAccum: u32,
    SpeedAdd: MPHType,
}
impl FlyClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).SpeedAccum).write(0_u32);
        (&raw mut (*this).SpeedAdd).write(0_u8);
    }
    pub unsafe fn Get_Speed(this: *const Self) -> MPHType {
        return ((*this).SpeedAdd);
    }
}
impl DefaultConstructibleUnsafe for FlyClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).SpeedAccum).write(0_u32);
        (&raw mut (*this).SpeedAdd).write(MPHType_MPH_IMMOBILE);
    }
}
impl DestructibleUnsafe for FlyClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl FlyClass {
    pub unsafe fn Physics(this: *mut Self, coord: *mut u32, mut facing: u8) -> ImpactType {
        if (((*this).SpeedAdd as i32) != (MPHType_MPH_IMMOBILE as i32)) {
            let mut actual: i32 =
                (((((*this).SpeedAdd as i32) as u32).wrapping_add((*this).SpeedAccum)) as i32);
            let mut result: div_t = (unsafe { div_3(actual, ((256) / (24))) });
            (*this).SpeedAccum = (result.rem as u32);
            actual -= result.rem;
            let mut old: u32 = (*coord);
            if (result.quot != 0) {
                let mut newcoord: u32 = 0_u32;
                newcoord = (unsafe { Coord_Move_4((*coord), facing, (actual as u16)) });
                if ((newcoord) == (*coord)) {
                    return (ImpactType_IMPACT_NONE);
                }
                (*coord) = newcoord;
                if (((newcoord as i64) & (4026531840_i64)) != 0) {
                    (*coord) = old;
                    return (ImpactType_IMPACT_EDGE);
                }
                return (ImpactType_IMPACT_NORMAL);
            }
        }
        return (ImpactType_IMPACT_NONE);
    }
}
impl FlyClass {
    pub unsafe fn Fly_Speed(this: *mut Self, mut speed: i32, mut maximum: MPHType) {
        {
            let mut __tmp_0: fixed = <fixed>::zero_init();
            (*this).SpeedAdd = (((maximum as u32).wrapping_mul(
                (unsafe {
                    fixed::to_u32(
                        &(*{
                            fixed::construct_1(&raw mut __tmp_0, speed, 256);
                            &mut __tmp_0
                        }),
                    )
                }),
            )) as MPHType)
        };
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const PRECISION_0);
}

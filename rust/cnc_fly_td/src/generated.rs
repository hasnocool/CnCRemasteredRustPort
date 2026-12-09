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
pub type ImpactType = u8;
pub const ImpactType_IMPACT_NONE: ImpactType = 0;
pub const ImpactType_IMPACT_NORMAL: ImpactType = 1;
pub const ImpactType_IMPACT_EDGE: ImpactType = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FlyClass {
    pub SpeedAccum: u32,
    pub SpeedAdd: MPHType,
}
/// `div`, the shipped division.
///
/// The unit divides the accumulated leptons by the number of pixels in a
/// cell, and the shipped code reaches `div` from `<cstdlib>`. The translator
/// emitted the call and not the body, because the declaration is the standard
/// library's. This is the shipped semantics spelled out: the quotient is the
/// integer part and the remainder carries the numerator's sign, which is what
/// C's `div` is defined to do -- and what a Rust `/` and `%` already do for
/// these operands.
#[derive(Copy, Clone, Default)]
pub struct div_t {
    /// The integer part.
    pub quot: i32,
    /// The remainder, with the numerator's sign.
    pub rem: i32,
}

#[inline]
pub unsafe fn div_0(numer: i32, denom: i32) -> div_t {
    let mut out: div_t = div_t { quot: 0, rem: 0 };
    out.quot = numer.wrapping_div(denom);
    out.rem = numer.wrapping_rem(denom);
    out
}

impl FlyClass {
pub unsafe fn Get_Speed(this: *const Self) -> MPHType {
        return ((*this).SpeedAdd);
    }
pub unsafe fn Physics(this: *mut Self, coord: *mut u32, mut facing: u8) -> ImpactType {
        if (((*this).SpeedAdd as i32) != (MPHType_MPH_IMMOBILE as i32)) {
            let mut actual: i32 =
                (((((*this).SpeedAdd as i32) as u32).wrapping_add((*this).SpeedAccum)) as i32);
            let mut result: div_t = (unsafe { div_0(actual, ((256) / (24))) });
            (*this).SpeedAccum = (result.rem as u32);
            actual -= result.rem;
            let mut old: u32 = (*coord);
            if (result.quot != 0) {
                let mut newcoord: u32 = 0_u32;
                newcoord = (unsafe { Coord_Move_1((*coord), facing, (actual as u16)) });
                if ((newcoord) == (*coord)) {
                    return (ImpactType_IMPACT_NONE);
                }
                (*coord) = newcoord;
                if (((newcoord) & (3221274624_u32)) != 0) {
                    (*coord) = old;
                    return (ImpactType_IMPACT_EDGE);
                }
                return (ImpactType_IMPACT_NORMAL);
            }
        }
        return (ImpactType_IMPACT_NONE);
    }
pub unsafe fn Fly_Speed(this: *mut Self, mut speed: i32, mut maximum: MPHType) {
        (*this).SpeedAdd =
            ((unsafe { Fixed_To_Cardinal_2(((maximum as i32) as u32), (speed as u32)) })
                as MPHType);
    }
}
impl Default for FlyClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FlyClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}

pub unsafe fn Coord_Move_1(mut start: u32, mut facing: u8, mut distance: u16) -> u32 {
    return ((unsafe { cnc_coord::coord_move(start, facing as cnc_coord::DirType, distance) }) as u32);
}
pub unsafe fn Fixed_To_Cardinal_2(mut base: u32, mut fixed: u32) -> u32 {
    let mut product: u32 = (base).wrapping_mul(fixed);
    product = (product).wrapping_add((128_u32 as u32));
    if (((product) & (4278190080_u32)) != 0) {
        return 65535_u32;
    }
    return ((product) >> (8));
}
pub unsafe fn __cpp2rust_init_globals() {}

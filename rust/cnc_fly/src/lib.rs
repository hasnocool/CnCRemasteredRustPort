//! `FlyClass` — `REDALERT/FLY.CPP`, translated.
//!
//! A flying object moves by accumulating leptons and, once a whole pixel's
//! worth has accumulated, moving the coordinate. The accumulator is what makes
//! the motion sub-pixel: a speed of 5 leptons a frame takes
//! `PIXEL_LEPTON_W` frames to move one pixel, and the fraction carries over.
//!
//! `Physics` is the whole of the unit, and its three outcomes are the whole of
//! the game's movement:
//!
//! * `IMPACT_NONE` — the object did not move at least a pixel, or is immobile.
//! * `IMPACT_NORMAL` — it moved, and stayed on the map.
//! * `IMPACT_EDGE` — it moved off the edge, and the coordinate is **put back**
//!   to where it was. The caller learns about the edge by finding the object
//!   unmoved, which is the detail that makes the edge case testable.
//!
//! `Fly_Speed` is the throttle: `speed` is a 0-to-255 setting and `maximum` is
//! the unit's ceiling, and the per-frame add is `maximum * fixed(speed, 256)` —
//! the shipped fixed-point arithmetic, carried here in full.
//!
//! **This unit was recorded as blocked by MSVC inline assembly**, and the wall
//! was misdiagnosed. `Physics` reaches `Coord_Move`, which reaches `calcx` and
//! `calcy`, and those two are the shipped instruction sequence — every step a
//! 16-bit integer operation with a 16-bit truncation — which is a pure integer
//! expression, re-spelled in `cnc_coord`'s extraction and verified against the
//! real instructions over **67,708,864** parameter pairs. The call routes onto
//! `cnc_coord` here, so the body exists exactly once.
//!
//! The detail that made the assembly look un-portable rather than merely ugly:
//! `cwd` writes **DX only** — AX is unchanged — and EAX's upper half is the zero
//! `movzx` put there, so `calcx` answers with the **zero extended** 16 bits.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;
/// The shipped facing, which `DEFINES.H` spells through `FUNCTION.H`.
pub type DirType = cnc_coord::DirType;
/// The shipped facings, which the game compares with `==`.
pub use cnc_coord::{DIR_E, DIR_MAX, DIR_MIN, DIR_N, DIR_NE, DIR_NW, DIR_S, DIR_SE, DIR_SW, DIR_W};

/// The three outcomes of a frame of movement, spelled as `FLY.H` does.
pub mod impact {
    use super::generated::*;
    /// No movement of significance occurred.
    pub const NONE: ImpactType = ImpactType_IMPACT_NONE;
    /// Some (non-eventful) movement occurred.
    pub const NORMAL: ImpactType = ImpactType_IMPACT_NORMAL;
    /// The edge of the world was reached, and the coordinate is put back.
    pub const EDGE: ImpactType = ImpactType_IMPACT_EDGE;
}

/// The speeds `DEFINES.H` carries, spelled as their macros.
pub use generated::{
    MPHType_MPH_FAST as MPH_FAST, MPHType_MPH_IMMOBILE as MPH_IMMOBILE,
    MPHType_MPH_KINDA_SLOW as MPH_KINDA_SLOW, MPHType_MPH_LIGHT_SPEED as MPH_LIGHT_SPEED,
    MPHType_MPH_MEDIUM as MPH_MEDIUM, MPHType_MPH_MEDIUM_FAST as MPH_MEDIUM_FAST,
    MPHType_MPH_MEDIUM_FASTER as MPH_MEDIUM_FASTER, MPHType_MPH_MEDIUM_SLOW as MPH_MEDIUM_SLOW,
    MPHType_MPH_ROCKET as MPH_ROCKET, MPHType_MPH_SLOW as MPH_SLOW,
    MPHType_MPH_SLOW_ISH as MPH_SLOW_ISH, MPHType_MPH_VERY_FAST as MPH_VERY_FAST,
    MPHType_MPH_VERY_SLOW as MPH_VERY_SLOW,
};

/// A moving object: a lepton accumulator and a per-frame add.
#[derive(Clone)]
pub struct Fly {
    inner: FlyClass,
}

/// A pixel is that many leptons — `DISPLAY.H`'s `PIXEL_LEPTON_W`.
pub const PIXEL_LEPTON_W: i32 = 256;

impl Fly {
    /// A brand-new fly, immobile and with nothing accumulated.
    pub fn new() -> Self {
        let mut f = Fly {
            inner: unsafe { std::mem::zeroed() },
        };
        // The shipped default constructor: the accumulator is zero and the
        // per-frame add is the immobile zero, which is what makes a new fly not
        // move until something sets its speed.
        unsafe {
            let noinit = NoInitClass {};
            FlyClass::construct_1(&raw mut f.inner, &raw const noinit);
        }
        f
    }

    /// The current per-frame add, which is what the object's speed is.
    pub fn get_speed(&self) -> MPHType {
        unsafe { FlyClass::Get_Speed(&raw const self.inner) }
    }

    /// The fraction of a pixel accumulated, which carries between frames.
    pub fn speed_accum(&self) -> u32 {
        self.inner.SpeedAccum
    }

    /// Set the throttle: `speed` is a 0-to-255 setting and `maximum` is the
    /// unit's ceiling.
    ///
    /// The shipped arithmetic is `maximum * fixed(speed, 256)` at the shipped
    /// 16-bit fraction, then a conversion back to an integer that rounds. Both
    /// halves are carried here, because the rounding is where a different
    /// spelling would change the answer.
    pub fn fly_speed(&mut self, speed: i32, maximum: MPHType) {
        unsafe { FlyClass::Fly_Speed(&raw mut self.inner, speed, maximum) }
    }

    /// Run one frame of movement, and say what happened.
    ///
    /// This is the whole of `Physics`: the accumulator is advanced by the
    /// per-frame add, a whole pixel's worth is extracted, and the coordinate is
    /// moved — unless the move takes it off the edge, in which case the
    /// coordinate is put back.
    pub fn physics(&mut self, coord: &mut u32, facing: DirType) -> ImpactType {
        let mut c = *coord;
        let out = unsafe { FlyClass::Physics(&raw mut self.inner, &raw mut c, facing as u8) };
        *coord = c;
        out
    }
}

impl Default for Fly {
    fn default() -> Self {
        Self::new()
    }
}

/// `div`, the shipped division.
///
/// The unit divides the accumulated leptons by the number of pixels in a cell,
/// and the shipped code reaches `div` from `<cstdlib>`.
pub fn div(numer: i32, denom: i32) -> div_t {
    unsafe { generated::div_3(numer, denom) }
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

/// `div`, the shipped division, handed back through the caller's storage so
/// both halves of the test see the same quotient and remainder.
#[no_mangle]
pub unsafe extern "C" fn cnc_fly_div(numer: i32, denom: i32, quot: *mut i32, rem: *mut i32) {
    let r = div(numer, denom);
    *quot = r.quot;
    *rem = r.rem;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_fly_make_fly() -> *mut Fly {
    Box::into_raw(Box::new(Fly::new()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_fly_free_fly(f: *mut Fly) {
    if !f.is_null() {
        drop(Box::from_raw(f));
    }
}

/// The per-frame add, which is the object's speed.
#[no_mangle]
pub unsafe extern "C" fn cnc_fly_get_speed(f: *const Fly) -> i32 {
    (*f).get_speed() as i32
}

/// The fraction of a pixel accumulated.
#[no_mangle]
pub unsafe extern "C" fn cnc_fly_speed_accum(f: *const Fly) -> i32 {
    (*f).speed_accum() as i32
}

/// Set the throttle.
#[no_mangle]
pub unsafe extern "C" fn cnc_fly_fly_speed(f: *mut Fly, speed: i32, maximum: i32) {
    (*f).fly_speed(speed, maximum as MPHType)
}

/// Run one frame of movement, and answer with the coordinate it landed on plus
/// the outcome — so a caller can test the edge case, which is the coordinate
/// being put back.
#[no_mangle]
pub unsafe extern "C" fn cnc_fly_physics(f: *mut Fly, coord: *mut u32, facing: i32) -> i32 {
    let outcome = (*f).physics(&mut *coord, facing as DirType);
    outcome as i32
}

#[test]
fn the_crate_is_wired() {
    let mut f = Fly::new();
    assert_eq!(f.get_speed(), MPH_IMMOBILE, "a new fly is immobile");
    assert_eq!(f.speed_accum(), 0, "and has accumulated nothing");
    // An immobile fly does not move.
    let mut coord = cnc_coord::coord(100, 100);
    assert_eq!(f.physics(&mut coord, DIR_E) as i32, impact::NONE as i32);
    assert_eq!(coord, cnc_coord::coord(100, 100), "and did not move");
}

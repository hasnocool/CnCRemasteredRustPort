//! `FlyClass` -- `TIBERIANDAWN/FLY.CPP`, translated.
//!
//! A flying object moves by accumulating leptons and, once a whole pixel's worth
//! has accumulated, moving the coordinate. The accumulator is what makes the
//! motion sub-pixel: the fraction left over after the pixel is extracted carries
//! into the next frame.
//!
//! `Physics` is the whole of the unit, and its three outcomes are the whole of
//! the game's movement:
//!
//! * `IMPACT_NONE` -- the object did not move at least a pixel, or is immobile.
//! * `IMPACT_NORMAL` -- it moved, and stayed on the map.
//! * `IMPACT_EDGE` -- it moved off the edge, and the coordinate is **put back**
//!   to where it was. The caller learns about the edge by finding the object
//!   unmoved, which is the detail that makes the edge case testable.
//!
//! This is the **Tiberian Dawn twin** of `cnc_fly`, and the plan's hazard is
//! exactly right: the two sources look alike and are not alike.
//!
//! * `Fly_Speed` in Tiberian Dawn is
//!   `Fixed_To_Cardinal((int)maximum, speed)` -- proportional,
//!   `(maximum * speed + 0x80) >> 8`, with the shipped `0xFF000000` clamp.
//!   Red Alert uses `maximum * fixed(speed, 256)`, which quantizes to whole
//!   ceilings: at setting 128 RA gives the whole ceiling, TD gives half. The
//!   RA quirk must **not** be carried here.
//! * The edge test masks the new coordinate with the literal `0xC000C000L` --
//!   the top two bits of each 16-bit component. Red Alert reaches
//!   `HIGH_COORD_MASK` (`0x80008000` in the shipped `DEFINES.H`), a different
//!   bit set, so a coordinate that is an edge in one game is not in the other.
//! * `PIXEL_LEPTON_W` is `ICON_LEPTON_W / ICON_PIXEL_W` = `256 / 24`, an integer
//!   division that truncates to **10**. It is not 256.
//!
//! `Physics` reaches `Coord_Move`, which belongs to `COORD.CPP`. That unit is
//! already migrated as `cnc_coord` -- including `calcx`/`calcy`, the shipped
//! 16-bit instruction sequence -- so this crate **depends on it and routes the
//! call there** rather than duplicating the arithmetic. This is the first
//! cross-crate twin: the Tiberian Dawn and Red Alert `Move_Point` bodies were
//! compared and are identical modulo comments, so the same mover serves both.
//!
//! `Fixed_To_Cardinal` belongs to `MiscAsm.cpp`, whose shipped body is 32-bit
//! MSVC inline assembly. It is spelled statement for statement in the extraction
//! (`cpp/extracted/fly_td/flystub.cpp`) and translated from there; there is no
//! shipped C body to prove it against, so both halves of the differential use
//! the same spelling, and the deviation is recorded in the evidence.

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

/// The shipped facing type. `DEFINES.H` spells it `unsigned char`; the route
/// through `cnc_coord` carries it as that crate's `DirType`, so the boundary
/// casts to the byte the generated code takes.
pub type DirType = cnc_coord::DirType;
/// The compass facings, which are the same values in both games.
pub use cnc_coord::{DIR_E, DIR_N, DIR_NE, DIR_NW, DIR_S, DIR_SE, DIR_SW, DIR_W};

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

/// The speeds `DEFINES.H` carries, spelled as their enumerators.
pub use generated::{
    MPHType_MPH_FAST as MPH_FAST, MPHType_MPH_IMMOBILE as MPH_IMMOBILE,
    MPHType_MPH_KINDA_SLOW as MPH_KINDA_SLOW, MPHType_MPH_LIGHT_SPEED as MPH_LIGHT_SPEED,
    MPHType_MPH_MEDIUM as MPH_MEDIUM, MPHType_MPH_MEDIUM_FAST as MPH_MEDIUM_FAST,
    MPHType_MPH_MEDIUM_FASTER as MPH_MEDIUM_FASTER, MPHType_MPH_MEDIUM_SLOW as MPH_MEDIUM_SLOW,
    MPHType_MPH_ROCKET as MPH_ROCKET, MPHType_MPH_SLOW as MPH_SLOW,
    MPHType_MPH_SLOW_ISH as MPH_SLOW_ISH, MPHType_MPH_VERY_FAST as MPH_VERY_FAST,
    MPHType_MPH_VERY_SLOW as MPH_VERY_SLOW,
};

/// A pixel is that many leptons -- `DISPLAY.H`'s `PIXEL_LEPTON_W`.
///
/// The macro is `(ICON_LEPTON_W / ICON_PIXEL_W)` = `256 / 24`, so it truncates to
/// 10. The Red Alert crate's wrapper spells 256 in one place; that is not this
/// shipped value and is deliberately not carried here.
pub const PIXEL_LEPTON_W: i32 = 256 / 24;

/// A moving object: a lepton accumulator and a per-frame add.
#[derive(Clone)]
pub struct Fly {
    raw: FlyClass,
}

impl Fly {
    /// A brand-new fly, immobile and with nothing accumulated.
    ///
    /// The shipped default constructor is `SpeedAdd = MPH_IMMOBILE;
    /// SpeedAccum = 0;`, which is all-zero here.
    pub fn new() -> Self {
        let mut raw: FlyClass = unsafe { std::mem::zeroed() };
        raw.SpeedAccum = 0;
        raw.SpeedAdd = MPH_IMMOBILE;
        Self { raw }
    }

    /// The current per-frame add, which is what the object's speed is.
    pub fn get_speed(&self) -> MPHType {
        unsafe { FlyClass::Get_Speed(&raw const self.raw) }
    }

    /// The fraction of a pixel accumulated, which carries between frames.
    pub fn speed_accum(&self) -> u32 {
        self.raw.SpeedAccum
    }

    /// Set the throttle: `speed` is the shipped 0-to-255 setting and `maximum`
    /// is the unit's ceiling.
    ///
    /// The shipped arithmetic is `Fixed_To_Cardinal((int)maximum, speed)`, which
    /// is `(maximum * speed + 0x80) >> 8` with the clamp. Unlike Red Alert's
    /// `fixed(speed, 256)`, this is proportional: setting 128 is half the
    /// ceiling, not the whole one.
    pub fn fly_speed(&mut self, speed: i32, maximum: MPHType) {
        unsafe { FlyClass::Fly_Speed(&raw mut self.raw, speed, maximum) }
    }

    /// Run one frame of movement, and say what happened.
    ///
    /// This is the whole of `Physics`: the accumulator is advanced by the
    /// per-frame add, a whole pixel's worth is extracted, and the coordinate is
    /// moved -- unless the move sets the shipped `0xC000C000` edge bits, in which
    /// case the coordinate is put back.
    pub fn physics(&mut self, coord: &mut u32, facing: DirType) -> ImpactType {
        unsafe { FlyClass::Physics(&raw mut self.raw, coord, facing as u8) }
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
    unsafe { generated::div_0(numer, denom) }
}

/// `Fixed_To_Cardinal`, the shipped Tiberian Dawn throttle.
///
/// Spelled from `MiscAsm.cpp`'s assembly: `(base * fixed + 0x80) >> 8`, with
/// `0xFFFF` when the `0xFF000000` clamp fires. Red Alert's `fixed(speed, 256)`
/// is a different function and is not this one.
pub fn fixed_to_cardinal(base: u32, fixed: u32) -> u32 {
    unsafe { generated::Fixed_To_Cardinal_2(base, fixed) }
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

/// `div`, the shipped division, handed back through the caller's storage so both
/// halves of the test see the same quotient and remainder.
#[no_mangle]
pub unsafe extern "C" fn cnc_fly_td_div(numer: i32, denom: i32, quot: *mut i32, rem: *mut i32) {
    let r = div(numer, denom);
    *quot = r.quot;
    *rem = r.rem;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_fly_td_make_fly() -> *mut Fly {
    Box::into_raw(Box::new(Fly::new()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_fly_td_free_fly(f: *mut Fly) {
    if !f.is_null() {
        drop(Box::from_raw(f));
    }
}

/// The per-frame add, which is the object's speed.
#[no_mangle]
pub unsafe extern "C" fn cnc_fly_td_get_speed(f: *const Fly) -> i32 {
    (*f).get_speed() as i32
}

/// The fraction of a pixel accumulated.
#[no_mangle]
pub unsafe extern "C" fn cnc_fly_td_speed_accum(f: *const Fly) -> i32 {
    (*f).speed_accum() as i32
}

/// Set the throttle.
#[no_mangle]
pub unsafe extern "C" fn cnc_fly_td_fly_speed(f: *mut Fly, speed: i32, maximum: i32) {
    (*f).fly_speed(speed, maximum as MPHType)
}

/// Run one frame of movement, and answer with the coordinate it landed on plus
/// the outcome -- so a caller can test the edge case, which is the coordinate
/// being put back.
#[no_mangle]
pub unsafe extern "C" fn cnc_fly_td_physics(f: *mut Fly, coord: *mut u32, facing: i32) -> i32 {
    (*f).physics(&mut *coord, facing as DirType) as i32
}

/// `Fixed_To_Cardinal`, for the differential's helper check.
#[no_mangle]
pub extern "C" fn cnc_fly_td_fixed_to_cardinal(base: u32, fixed: u32) -> u32 {
    fixed_to_cardinal(base, fixed)
}

#[test]
fn the_crate_is_wired() {
    let mut f = Fly::new();
    assert_eq!(f.get_speed(), MPH_IMMOBILE, "a new fly is immobile");
    assert_eq!(f.speed_accum(), 0, "and has accumulated nothing");
    let mut coord = cnc_coord::coord(100, 100);
    assert_eq!(f.physics(&mut coord, DIR_E) as i32, impact::NONE as i32);
    assert_eq!(coord, cnc_coord::coord(100, 100), "and did not move");
}

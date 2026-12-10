//! `Desired_Facing8` and `Desired_Facing256` from `REDALERT/FACE.CPP` /
//! `FACE.H`.
//!
//! The seventh `function.h`-blocked unit this repository migrates, and the one
//! with the smallest pre-pass: **the umbrella contributes nothing, so it is
//! simply dropped.** Measured — after `clang++ -E -DTRUE_FALSE_DEFINED` over the
//! shipped file the unit is 67 live lines whose only external names are `DirType`
//! and the four arithmetic operators, and both are declared in `FACE.H`, the
//! module's own header. The live code compiles against `FACE.H` alone. There is
//! no stub, because there is nothing to stub.
//!
//! The unit itself is real geometry: two functions that compute a facing from two
//! points, at eight directions and at 256.
//!
//! * `Desired_Facing8` takes the absolute differences, finds the larger axis,
//!   and if the smaller is more than half the larger it adds a sixteenth turn —
//!   which rounds the diagonal to the nearest compass point. The sign bits are
//!   accumulated into `index` with `|= 0x00C0` and `^= 0x0040`, and the result
//!   is a `DirType`.
//! * `Desired_Facing256` divides the quadrant into thirty-seconds
//!   (`frac = smaller * 32 / bigger`), then mirrors them about the diagonal so
//!   that the eight octants each cover the same range — and returns `0xFF` when
//!   the two points coincide, which is the one input with no facing.
//!
//! Both are pure integer arithmetic over `DirType`, an `unsigned char` whose
//! eight named values are `k << 5` — the same spelling `FACE.H` and `cnc_facing`'s
//! `facingstub.h` carry.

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
    use crate::postfix::*;
    include!("generated.rs");
}

/// `DirType`, `FACE.H`'s: an `unsigned char` facing.
pub use generated::DirType;
/// East.
pub use generated::DirType_DIR_E as DIR_E;
/// The largest facing.
pub use generated::DirType_DIR_MAX as DIR_MAX;
/// The smallest facing.
pub use generated::DirType_DIR_MIN as DIR_MIN;
/// North.
pub use generated::DirType_DIR_N as DIR_N;
/// North-east.
pub use generated::DirType_DIR_NE as DIR_NE;
/// North-west.
pub use generated::DirType_DIR_NW as DIR_NW;
/// South.
pub use generated::DirType_DIR_S as DIR_S;
/// South-east.
pub use generated::DirType_DIR_SE as DIR_SE;
/// South-west.
pub use generated::DirType_DIR_SW as DIR_SW;
/// West.
pub use generated::DirType_DIR_W as DIR_W;

/// `Desired_Facing8(x1, y1, x2, y2)`: the eight compass facings.
///
/// The sign of each difference selects an octant, and the ratio of the two
/// differences decides whether the diagonal counts as a half-point of the larger
/// axis — which is the rounding.
pub fn desired_facing8(x1: i32, y1: i32, x2: i32, y2: i32) -> u8 {
    unsafe { generated::Desired_Facing8_4(x1, y1, x2, y2) }
}

/// `Desired_Facing256(srcx, srcy, dstx, dsty)`: the 256 facings.
///
/// Each octant covers thirty-two values, mirrored about the diagonal so the
/// whole circle is even. Two points that coincide have no facing, and the shipped
/// function says so with `0xFF`.
pub fn desired_facing256(srcx: i32, srcy: i32, dstx: i32, dsty: i32) -> u8 {
    unsafe { generated::Desired_Facing256_5(srcx, srcy, dstx, dsty) }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `Desired_Facing8`.
///
/// The return is widened to `i32` rather than left as the `u8` the shipped
/// function returns. That is a real ABI fix, not a tidying: an `extern "C"`
/// function returning `u8` places it in `AL` and leaves the upper bits of `EAX`
/// unguaranteed, and the differential harness reads it as `int` — so a
/// coincident-pair facing, which the shipped function truncates to 0, was
/// reaching the harness as 256. The harness caught it, which is what the grid
/// sweep is for.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_face_desired_facing8(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    desired_facing8(x1, y1, x2, y2) as i32
}

/// `Desired_Facing256`, widened for the same reason.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_face_desired_facing256(
    srcx: i32,
    srcy: i32,
    dstx: i32,
    dsty: i32,
) -> i32 {
    desired_facing256(srcx, srcy, dstx, dsty) as i32
}

/// The `DirType` values, so the harness can check both sides agree on them
/// before comparing any facing.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_face_dir(i: i32) -> i32 {
    match i {
        0 => DIR_MIN as i32,
        1 => DIR_N as i32,
        2 => DIR_NE as i32,
        3 => DIR_E as i32,
        4 => DIR_SE as i32,
        5 => DIR_S as i32,
        6 => DIR_SW as i32,
        7 => DIR_W as i32,
        8 => DIR_NW as i32,
        9 => DIR_MAX as i32,
        _ => -1,
    }
}

//! The coordinate system — `TIBERIANDAWN/COORD.CPP`, translated.
//!
//! The map is a grid of cells, each 256 leptons square, and everything the game
//! moves lives at lepton resolution. This module is the arithmetic between the
//! two worlds, plus the list of cell offsets an object overlaps:
//!
//! * `coord` / `coord_x` / `coord_y` pack and unpack a coordinate; the
//!   `Coord_XLepton`/`Coord_YLepton` accessors read the sub-cell leptons.
//! * `fixed_to_cardinal` is `COORDA.ASM`'s 32-bit multiply, rounding and
//!   overflow-to-`0xFFFF`.
//! * `coord_spillage_list` builds the offsets an object of a given pixel size
//!   covers, in the move table, the hand-built list, or the 5x5 gigundo table.
//! * `coord_move` moves a coordinate by a facing and a distance,
//!   `coord_scatter` moves it by a (deterministic, in the stub) random one,
//!   `move_point` moves a pixel point by a facing.
//! * `calcx` / `calcy` are the shipped instruction sequence re-spelled.
//!
//! **This is the Tiberian Dawn twin, and its constants are the hazard.** The
//! Red Alert crate (`cnc_coord`) is the same algebra over a 128x128 map; this
//! source's map is **64x64**, so `MAP_CELL_W`/`MAP_CELL_H` are 64 and every
//! spillage offset is half the Red Alert answer. `DIR_MAX` is 254, not 255. A
//! constant carried over from the Red Alert crate still compiles and still
//! returns a plausible-looking list, and it is the wrong cell offset — which is
//! why `tools/patch_coord_td_output.py` asserts every value and fails naming
//! the constant that disagrees.
//!
//! The second hazard is the two `__asm` functions. They are a pure integer
//! expression — `movzx`/`imul`/`shl`/`rcl`/`mov al,ah`/`mov ah,dl`/`cwd` — with
//! a 16-bit truncation. The detail that makes the re-spelling non-obvious:
//! `cwd` writes **DX only**, so the answer the caller receives is the **zero
//! extended** 16-bit value, not a sign-extended one. `calcx(-126, 1)` is
//! `65284`, not `-252`; the differential harness pins it against the real
//! instructions.
//!
//! The closure that used to come from the umbrella `function.h` is in
//! `cpp/extracted/coord_td/coordstub.h`: the packed `COORDINATE`/`CELL` types,
//! the map and icon spellings, the `DirType`/`FacingType` enums, the inline
//! accessors, `Fixed_To_Cardinal`, `MIN`, `Random_Pick` and the `Pixel2Lepton`
//! table. Measured, no class reaches a live line — unlike the Red Alert twin,
//! there are no composite unions, `Rect` or `TargetClass` here.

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

/// `DEFINES.H`'s packed types: a coordinate is a pair of 16-bit leptons and a
/// cell a pair of 7-bit offsets, both pinned to the Win32 widths.
pub type COORDINATE = u32;
pub type CELL = i16;

/// `DEFINES.H`'s facings, re-exported under the shipped `DIR_*` spellings. The
/// translator keeps the enumerators as `DirType_DIR_*`; these are the names the
/// rest of the game compares with `==`.
pub const DIR_MIN: DirType = DirType_DIR_MIN;
pub const DIR_N: DirType = DirType_DIR_N;
pub const DIR_NE: DirType = DirType_DIR_NE;
pub const DIR_E: DirType = DirType_DIR_E;
pub const DIR_SE: DirType = DirType_DIR_SE;
pub const DIR_S: DirType = DirType_DIR_S;
pub const DIR_SW: DirType = DirType_DIR_SW;
pub const DIR_SW_X1: DirType = DirType_DIR_SW_X1;
pub const DIR_SW_X2: DirType = DirType_DIR_SW_X2;
pub const DIR_W: DirType = DirType_DIR_W;
pub const DIR_NW: DirType = DirType_DIR_NW;
pub const DIR_MAX: DirType = DirType_DIR_MAX;

/// `DEFINES.H`'s map controls — the Tiberian Dawn values, 64x64.
pub const MAP_CELL_W: i32 = 64;
pub const MAP_CELL_H: i32 = 64;
pub const MAP_CELL_TOTAL: i32 = MAP_CELL_W * MAP_CELL_H;
/// `DEFINES.H`'s number that ends a spillage list.
pub const REFRESH_EOL: i16 = 32767;
/// `DISPLAY.H`'s icon dimensions: a cell is 24 pixels, which is 256 leptons.
pub const ICON_PIXEL_W: i32 = 24;
pub const ICON_PIXEL_H: i32 = 24;
pub const ICON_LEPTON_W: i32 = 256;
pub const ICON_LEPTON_H: i32 = 256;
/// `DEFINES.H`'s `FACING_COUNT`, which sizes the move table.
pub const FACING_COUNT: i32 = 8;

/// Pack a coordinate from two 16-bit components, the way `XY_Coord` does.
pub fn coord(x: i32, y: i32) -> COORDINATE {
    unsafe { XY_Coord_0(x, y) }
}

/// The X component of a coordinate, sign-read as the shipped `short`.
pub fn coord_x(c: COORDINATE) -> i32 {
    unsafe { Coord_X_1(c) }
}

/// The Y component of a coordinate, sign-read as the shipped `short`.
pub fn coord_y(c: COORDINATE) -> i32 {
    unsafe { Coord_Y_2(c) }
}

/// The X lepton-within-cell byte of a coordinate.
pub fn coord_x_lepton(c: COORDINATE) -> i16 {
    unsafe { Coord_XLepton_3(c) }
}

/// The Y lepton-within-cell byte of a coordinate.
pub fn coord_y_lepton(c: COORDINATE) -> i16 {
    unsafe { Coord_YLepton_4(c) }
}

/// Snap a coordinate to the centre of its cell, the way the map does.
pub fn coord_snap(c: COORDINATE) -> COORDINATE {
    unsafe { Coord_Snap_5(c) }
}

/// `COORDA.ASM`'s `Fixed_To_Cardinal`: `(base * fixed + 0x80) >> 8`, or
/// `0xFFFF` when the product's high byte is set.
pub fn fixed_to_cardinal(base: u32, fixed: u32) -> u32 {
    unsafe { Fixed_To_Cardinal_6(base, fixed) }
}

/// `calcx`, the shipped instruction sequence re-spelled.
///
/// The result is the **zero extended** 16-bit answer: `cwd` writes DX only and
/// AX — with the upper half `movzx` zeroed — is unchanged.
pub fn calcx(param1: i16, distance: i16) -> i32 {
    unsafe { calcx_17(param1, distance) }
}

/// `calcy`, the same sequence with the shipped trailing `neg eax`.
pub fn calcy(param1: i16, distance: i16) -> i32 {
    unsafe { calcy_18(param1, distance) }
}

/// Move a pixel point by a facing and a distance. The two shorts are the shipped
/// references, written in place.
pub fn move_point(x: &mut i16, y: &mut i16, facing: DirType, distance: u16) {
    unsafe { Move_Point_15(x, y, facing, distance) }
}

/// Move a coordinate by a facing and a distance.
pub fn coord_move(start: COORDINATE, facing: DirType, distance: u16) -> COORDINATE {
    unsafe { Coord_Move_14(start, facing, distance) }
}

/// Scatter a coordinate by a random direction and a fixed distance. The stub's
/// `Random_Pick` answers `DIR_N`, so this is deterministic and measurable.
pub fn coord_scatter(c: COORDINATE, distance: u32, lock: bool) -> COORDINATE {
    unsafe { Coord_Scatter_16(c, distance, lock) }
}

/// The spillage list for a coordinate and an object size, terminator included.
///
/// The shipped function answers with a pointer into a static buffer; this
/// wrapper copies the list up to and including `REFRESH_EOL`, so a caller that
/// walks until it sees the marker behaves the same on both sides.
pub fn coord_spillage_list(c: COORDINATE, maxsize: i32) -> Vec<i16> {
    let mut list = Vec::new();
    let p = unsafe { Coord_Spillage_List_9(c, maxsize) };
    if p.is_null() {
        return list;
    }
    for i in 0..64isize {
        let value = unsafe { *p.offset(i) };
        list.push(value);
        if value == REFRESH_EOL {
            break;
        }
    }
    list
}

// ---------------------------------------------------------------------------
// C ABI
//
// The ABI takes and hands back 64-bit integers where the shipped function uses
// a 32-bit coordinate, and narrows at the boundary. That is the same ABI fix
// the other crates needed: an `extern "C"` fn returning a narrow type places it
// in `AL` and leaves the upper bits of the return register unguaranteed, and
// the differential harness reads `int`.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_td_calcx(param1: i32, distance: i32) -> i32 {
    calcx(param1 as i16, distance as i16)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_td_calcy(param1: i32, distance: i32) -> i32 {
    calcy(param1 as i16, distance as i16)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_td_xy(x: i32, y: i32) -> i64 {
    coord(x, y) as i64
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_td_coord_x(c: i64) -> i32 {
    coord_x(c as u32)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_td_coord_y(c: i64) -> i32 {
    coord_y(c as u32)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_td_coord_xlepton(c: i64) -> i32 {
    coord_x_lepton(c as u32) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_td_coord_ylepton(c: i64) -> i32 {
    coord_y_lepton(c as u32) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_td_coord_snap(c: i64) -> i64 {
    coord_snap(c as u32) as i64
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_td_fixed_to_cardinal(base: u32, fixed: u32) -> u32 {
    fixed_to_cardinal(base, fixed)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_td_coord_move(start: i64, facing: i32, distance: u32) -> i64 {
    coord_move(start as u32, facing as DirType, distance as u16) as i64
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_td_coord_scatter(c: i64, distance: u32, lock: i32) -> i64 {
    coord_scatter(c as u32, distance, lock != 0) as i64
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_td_move_point(
    x: *mut i16,
    y: *mut i16,
    facing: i32,
    distance: u32,
) {
    move_point(&mut *x, &mut *y, facing as DirType, distance as u16)
}

/// The spillage list, handed back as a pointer into the translation's own
/// static buffer with the terminator included, the same shape the shipped
/// function answers with.
#[no_mangle]
pub unsafe extern "C" fn cnc_coord_td_spillage_list(
    c: i64,
    maxsize: i32,
    count: *mut i32,
) -> *const i16 {
    let p = Coord_Spillage_List_9(c as u32, maxsize);
    if p.is_null() {
        if !count.is_null() {
            *count = 0;
        }
        return p;
    }
    let mut n = 0isize;
    while n < 64 && *p.offset(n) != REFRESH_EOL {
        n += 1;
    }
    if n < 64 && *p.offset(n) == REFRESH_EOL {
        n += 1;
    }
    if !count.is_null() {
        *count = n as i32;
    }
    p
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(MAP_CELL_W, 64);
    assert_eq!(MAP_CELL_H, 64);
    assert_eq!(DIR_MAX, 254);
    assert_eq!(REFRESH_EOL, 32767);
    assert_eq!(coord(0x100, 0x200), 0x0200_0100);
}

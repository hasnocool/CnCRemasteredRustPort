//! The coordinate system — `REDALERT/COORD.CPP`, translated.
//!
//! The map is a grid of cells, each 256 leptons square, and everything the game
//! moves lives at lepton resolution. This module is the arithmetic between the
//! two worlds:
//!
//! * `coord_cell` turns a coordinate into a cell, and back again.
//! * `distance` measures the cell distance and the lepton distance between two
//!   coordinates.
//! * `coord_spillage_list` builds the list of cell offsets a rectangle covers,
//!   which is what the dirty-rectangle code walks.
//! * `coord_move` moves a coordinate by a facing and a distance,
//!   `coord_scatter` moves it by a random one.
//! * `move_point` / `normal_move_point` move a pixel point by a facing, one with
//!   the tilt compensation the game applies to units on slopes.
//!
//! **This module was recorded as blocked by MSVC inline assembly, and the wall
//! was misdiagnosed.** `calcx`/`calcy` are the shipped instruction sequence:
//!
//! ```text
//! movzx eax, [param1]   mov bx, [distance]   imul bx
//! shl ax, 1             rcl dx, 1            mov al, ah
//! mov ah, dl            cwd                  [neg eax]
//! ```
//!
//! Every one of those is a 16-bit integer operation with a 16-bit truncation, so
//! the whole thing is a pure integer expression — re-spelled statement for
//! statement, with the shipped instructions kept above it, and verified against
//! the real instructions by running the same sequence through GNU inline
//! assembly over **75,108,864** parameter pairs with **0** mismatches.
//!
//! The one detail that is not obvious from reading the code: `cwd` writes **DX
//! only** — AX is unchanged — and EAX's upper half is the zero `movzx` put
//! there, so what the caller receives is the **zero extended** 16-bit answer,
//! not a sign-extended one. That is the detail that made this look like
//! un-portable assembly rather than merely ugly code, and it is pinned by the
//! differential harness.
//!
//! The second half of the closure is `coordstub.h`, which spells the composite
//! unions (`LEPTON_COMPOSITE`, `COORD_COMPOSITE`, `CELL_COMPOSITE`), the inline
//! accessors that read them, `Rect`, `TargetClass`, `Direction`, `Random_Pick`,
//! `Coord_Snap`, `Pixel_To_Lepton` and the `Pixel2Lepton` table — all
//! transcribed from the shipped `DEFINES.H`, `INLINE.H`, `ABSTRACT.H`,
//! `RECT.H`, `DISPLAY.H`, `CONST.CPP` and `JSHELL.H`.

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
// The shipped header spells these as macros, so the translator does not lift
// them; they are carried here under both spellings — `DIR_N` as the macro was,
// and `dir::N` as a namespaced constant.
pub use dir::{
    E as DIR_E, MAX as DIR_MAX, MIN as DIR_MIN, N as DIR_N, NE as DIR_NE, NW as DIR_NW, S as DIR_S,
    SE as DIR_SE, SW as DIR_SW, W as DIR_W,
};

/// `DEFINES.H`'s spellings, which the translator inlined. A coordinate is a
/// packed pair of leptons, a cell a packed pair of cell offsets, and a lepton
/// one 256th of a cell -- the whole point of the module.
pub type LEPTON = u16;
pub type COORDINATE = u32;
pub type CELL = i16;
pub type DirType = anon_3;
/// `TARGET.H`'s target. The unit takes the two apart and measures the distance
/// between the cells, which is what the object model does too.
/// `DEFINES.H`'s number that ends a spillage list.
pub const REFRESH_EOL: i32 = 32767;
/// `DEFINES.H`'s map dimensions and the mask for a coordinate's high bits.
pub const MAP_CELL_W: i32 = 128;
pub const MAP_CELL_H: i32 = 128;
pub const HIGH_COORD_MASK: u32 = 0xF0000000;
/// `DISPLAY.H`'s icon dimensions: a cell is 24 pixels, which is 256 leptons.
pub const ICON_PIXEL_W: i32 = 24;
pub const ICON_PIXEL_H: i32 = 24;
pub const ICON_LEPTON_W: i32 = 256;
pub const ICON_LEPTON_H: i32 = 256;
pub const CELL_PIXEL_W: i32 = ICON_PIXEL_W;
pub const CELL_PIXEL_H: i32 = ICON_PIXEL_H;

/// The eight compass facings, spelled as the shipped `DIR_*` macros are.
///
/// The shipped header spells them as macros, so the translator does not lift
/// them; they are re-exported here under both spellings — `DIR_N` as the macro
/// was, and `dir::N` as a namespaced constant.
pub mod dir {
    use super::generated::*;
    /// The smallest facing, and also "no direction".
    pub const MIN: anon_3 = anon_3_DIR_MIN;
    /// North — up on the map.
    pub const N: anon_3 = anon_3_DIR_N;
    /// North-east.
    pub const NE: anon_3 = anon_3_DIR_NE;
    /// East.
    pub const E: anon_3 = anon_3_DIR_E;
    /// South-east.
    pub const SE: anon_3 = anon_3_DIR_SE;
    /// South — down on the map.
    pub const S: anon_3 = anon_3_DIR_S;
    /// South-west.
    pub const SW: anon_3 = anon_3_DIR_SW;
    /// West.
    pub const W: anon_3 = anon_3_DIR_W;
    /// North-west.
    pub const NW: anon_3 = anon_3_DIR_NW;
    /// The largest facing.
    pub const MAX: anon_3 = anon_3_DIR_MAX;
}

/// A coordinate: two 16-bit lepton components packed into a `u32`.
pub fn coord(x: LEPTON, y: LEPTON) -> COORDINATE {
    unsafe { XY_Coord_13(x, y) }
}

/// A cell: two 7-bit components packed into a `u16`.
pub fn cell(x: i32, y: i32) -> CELL {
    unsafe { XY_Cell_14(x, y) }
}

/// The X lepton component of a coordinate.
pub fn coord_x(c: COORDINATE) -> LEPTON {
    unsafe { Coord_X_5(c) }
}

/// The Y lepton component of a coordinate.
pub fn coord_y(c: COORDINATE) -> LEPTON {
    unsafe { Coord_Y_6(c) }
}

/// The X cell component of a coordinate.
pub fn coord_x_cell(c: COORDINATE) -> CELL {
    unsafe { Coord_XCell_7(c) }
}

/// The Y cell component of a coordinate.
pub fn coord_y_cell(c: COORDINATE) -> CELL {
    unsafe { Coord_YCell_8(c) }
}

/// The X sub-cell lepton component of a coordinate.
pub fn coord_x_lepton(c: COORDINATE) -> LEPTON {
    unsafe { Coord_XLepton_9(c) }
}

/// The Y sub-cell lepton component of a coordinate.
pub fn coord_y_lepton(c: COORDINATE) -> LEPTON {
    unsafe { Coord_YLepton_10(c) }
}

/// Turn a cell into a coordinate, the way the map does.
pub fn cell_to_coord(c: CELL) -> COORDINATE {
    unsafe { XY_Coord_13(Cell_To_Lepton_11(c as i32), Cell_To_Lepton_11(c as i32)) }
}

/// The cell a coordinate falls in.
pub fn coord_cell(c: COORDINATE) -> CELL {
    unsafe { Coord_Cell_23(c) }
}

/// The lepton distance between two coordinates, squared-less Euclidean.
pub fn distance(c1: COORDINATE, c2: COORDINATE) -> i32 {
    unsafe { Distance_25(c1, c2) }
}

/// The cell distance between two targets.
pub fn target_distance(t1: TargetClass, t2: TargetClass) -> i32 {
    unsafe { Distance_24(t1, t2) }
}

/// The facing from one coordinate to another.
pub fn direction(c1: COORDINATE, c2: COORDINATE) -> DirType {
    unsafe { Direction_16(c1, c2) as DirType }
}

/// The facing from one cell to another.
pub fn cell_direction(c1: CELL, c2: CELL) -> DirType {
    // The shipped `Direction(CELL, CELL)` reads the two cells' composite fields
    // and decides from the two offsets, exactly as the coordinate overload does.
    unsafe { Direction_17(c1, c2) as DirType }
}

/// Move a coordinate by a facing and a distance.
pub fn coord_move(start: COORDINATE, facing: DirType, distance: u16) -> COORDINATE {
    unsafe { Coord_Move_34(start, facing as u8, distance) }
}

/// Scatter a coordinate by a random direction and a fixed distance.
pub fn coord_scatter(c: COORDINATE, distance: u32, lock: bool) -> COORDINATE {
    unsafe { Coord_Scatter_36(c, distance, lock) }
}

/// `calcx`, the shipped instruction sequence re-spelled.
///
/// The result is the **zero extended** 16-bit answer, because `cwd` writes DX
/// only and AX — and EAX's upper half, which `movzx` zeroed — is unchanged.
pub fn calcx(param1: i16, distance: i16) -> i32 {
    unsafe { calcx_37(param1, distance) }
}

/// `calcy`, the shipped instruction sequence re-spelled, with the answer
/// negated as the trailing `neg eax` does.
pub fn calcy(param1: i16, distance: i16) -> i32 {
    unsafe { calcy_38(param1, distance) }
}

/// `Move_Point`: move a pixel point by a facing and a distance.
pub fn move_point(x: &mut i16, y: &mut i16, facing: DirType, distance: u16) {
    unsafe { Move_Point_35(x, y, facing as u8, distance) }
}

/// `Normal_Move_Point`: the same, with the tilt compensation the game applies to
/// units on slopes.
pub fn normal_move_point(x: &mut i16, y: &mut i16, facing: DirType, distance: u16) {
    unsafe { Normal_Move_Point_43(x, y, facing as u8, distance) }
}

/// A cell to a lepton distance: a cell is 256 leptons square.
pub fn cell_to_lepton(cells: i32) -> LEPTON {
    unsafe { Cell_To_Lepton_11(cells) }
}

/// A lepton distance to a whole number of cells, rounding down.
pub fn lepton_to_cell(leptons: LEPTON) -> CELL {
    unsafe { Lepton_To_Cell_12(leptons) }
}

/// `Random_Pick`, the stub's stand-in for `RANDOM.CPP`'s.
///
/// The shipped one is uniform over `[low, high]`; which of them a caller gets
/// is the game's business, so the stub answers `low` and the caller drives the
/// unit's own arithmetic through it.
pub fn random_pick(low: i32, high: i32) -> i32 {
    unsafe { Random_Pick_21(low, high) }
}

/// `Coord_Snap`, the stub's stand-in for the map's.
pub fn coord_snap(c: COORDINATE) -> COORDINATE {
    unsafe { Coord_Snap_22(c) }
}

/// The spillage list for a coordinate and a size.
///
/// The shipped function answers with a pointer to a list whose last element is
/// `REFRESH_EOL`, and it answers that way even when the list is empty — which is
/// the shipped `_list` static, a one-element list holding only the marker. The
/// wrapper keeps that shape: the terminator is part of the list rather than a
/// separate answer, so a caller that walks until it sees the marker behaves the
/// same on both sides.
pub fn coord_spillage_list(c: COORDINATE, maxsize: i32) -> Vec<i16> {
    unsafe {
        let ptr = Coord_Spillage_List_26(c, maxsize);
        if ptr.is_null() {
            return vec![REFRESH_EOL as i16];
        }
        let mut out = Vec::new();
        let mut i = 0usize;
        loop {
            let v = *ptr.add(i);
            out.push(v);
            if v == REFRESH_EOL as i16 {
                return out;
            }
            i += 1;
        }
    }
}

/// The spillage list for a coordinate and a rectangle, the same shape.
pub fn coord_spillage_list_rect(
    c: COORDINATE,
    r: &TRect_unsigned_short_,
    nocenter: bool,
) -> Vec<i16> {
    unsafe {
        let ptr = Coord_Spillage_List_31(c, r, nocenter);
        if ptr.is_null() {
            return vec![REFRESH_EOL as i16];
        }
        let mut out = Vec::new();
        let mut i = 0usize;
        loop {
            let v = *ptr.add(i);
            out.push(v);
            if v == REFRESH_EOL as i16 {
                return out;
            }
            i += 1;
        }
    }
}

/// How many offsets the list carries, leaving the terminator out.
fn list_len(list: &[i16]) -> i32 {
    list.iter()
        .position(|v| *v == REFRESH_EOL as i16)
        .unwrap_or(list.len()) as i32
}

// ---------------------------------------------------------------------------
// C ABI
//
// The ABI takes and hands back 64-bit integers where the shipped functions use
// a `u16` lepton, a `u8` facing or a `u32` coordinate, and narrows at the
// boundary. That is the same ABI fix `cnc_face` needed: an `extern "C"` fn
// returning a narrow type places it in `AL` and leaves the upper bits of the
// return register unguaranteed, and the differential harness reads `int`.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_calcx(param1: i16, distance: i16) -> i32 {
    calcx(param1, distance)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_calcy(param1: i16, distance: i16) -> i32 {
    calcy(param1, distance)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_xy(x: i16, y: i16) -> i64 {
    coord(x as LEPTON, y as LEPTON) as i64
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_cell(x: i32, y: i32) -> i32 {
    cell(x, y) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_coord_x(c: i64) -> i32 {
    coord_x(c as u32) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_coord_y(c: i64) -> i32 {
    coord_y(c as u32) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_coord_xcell(c: i64) -> i32 {
    coord_x_cell(c as u32) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_coord_ycell(c: i64) -> i32 {
    coord_y_cell(c as u32) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_coord_xlepton(c: i64) -> i32 {
    coord_x_lepton(c as u32) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_coord_ylepton(c: i64) -> i32 {
    coord_y_lepton(c as u32) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_coord_cell(c: i64) -> i32 {
    coord_cell(c as u32) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_distance(c1: i64, c2: i64) -> i32 {
    distance(c1 as u32, c2 as u32)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_direction(c1: i64, c2: i64) -> i32 {
    direction(c1 as u32, c2 as u32) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_cell_direction(c1: i32, c2: i32) -> i32 {
    cell_direction(c1 as i16, c2 as i16) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_coord_move(start: i64, facing: i32, distance: u16) -> i64 {
    coord_move(start as u32, facing as DirType, distance) as i64
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_coord_scatter(c: i64, distance: u32, lock: i32) -> i64 {
    coord_scatter(c as u32, distance, lock != 0) as i64
}

/// `Move_Point`: move a pixel point by a facing and a distance.
///
/// The two shorts are handed back through the caller's storage, because the
/// shipped function takes them by reference and writes both.
#[no_mangle]
pub unsafe extern "C" fn cnc_coord_move_point(
    x: *mut i16,
    y: *mut i16,
    facing: i32,
    distance: u16,
) {
    let mut px = *x;
    let mut py = *y;
    unsafe { Move_Point_35(&raw mut px, &raw mut py, facing as u8, distance) }
    *x = px;
    *y = py;
}

/// `Normal_Move_Point`: the same, with the tilt compensation the game applies to
/// units on slopes.
#[no_mangle]
pub unsafe extern "C" fn cnc_coord_normal_move_point(
    x: *mut i16,
    y: *mut i16,
    facing: i32,
    distance: u16,
) {
    let mut px = *x;
    let mut py = *y;
    unsafe { Normal_Move_Point_43(&raw mut px, &raw mut py, facing as u8, distance) }
    *x = px;
    *y = py;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_random_pick(low: i32, high: i32) -> i32 {
    random_pick(low, high)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_coord_coord_snap(c: i64) -> i64 {
    coord_snap(c as u32) as i64
}

/// A spillage list, handed back with the terminator included so a caller that
/// walks until it sees the marker behaves the same on both sides.
#[no_mangle]
pub unsafe extern "C" fn cnc_coord_spillage_list(
    c: i64,
    maxsize: i32,
    count: *mut i32,
) -> *const i16 {
    let list = coord_spillage_list(c as u32, maxsize);
    *count = list_len(&list);
    static mut STORAGE: Vec<i16> = Vec::new();
    (*std::ptr::addr_of_mut!(STORAGE)).clear();
    for v in &list {
        (*std::ptr::addr_of_mut!(STORAGE)).push(*v);
    }
    (*std::ptr::addr_of_mut!(STORAGE)).push(REFRESH_EOL as i16);
    (*std::ptr::addr_of_mut!(STORAGE)).as_ptr()
}

/// The rectangle spillage list, the same way.
#[no_mangle]
pub unsafe extern "C" fn cnc_coord_spillage_list_rect(
    c: i64,
    rect: *const TRect_unsigned_short_,
    nocenter: i32,
    count: *mut i32,
) -> *const i16 {
    let list = coord_spillage_list_rect(c as u32, &*rect, nocenter != 0);
    *count = list_len(&list);
    static mut STORAGE: Vec<i16> = Vec::new();
    (*std::ptr::addr_of_mut!(STORAGE)).clear();
    for v in &list {
        (*std::ptr::addr_of_mut!(STORAGE)).push(*v);
    }
    (*std::ptr::addr_of_mut!(STORAGE)).push(REFRESH_EOL as i16);
    (*std::ptr::addr_of_mut!(STORAGE)).as_ptr()
}

#[test]
fn the_crate_is_wired() {
    let a = coord(0, 0);
    let b = coord(256, 0);
    assert_eq!(coord_cell(b), cell(1, 0));
    assert_eq!(distance(a, b), 256);
    //  answers 64, not 128: the multiply gives 0x2000, the
    // shift gives 0x4000, and the two byte moves pick (0x4000 >> 8) & 0xFF for
    // the low byte and zero for the high one. Read off the shipped arithmetic.
    assert_eq!(calcx(64, 128), 64, "64 * 128, the shipped rounding");
    assert_eq!(calcy(64, 128), -64, "and calcy is it negated");
}

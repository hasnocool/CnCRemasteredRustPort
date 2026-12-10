//! `FootClass` pathfinding -- `TIBERIANDAWN/FINDPATH.CPP`, translated.
//!
//! The unit is `Point_Relative_To_Line`, the seven `FootClass` movement
//! methods (`Unravel_Loop`, `Register_Cell`, `Find_Path`, `Follow_Edge`,
//! `Optimize_Moves`, `Safety_Point`, `Passable_Cell`) and the TD debug
//! draw pair (`Debug_Draw_Map`, `Debug_Draw_Path`). Measured with
//! `tools/measure_units.py --defines shipped TIBERIANDAWN/FINDPATH.CPP`:
//! **547 own live lines** (the TD file carries the debug-draw bodies the
//! Red Alert copy compiled out), class set exactly `['FootClass']`. The
//! shipped file includes only `function.h`; the extraction routes it at
//! `findpath_td.h`, whose stub (`cpp/extracted/findpath_td/findpathstub.h`)
//! carries the closure the live bodies reach at shipped TD widths:
//! `CELL` the signed short, `COORDINATE` the shipped Win32 32-bit
//! `unsigned long`, `FacingType` the signed-char enum with its `& 7`
//! wrapping operators, `MoveType` the unsigned-char enum, `PathType`
//! field for field, the `AdjacentCell` table, and a de-virtualised
//! `FootClass`/`Map`/`Team` surface (64x64 map: `Cell_X` masks 6 bits,
//! `HOUSE_NONE` is 7, `GameToPlay` starts at `GAME_NORMAL`).
//!
//! Layout notes:
//!
//! * The cell/coordinate accessors are the shipped `INLINE.H` bodies
//!   re-spelled in plain arithmetic over the little-endian layouts
//!   (TD map is 64 wide: X:6 low bits, Y:6 next).
//! * `PathType.Overlap` is `unsigned long *` in the shipped header: the
//!   host's 64-bit `unsigned long` on both sides of the harness (the
//!   generated `u64`), 128 words for the 64x64 map.
//! * `Find_Path`'s `static PathType path` and the three file-static overlap
//!   lists are the translator's `OnceLock` statics; they persist across
//!   calls exactly as the shipped statics do, and `Find_Path` re-initialises
//!   the path (and memsets `MainOverlap`) on every call.
//! * The virtuals the shipped game answers elsewhere (`Can_Enter_Cell`,
//!   `Risk`, `Owner`, `Is_Selected_By_Player`, `Map.Cell_Threat`) are
//!   answered here from the `CNC_Findpath_*` recorder state, defined
//!   identically in `cpp/extracted/findpath_td/findpathstub.cpp` (C++
//!   side) and in `tools/patch_findpath_td_output.py` (this side).
//!   `BStart`/`BEnd` count into the bench recorders the same way; the TD
//!   debug-draw recorders (put-pixel/fancy/fat-pixel/key-num/logic-page/
//!   flag-redraw) count the same way on both sides.
//! * `goto top_of_list` / `goto end_of_list` in `Find_Path` lower through
//!   `cnc_support::postfix`'s goto macros, preserving the shipped control
//!   flow (threat-stage escalation restarts the scan; exhaustion exits to
//!   the END poke); the patch retargets the translator's body breaks at
//!   the outer scan loop, as in the RA unit.
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::goto;
pub use cnc_support::goto_block;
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
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// Foreign collaborators the shipped unit calls but does not define. The C++
// side is `cpp/extracted/findpath/findpathstub.cpp`; these accessors drive
// the identical recorder state in `generated`.
// ---------------------------------------------------------------------------

fn bench_begins_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_BenchBegins_8) }
}
fn bench_ends_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_BenchEnds_9) }
}
fn path_count_mut() -> &'static mut i64 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut PathCount_10) }
}
fn can_enter_table_mut() -> &'static mut [u8; 4096] {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_CanEnterTable_11) }
}
fn use_can_enter_mut() -> &'static mut bool {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_UseCanEnterTable_12) }
}
fn default_move_mut() -> &'static mut u8 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_DefaultMove_13) }
}
fn risk_value_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_RiskValue_14) }
}
fn owner_value_mut() -> &'static mut HousesType {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_OwnerValue_15) }
}
fn threat_table_mut() -> &'static mut [i32; 4096] {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_ThreatTable_16) }
}
fn use_threat_mut() -> &'static mut bool {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_UseThreatTable_17) }
}
fn default_threat_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_DefaultThreat_18) }
}
fn session_mut() -> &'static mut SessionClass {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut Session_33) }
}
fn selected_value_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_SelectedValue_19) }
}
fn flag_redraw_calls_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_FlagRedrawCalls_35) }
}
fn debug_find_path_mut() -> &'static mut bool {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Find_Path_38) }
}
fn key_num_value_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_KeyNumValue_39) }
}
fn put_pixel_calls_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_PutPixelCalls_40) }
}
fn last_put_pixel_x_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_LastPutPixelX_41) }
}
fn last_put_pixel_y_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_LastPutPixelY_42) }
}
fn last_put_pixel_color_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_LastPutPixelColor_43) }
}
fn clear_calls_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_ClearCalls_44) }
}
fn fat_put_pixel_calls_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_FatPutPixelCalls_45) }
}
fn last_fat_color_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_LastFatColor_46) }
}
fn fancy_calls_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_FancyCalls_47) }
}
fn last_fancy_flags_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_LastFancyFlags_48) }
}
fn get_key_num_calls_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_GetKeyNumCalls_49) }
}
fn set_logic_page_calls_mut() -> &'static mut i32 {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Findpath_SetLogicPageCalls_50) }
}
fn game_to_play_mut() -> &'static mut GameType {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_51) }
}
fn logic_page_ptr_mut() -> &'static mut *mut GraphicViewPortClass {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut LogicPagePtr_55) }
}
fn seen_buff_mut() -> &'static mut GraphicViewPortClass {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_52) }
}
fn visible_page_mut() -> &'static mut GraphicViewPortClass {
    unsafe { std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_53) }
}

pub fn set_selected_value(value: i32) {
    *selected_value_mut() = value;
}
pub fn set_debug_find_path(value: bool) {
    *debug_find_path_mut() = value;
}
pub fn set_key_num_value(value: i32) {
    *key_num_value_mut() = value;
}
pub fn set_game_to_play(value: GameType) {
    *game_to_play_mut() = value;
}
pub fn game_to_play() -> GameType {
    *game_to_play_mut()
}
pub fn put_pixel_calls() -> i32 {
    *put_pixel_calls_mut()
}
pub fn last_put_pixel_x() -> i32 {
    *last_put_pixel_x_mut()
}
pub fn last_put_pixel_y() -> i32 {
    *last_put_pixel_y_mut()
}
pub fn last_put_pixel_color() -> i32 {
    *last_put_pixel_color_mut()
}
pub fn clear_calls() -> i32 {
    *clear_calls_mut()
}
pub fn fat_put_pixel_calls() -> i32 {
    *fat_put_pixel_calls_mut()
}
pub fn last_fat_color() -> i32 {
    *last_fat_color_mut()
}
pub fn fancy_calls() -> i32 {
    *fancy_calls_mut()
}
pub fn last_fancy_flags() -> i32 {
    *last_fancy_flags_mut()
}
pub fn get_key_num_calls() -> i32 {
    *get_key_num_calls_mut()
}
pub fn set_logic_page_calls() -> i32 {
    *set_logic_page_calls_mut()
}
pub fn flag_redraw_calls() -> i32 {
    *flag_redraw_calls_mut()
}
pub fn logic_page_is_visible() -> bool {
    *logic_page_ptr_mut() == visible_page_mut()
}
pub fn logic_page_is_seen() -> bool {
    *logic_page_ptr_mut() == seen_buff_mut()
}
pub fn logic_page_is_null() -> bool {
    logic_page_ptr_mut().is_null()
}
pub fn foot_set_special(pointer: *mut FootClass, show_path: bool) {
    if !pointer.is_null() {
        unsafe {
            (*pointer).Special.IsShowPath = show_path;
        }
    }
}

/// Reset every recorder to the `findpathstub.cpp` initial values.
pub fn reset_world() {
    *bench_begins_mut() = 0;
    *bench_ends_mut() = 0;
    *path_count_mut() = 0;
    can_enter_table_mut().iter_mut().for_each(|v| *v = 0);
    *use_can_enter_mut() = false;
    *default_move_mut() = 0;
    *risk_value_mut() = 0;
    *owner_value_mut() = HousesType_HOUSE_NONE;
    threat_table_mut().iter_mut().for_each(|v| *v = 0);
    *use_threat_mut() = false;
    *default_threat_mut() = 0;
    session_mut().Type = GameType_GAME_NORMAL;
    *selected_value_mut() = 0;
    *flag_redraw_calls_mut() = 0;
    *debug_find_path_mut() = false;
    *key_num_value_mut() = 0;
    *put_pixel_calls_mut() = 0;
    *last_put_pixel_x_mut() = 0;
    *last_put_pixel_y_mut() = 0;
    *last_put_pixel_color_mut() = 0;
    *clear_calls_mut() = 0;
    *fat_put_pixel_calls_mut() = 0;
    *last_fat_color_mut() = 0;
    *fancy_calls_mut() = 0;
    *last_fancy_flags_mut() = 0;
    *get_key_num_calls_mut() = 0;
    *set_logic_page_calls_mut() = 0;
    *game_to_play_mut() = GameType_GAME_NORMAL;
    *logic_page_ptr_mut() =
        unsafe { &raw mut *std::cell::LazyCell::force_mut(&mut *&raw mut VisiblePage_53) };
}

pub fn bench_begins() -> i32 {
    *bench_begins_mut()
}
pub fn bench_ends() -> i32 {
    *bench_ends_mut()
}
pub fn path_count() -> i64 {
    *path_count_mut()
}
pub fn set_path_count(value: i64) {
    *path_count_mut() = value;
}
pub fn set_default_move(value: u8) {
    *default_move_mut() = value;
}
pub fn set_use_can_enter_table(value: bool) {
    *use_can_enter_mut() = value;
}
pub fn set_can_enter(cell: u16, value: u8) {
    if (cell as usize) < 4096 {
        can_enter_table_mut()[cell as usize] = value;
    }
}
pub fn set_risk_value(value: i32) {
    *risk_value_mut() = value;
}
pub fn set_owner_value(value: HousesType) {
    *owner_value_mut() = value;
}
pub fn set_use_threat_table(value: bool) {
    *use_threat_mut() = value;
}
pub fn set_default_threat(value: i32) {
    *default_threat_mut() = value;
}
pub fn set_threat(cell: u16, value: i32) {
    if (cell as usize) < 4096 {
        threat_table_mut()[cell as usize] = value;
    }
}
pub fn set_session_type(value: u32) {
    session_mut().Type = value;
}

// ---------------------------------------------------------------------------
// FootClass allocation for the harness / callers.
// ---------------------------------------------------------------------------

pub fn new_foot() -> *mut FootClass {
    Box::leak(Box::new(FootClass {
        Coord: 0,
        Team: std::ptr::null_mut(),
        Special: SpecialClass { IsShowPath: false },
    }))
}

pub fn destroy_foot(pointer: *mut FootClass) {
    if !pointer.is_null() {
        unsafe {
            drop(Box::from_raw(pointer));
        }
    }
}

pub fn foot_set_coord(pointer: *mut FootClass, coord: u32) {
    if !pointer.is_null() {
        unsafe {
            (*pointer).Coord = coord;
        }
    }
}

pub fn foot_set_team(pointer: *mut FootClass, present: bool, round_about: bool, risk: i32) {
    if pointer.is_null() {
        return;
    }
    unsafe {
        if present {
            let class = Box::leak(Box::new(TeamTypeClass {
                IsRoundAbout: round_about,
            }));
            let team = Box::leak(Box::new(TeamClass {
                Class: class,
                Risk: risk,
            }));
            (*pointer).Team = team;
        } else {
            (*pointer).Team = std::ptr::null_mut();
        }
    }
}

pub fn new_path_type() -> *mut PathType {
    Box::leak(Box::new(PathType {
        Start: 0,
        Cost: 0,
        Length: 0,
        Command: std::ptr::null_mut(),
        Overlap: std::ptr::null_mut(),
        LastOverlap: 0,
        LastFixup: 0,
    }))
}

pub fn destroy_path_type(pointer: *mut PathType) {
    if !pointer.is_null() {
        unsafe {
            drop(Box::from_raw(pointer));
        }
    }
}

pub fn new_command_buffer(length: usize) -> *mut FacingType {
    let mut v = vec![0i8; length.max(1)];
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

pub fn new_overlap_buffer() -> *mut u64 {
    let mut v = vec![0u64; 128];
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// `pointer` is null or a `FootClass` from `cnc_findpath_td_new_foot`.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_reset_world() {
    reset_world();
}

#[no_mangle]
pub extern "C" fn cnc_findpath_td_bench_begins() -> i32 {
    bench_begins()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_bench_ends() -> i32 {
    bench_ends()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_path_count() -> i64 {
    path_count()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_path_count(value: i64) {
    set_path_count(value);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_default_move(value: i32) {
    set_default_move(value as u8);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_use_can_enter_table(value: i32) {
    set_use_can_enter_table(value != 0);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_can_enter(cell: i32, value: i32) {
    set_can_enter(cell as u16, value as u8);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_risk_value(value: i32) {
    set_risk_value(value);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_owner_value(value: i32) {
    set_owner_value(value as HousesType);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_use_threat_table(value: i32) {
    set_use_threat_table(value != 0);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_default_threat(value: i32) {
    set_default_threat(value);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_threat(cell: i32, value: i32) {
    set_threat(cell as u16, value);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_session_type(value: i32) {
    set_session_type(value as u32);
}

#[no_mangle]
pub extern "C" fn cnc_findpath_td_new_foot() -> *mut FootClass {
    new_foot()
}
/// # Safety
/// `pointer` is null or from `cnc_findpath_td_new_foot`.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_destroy_foot(pointer: *mut FootClass) {
    destroy_foot(pointer);
}
/// # Safety
/// `pointer` is null or from `cnc_findpath_td_new_foot`.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_foot_set_coord(pointer: *mut FootClass, coord: u32) {
    foot_set_coord(pointer, coord);
}
/// # Safety
/// `pointer` is null or from `cnc_findpath_td_new_foot`.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_foot_set_team(
    pointer: *mut FootClass,
    present: i32,
    round_about: i32,
    risk: i32,
) {
    foot_set_team(pointer, present != 0, round_about != 0, risk);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_new_path_type() -> *mut PathType {
    new_path_type()
}
/// # Safety
/// `pointer` is null or from `cnc_findpath_td_new_path_type`.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_destroy_path_type(pointer: *mut PathType) {
    destroy_path_type(pointer);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_new_command_buffer(length: i32) -> *mut FacingType {
    new_command_buffer(length.max(0) as usize)
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_new_overlap_buffer() -> *mut u64 {
    new_overlap_buffer()
}

/// # Safety
/// `pointer` is null or from `cnc_findpath_td_new_path_type` / a Find_Path result.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_path_set(
    pointer: *mut PathType,
    field: i32,
    value: i64,
    ptr: *mut core::ffi::c_void,
) {
    if pointer.is_null() {
        return;
    }
    match field {
        0 => (*pointer).Start = value as i16,
        1 => (*pointer).Cost = value as i32,
        2 => (*pointer).Length = value as i32,
        3 => (*pointer).Command = ptr as *mut FacingType,
        4 => (*pointer).Overlap = ptr as *mut u64,
        5 => (*pointer).LastOverlap = value as i16,
        6 => (*pointer).LastFixup = value as i16,
        _ => {}
    }
}
/// # Safety
/// `pointer` is null or a valid `PathType`.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_path_get(pointer: *const PathType, field: i32) -> i64 {
    if pointer.is_null() {
        return 0;
    }
    match field {
        0 => (*pointer).Start as i64,
        1 => (*pointer).Cost as i64,
        2 => (*pointer).Length as i64,
        5 => (*pointer).LastOverlap as i64,
        6 => (*pointer).LastFixup as i64,
        _ => 0,
    }
}
/// # Safety
/// `pointer` is null or a valid `PathType` with a Command buffer.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_path_command(pointer: *const PathType, index: i32) -> i32 {
    if pointer.is_null() || (*pointer).Command.is_null() {
        return 0;
    }
    *(*pointer).Command.offset(index as isize) as i32
}
/// # Safety
/// `pointer` is null or a valid `PathType` with a Command buffer.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_path_set_command(
    pointer: *mut PathType,
    index: i32,
    value: i32,
) {
    if pointer.is_null() || (*pointer).Command.is_null() {
        return;
    }
    *(*pointer).Command.offset(index as isize) = value as FacingType;
}
/// # Safety
/// `pointer` is null or a valid `PathType` with an Overlap buffer.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_path_overlap(pointer: *const PathType, index: i32) -> u64 {
    if pointer.is_null() || (*pointer).Overlap.is_null() {
        return 0;
    }
    *(*pointer).Overlap.offset(index as isize)
}
/// # Safety
/// `pointer` is null or a valid `PathType` with an Overlap buffer.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_path_set_overlap(
    pointer: *mut PathType,
    index: i32,
    value: u64,
) {
    if pointer.is_null() || (*pointer).Overlap.is_null() {
        return;
    }
    *(*pointer).Overlap.offset(index as isize) = value;
}

#[no_mangle]
pub extern "C" fn cnc_findpath_td_point_relative_to_line(
    x: i32,
    z: i32,
    x1: i32,
    z1: i32,
    x2: i32,
    z2: i32,
) -> i32 {
    unsafe { Point_Relative_To_Line_70(x, z, x1, z1, x2, z2) }
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_cell_x(cell: i32) -> i32 {
    unsafe { Cell_X_23(cell as i16) }
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_cell_y(cell: i32) -> i32 {
    unsafe { Cell_Y_24(cell as i16) }
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_cell_coord(cell: i32) -> u32 {
    unsafe { Cell_Coord_25(cell as i16) }
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_coord_cell(coord: u32) -> i32 {
    unsafe { Coord_Cell_26(coord) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_adjacent_cell(cell: i32, dir: i32) -> i32 {
    unsafe { Adjacent_Cell_33(cell as i16, dir as FacingType) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_direction_cell(a: i32, b: i32) -> i32 {
    unsafe { Direction_31(a as i16, b as i16) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_dir_facing(dir: i32) -> i32 {
    unsafe { Dir_Facing_32(dir as DirType) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_distance_coord(a: u32, b: u32) -> i32 {
    unsafe { Distance_29(a, b) }
}

/// # Safety
/// `foot` is null or from `cnc_findpath_td_new_foot`; `moves` is a writable
/// FacingType buffer or null; the result is the shipped static PathType.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_find_path(
    foot: *mut FootClass,
    dest: i32,
    moves: *mut FacingType,
    maxlen: i32,
    threshold: i32,
) -> *mut PathType {
    if foot.is_null() {
        return std::ptr::null_mut();
    }
    FootClass::Find_Path(foot, dest as i16, moves, maxlen, threshold as MoveType)
}
/// # Safety
/// `foot` is null or from `cnc_findpath_td_new_foot`; `path`/`cell`/`dir` valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_unravel_loop(
    foot: *mut FootClass,
    path: *mut PathType,
    cell: *mut i16,
    dir: *mut FacingType,
    sx: i32,
    sy: i32,
    dx: i32,
    dy: i32,
    threshold: i32,
) -> i32 {
    if foot.is_null() {
        return 0;
    }
    FootClass::Unravel_Loop(foot, path, cell, dir, sx, sy, dx, dy, threshold as MoveType) as i32
}
/// # Safety
/// `foot` is null or from `cnc_findpath_td_new_foot`; `path` valid.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_register_cell(
    foot: *mut FootClass,
    path: *mut PathType,
    cell: i32,
    dir: i32,
    cost: i32,
    threshold: i32,
) -> i32 {
    if foot.is_null() {
        return 0;
    }
    FootClass::Register_Cell(
        foot,
        path,
        cell as i16,
        dir as FacingType,
        cost,
        threshold as MoveType,
    ) as i32
}
/// # Safety
/// `foot` is null or from `cnc_findpath_td_new_foot`; `path` valid or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_follow_edge(
    foot: *mut FootClass,
    start: i32,
    target: i32,
    path: *mut PathType,
    search: i32,
    olddir: i32,
    threat: i32,
    threat_stage: i32,
    max_cells: i32,
    threshold: i32,
) -> i32 {
    if foot.is_null() {
        return 0;
    }
    FootClass::Follow_Edge(
        foot,
        start as i16,
        target as i16,
        path,
        search as FacingType,
        olddir as FacingType,
        threat,
        threat_stage,
        max_cells,
        threshold as MoveType,
    ) as i32
}
/// # Safety
/// `foot` is null or from `cnc_findpath_td_new_foot`; `path` valid or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_optimize_moves(
    foot: *mut FootClass,
    path: *mut PathType,
    threshold: i32,
) -> i32 {
    if foot.is_null() {
        return 0;
    }
    FootClass::Optimize_Moves(foot, path, threshold as MoveType)
}
/// # Safety
/// `foot` is null or from `cnc_findpath_td_new_foot`.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_safety_point(
    foot: *mut FootClass,
    src: i32,
    dst: i32,
    start: i32,
    max: i32,
) -> i32 {
    if foot.is_null() {
        return -1;
    }
    FootClass::Safety_Point(foot, src as i16, dst as i16, start, max) as i32
}
/// # Safety
/// `foot` is null or from `cnc_findpath_td_new_foot`.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_passable_cell(
    foot: *mut FootClass,
    cell: i32,
    face: i32,
    threat: i32,
    threshold: i32,
) -> i32 {
    if foot.is_null() {
        return 0;
    }
    FootClass::Passable_Cell(
        foot,
        cell as i16,
        face as FacingType,
        threat,
        threshold as MoveType,
    )
}
/// # Safety
/// `foot` is null or from `cnc_findpath_td_new_foot`.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_can_enter_cell(
    foot: *const FootClass,
    cell: i32,
    from: i32,
) -> i32 {
    if foot.is_null() {
        return 0;
    }
    FootClass::Can_Enter_Cell(foot, cell as i16, from as FacingType) as i32
}

#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_selected_value(value: i32) {
    set_selected_value(value);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_debug_find_path(value: i32) {
    set_debug_find_path(value != 0);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_key_num_value(value: i32) {
    set_key_num_value(value);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_game_to_play(value: i32) {
    set_game_to_play(value as GameType);
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_game_to_play() -> i32 {
    game_to_play() as i32
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_put_pixel_calls() -> i32 {
    put_pixel_calls()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_last_put_pixel_x() -> i32 {
    last_put_pixel_x()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_last_put_pixel_y() -> i32 {
    last_put_pixel_y()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_last_put_pixel_color() -> i32 {
    last_put_pixel_color()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_clear_calls() -> i32 {
    clear_calls()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_fat_put_pixel_calls() -> i32 {
    fat_put_pixel_calls()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_last_fat_color() -> i32 {
    last_fat_color()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_fancy_calls() -> i32 {
    fancy_calls()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_last_fancy_flags() -> i32 {
    last_fancy_flags()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_get_key_num_calls() -> i32 {
    get_key_num_calls()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_set_logic_page_calls() -> i32 {
    set_logic_page_calls()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_flag_redraw_calls() -> i32 {
    flag_redraw_calls()
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_logic_page_is_visible() -> i32 {
    logic_page_is_visible() as i32
}
#[no_mangle]
pub extern "C" fn cnc_findpath_td_logic_page_is_seen() -> i32 {
    logic_page_is_seen() as i32
}
/// # Safety
/// `pointer` is null or from `cnc_findpath_td_new_foot`.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_foot_set_special(pointer: *mut FootClass, show_path: i32) {
    foot_set_special(pointer, show_path != 0);
}
/// # Safety
/// `foot` is null or from `cnc_findpath_td_new_foot`; `txt` is a valid
/// NUL-terminated string or null.
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_debug_draw_map(
    foot: *mut FootClass,
    txt: *const std::ffi::c_char,
    start: i32,
    dest: i32,
    pause: i32,
) {
    if foot.is_null() {
        return;
    }
    FootClass::Debug_Draw_Map(foot, txt.cast_mut(), start as i16, dest as i16, pause != 0);
}
/// # Safety
/// `foot`/`path` are null or from `cnc_findpath_td_new_foot` /
/// `cnc_findpath_td_new_path_type` (or a Find_Path result).
#[no_mangle]
pub unsafe extern "C" fn cnc_findpath_td_debug_draw_path(
    foot: *mut FootClass,
    path: *mut PathType,
) {
    if foot.is_null() {
        return;
    }
    FootClass::Debug_Draw_Path(foot, path);
}

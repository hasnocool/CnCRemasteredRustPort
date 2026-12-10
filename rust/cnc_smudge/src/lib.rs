//! `SmudgeClass` from `REDALERT/SMUDGE.CPP` / `SMUDGE.H`.
//!
//! A smudge is a *transitory* object: it exists only long enough to write its
//! artwork into the map's cell data and then deletes itself. That shape is the
//! whole unit, and it is why the constructor is the interesting member:
//!
//! ```text
//! SmudgeClass(type, pos, house)
//!     -> ObjectClass(RTTI_SMUDGE, Smudges.ID(this))
//!     -> Unlimbo(pos)                 (virtual Mark(MARK_DOWN) reaches the
//!                                      derived Mark, which writes the cells)
//!     -> delete this                  (the map now carries the smudge)
//! ```
//!
//! The shipped unit includes `function.h`, the 17,520-line umbrella that pulls
//! in the whole object model. Measured, its 140 own live lines reach only the
//! names `cpp/extracted/smudge/smudgestub.h` supplies, with the foreign bases
//! flattened to the reached members -- the same manoeuvre every `function.h`
//! slice in this tree applies. The two declared reductions are in that file's
//! preamble and are compiled by both halves of the differential.
//!
//! ## The shipped constants the unit rests on
//!
//! `RTTI_SMUDGE` is **17** (`DEFINES.H:439`), `MARK_UP`/`MARK_DOWN` are
//! **0/1** (`DEFINES.H:3000-3007`), `SPEED_TRACK` is **1**
//! (`DEFINES.H:3139`), `SMUDGE_NONE` is **-1**, `SMUDGE_CRATER1` **0**,
//! `SMUDGE_BIB1` **12** and `SMUDGE_COUNT` **15** (`DEFINES.H:2216-2236`),
//! `HOUSE_NONE` is **-1** (`DEFINES.H:1172`) and `OVERLAY_NONE` is **-1**
//! (`DEFINES.H:1523`). The map is **128 by 128** cells (`DEFINES.H:514-516`)
//! and a cell is **256** leptons (`DISPLAY.H:44-52`).
//!
//! ## The three rules that are the opposite of the natural reading
//!
//! * **A placed smudge deletes itself.** The constructor returns a pointer into
//!   a freed pool slot (`Class` is null, `IsActive` false); the observable is
//!   the map, not the object.
//! * **A crater picks its own cell sub-index.** `SMUDGE_CRATER1 +`
//!   `CellClass::Spot_Index(Coord)`, so the same crater type lands on different
//!   crater art depending on which quarter of the cell it was placed in.
//! * **An existing crater can be deepened.** On a crater mark over a crater,
//!   `SmudgeData` increments and clamps at **4** -- but only before the
//!   `SMUDGE_NONE` test can place anything, so a second crater never replaces
//!   the first's type.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::{c_char, c_void};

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
    use cnc_support::libcshim::*;
    include!("generated.rs");
}

pub use generated::{
    smudge_default_cell, smudge_default_map, CCINIClass, CellClass, MapClass, ObjectClass,
    ObjectTypeClass, OverlayTypeClass, SmudgeClass, SmudgeHeapClass, SmudgeTypeClass,
    SmudgeTypeHeapClass,
};

/// The shipped `DEFINES.H` / `DISPLAY.H` values the unit's own bodies name.
pub const MAP_CELL_W: i32 = 128;
pub const MAP_CELL_H: i32 = 128;
pub const MAP_CELL_TOTAL: usize = (MAP_CELL_W * MAP_CELL_H) as usize;
pub const CELL_LEPTON_W: i32 = 256;
pub const RTTI_SMUDGE: u8 = generated::RTTIType_RTTI_SMUDGE;
pub const MARK_UP: u8 = generated::MarkType_MARK_UP;
pub const MARK_DOWN: u8 = generated::MarkType_MARK_DOWN;
pub const SPEED_TRACK: i8 = generated::SpeedType_SPEED_TRACK;
pub const SMUDGE_NONE: i8 = generated::SmudgeType_SMUDGE_NONE;
pub const SMUDGE_CRATER1: i8 = generated::SmudgeType_SMUDGE_CRATER1;
pub const SMUDGE_BIB1: i8 = generated::SmudgeType_SMUDGE_BIB1;
pub const SMUDGE_COUNT: i8 = generated::SmudgeType_SMUDGE_COUNT;
pub const HOUSE_NONE: i8 = generated::HousesType_HOUSE_NONE;
pub const OVERLAY_NONE: i8 = generated::OverlayType_OVERLAY_NONE;
pub const POOL_CAP: usize = 256;

// The shipped enumerators the crate's callers name, re-exported under the
// spellings `DEFINES.H` gives them.
pub use generated::{
    HousesType_HOUSE_BAD as HOUSE_BAD, HousesType_HOUSE_ENGLAND as HOUSE_ENGLAND,
    HousesType_HOUSE_FRANCE as HOUSE_FRANCE, HousesType_HOUSE_GERMANY as HOUSE_GERMANY,
    HousesType_HOUSE_GOOD as HOUSE_GOOD, HousesType_HOUSE_GREECE as HOUSE_GREECE,
    HousesType_HOUSE_MULTI1 as HOUSE_MULTI1, HousesType_HOUSE_NEUTRAL as HOUSE_NEUTRAL,
    HousesType_HOUSE_SPAIN as HOUSE_SPAIN, HousesType_HOUSE_TURKEY as HOUSE_TURKEY,
    HousesType_HOUSE_UKRAINE as HOUSE_UKRAINE, HousesType_HOUSE_USSR as HOUSE_USSR,
    OverlayType_OVERLAY_BARBWIRE_WALL as OVERLAY_BARBWIRE_WALL,
    OverlayType_OVERLAY_BRICK_WALL as OVERLAY_BRICK_WALL,
    OverlayType_OVERLAY_CYCLONE_WALL as OVERLAY_CYCLONE_WALL,
    OverlayType_OVERLAY_FENCE as OVERLAY_FENCE, OverlayType_OVERLAY_GOLD1 as OVERLAY_GOLD1,
    OverlayType_OVERLAY_SANDBAG_WALL as OVERLAY_SANDBAG_WALL,
    OverlayType_OVERLAY_WOOD_WALL as OVERLAY_WOOD_WALL, SmudgeType_SMUDGE_BIB2 as SMUDGE_BIB2,
    SmudgeType_SMUDGE_BIB3 as SMUDGE_BIB3, SmudgeType_SMUDGE_CRATER2 as SMUDGE_CRATER2,
    SmudgeType_SMUDGE_CRATER3 as SMUDGE_CRATER3, SmudgeType_SMUDGE_CRATER4 as SMUDGE_CRATER4,
    SmudgeType_SMUDGE_CRATER5 as SMUDGE_CRATER5, SmudgeType_SMUDGE_CRATER6 as SMUDGE_CRATER6,
    SmudgeType_SMUDGE_SCORCH1 as SMUDGE_SCORCH1, SmudgeType_SMUDGE_SCORCH2 as SMUDGE_SCORCH2,
    SmudgeType_SMUDGE_SCORCH3 as SMUDGE_SCORCH3, SmudgeType_SMUDGE_SCORCH4 as SMUDGE_SCORCH4,
    SmudgeType_SMUDGE_SCORCH5 as SMUDGE_SCORCH5, SmudgeType_SMUDGE_SCORCH6 as SMUDGE_SCORCH6,
};

/// The single pool buffer, leaked once. The shipped `Smudges` heap is a static
/// array and is never freed; the same is true here.
static mut SMUDGE_POOL: *mut SmudgeClass = std::ptr::null_mut();
static mut SMUDGE_POOL_LEN: usize = 0;

/// The INI the ABI's `Read_INI`/`Write_INI` entry points operate on.
static mut SMUDGE_INI: std::cell::LazyCell<CCINIClass> =
    std::cell::LazyCell::new(|| CCINIClass::default());

unsafe fn ini_mut() -> &'static mut CCINIClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut SMUDGE_INI)
}

/// Allocate the pool's backing store and the type heap's records, then reset
/// the world the way the game's `Init_Heap` / scenario load does. The map, the
/// game flag and the pool are all at their shipped defaults afterwards.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_pool_init(count: i32) {
    let mut len = if count <= 0 { POOL_CAP } else { count as usize };
    if len > POOL_CAP {
        len = POOL_CAP;
    }
    if SMUDGE_POOL.is_null() || SMUDGE_POOL_LEN < len {
        if !SMUDGE_POOL.is_null() {
            let old = std::ptr::slice_from_raw_parts_mut(SMUDGE_POOL, SMUDGE_POOL_LEN);
            drop(Box::from_raw(old));
        }
        let mut values: Vec<SmudgeClass> = Vec::with_capacity(len);
        for _ in 0..len {
            values.push(std::mem::zeroed());
        }
        let mut boxed = values.into_boxed_slice();
        SMUDGE_POOL = boxed.as_mut_ptr();
        SMUDGE_POOL_LEN = len;
        std::mem::forget(boxed);
    }
    SmudgeHeapClass::Set_Heap(
        generated::smudges_mut(),
        SMUDGE_POOL as *mut c_void,
        len as i32,
        std::mem::size_of::<SmudgeClass>() as i32,
    );
    *generated::map_mut() = smudge_default_map();
    *generated::smudge_types_mut() = SmudgeTypeHeapClass::default();
    *generated::overlay_type_mut() = OverlayTypeClass::default();
    *generated::smudge_strtok_state_mut() = std::ptr::null_mut();
    *generated::game_active_mut() = false;
    *ini_mut() = CCINIClass::default();
}

/// `GameActive`, which the flattened `ObjectClass` bodies and the destructor
/// hook read.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_world_reset(game_active: i32) {
    *generated::game_active_mut() = game_active != 0;
}

/// The map window's origin and extent, as `MapClass` carries them.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_map_dims(x: i32, y: i32, w: i32, h: i32) {
    let map = generated::map_mut();
    map.MapCellX = x;
    map.MapCellY = y;
    map.MapCellWidth = w;
    map.MapCellHeight = h;
}

/// Reset the whole map: every cell at its default, every redraw flag clear,
/// every counter zero.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_map_clear() {
    *generated::map_mut() = smudge_default_map();
}

/// Set one cell's shipped fields.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_map_cell_set(
    cell: i32,
    smudge: i32,
    smudge_data: i32,
    owner: i32,
    overlay: i32,
    is_flagged: i32,
) {
    if cell < 0 || cell as usize >= MAP_CELL_TOTAL {
        return;
    }
    let entry = &mut generated::map_mut().Array[cell as usize];
    entry.Smudge = smudge as i8;
    entry.SmudgeData = smudge_data as u8;
    entry.Owner = owner as i8;
    entry.Overlay = overlay as i8;
    entry.IsFlagged = is_flagged != 0;
}

/// The reached cell fields the harness compares.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_cell_smudge(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].Smudge as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_cell_data(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].SmudgeData as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_cell_owner(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].Owner as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_cell_overlay(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].Overlay as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_cell_isflagged(cell: i32) -> i32 {
    i32::from(generated::map_mut().Array[cell as usize].IsFlagged)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_cell_redraw(cell: i32) -> i32 {
    generated::map_mut().Array[cell as usize].RedrawCount
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_cell_flagged(cell: i32) -> i32 {
    i32::from(generated::map_mut().Flagged[cell as usize])
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_map_flag_to_redraw() -> i32 {
    generated::map_mut().FlagToRedraw
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_map_submit() -> i32 {
    generated::map_mut().SubmitCount
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_map_remove() -> i32 {
    generated::map_mut().RemoveCount
}

/// `Smudges.ActiveCount`, the shipped heap's live-slot count.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_pool_active() -> i32 {
    generated::smudges_mut().ActiveCount
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_pool_id(object: *const SmudgeClass) -> i32 {
    SmudgeHeapClass::ID(generated::smudges_mut(), object as *const c_void)
}

/// `SmudgeClass::Init`: `Smudges.Free_All()`.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_init() {
    SmudgeClass::Init();
}

/// Set one smudge type's reached fields for a differential case.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_type_set(
    slot: i32,
    width: i32,
    height: i32,
    is_bib: i32,
    is_crater: i32,
    name: *const c_char,
) {
    let entry = &mut *SmudgeTypeHeapClass::Ptr(generated::smudge_types_mut(), slot);
    entry.Width = width;
    entry.Height = height;
    entry.IsBib = is_bib != 0;
    entry.IsCrater = is_crater != 0;
    if !name.is_null() {
        ObjectTypeClass::Set_Name(entry as *mut SmudgeTypeClass as *mut ObjectTypeClass, name);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_type_width(slot: i32) -> i32 {
    (*SmudgeTypeHeapClass::Ptr(generated::smudge_types_mut(), slot)).Width
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_type_height(slot: i32) -> i32 {
    (*SmudgeTypeHeapClass::Ptr(generated::smudge_types_mut(), slot)).Height
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_type_isbib(slot: i32) -> i32 {
    i32::from((*SmudgeTypeHeapClass::Ptr(generated::smudge_types_mut(), slot)).IsBib)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_type_iscrater(slot: i32) -> i32 {
    i32::from((*SmudgeTypeHeapClass::Ptr(generated::smudge_types_mut(), slot)).IsCrater)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_type_name(slot: i32) -> *const c_char {
    (*SmudgeTypeHeapClass::Ptr(generated::smudge_types_mut(), slot))
        .IniName
        .as_ptr()
}

/// `new SmudgeClass(type, pos, house)`: the shipped pool operator new followed
/// by the constructor. With a real position the constructor marks itself down
/// and deletes itself, exactly as the shipped code does; the returned pointer
/// is then only an observation of the allocation that was made.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_new(
    smudge_type: i32,
    pos: i32,
    house: i32,
) -> *mut SmudgeClass {
    let memory =
        SmudgeClass::operator_new_1(std::mem::size_of::<SmudgeClass>()) as *mut SmudgeClass;
    if memory.is_null() {
        return std::ptr::null_mut();
    }
    SmudgeClass::construct_2(memory, smudge_type as i8, pos as u32, house as i8);
    memory
}

/// An allocated smudge in the state a placed object is in for `Mark(MARK_UP)`
/// and `Disown`: the constructor's limbo form, then `Coord`/`IsInLimbo`/
/// `IsDown` written the way `Unlimbo` leaves them.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_prepare(smudge_type: i32, coord: u32) -> *mut SmudgeClass {
    let memory =
        SmudgeClass::operator_new_1(std::mem::size_of::<SmudgeClass>()) as *mut SmudgeClass;
    if memory.is_null() {
        return std::ptr::null_mut();
    }
    SmudgeClass::construct_2(memory, smudge_type as i8, u32::MAX, HOUSE_NONE);
    (*memory).Coord = coord;
    (*memory).IsInLimbo = 0;
    (*memory).IsDown = 1;
    memory
}

/// `SmudgeClass::Mark`.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_mark(object: *mut SmudgeClass, mark: i32) -> i32 {
    if object.is_null() {
        return 0;
    }
    i32::from(SmudgeClass::Mark(&mut *object, mark as u8))
}

/// `SmudgeClass::Disown`.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_disown(object: *mut SmudgeClass, cell: i32) {
    if object.is_null() {
        return;
    }
    SmudgeClass::Disown(object, cell as i16);
}

/// The reached smudge object fields.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_rtti(object: *const SmudgeClass) -> i32 {
    (*object).RTTI as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_id(object: *const SmudgeClass) -> i32 {
    (*object).ID
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_coord(object: *const SmudgeClass) -> u32 {
    (*object).Coord
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_is_active(object: *const SmudgeClass) -> i32 {
    (*object).IsActive as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_is_down(object: *const SmudgeClass) -> i32 {
    (*object).IsDown as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_is_in_limbo(object: *const SmudgeClass) -> i32 {
    (*object).IsInLimbo as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_is_to_display(object: *const SmudgeClass) -> i32 {
    (*object).IsToDisplay as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_class_type(object: *const SmudgeClass) -> i32 {
    (*(*object).Class).Type as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_class_width(object: *const SmudgeClass) -> i32 {
    (*(*object).Class).Width
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_class_height(object: *const SmudgeClass) -> i32 {
    (*(*object).Class).Height
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_class_isbib(object: *const SmudgeClass) -> i32 {
    i32::from((*(*object).Class).IsBib)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_class_iscrater(object: *const SmudgeClass) -> i32 {
    i32::from((*(*object).Class).IsCrater)
}

// ---------------------------------------------------------------------------
// The INI surface, over the crate's own `CCINIClass` -- the same stub body the
// C++ half of the harness compiles.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_ini_reset() {
    *ini_mut() = CCINIClass::default();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_ini_add(
    section: *const c_char,
    entry: *const c_char,
    value: *const c_char,
) {
    CCINIClass::Add_Entry(ini_mut(), section, entry, value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_ini_count(section: *const c_char) -> i32 {
    CCINIClass::Entry_Count(ini_mut(), section)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_ini_entry(section: *const c_char, index: i32) -> *const c_char {
    CCINIClass::Get_Entry(ini_mut(), section, index)
}

/// The value stored under `section`/`entry`, or the empty string. The INI
/// reader's own `Get_String` is what the unit calls; this is the harness's
/// window into the same table.
#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_ini_value(
    section: *const c_char,
    entry: *const c_char,
) -> *const c_char {
    let ini = ini_mut();
    let mut i = 0;
    while i < ini.Count {
        let e = &ini.Entries[i as usize];
        if generated::smudge_strcaseeq_6(e.Section.as_ptr(), section)
            && generated::smudge_strcaseeq_6(e.Name.as_ptr(), entry)
        {
            return e.Value.as_ptr();
        }
        i += 1;
    }
    c"".as_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_read_ini() {
    SmudgeClass::Read_INI(ini_mut());
}

#[no_mangle]
pub unsafe extern "C" fn cnc_smudge_write_ini() {
    SmudgeClass::Write_INI(ini_mut());
}

#[test]
fn the_crate_is_wired() {
    // The shipped numbering the unit rests on, through the generated constants.
    assert_eq!(RTTI_SMUDGE, 17);
    assert_eq!(SMUDGE_COUNT, 15);
    assert_eq!(SMUDGE_BIB1, 12);
    assert_eq!(SMUDGE_NONE, -1);
    assert_eq!(HOUSE_NONE, -1);
    assert_eq!(MAP_CELL_W * MAP_CELL_H, 16384);
}

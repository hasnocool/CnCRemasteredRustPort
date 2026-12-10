//! `CrateClass` -- `REDALERT/CRATE.CPP`, translated.
//!
//! A crate is a map overlay that regenerates: `Create_Crate` clears the crate
//! this class already tracks, asks `Put_Crate` to place a new wood or water
//! crate on a clear cell, records the cell, and arms the countdown timer over
//! `Rule.CrateTime` minutes. `Remove_It` takes the overlay off the map and
//! invalidates the record. `Is_Here`, `Is_Valid` and `Is_Expired` are the small
//! inline predicates the rest of the game polls.
//!
//! The closure is de-virtualized, not rejected. `CRATE.CPP` includes
//! `function.h`, which is 17,441 preprocessed lines of the object model, but
//! measured the unit's live lines reach only:
//!
//!   * `Map`: `In_Radar`, `operator[]`, `Pick_Random_Location` and
//!     `Nearby_Location`, whose shipped bodies are transcribed in
//!     `cratestub.h` over a per-cell terrain flag;
//!   * `CellClass`: the `Overlay`/`OverlayData` pair and the reached
//!     `Is_Clear_To_Build`/`Redraw_Objects` shape;
//!   * `OverlayClass`, reached only through `new OverlayClass(type, cell)`,
//!     flattened to `OverlayClass::Mark`'s reached cell write;
//!   * `Rule`'s `CrateTime` and `WaterCrateChance`, `ScenarioInit`, `Frame`,
//!     and the two random helpers.
//!
//! Everything else the umbrella carries -- the object pool, the screens, the
//! rest of `MapClass` -- is not reached by these four bodies and is not
//! carried.
//!
//! **The constants are the risk.** The crate's choice is the shipped overlay
//! numbering (`OVERLAY_WOOD_CRATE` 21, `OVERLAY_STEEL_CRATE` 22,
//! `OVERLAY_WATER_CRATE` 24, `OVERLAY_NONE` -1), the locomotion numbering
//! (`SPEED_TRACK` 1, `SPEED_FLOAT` 4), and the clock
//! (`TICKS_PER_SECOND` 15, so `TICKS_PER_MINUTE` 900). The regen interval is
//! `Random_Pick(CrateTime * 450, CrateTime * 1800)` ticks, which
//! `tools/patch_crate_output.py` asserts from the shipped text.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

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

pub use generated::{fixed, CellClass, CrateClass, MapClass, OverlayType, RulesClass, SpeedType};

/// `DEFINES.H:3123`'s tick rate.
pub const TICKS_PER_SECOND: i32 = 15;

/// `DEFINES.H:3124`'s minute.
pub const TICKS_PER_MINUTE: i32 = TICKS_PER_SECOND * 60;

/// `DEFINES.H:514-515`'s map extent.
pub const MAP_CELL_W: i32 = 128;
pub const MAP_CELL_H: i32 = 128;
pub const MAP_CELL_TOTAL: usize = (MAP_CELL_W * MAP_CELL_H) as usize;

/// The shipped overlay values the crate names (`DEFINES.H:1523-1550`).
pub const OVERLAY_NONE: OverlayType = generated::OverlayType_OVERLAY_NONE;
pub const OVERLAY_SANDBAG_WALL: OverlayType = generated::OverlayType_OVERLAY_SANDBAG_WALL;
pub const OVERLAY_WOOD_CRATE: OverlayType = generated::OverlayType_OVERLAY_WOOD_CRATE;
pub const OVERLAY_STEEL_CRATE: OverlayType = generated::OverlayType_OVERLAY_STEEL_CRATE;
pub const OVERLAY_WATER_CRATE: OverlayType = generated::OverlayType_OVERLAY_WATER_CRATE;

/// The shipped locomotion values the crate passes (`DEFINES.H:3137-3144`).
pub const SPEED_FOOT: SpeedType = generated::SpeedType_SPEED_FOOT;
pub const SPEED_TRACK: SpeedType = generated::SpeedType_SPEED_TRACK;
pub const SPEED_FLOAT: SpeedType = generated::SpeedType_SPEED_FLOAT;

/// A cell's observable state: the shipped overlay pair, the declared terrain
/// flags the closure reduces the clearance predicates to, and how many times
/// the crate asked for a redraw.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct CellState {
    pub overlay: OverlayType,
    pub overlay_data: u8,
    pub clear_foot: bool,
    pub clear_float: bool,
    pub redraw_count: i32,
}

/// A crate: the cell it tracks and its countdown timer.
#[derive(Clone)]
pub struct Crate {
    raw: CrateClass,
}

impl Crate {
    /// `CrateClass(void) : Timer(NoInitClass()), Cell(-1) {}` -- no crate yet.
    pub fn new() -> Self {
        let mut raw: CrateClass = unsafe { std::mem::zeroed() };
        // The shipped constructor chains `Timer(NoInitClass())`; the stub
        // spellings that as a stopped timer at zero, and `Init` immediately
        // stops it again. Mirror the stub's bytes so both sides start alike.
        raw.Timer.DelayTime = 0;
        raw.Timer.Started = 0xFFFF_FFFF;
        raw.Timer.WasStarted = false;
        raw.Cell = -1;
        Self { raw }
    }

    /// `Init()`: forget the tracked crate and stop the timer.
    pub fn init(&mut self) {
        unsafe { generated::CrateClass::Init(&raw mut self.raw) }
    }

    /// `Create_Crate(cell)`: clear any tracked crate, place a new one, and arm
    /// the timer. Answers whether the placement succeeded.
    pub fn create_crate(&mut self, cell: i16) -> bool {
        unsafe { generated::CrateClass::Create_Crate(&raw mut self.raw, cell) }
    }

    /// `Remove_It()`: take the tracked crate off the map and invalidate it.
    pub fn remove_it(&mut self) -> bool {
        unsafe { generated::CrateClass::Remove_It(&raw mut self.raw) }
    }

    /// `Is_Here(cell)`: is the tracked crate in this cell?
    pub fn is_here(&self, cell: i16) -> bool {
        unsafe { generated::CrateClass::Is_Here(&raw const self.raw, cell) }
    }

    /// `Is_Expired()`: a valid crate whose countdown has reached zero.
    pub fn is_expired(&self) -> bool {
        unsafe { generated::CrateClass::Is_Expired(&raw const self.raw) }
    }

    /// `Is_Valid()`: is a cell being tracked?
    pub fn is_valid(&self) -> bool {
        unsafe { generated::CrateClass::Is_Valid(&raw const self.raw) }
    }

    /// The tracked cell, or `-1`.
    pub fn cell(&self) -> i16 {
        self.raw.Cell
    }

    /// The countdown's remaining ticks, through the shipped conversion.
    pub fn timer_value(&self) -> u32 {
        unsafe { generated::CDTimerClass_FrameTimerClass_::Value(&raw const self.raw.Timer) }
    }

    /// The countdown's armed value, in ticks.
    pub fn timer_delay(&self) -> u32 {
        self.raw.Timer.DelayTime
    }

    /// Is the countdown running (not stopped)?
    pub fn timer_started(&self) -> bool {
        self.raw.Timer.Started != 0xFFFF_FFFF
    }
}

impl Default for Crate {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// The world the closure runs against. These are the globals the shipped
// `GLOBALS.CPP` owns; the differential harness drives both sides through the
// same values.
// ---------------------------------------------------------------------------

/// The game's frame counter, which `CONQUER.CPP` advances once per frame.
pub fn frame() -> i32 {
    unsafe { *generated::crate_frame_mut() }
}

pub fn set_frame(value: i32) {
    unsafe { *generated::crate_frame_mut() = value }
}

/// `ScenarioInit`, the scenario loader's flag.
pub fn scenario_init() -> i32 {
    unsafe { *generated::crate_scenario_init_mut() }
}

pub fn set_scenario_init(value: i32) {
    unsafe { *generated::crate_scenario_init_mut() = value }
}

/// The deterministic generator the closure uses in place of `Scen.RandomNumber`.
pub fn random_seed() -> u32 {
    unsafe { *generated::crate_random_seed_mut() }
}

pub fn set_random_seed(value: u32) {
    unsafe { *generated::crate_random_seed_mut() = value }
}

/// Set `Rule.CrateTime` and `Rule.WaterCrateChance`, the two fields this unit
/// reads. `water_num / water_den` is the shipped `fixed` fraction.
pub fn set_rule(crate_time: i32, water_num: i32, water_den: i32) {
    unsafe {
        let rule = generated::crate_rule_mut();
        generated::fixed::construct_1(&raw mut rule.CrateTime, crate_time);
        generated::fixed::construct_2(&raw mut rule.WaterCrateChance, water_num, water_den);
    }
}

/// `Rule.CrateTime`, converted to a whole number.
pub fn crate_time() -> i32 {
    unsafe { generated::fixed::to_u32(&raw const generated::crate_rule_mut().CrateTime) as i32 }
}

/// `Rule.WaterCrateChance`, converted to a whole percentage.
pub fn water_crate_chance() -> i32 {
    unsafe {
        generated::fixed::to_u32(&raw const generated::crate_rule_mut().WaterCrateChance) as i32
    }
}

/// Reset the map to the shipped defaults: 128 by 128, every cell
/// `OVERLAY_NONE`, clear for both locomotion kinds, no redraws requested.
pub fn map_reset() {
    unsafe {
        let map = generated::crate_map_mut();
        map.MapCellX = 0;
        map.MapCellY = 0;
        map.MapCellWidth = MAP_CELL_W;
        map.MapCellHeight = MAP_CELL_H;
        map.PickRandomCalls = 0;
        map.NearbyCalls = 0;
        for cell in map.Cells.iter_mut() {
            *cell = default_cell();
        }
    }
}

fn default_cell() -> CellClass {
    CellClass {
        Overlay: OVERLAY_NONE,
        OverlayData: 0,
        Smudge: 0,
        IsFlagged: 0,
        ClearFoot: 1,
        ClearFloat: 1,
        RedrawCount: 0,
    }
}

/// Set the map's radar window, the way a scenario's map geometry is set.
pub fn map_configure(x: i32, y: i32, width: i32, height: i32) {
    unsafe {
        let map = generated::crate_map_mut();
        map.MapCellX = x;
        map.MapCellY = y;
        map.MapCellWidth = width;
        map.MapCellHeight = height;
    }
}

/// Set one cell's observable state.
pub fn map_set_cell(
    cell: i16,
    overlay: OverlayType,
    overlay_data: u8,
    clear_foot: bool,
    clear_float: bool,
) {
    unsafe {
        let map = generated::crate_map_mut();
        let index = cell as u16 as usize;
        let slot = &mut map.Cells[index];
        slot.Overlay = overlay;
        slot.OverlayData = overlay_data;
        slot.ClearFoot = clear_foot as u8;
        slot.ClearFloat = clear_float as u8;
        slot.RedrawCount = 0;
    }
}

/// Read one cell's observable state.
pub fn map_cell(cell: i16) -> CellState {
    unsafe {
        let map = generated::crate_map_mut();
        let slot = &map.Cells[cell as u16 as usize];
        CellState {
            overlay: slot.Overlay,
            overlay_data: slot.OverlayData,
            clear_foot: slot.ClearFoot != 0,
            clear_float: slot.ClearFloat != 0,
            redraw_count: slot.RedrawCount,
        }
    }
}

/// How many times `Map.Pick_Random_Location` has been asked.
pub fn map_pick_calls() -> i32 {
    unsafe { generated::crate_map_mut().PickRandomCalls }
}

/// How many times `Map.Nearby_Location` has been asked.
pub fn map_nearby_calls() -> i32 {
    unsafe { generated::crate_map_mut().NearbyCalls }
}

/// A cell index from a 7-bit pair, the way the map packs one.
pub fn xy_cell(x: i32, y: i32) -> i16 {
    unsafe { generated::XY_Cell_11(x, y) }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_crate_new() -> *mut Crate {
    Box::into_raw(Box::new(Crate::new()))
}

/// # Safety
/// `crate_` must come from `cnc_crate_new` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_crate_destroy(crate_: *mut Crate) {
    if !crate_.is_null() {
        drop(Box::from_raw(crate_));
    }
}

/// # Safety
/// `crate_` must be a live pointer from `cnc_crate_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_crate_init(crate_: *mut Crate) {
    if !crate_.is_null() {
        (*crate_).init();
    }
}

/// # Safety
/// `crate_` must be a live pointer from `cnc_crate_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_crate_create(crate_: *mut Crate, cell: i16) -> i32 {
    if crate_.is_null() {
        return 0;
    }
    (*crate_).create_crate(cell) as i32
}

/// # Safety
/// `crate_` must be a live pointer from `cnc_crate_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_crate_remove_it(crate_: *mut Crate) -> i32 {
    if crate_.is_null() {
        return 0;
    }
    (*crate_).remove_it() as i32
}

/// # Safety
/// `crate_` must be a live pointer from `cnc_crate_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_crate_is_here(crate_: *const Crate, cell: i16) -> i32 {
    if crate_.is_null() {
        return 0;
    }
    (*crate_).is_here(cell) as i32
}

/// # Safety
/// `crate_` must be a live pointer from `cnc_crate_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_crate_is_expired(crate_: *const Crate) -> i32 {
    if crate_.is_null() {
        return 0;
    }
    (*crate_).is_expired() as i32
}

/// # Safety
/// `crate_` must be a live pointer from `cnc_crate_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_crate_is_valid(crate_: *const Crate) -> i32 {
    if crate_.is_null() {
        return 0;
    }
    (*crate_).is_valid() as i32
}

/// # Safety
/// `crate_` must be a live pointer from `cnc_crate_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_crate_cell(crate_: *const Crate) -> i32 {
    if crate_.is_null() {
        return -1;
    }
    (*crate_).cell() as i32
}

/// # Safety
/// `crate_` must be a live pointer from `cnc_crate_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_crate_timer_value(crate_: *const Crate) -> u32 {
    if crate_.is_null() {
        return 0;
    }
    (*crate_).timer_value()
}

/// # Safety
/// `crate_` must be a live pointer from `cnc_crate_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_crate_timer_delay(crate_: *const Crate) -> u32 {
    if crate_.is_null() {
        return 0;
    }
    (*crate_).timer_delay()
}

/// # Safety
/// `crate_` must be a live pointer from `cnc_crate_new`.
#[no_mangle]
pub unsafe extern "C" fn cnc_crate_timer_started(crate_: *const Crate) -> i32 {
    if crate_.is_null() {
        return 0;
    }
    (*crate_).timer_started() as i32
}

// The world controls, in the same shape.

#[no_mangle]
pub extern "C" fn cnc_crate_set_seed(seed: u32) {
    set_random_seed(seed)
}

#[no_mangle]
pub extern "C" fn cnc_crate_get_seed() -> u32 {
    random_seed()
}

#[no_mangle]
pub extern "C" fn cnc_crate_set_frame(value: i32) {
    set_frame(value)
}

#[no_mangle]
pub extern "C" fn cnc_crate_get_frame() -> i32 {
    frame()
}

#[no_mangle]
pub extern "C" fn cnc_crate_set_scenario_init(value: i32) {
    set_scenario_init(value)
}

#[no_mangle]
pub extern "C" fn cnc_crate_get_scenario_init() -> i32 {
    scenario_init()
}

#[no_mangle]
pub extern "C" fn cnc_crate_set_rule(crate_time: i32, water_num: i32, water_den: i32) {
    set_rule(crate_time, water_num, water_den)
}

#[no_mangle]
pub extern "C" fn cnc_crate_get_crate_time() -> i32 {
    crate_time()
}

#[no_mangle]
pub extern "C" fn cnc_crate_get_water_chance() -> i32 {
    water_crate_chance()
}

#[no_mangle]
pub extern "C" fn cnc_crate_map_reset() {
    map_reset()
}

#[no_mangle]
pub extern "C" fn cnc_crate_map_configure(x: i32, y: i32, width: i32, height: i32) {
    map_configure(x, y, width, height)
}

#[no_mangle]
pub extern "C" fn cnc_crate_map_set_cell(
    cell: i16,
    overlay: i32,
    overlay_data: i32,
    clear_foot: i32,
    clear_float: i32,
) {
    map_set_cell(
        cell,
        overlay as OverlayType,
        overlay_data as u8,
        clear_foot != 0,
        clear_float != 0,
    )
}

#[no_mangle]
pub extern "C" fn cnc_crate_map_get_overlay(cell: i16) -> i32 {
    map_cell(cell).overlay as i32
}

#[no_mangle]
pub extern "C" fn cnc_crate_map_get_overlay_data(cell: i16) -> i32 {
    map_cell(cell).overlay_data as i32
}

#[no_mangle]
pub extern "C" fn cnc_crate_map_get_clear_foot(cell: i16) -> i32 {
    map_cell(cell).clear_foot as i32
}

#[no_mangle]
pub extern "C" fn cnc_crate_map_get_clear_float(cell: i16) -> i32 {
    map_cell(cell).clear_float as i32
}

#[no_mangle]
pub extern "C" fn cnc_crate_map_get_redraw(cell: i16) -> i32 {
    map_cell(cell).redraw_count
}

#[no_mangle]
pub extern "C" fn cnc_crate_map_pick_calls() -> i32 {
    map_pick_calls()
}

#[no_mangle]
pub extern "C" fn cnc_crate_map_nearby_calls() -> i32 {
    map_nearby_calls()
}

#[no_mangle]
pub extern "C" fn cnc_crate_xy_cell(x: i32, y: i32) -> i16 {
    xy_cell(x, y)
}

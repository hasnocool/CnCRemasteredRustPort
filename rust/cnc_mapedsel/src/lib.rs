//! `MapEditClass` selection routines from `REDALERT/MAPEDSEL.CPP`,
//! translated.
//!
//! The map-editor object-selection slice: `Select_Object` (click
//! pick with unselect/popup on change), `Select_Next` (advance to
//! the map's next object and scroll the tactical view to it),
//! `Popup_Controls` (rebuild the bottom gadget row for the current
//! selection: none / non-techno / techno / building), `Grab_Object`
//! and `Move_Grabbed_Object` (lift, reposition with infantry
//! free-spot handling and building base-node fixup, drop), and
//! `Change_House` (reassign a techno's owning house).
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR`, which the
//! shipped build never defines (measured 0 own live lines with
//! `--defines shipped`); per the assignment this unit is translated
//! with the guard defined in the stub header (the `cnc_mcimovie`
//! precedent), so the shipped body reaches the translator verbatim.
//!
//! **The closure** (`cpp/extracted/mapedsel/mapedselstub.h`)
//! carries the reached slice over a scripted recorder: the
//! `MouseClass` selection state, the object/techno/building/
//! infantry table, popup gadgets with add/remove sequence capture,
//! coordinate helpers with the shipped `INLINE.H` formulas, and
//! the AI-base node list. The stub TU is translated with the unit;
//! this crate mirrors the record accessors.
//! `tools/patch_mapedsel_output.py` flattens the class chains and
//! stabilises the recorder names.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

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

pub use generated::{
    BaseClass, BaseNode, BuildingClass, GadgetClass, HouseClass, HousesType, InfantryClass,
    MapClass, MapEditClass, MapedselStubRecord, MissionType, MouseClass, ObjectClass,
    ObjectTypeClass, SelectedObjectsType, TechnoClass, TechnoTypeClass,
};

use std::ffi::{c_char, c_void, CStr};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- safe wrapper ------------------------------------------------------------

/// One `MapEditClass` editor object (zero-initialised selection state).
pub struct MapEdit {
    raw: *mut MapEditClass,
}

impl MapEdit {
    pub fn new() -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<MapEditClass>() }));
        Self { raw }
    }

    pub fn raw(&self) -> *mut MapEditClass {
        self.raw
    }

    pub fn select_object(&mut self) -> i32 {
        unsafe { MapEditClass::Select_Object(self.raw) }
    }

    pub fn select_next(&mut self) {
        unsafe { MapEditClass::Select_Next(self.raw) }
    }

    pub fn popup_controls(&mut self) {
        unsafe { MapEditClass::Popup_Controls(self.raw) }
    }

    pub fn grab_object(&mut self) {
        unsafe { MapEditClass::Grab_Object(self.raw) }
    }

    pub fn move_grabbed_object(&mut self) -> i32 {
        unsafe { MapEditClass::Move_Grabbed_Object(self.raw) }
    }

    pub fn change_house(&mut self, house: HousesType) -> bool {
        unsafe { MapEditClass::Change_House(self.raw, house) }
    }
}

impl Drop for MapEdit {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut MapedselStubRecord {
    init();
    unsafe { generated::CNC_MAPEDSEL_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_MAPEDSEL_Record_Reset() }
}

pub fn mouse_set(x: i32, y: i32) {
    unsafe { generated::CNC_MAPEDSEL_Mouse_Set(x, y) }
}

pub fn click_cell_set(cell: i32) {
    unsafe { generated::CNC_MAPEDSEL_ClickCell_Set(cell) }
}

pub fn cell_object_set(idx: i32) {
    unsafe { generated::CNC_MAPEDSEL_CellObject_Set(idx) }
}

pub fn next_object_set(idx: i32) {
    unsafe { generated::CNC_MAPEDSEL_NextObject_Set(idx) }
}

pub fn spot_free_set(result: i32) {
    unsafe { generated::CNC_MAPEDSEL_SpotFree_Set(result) }
}

pub fn closest_spot_set(coord: i64) {
    unsafe { generated::CNC_MAPEDSEL_ClosestSpot_Set(coord) }
}

pub fn pixel_coord_set(coord: i64) {
    unsafe { generated::CNC_MAPEDSEL_PixelCoord_Set(coord) }
}

pub fn can_enter_set(result: i32) {
    unsafe { generated::CNC_MAPEDSEL_CanEnter_Set(result) }
}

pub fn house_null_set(value: i32) {
    unsafe { generated::CNC_MAPEDSEL_HouseNull_Set(value) }
}

pub fn scenario_init_set(value: i32) {
    init();
    unsafe { *generated::ScenarioInit_22_get_mut() = value }
}

// --- object table / selection helpers ----------------------------------------

fn object_ptr(idx: i32) -> *mut BuildingClass {
    unsafe {
        let table = generated::ObjectTable_24_get_mut();
        &mut table[idx as usize] as *mut BuildingClass
    }
}

fn house_index(ptr: *mut HouseClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let table = generated::HouseTable_26_get();
        let base = table.as_ptr() as usize;
        ((ptr as usize - base) / std::mem::size_of::<HouseClass>()) as i64
    }
}

/// Object field pokes: 0 Coord, 1 Strength, 2 RTTI, 3 IsTechno,
/// 4 IsInfantry, 5 Mission, 6 HealthRatio, 7 OwnerHouse,
/// 8 PrimaryFacing, 9 IsAllowedToSell, 10 IsToRebuild,
/// 11 TypeRTTI, 12 TypeIsTurret.
pub fn object_set(idx: i32, field: i32, value: i64) {
    init();
    unsafe {
        let o = &mut *object_ptr(idx);
        match field {
            0 => o.Coord = value as i32,
            1 => o.Strength = value as i32,
            2 => o.RTTI = value as i32,
            3 => o.IsTechnoFlag = value != 0,
            4 => o.IsInfantryFlag = value != 0,
            5 => o.Mission = value as i32,
            6 => o.HealthRatio = value as i32,
            7 => o.OwnerHouse = value as HousesType,
            8 => o.PrimaryFacing = value as i32,
            9 => o.IsAllowedToSell = value != 0,
            10 => o.IsToRebuild = value != 0,
            11 => (*o.TypePtr).RTTI = value as i32,
            12 => (*o.TypePtr).IsTurretEquipped = value != 0,
            _ => {}
        }
    }
}

pub fn object_get(idx: i32, field: i32) -> i64 {
    init();
    unsafe {
        let o = &*object_ptr(idx);
        match field {
            0 => o.Coord as i64,
            1 => o.Strength as i64,
            2 => o.RTTI as i64,
            3 => o.IsTechnoFlag as i64,
            4 => o.IsInfantryFlag as i64,
            5 => o.Mission as i64,
            6 => o.HealthRatio as i64,
            7 => o.OwnerHouse as i64,
            8 => o.PrimaryFacing as i64,
            9 => o.IsAllowedToSell as i64,
            10 => o.IsToRebuild as i64,
            11 => (*o.TypePtr).RTTI as i64,
            12 => (*o.TypePtr).IsTurretEquipped as i64,
            13 => house_index(o.House),
            14 => o.IsOwnedByPlayer as i64,
            _ => 0,
        }
    }
}

pub fn current_clear() {
    init();
    unsafe {
        (*generated::CurrentObject_16_get_mut()).Count_ = 0;
    }
}

pub fn current_add(idx: i32) {
    init();
    unsafe {
        let cur = generated::CurrentObject_16_get_mut();
        if (*cur).Count_ < 16 {
            (*cur).Items[(*cur).Count_ as usize] = object_ptr(idx) as *mut ObjectClass;
            (*cur).Count_ += 1;
        }
    }
}

pub fn base_add_node(obj_idx: i32, cell: i64) {
    init();
    unsafe {
        let base = generated::Base_15_get_mut();
        if (*base).NodeCount < 4 {
            let n = (*base).NodeCount as usize;
            (*base).Nodes[n].Building = object_ptr(obj_idx);
            (*base).Nodes[n].Cell = cell as i32;
            (*base).NodeCount += 1;
        }
    }
}

pub fn base_clear() {
    init();
    unsafe {
        (*generated::Base_15_get_mut()).NodeCount = 0;
    }
}

pub fn player_set(idx: i32) {
    init();
    unsafe {
        *generated::PlayerPtr_14_get_mut() = HouseClass::As_Pointer(idx);
    }
}

pub fn new_gadget(id: i32) -> *mut GadgetClass {
    init();
    let g = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<GadgetClass>() }));
    unsafe { (*g).Id = id };
    g
}

pub fn destroy_gadget(ptr: *mut GadgetClass) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr)) };
    }
}

/// Button-field pokes: 0 HouseList, 1 MissionList, 2 HealthGauge,
/// 3 FacingDial, 4 MapArea, 5 HealthText, 6 Sellable, 7 Rebuildable,
/// 8 BaseGauge, 9 BaseLabel.
pub fn set_button(m: *mut MapEditClass, which: i32, gadget: *mut GadgetClass) {
    unsafe {
        match which {
            0 => (*m).HouseList = gadget,
            1 => (*m).MissionList = gadget,
            2 => (*m).HealthGauge = gadget,
            3 => (*m).FacingDial = gadget,
            4 => (*m).MapArea = gadget,
            5 => (*m).HealthText = gadget,
            6 => (*m).Sellable = gadget,
            7 => (*m).Rebuildable = gadget,
            8 => (*m).BaseGauge = gadget,
            9 => (*m).BaseLabel = gadget,
            _ => {}
        }
    }
}

/// MapEdit field pokes: 0 ZoneCell, 1 TacticalCoord, 2 TacPixelX,
/// 3 TacPixelY, 4 TacLeptonWidth, 5 TacLeptonHeight, 6 GrabOffset,
/// 7 GrabbedObjectIdx.
pub fn set_field(m: *mut MapEditClass, field: i32, value: i64) {
    unsafe {
        match field {
            0 => (*m).ZoneCell = value as i32,
            1 => (*m).TacticalCoord = value as i32,
            2 => (*m).TacPixelX = value as i32,
            3 => (*m).TacPixelY = value as i32,
            4 => (*m).TacLeptonWidth = value as i16,
            5 => (*m).TacLeptonHeight = value as i16,
            6 => (*m).GrabOffset = value as i32,
            7 => {
                (*m).GrabbedObject = if value < 0 {
                    std::ptr::null_mut()
                } else {
                    object_ptr(value as i32) as *mut ObjectClass
                }
            }
            _ => {}
        }
    }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_mapedsel_snapshot`).
pub const SNAPSHOT_LEN: usize = 90;

fn hash_cstr(ptr: *const c_char) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    let bytes = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    hash_bytes(bytes)
}

fn hash_bytes(bytes: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &b in bytes {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn hash_seq(seq: &[i32]) -> i64 {
    let mut h: u64 = 5381;
    for &v in seq {
        h = h.wrapping_mul(33).wrapping_add(v as u64);
    }
    h as i64
}

fn object_idx(ptr: *mut ObjectClass) -> i64 {
    if ptr.is_null() {
        -1
    } else {
        unsafe { (*ptr).Idx as i64 }
    }
}

/// The numeric snapshot: MapEdit fields, gadget states, then the
/// recorder counters and sequences.
pub fn snapshot_values(m: *const MapEditClass) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let cur = &*generated::CurrentObject_16_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !m.is_null() {
            let this = &*m;
            out[0] = cur.Count_ as i64;
            out[1] = if cur.Count_ > 0 {
                object_idx(cur.Items[0])
            } else {
                -1
            };
            out[2] = object_idx(this.GrabbedObject);
            out[3] = this.GrabOffset as i64;
            out[4] = this.ZoneCell as i64;
            out[5] = this.TacticalCoord as i64;
            out[6] = this.TacPixelX as i64;
            out[7] = this.TacPixelY as i64;
            out[8] = this.TacLeptonWidth as i64;
            out[9] = this.TacLeptonHeight as i64;
            let gadgets = [
                this.HouseList,
                this.MissionList,
                this.HealthGauge,
                this.FacingDial,
                this.MapArea,
                this.HealthText,
                this.Sellable,
                this.Rebuildable,
                this.BaseGauge,
                this.BaseLabel,
            ];
            for (i, g) in gadgets.iter().enumerate() {
                if !g.is_null() {
                    out[12 + i] = (**g).SelectedIndex as i64;
                    out[22 + i] = (**g).Value as i64;
                    out[32 + i] = (**g).Direction as i64;
                    out[42 + i] = (**g).OnOff as i64;
                }
            }
        }
        out[10] = *generated::ScenarioInit_22_get() as i64;
        out[11] = hash_cstr(generated::HealthBuf_19_get().as_ptr());
        out[52] = r.SelectCalls as i64;
        out[53] = r.LastSelectedIdx as i64;
        out[54] = r.UnselectCalls as i64;
        out[55] = r.SetTacticalCalls as i64;
        out[56] = r.LastTacticalCoord;
        out[57] = r.ScenarioInitAtTactical as i64;
        out[58] = r.DefaultMouseCalls as i64;
        out[59] = r.LastDefaultMouse as i64;
        out[60] = r.OverrideMouseCalls as i64;
        out[61] = r.LastOverrideMouse as i64;
        out[62] = r.HidClearCalls as i64;
        out[63] = r.FlagRedrawCalls as i64;
        out[64] = r.LastFlagRedraw as i64;
        out[65] = r.ClickCellCalcCalls as i64;
        out[66] = r.LastClickX as i64;
        out[67] = r.LastClickY as i64;
        out[68] = r.CellObjectCalls as i64;
        out[69] = r.NextObjectCalls as i64;
        out[70] = r.AddButtonCalls as i64;
        out[71] = hash_seq(&r.AddSeq[..r.AddSeqLen.max(0) as usize]);
        out[72] = r.RemoveButtonCalls as i64;
        out[73] = hash_seq(&r.RemoveSeq[..r.RemoveSeqLen.max(0) as usize]);
        out[74] = r.MarkCalls as i64;
        out[75] = r.LastMark as i64;
        out[76] = r.LastMarkIdx as i64;
        out[77] = r.CanEnterCalls as i64;
        out[78] = r.LastCanEnterCell as i64;
        out[79] = r.SpotFreeCalls as i64;
        out[80] = r.ClosestCalls as i64;
        out[81] = r.ClearOccupyCalls as i64;
        out[82] = r.LastClearOccupyCoord;
        out[83] = r.SetOccupyCalls as i64;
        out[84] = r.LastSetOccupyCoord;
        out[85] = r.PlayerHouseIdx as i64;
        out[86] = r.HouseNullLast as i64;
        out[87] = r.BaseIsNodeCalls as i64;
        out[88] = r.BaseGetNodeCalls as i64;
        let base = &*generated::Base_15_get();
        out[89] = if base.NodeCount > 0 {
            base.Nodes[0].Cell as i64
        } else {
            0
        };
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_new() -> *mut c_void {
    Box::into_raw(Box::new(MapEdit::new())) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut MapEdit));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_select_object(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEdit)).select_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_select_next(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).select_next()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_popup_controls(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).popup_controls()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_grab_object(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).grab_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_move_grabbed_object(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEdit)).move_grabbed_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_change_house(ptr: *mut c_void, house: i32) -> i32 {
    (*(ptr as *mut MapEdit)).change_house(house as HousesType) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_record_get() -> *mut MapedselStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_mouse_set(x: i32, y: i32) {
    mouse_set(x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_click_cell_set(cell: i32) {
    click_cell_set(cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_cell_object_set(idx: i32) {
    cell_object_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_next_object_set(idx: i32) {
    next_object_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_spot_free_set(result: i32) {
    spot_free_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_closest_spot_set(coord: i64) {
    closest_spot_set(coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_pixel_coord_set(coord: i64) {
    pixel_coord_set(coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_can_enter_set(result: i32) {
    can_enter_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_house_null_set(value: i32) {
    house_null_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_scenario_init_set(value: i32) {
    scenario_init_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_object_set(idx: i32, field: i32, value: i64) {
    object_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_object_get(idx: i32, field: i32) -> i64 {
    object_get(idx, field)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_current_clear() {
    current_clear()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_current_add(idx: i32) {
    current_add(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_base_add_node(obj_idx: i32, cell: i64) {
    base_add_node(obj_idx, cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_base_clear() {
    base_clear()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_player_set(idx: i32) {
    player_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_new_gadget(id: i32) -> *mut GadgetClass {
    new_gadget(id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_destroy_gadget(ptr: *mut GadgetClass) {
    destroy_gadget(ptr)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_set_button(
    ptr: *mut c_void,
    which: i32,
    gadget: *mut GadgetClass,
) {
    set_button((*(ptr as *mut MapEdit)).raw, which, gadget)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_set_field(ptr: *mut c_void, field: i32, value: i64) {
    set_field((*(ptr as *mut MapEdit)).raw, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_snapshot(ptr: *mut c_void, out: *mut i64, len: i32) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let raw = if ptr.is_null() {
        std::ptr::null()
    } else {
        (*(ptr as *mut MapEdit)).raw
    };
    let values = snapshot_values(raw);
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_sizeof() -> i32 {
    std::mem::size_of::<MapEditClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_unused(_p: *mut c_void) {}

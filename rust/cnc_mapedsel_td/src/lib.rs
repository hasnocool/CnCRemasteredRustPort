//! `MapEditClass` selection routines from `TIBERIANDAWN/MAPEDSEL.CPP`,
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
//! **The closure** (`cpp/extracted/mapedsel_td/mapedseltdstub.h`)
//! carries the reached slice over a scripted recorder: the
//! `MouseClass` selection state, the object/techno/building/
//! infantry table, popup gadgets with add/remove sequence capture,
//! coordinate helpers with the shipped `INLINE.H` formulas, and
//! the AI-base node list. The stub TU is translated with the unit;
//! this crate mirrors the record accessors.
//! `tools/patch_mapedsel_td_output.py` flattens the class chains and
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
    MapClass, MapEditClass, MapedselTdStubRecord, MissionType, MouseClass, ObjectClass,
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

pub fn record_get() -> *mut MapedselTdStubRecord {
    init();
    unsafe { generated::CNC_MAPEDSEL_TD_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_MAPEDSEL_TD_Record_Reset() }
}

pub fn mouse_set(x: i32, y: i32) {
    unsafe { generated::CNC_MAPEDSEL_TD_Mouse_Set(x, y) }
}

pub fn click_cell_set(cell: i32) {
    unsafe { generated::CNC_MAPEDSEL_TD_ClickCell_Set(cell) }
}

pub fn cell_object_set(idx: i32) {
    unsafe { generated::CNC_MAPEDSEL_TD_CellObject_Set(idx) }
}

pub fn next_object_set(idx: i32) {
    unsafe { generated::CNC_MAPEDSEL_TD_NextObject_Set(idx) }
}

pub fn spot_free_set(result: i32) {
    unsafe { generated::CNC_MAPEDSEL_TD_SpotFree_Set(result) }
}

pub fn closest_spot_set(coord: i64) {
    unsafe { generated::CNC_MAPEDSEL_TD_ClosestSpot_Set(coord) }
}

pub fn pixel_coord_set(coord: i64) {
    unsafe { generated::CNC_MAPEDSEL_TD_PixelCoord_Set(coord) }
}

pub fn can_enter_set(result: i32) {
    unsafe { generated::CNC_MAPEDSEL_TD_CanEnter_Set(result) }
}

pub fn house_null_set(value: i32) {
    unsafe { generated::CNC_MAPEDSEL_TD_HouseNull_Set(value) }
}

pub fn scenario_init_set(value: i32) {
    init();
    unsafe { *generated::ScenarioInit_25_get_mut() = value }
}

// --- object table / selection helpers ----------------------------------------

fn object_ptr(idx: i32) -> *mut BuildingClass {
    unsafe {
        let table = generated::ObjectTable_27_get_mut();
        &mut table[idx as usize] as *mut BuildingClass
    }
}

fn house_index(ptr: *mut HouseClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let table = generated::HouseTable_29_get();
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
        (*generated::CurrentObject_18_get_mut()).Count_ = 0;
    }
}

pub fn current_add(idx: i32) {
    init();
    unsafe {
        let cur = generated::CurrentObject_18_get_mut();
        if (*cur).Count_ < 16 {
            (*cur).Items[(*cur).Count_ as usize] = object_ptr(idx) as *mut ObjectClass;
            (*cur).Count_ += 1;
        }
    }
}

pub fn base_add_node(obj_idx: i32, cell: i64) {
    init();
    unsafe {
        let base = generated::Base_17_get_mut();
        if (*base).NodeCount < 4 {
            let n = (*base).NodeCount as usize;
            (*base).Nodes[n].Building = object_ptr(obj_idx);
            (*base).Nodes[n].Coord = cell as i32;
            (*base).NodeCount += 1;
        }
    }
}

pub fn base_clear() {
    init();
    unsafe {
        (*generated::Base_17_get_mut()).NodeCount = 0;
    }
}

pub fn player_set(idx: i32) {
    init();
    unsafe {
        *generated::PlayerPtr_16_get_mut() = HouseClass::As_Pointer(idx);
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

/// Button-field pokes: 0 GDIButton, 1 NODButton, 2 NeutralButton,
/// 3 Multi1Button, 4 Multi2Button, 5 Multi3Button, 6 Multi4Button,
/// 7 MissionList, 8 HealthGauge, 9 FacingDial, 10 MapArea,
/// 11 HealthText, 12 BaseGauge, 13 BaseLabel.
pub fn set_button(m: *mut MapEditClass, which: i32, gadget: *mut GadgetClass) {
    unsafe {
        match which {
            0 => (*m).GDIButton = gadget,
            1 => (*m).NODButton = gadget,
            2 => (*m).NeutralButton = gadget,
            3 => (*m).Multi1Button = gadget,
            4 => (*m).Multi2Button = gadget,
            5 => (*m).Multi3Button = gadget,
            6 => (*m).Multi4Button = gadget,
            7 => (*m).MissionList = gadget,
            8 => (*m).HealthGauge = gadget,
            9 => (*m).FacingDial = gadget,
            10 => (*m).MapArea = gadget,
            11 => (*m).HealthText = gadget,
            12 => (*m).BaseGauge = gadget,
            13 => (*m).BaseLabel = gadget,
            _ => {}
        }
    }
}

pub fn verify_house_set(result: i32) {
    unsafe { generated::CNC_MAPEDSEL_TD_VerifyHouse_Set(result) }
}

pub fn scen_player_set(value: i32) {
    unsafe { generated::CNC_MAPEDSEL_TD_ScenPlayer_Set(value) }
}

pub fn buttons_set(is_null: i32) {
    unsafe { generated::CNC_MAPEDSEL_TD_Buttons_Set(is_null) }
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

/// One `i64` per numeric snapshot slot (see `cnc_mapedsel_td_snapshot`).
pub const SNAPSHOT_LEN: usize = 130;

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
        let cur = &*generated::CurrentObject_18_get();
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
                this.GDIButton,
                this.NODButton,
                this.NeutralButton,
                this.Multi1Button,
                this.Multi2Button,
                this.Multi3Button,
                this.Multi4Button,
                this.MissionList,
                this.HealthGauge,
                this.FacingDial,
                this.MapArea,
                this.HealthText,
                this.BaseGauge,
                this.BaseLabel,
            ];
            for (i, g) in gadgets.iter().enumerate() {
                if !g.is_null() {
                    out[12 + i] = (**g).SelectedIndex as i64;
                    out[26 + i] = (**g).Value as i64;
                    out[40 + i] = (**g).Direction as i64;
                    out[54 + i] = (**g).OnOff as i64;
                }
            }
        }
        out[68] = *generated::ScenarioInit_25_get() as i64;
        out[69] = hash_cstr(generated::HealthBuf_22_get().as_ptr());
        out[70] = r.SelectCalls as i64;
        out[71] = r.LastSelectedIdx as i64;
        out[72] = r.UnselectCalls as i64;
        out[73] = r.SetTacticalCalls as i64;
        out[74] = r.LastTacticalCoord;
        out[75] = r.ScenarioInitAtTactical as i64;
        out[76] = r.DefaultMouseCalls as i64;
        out[77] = r.LastDefaultMouse as i64;
        out[78] = r.OverrideMouseCalls as i64;
        out[79] = r.LastOverrideMouse as i64;
        out[80] = r.HidClearCalls as i64;
        out[81] = r.FlagRedrawCalls as i64;
        out[82] = r.LastFlagRedraw as i64;
        out[83] = r.ClickCellCalcCalls as i64;
        out[84] = r.LastClickX as i64;
        out[85] = r.LastClickY as i64;
        out[86] = r.CellObjectCalls as i64;
        out[87] = r.NextObjectCalls as i64;
        out[88] = r.AddButtonCalls as i64;
        out[89] = hash_seq(&r.AddSeq[..r.AddSeqLen.max(0) as usize]);
        out[90] = r.RemoveButtonCalls as i64;
        out[91] = hash_seq(&r.RemoveSeq[..r.RemoveSeqLen.max(0) as usize]);
        out[92] = r.MarkCalls as i64;
        out[93] = r.LastMark as i64;
        out[94] = r.LastMarkIdx as i64;
        out[95] = r.CanEnterCalls as i64;
        out[96] = r.LastCanEnterCell as i64;
        out[97] = r.SpotFreeCalls as i64;
        out[98] = r.ClosestCalls as i64;
        out[99] = r.ClearOccupyCalls as i64;
        out[100] = r.LastClearOccupyCoord;
        out[101] = r.SetOccupyCalls as i64;
        out[102] = r.LastSetOccupyCoord;
        out[103] = r.PlayerHouseIdx as i64;
        out[104] = r.HouseNullLast as i64;
        out[105] = r.BaseIsNodeCalls as i64;
        out[106] = r.BaseGetNodeCalls as i64;
        let base = &*generated::Base_17_get();
        out[107] = if base.NodeCount > 0 {
            base.Nodes[0].Coord as i64
        } else {
            0
        };
        out[108] = r.VerifyHouseCalls as i64;
        out[109] = r.LastVerifyHouse as i64;
        out[110] = r.SetHouseButtonsCalls as i64;
        out[111] = r.LastSetHouseButtonsHouse as i64;
        out[112] = r.LastSetHouseButtonsBase as i64;
        out[113] = *generated::ScenPlayer_13_get() as i64;
        out[114] = if (*generated::Buttons_21_get()).is_null() {
            1
        } else {
            0
        };
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_new() -> *mut c_void {
    Box::into_raw(Box::new(MapEdit::new())) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut MapEdit));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_select_object(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEdit)).select_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_select_next(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).select_next()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_popup_controls(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).popup_controls()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_grab_object(ptr: *mut c_void) {
    (*(ptr as *mut MapEdit)).grab_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_move_grabbed_object(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEdit)).move_grabbed_object()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_change_house(ptr: *mut c_void, house: i32) -> i32 {
    (*(ptr as *mut MapEdit)).change_house(house as HousesType) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_record_get() -> *mut MapedselTdStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_mouse_set(x: i32, y: i32) {
    mouse_set(x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_click_cell_set(cell: i32) {
    click_cell_set(cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_cell_object_set(idx: i32) {
    cell_object_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_next_object_set(idx: i32) {
    next_object_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_spot_free_set(result: i32) {
    spot_free_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_closest_spot_set(coord: i64) {
    closest_spot_set(coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_pixel_coord_set(coord: i64) {
    pixel_coord_set(coord)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_can_enter_set(result: i32) {
    can_enter_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_house_null_set(value: i32) {
    house_null_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_scenario_init_set(value: i32) {
    scenario_init_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_object_set(idx: i32, field: i32, value: i64) {
    object_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_object_get(idx: i32, field: i32) -> i64 {
    object_get(idx, field)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_current_clear() {
    current_clear()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_current_add(idx: i32) {
    current_add(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_base_add_node(obj_idx: i32, cell: i64) {
    base_add_node(obj_idx, cell)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_base_clear() {
    base_clear()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_player_set(idx: i32) {
    player_set(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_new_gadget(id: i32) -> *mut GadgetClass {
    new_gadget(id)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_destroy_gadget(ptr: *mut GadgetClass) {
    destroy_gadget(ptr)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_set_button(
    ptr: *mut c_void,
    which: i32,
    gadget: *mut GadgetClass,
) {
    set_button((*(ptr as *mut MapEdit)).raw, which, gadget)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_set_field(ptr: *mut c_void, field: i32, value: i64) {
    set_field((*(ptr as *mut MapEdit)).raw, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_verify_house_set(result: i32) {
    verify_house_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_scen_player_set(value: i32) {
    scen_player_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_buttons_set(is_null: i32) {
    buttons_set(is_null)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_snapshot(
    ptr: *mut c_void,
    out: *mut i64,
    len: i32,
) -> i32 {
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
pub unsafe extern "C" fn cnc_mapedsel_td_sizeof() -> i32 {
    std::mem::size_of::<MapEditClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedsel_td_unused(_p: *mut c_void) {}

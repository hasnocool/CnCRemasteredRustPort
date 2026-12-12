//! `MapEditClass` scenario-dialog routines from
//! `REDALERT/MAPEDDLG.CPP`, translated.
//!
//! The scenario-editor dialogs: `New_Scenario`, `Load_Scenario`,
//! `Save_Scenario`, `Pick_Scenario` (scenario number/player/dir/var
//! picker), `Size_Map` (draggable map bounds), `Scenario_Dialog`
//! (global scenario parameters), `Handle_Triggers` (the
//! select/edit/new/delete loop), and `Select_Trigger`.
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR`, which the
//! shipped build never defines (measured 0 own live lines with
//! `--defines shipped`); per the `cnc_mapedtm` precedent this unit
//! is translated with the guard defined in the stub header, so the
//! shipped body reaches the translator verbatim.
//!
//! **The closure** (`cpp/extracted/mapeddlg/mapeddlgstub.h`) carries
//! the reached slice over a scripted recorder: `Scen`/`Session`
//! state, `HouseClass`/`HouseStaticClass` tables, trigger types
//! with a scriptable failing `operator new`, gadget/dialog
//! recorders with a scripted `Input()` queue, and the `LogicPage`
//! drawing recorders. The stub TU is translated with the unit;
//! this crate mirrors the record accessors.
//! `tools/patch_mapeddlg_output.py` flattens the gadget chains,
//! routes `new TriggerTypeClass()` through the stub's scripted
//! `operator new`, and stabilises the recorder names.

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
    BaseClass, CCPtr_TriggerTypeClass_, CellClass, CheckBoxClass, CheckListClass, ControlClass,
    DropListClass, EditClass, GadgetClass, GraphicBufferClass, GraphicViewPortClass, HouseClass,
    HouseStaticClass, HouseTypeClass, ListClass, MapEditClass, MapeddlgStubRecord, MouseClass,
    ObjectClass, PaletteClass, PlayerListClass, RemapControlType, ScenarioClass, SessionClass,
    SliderClass, StaticButtonClass, TListClass_CCPtr_TriggerTypeClass__, TemplateTypeClass,
    TerrainClass, TerrainTypeClass, TextButtonClass, ThemeClass, TriggerTypeClass,
    TriggerTypesClass,
};

pub type HousesType = i32;
pub type ScenarioPlayerType = generated::ScenarioPlayerType;
pub type ScenarioDirType = generated::ScenarioDirType;
pub type ScenarioVarType = generated::ScenarioVarType;
pub type TheaterType = i32;
pub type ThemeType = i32;
pub type VQType = i32;
pub type SourceType = i32;

use std::ffi::{c_char, c_void};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- safe wrapper ------------------------------------------------------------

/// One `MapEditClass` editor object (dialog state).
pub struct MapEditDlg {
    raw: *mut MapEditClass,
}

fn trigger_table_index(ptr: *const TriggerTypeClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::TriggerTable_46_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<TriggerTypeClass>();
        if off < 16 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

impl MapEditDlg {
    pub fn new() -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<MapEditClass>() }));
        unsafe {
            (*raw).Changed = 0;
            (*raw).CurTrigger = std::ptr::null_mut();
            (*raw).LastHouse = 8; // HOUSE_GOOD (stub ctor default)
        }
        Self { raw }
    }

    pub fn raw(&self) -> *mut MapEditClass {
        self.raw
    }

    pub fn new_scenario(&mut self) -> i32 {
        unsafe { MapEditClass::New_Scenario(self.raw) }
    }

    pub fn load_scenario(&mut self) -> i32 {
        unsafe { MapEditClass::Load_Scenario(self.raw) }
    }

    pub fn save_scenario(&mut self) -> i32 {
        unsafe { MapEditClass::Save_Scenario(self.raw) }
    }

    pub fn pick_scenario(
        &mut self,
        caption: *const c_char,
        scen_num: &mut i32,
        player: &mut ScenarioPlayerType,
        dir: &mut ScenarioDirType,
        var: &mut ScenarioVarType,
    ) -> i32 {
        unsafe { MapEditClass::Pick_Scenario(self.raw, caption, scen_num, player, dir, var) }
    }

    pub fn size_map(&mut self, x: i32, y: i32, w: i32, h: i32) -> i32 {
        unsafe { MapEditClass::Size_Map(self.raw, x, y, w, h) }
    }

    pub fn scenario_dialog(&mut self) -> i32 {
        unsafe { MapEditClass::Scenario_Dialog(self.raw) }
    }

    pub fn handle_triggers(&mut self) {
        unsafe { MapEditClass::Handle_Triggers(self.raw) }
    }

    pub fn select_trigger(&mut self) -> i32 {
        unsafe { MapEditClass::Select_Trigger(self.raw) }
    }

    pub fn cur_trigger_idx(&self) -> i64 {
        unsafe { trigger_table_index((*self.raw).CurTrigger) }
    }

    pub fn set_cur_trigger(&mut self, idx: i32) {
        init();
        unsafe {
            (*self.raw).CurTrigger = if idx < 0 {
                std::ptr::null_mut()
            } else {
                let table = generated::TriggerTable_46_get_mut();
                &mut table[idx as usize] as *mut TriggerTypeClass
            };
        }
    }

    pub fn set_field(&mut self, field: i32, value: i64) {
        unsafe {
            match field {
                0 => (*self.raw).Changed = value as i32,
                1 => (*self.raw).LastHouse = value as HousesType,
                _ => {}
            }
        }
    }
}

impl Drop for MapEditDlg {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut MapeddlgStubRecord {
    init();
    unsafe { generated::CNC_MAPEDDLG_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_MAPEDDLG_Record_Reset() }
}

pub fn new_trigger_fails_set(value: i32) {
    unsafe { generated::CNC_MAPEDDLG_NewTriggerFails_Set(value) }
}

pub fn edit_trigger_set(result: i32) {
    unsafe { generated::CNC_MAPEDDLG_EditTrigger_Set(result) }
}

pub fn attaches_set(result: i32) {
    unsafe { generated::CNC_MAPEDDLG_Attaches_Set(result) }
}

pub fn input_set(index: i32, keynum: i32) {
    unsafe { generated::CNC_MAPEDDLG_Input_Set(index, keynum) }
}

pub fn input_clear() {
    unsafe { generated::CNC_MAPEDDLG_Input_Clear() }
}

pub fn mouse_set(x: i32, y: i32) {
    unsafe { generated::CNC_MAPEDDLG_Mouse_Set(x, y) }
}

pub fn logic_lock_set(result: i32) {
    unsafe { generated::CNC_MAPEDDLG_LogicLock_Set(result) }
}

pub fn read_scenario_set(result: i32) {
    unsafe { generated::CNC_MAPEDDLG_ReadScenario_Set(result) }
}

pub fn list_index_set(value: i32) {
    unsafe { generated::CNC_MAPEDDLG_ListIndex_Set(value) }
}

pub fn scen_set(field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDDLG_Scen_Set(field, value) }
}

pub fn scen_name_set(name: *const c_char) {
    unsafe { generated::CNC_MAPEDDLG_ScenName_Set(name) }
}

pub fn scen_description_set(text: *const c_char) {
    unsafe { generated::CNC_MAPEDDLG_ScenDescription_Set(text) }
}

pub fn house_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDDLG_House_Set(idx, field, value) }
}

pub fn house_control_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDDLG_HouseControl_Set(idx, field, value) }
}

pub fn house_name_set(idx: i32, name: *const c_char) {
    unsafe { generated::CNC_MAPEDDLG_HouseName_Set(idx, name) }
}

pub fn trigger_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDDLG_Trigger_Set(idx, field, value) }
}

pub fn trigger_name_set(idx: i32, name: *const c_char) {
    unsafe { generated::CNC_MAPEDDLG_TriggerName_Set(idx, name) }
}

pub fn theater_name_set(idx: i32, name: *const c_char) {
    unsafe { generated::CNC_MAPEDDLG_TheaterName_Set(idx, name) }
}

pub fn cell_set(cell: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDDLG_Cell_Set(cell, field, value) }
}

pub fn object_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDDLG_Object_Set(idx, field, value) }
}

pub fn terrain_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDDLG_Terrain_Set(idx, field, value) }
}

pub fn template_set(idx: i32, mask: i32) {
    unsafe { generated::CNC_MAPEDDLG_Template_Set(idx, mask) }
}

pub fn session_set(field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDDLG_Session_Set(field, value) }
}

pub fn session_handle_set(name: *const c_char) {
    unsafe { generated::CNC_MAPEDDLG_SessionHandle_Set(name) }
}

pub fn rule_set(value: i32) {
    unsafe { generated::CNC_MAPEDDLG_Rule_Set(value) }
}

pub fn last_theater_set(value: i32) {
    unsafe { generated::CNC_MAPEDDLG_LastTheater_Set(value) }
}

pub fn trigger_ptr(idx: i32) -> *mut TriggerTypeClass {
    init();
    unsafe { generated::CNC_MAPEDDLG_Trigger_Ptr(idx) }
}

pub fn house_ptr(idx: i32) -> *mut HouseClass {
    init();
    unsafe { generated::CNC_MAPEDDLG_House_Ptr(idx) }
}

pub fn set_player_ptr(idx: i32) {
    init();
    unsafe {
        *generated::PlayerPtr_25_get_mut() = if idx < 0 {
            std::ptr::null_mut()
        } else {
            let table = generated::HouseTable_45_get_mut();
            &mut table[idx as usize] as *mut HouseClass
        };
    }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_mapeddlg_snapshot`).
pub const SNAPSHOT_LEN: usize = 221;

fn hash_cstr(ptr: *const c_char) -> i64 {
    if ptr.is_null() {
        return 0;
    }
    let bytes = unsafe { std::ffi::CStr::from_ptr(ptr) }.to_bytes();
    hash_bytes(bytes)
}

fn hash_bytes(bytes: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &b in bytes {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn hash_buf(buf: &[c_char]) -> i64 {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    hash_bytes(&buf[..end].iter().map(|&c| c as u8).collect::<Vec<_>>())
}

fn object_index(ptr: *const ObjectClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::ObjectTable_47_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<ObjectClass>();
        if off < 8 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

fn terrain_index(ptr: *const TerrainClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::TerrainTable_48_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<TerrainClass>();
        if off < 8 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

fn house_index(ptr: *const HouseClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::HouseTable_45_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<HouseClass>();
        if off < 16 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

/// The numeric snapshot: MapEdit/Scen state, then the recorder
/// counters and last-call arguments (strings hashed).
pub fn snapshot_values(m: *const MapEditClass) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !m.is_null() {
            let this = &*m;
            out[0] = this.Changed as i64;
            out[1] = this.CurTrigger.is_null() as i64;
            out[2] = trigger_table_index(this.CurTrigger);
            out[3] = this.LastHouse as i64;
            out[4] = this.TacticalCoord as i64;
        }
        {
            let scen = generated::Scen_29_get();
            out[10] = scen.Scenario as i64;
            out[11] = scen.Theater as i64;
            out[12] = scen.IntroMovie as i64;
            out[13] = scen.BriefMovie as i64;
            out[14] = scen.ActionMovie as i64;
            out[15] = scen.WinMovie as i64;
            out[16] = scen.LoseMovie as i64;
            out[17] = scen.TransitTheme as i64;
            out[18] = scen.IsToInherit as i64;
            out[19] = scen.IsToCarryOver as i64;
            out[20] = scen.IsTanyaEvac as i64;
            out[21] = scen.IsEndOfGame as i64;
            out[22] = scen.IsInheritTimer as i64;
            out[23] = scen.IsNoSpyPlane as i64;
            out[24] = scen.IsSkipScore as i64;
            out[25] = scen.IsNoMapSel as i64;
            out[26] = scen.IsOneTimeOnly as i64;
            out[27] = scen.IsTruckCrate as i64;
            out[28] = scen.IsMoneyTiberium as i64;
            out[29] = scen.Waypoint[98] as i64;
            out[30] = scen.Waypoint[99] as i64;
            out[31] = hash_buf(&scen.Description);
            out[32] = hash_buf(&scen.ScenarioName);
        }
        {
            let pp = *generated::PlayerPtr_25_get();
            out[33] = pp.is_null() as i64;
            out[34] = if pp.is_null() { -1 } else { (*pp).Idx as i64 };
            if !pp.is_null() {
                out[35] = (*pp).IsHuman as i64;
                out[36] = (*pp).IsPlayerControl as i64;
            }
        }
        out[37] = (*generated::Base_32_get()).House as i64;
        out[38] = *generated::LastTheater_12_get() as i64;
        out[39] = *generated::ScenarioInit_40_get() as i64;
        out[40] = *generated::MapCellX_41_get() as i64;
        out[41] = *generated::MapCellY_42_get() as i64;
        out[42] = *generated::MapCellWidth_43_get() as i64;
        out[43] = *generated::MapCellHeight_44_get() as i64;
        {
            let h0 = &generated::HouseTable_45_get()[0];
            out[44] = h0.Control.InitialCredits as i64;
            out[45] = h0.Control.TechLevel as i64;
            out[46] = h0.Control.Edge as i64;
            out[47] = h0.Control.MaxUnit as i64;
            out[48] = h0.Control.MaxInfantry as i64;
            out[49] = h0.Control.IQ as i64;
            out[50] = h0.Control.Allies as i64;
            out[51] = h0.IsHuman as i64;
            out[52] = h0.IsPlayerControl as i64;
            out[53] = if h0.Class.is_null() {
                -1
            } else {
                (*h0.Class).House as i64
            };
            let h1 = &generated::HouseTable_45_get()[1];
            out[54] = h1.Control.InitialCredits as i64;
            out[55] = h1.Control.TechLevel as i64;
            out[56] = h1.Control.Edge as i64;
            out[57] = h1.Control.MaxUnit as i64;
            out[58] = h1.Control.IQ as i64;
            out[59] = h1.Control.Allies as i64;
        }
        {
            let sess = generated::Session_30_get();
            out[60] = sess.NumPlayers as i64;
            out[61] = sess.Players.Count_ as i64;
            out[62] = sess.House as i64;
            out[63] = sess.ColorIdx as i64;
            out[64] = hash_buf(&sess.Handle);
            if sess.Players.Count_ > 0 {
                let n = &*sess.Players.Items[0];
                out[65] = hash_buf(&n.Name);
                out[66] = n.Player.House as i64;
                out[67] = n.Player.Color as i64;
            }
        }
        {
            let cell0 = &generated::CellTable_28_get()[0];
            out[68] = cell0.TType as i64;
            out[69] = cell0.TIcon as i64;
            out[70] = cell0.IsWaypoint as i64;
            out[71] = cell0.LandTypeVal as i64;
            out[72] = object_index(cell0.Occupier);
            out[73] = terrain_index(cell0.Terrain);
        }
        out[74] = (*generated::Rule_21_get()).MaxIQ as i64;
        out[100] = r.NewTriggerFails as i64;
        out[101] = r.NewCalls as i64;
        out[102] = r.DeleteCalls as i64;
        out[103] = r.EditTriggerCalls as i64;
        out[104] = r.LastEditTriggerIdx as i64;
        out[105] = r.EditTriggerResult as i64;
        out[106] = r.AttachesResult as i64;
        out[107] = r.DetachAllCalls as i64;
        out[108] = r.LastDetachTarget;
        out[109] = r.MessageBoxCalls as i64;
        out[110] = hash_cstr(r.LastMessage.as_ptr());
        out[111] = r.HouseCtorCalls as i64;
        out[112] = r.LastHouseCtorIdx as i64;
        out[113] = r.HouseAsPointerCalls as i64;
        out[114] = r.LastHouseArg as i64;
        out[115] = r.ClearScenarioCalls as i64;
        out[116] = r.FillInDataCalls as i64;
        out[117] = r.ReadScenarioINICalls as i64;
        out[118] = r.ReadScenarioResult as i64;
        out[119] = r.LastReadScenarioHash;
        out[120] = r.WriteScenarioINICalls as i64;
        out[121] = r.LastWriteScenarioHash;
        out[122] = r.ClearVectorCalls as i64;
        out[123] = r.GamePaletteSetCalls as i64;
        out[124] = r.SetScenarioNameCalls as i64;
        out[125] = r.LastSetScenNum as i64;
        out[126] = r.LastSetScenPlayer as i64;
        out[127] = r.LastSetScenDir as i64;
        out[128] = r.LastSetScenVar as i64;
        out[129] = r.DisectCalls as i64;
        out[130] = r.InitTheaterCalls as i64;
        out[131] = r.LastInitTheater as i64;
        out[132] = r.ResetTheaterShapesCalls as i64;
        out[133] = r.TypeInitCalls as i64;
        out[134] = r.TerrainDeleteCalls as i64;
        out[135] = r.LastDeletedTerrainIdx as i64;
        out[136] = r.TemplateAsRefCalls as i64;
        out[137] = r.LockCalls as i64;
        out[138] = r.LogicLockResult as i64;
        out[139] = r.UnlockCalls as i64;
        out[140] = r.DrawRectCalls as i64;
        out[141] = r.LastRectX1 as i64;
        out[142] = r.LastRectY1 as i64;
        out[143] = r.LastRectX2 as i64;
        out[144] = r.LastRectY2 as i64;
        out[145] = r.LastRectColor as i64;
        out[146] = r.FillRectCalls as i64;
        out[147] = r.LastFillX1 as i64;
        out[148] = r.LastFillY1 as i64;
        out[149] = r.LastFillX2 as i64;
        out[150] = r.LastFillY2 as i64;
        out[151] = r.LastFillColor as i64;
        out[152] = r.PutPixelCalls as i64;
        out[153] = r.LastPutPixelX as i64;
        out[154] = r.LastPutPixelY as i64;
        out[155] = r.LastPutPixelColor as i64;
        out[156] = r.DrawLineCalls as i64;
        out[157] = r.DialogBoxCalls as i64;
        out[158] = r.LastBoxX as i64;
        out[159] = r.LastBoxY as i64;
        out[160] = r.LastBoxW as i64;
        out[161] = r.LastBoxH as i64;
        out[162] = r.DrawCaptionCalls as i64;
        out[163] = r.LastCaptionHash;
        out[164] = r.FancyCalls as i64;
        out[165] = r.LastFancyTextHash;
        out[166] = r.LastFancyX as i64;
        out[167] = r.LastFancyY as i64;
        out[168] = r.LastFancyBack as i64;
        out[169] = r.LastFancyFlags as i64;
        out[170] = r.LastFancyQuant as i64;
        out[171] = r.PlainTextCalls as i64;
        out[172] = r.LastPlainTextHash;
        out[173] = r.LastPlainX as i64;
        out[174] = r.LastPlainY as i64;
        out[175] = r.LastPlainFore as i64;
        out[176] = r.SetLogicPageCalls as i64;
        out[177] = r.HidClearCalls as i64;
        out[178] = r.FlagRedrawCalls as i64;
        out[179] = r.FlagCellCalls as i64;
        out[180] = r.LastFlagCell as i64;
        out[181] = r.RenderCalls as i64;
        out[182] = r.CallBackCalls as i64;
        out[183] = r.HideMouseCalls as i64;
        out[184] = r.ShowMouseCalls as i64;
        out[185] = r.InputCalls as i64;
        out[186] = r.InputPos as i64;
        out[187] = r.TextButtonCtorCalls as i64;
        out[188] = r.EditCtorCalls as i64;
        out[189] = r.ListCtorCalls as i64;
        out[190] = r.DropListCtorCalls as i64;
        out[191] = r.CheckBoxCtorCalls as i64;
        out[192] = r.CheckListCtorCalls as i64;
        out[193] = r.SliderCtorCalls as i64;
        out[194] = r.StaticButtonCtorCalls as i64;
        out[195] = r.TListCtorCalls as i64;
        out[196] = r.AddTailCalls as i64;
        out[197] = r.AddItemCalls as i64;
        out[198] = r.LastAddItemHash;
        out[199] = r.CheckItemCalls as i64;
        out[200] = r.IsCheckedCalls as i64;
        out[201] = r.SliderSetValueCalls as i64;
        out[202] = r.LastSliderValue as i64;
        out[203] = r.SliderSetMaximumCalls as i64;
        out[204] = r.LastSliderMaximum as i64;
        out[205] = r.CollapseCalls as i64;
        out[206] = r.MFCDCalls as i64;
        out[207] = r.LastMFCDHash;
        out[208] = r.SetTextCalls as i64;
        out[209] = r.GetTextCalls as i64;
        out[210] = r.DrawMeCalls as i64;
        out[211] = r.DrawAllCalls as i64;
        out[212] = r.FlagListRedrawCalls as i64;
        out[213] = r.TurnOnCalls as i64;
        out[214] = r.TurnOffCalls as i64;
        out[215] = r.SetSelectedIndexCalls as i64;
        out[216] = r.LastSelectedIndex as i64;
        out[217] = r.ListIndexOverride as i64;
        out[218] = r.SortCalls as i64;
        out[219] = r.SetTacticalCalls as i64;
        out[220] = r.LastTacticalCoord;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_new() -> *mut c_void {
    Box::into_raw(Box::new(MapEditDlg::new())) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut MapEditDlg));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_new_scenario(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditDlg)).new_scenario()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_load_scenario(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditDlg)).load_scenario()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_save_scenario(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditDlg)).save_scenario()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_pick_scenario(
    ptr: *mut c_void,
    caption: *const c_char,
    scen_num: *mut i32,
    player: *mut ScenarioPlayerType,
    dir: *mut ScenarioDirType,
    var: *mut ScenarioVarType,
) -> i32 {
    (*(ptr as *mut MapEditDlg)).pick_scenario(
        caption,
        &mut *scen_num,
        &mut *player,
        &mut *dir,
        &mut *var,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_size_map(
    ptr: *mut c_void,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> i32 {
    (*(ptr as *mut MapEditDlg)).size_map(x, y, w, h)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_scenario_dialog(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditDlg)).scenario_dialog()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_handle_triggers(ptr: *mut c_void) {
    (*(ptr as *mut MapEditDlg)).handle_triggers()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_select_trigger(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditDlg)).select_trigger()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_set_field(ptr: *mut c_void, field: i32, value: i64) {
    (*(ptr as *mut MapEditDlg)).set_field(field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_set_cur_trigger(ptr: *mut c_void, idx: i32) {
    (*(ptr as *mut MapEditDlg)).set_cur_trigger(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_set_player_ptr(idx: i32) {
    set_player_ptr(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_cur_trigger_idx(ptr: *mut c_void) -> i64 {
    (*(ptr as *mut MapEditDlg)).cur_trigger_idx()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_trigger_ptr(idx: i32) -> *mut TriggerTypeClass {
    trigger_ptr(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_house_ptr(idx: i32) -> *mut HouseClass {
    house_ptr(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_record_get() -> *mut MapeddlgStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_new_trigger_fails_set(value: i32) {
    new_trigger_fails_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_edit_trigger_set(result: i32) {
    edit_trigger_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_attaches_set(result: i32) {
    attaches_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_input_set(index: i32, keynum: i32) {
    input_set(index, keynum)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_input_clear() {
    input_clear()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_mouse_set(x: i32, y: i32) {
    mouse_set(x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_logic_lock_set(result: i32) {
    logic_lock_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_read_scenario_set(result: i32) {
    read_scenario_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_list_index_set(value: i32) {
    list_index_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_scen_set(field: i32, value: i64) {
    scen_set(field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_scen_name_set(name: *const c_char) {
    scen_name_set(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_scen_description_set(text: *const c_char) {
    scen_description_set(text)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_house_set(idx: i32, field: i32, value: i64) {
    house_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_house_control_set(idx: i32, field: i32, value: i64) {
    house_control_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_house_name_set(idx: i32, name: *const c_char) {
    house_name_set(idx, name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_trigger_set(idx: i32, field: i32, value: i64) {
    trigger_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_trigger_name_set(idx: i32, name: *const c_char) {
    trigger_name_set(idx, name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_theater_name_set(idx: i32, name: *const c_char) {
    theater_name_set(idx, name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_cell_set(cell: i32, field: i32, value: i64) {
    cell_set(cell, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_object_set(idx: i32, field: i32, value: i64) {
    object_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_terrain_set(idx: i32, field: i32, value: i64) {
    terrain_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_template_set(idx: i32, mask: i32) {
    template_set(idx, mask)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_session_set(field: i32, value: i64) {
    session_set(field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_session_handle_set(name: *const c_char) {
    session_handle_set(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_rule_set(value: i32) {
    rule_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_last_theater_set(value: i32) {
    last_theater_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_snapshot(ptr: *mut c_void, out: *mut i64, len: i32) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let raw = if ptr.is_null() {
        std::ptr::null()
    } else {
        (*(ptr as *mut MapEditDlg)).raw
    };
    let values = snapshot_values(raw);
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_sizeof() -> i32 {
    std::mem::size_of::<MapEditClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_unused(_p: *mut c_void) {}

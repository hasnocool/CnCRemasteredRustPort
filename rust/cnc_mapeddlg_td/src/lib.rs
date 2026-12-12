//! `MapEditClass` scenario-dialog routines from
//! `TIBERIANDAWN/MAPEDDLG.CPP`, translated.
//!
//! The scenario-editor dialogs: `New_Scenario`, `Load_Scenario`,
//! `Save_Scenario`, `Pick_Scenario` (scenario number/player/dir/var
//! picker), `Size_Map` (draggable map bounds), `Scenario_Dialog`
//! (theater/credits/edges), `Handle_Triggers` (the
//! select/edit/new/delete loop over `Edit_Trigger`),
//! `Select_Trigger`, `Edit_Trigger`, and the MASTER.INI importers
//! `Import_Triggers`/`Import_Teams`.
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR`, which the
//! shipped build never defines (measured 0 own live lines with
//! `--defines shipped`); per the `cnc_mapedtm` precedent this unit
//! is translated with the guard defined in the stub header, so the
//! shipped body reaches the translator verbatim.
//!
//! **The closure** (`cpp/extracted/mapeddlg_td/mapeddlgtdstub.h`)
//! carries the reached slice over a scripted recorder: MouseClass
//! scenario state, `HouseClass`/`TriggerClass`/`TeamTypeClass`
//! tables, gadget/dialog recorders with a scripted `Input()` queue,
//! the `LogicPage` drawing recorders, and a scripted MASTER.INI
//! buffer with a mini profile-string parser. The stub TU is
//! translated with the unit; this crate mirrors the record
//! accessors. `tools/patch_mapeddlg_td_output.py` flattens the
//! gadget chains, routes `new TriggerClass()` through the stub's
//! scripted `operator new`, and stabilises the recorder names.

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
    use crate::atol_122;
    use crate::cnc_strcat;
    use crate::cnc_strstr;
    use crate::libcshim::*;
    use crate::postfix::*;
    use crate::strtok_133;
    include!("generated.rs");
}

pub use generated::{
    BaseClass, CellClass, CheckListClass, ControlClass, EditClass, GadgetClass, GraphicBufferClass,
    GraphicViewPortClass, HouseClass, HouseTypeClass, ListClass, MapEditClass,
    MapeddlgTdStubRecord, MouseClass, ObjectClass, PaletteClass, RemapControlType, TeamTypeClass,
    TemplateTypeClass, TerrainClass, TerrainTypeClass, TextButtonClass, TriggerClass,
    TriggersClass,
};

pub type HousesType = i32;
pub type ScenarioPlayerType = generated::ScenarioPlayerType;
pub type ScenarioDirType = generated::ScenarioDirType;
pub type ScenarioVarType = generated::ScenarioVarType;
pub type TheaterType = i32;
pub type SourceType = i32;
pub type EventType = i32;

use std::ffi::{c_char, c_void};

static mut STRTOK_STATE: *mut c_char = std::ptr::null_mut();

/// `strtok` shim (suffix kept from the translator's numbering).
pub unsafe fn strtok_133(string: *mut c_char, delimiters: *const c_char) -> *mut c_char {
    let mut current = if string.is_null() {
        STRTOK_STATE
    } else {
        string
    };
    if current.is_null() {
        return std::ptr::null_mut();
    }
    while *current != 0 && libcshim::cnc_strchr(delimiters, *current as i32) != std::ptr::null_mut()
    {
        current = current.offset(1);
    }
    if *current == 0 {
        STRTOK_STATE = std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let start = current;
    while *current != 0 && libcshim::cnc_strchr(delimiters, *current as i32) == std::ptr::null_mut()
    {
        current = current.offset(1);
    }
    if *current != 0 {
        *current = 0;
        STRTOK_STATE = current.offset(1);
    } else {
        STRTOK_STATE = std::ptr::null_mut();
    }
    start
}

/// `atol` shim (suffix kept from the translator's numbering).
pub unsafe fn atol_122(text: *const c_char) -> i64 {
    if text.is_null() {
        return 0;
    }
    let s = std::ffi::CStr::from_ptr(text).to_string_lossy();
    let s = s.trim_start();
    let (neg, digits) = match s.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let mut v: i64 = 0;
    for c in digits.chars() {
        match c.to_digit(10) {
            Some(d) => v = v * 10 + d as i64,
            None => break,
        }
    }
    if neg {
        -v
    } else {
        v
    }
}

/// `strcat` shim (absent from `cnc_support::libcshim`).
pub unsafe fn cnc_strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    let dlen = libcshim::cnc_strlen(dest);
    let mut i = 0usize;
    loop {
        let c = *src.offset(i as isize);
        *dest.offset((dlen + i) as isize) = c;
        if c == 0 {
            break;
        }
        i += 1;
    }
    dest
}

/// `strstr` shim (absent from `cnc_support::libcshim`).
pub unsafe fn cnc_strstr(haystack: *const c_char, needle: *const c_char) -> *mut c_char {
    if haystack.is_null() || needle.is_null() {
        return std::ptr::null_mut();
    }
    if *needle == 0 {
        return haystack as *mut c_char;
    }
    let hlen = libcshim::cnc_strlen(haystack);
    let nlen = libcshim::cnc_strlen(needle);
    if nlen > hlen {
        return std::ptr::null_mut();
    }
    let mut i = 0usize;
    while i + nlen <= hlen {
        let mut j = 0usize;
        while j < nlen && *haystack.offset((i + j) as isize) == *needle.offset(j as isize) {
            j += 1;
        }
        if j == nlen {
            return haystack.offset(i as isize) as *mut c_char;
        }
        i += 1;
    }
    std::ptr::null_mut()
}

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- safe wrapper ------------------------------------------------------------

/// One `MapEditClass` editor object (dialog state).
pub struct MapEditDlgTd {
    raw: *mut MapEditClass,
}

fn trigger_table_index(ptr: *const TriggerClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::TriggerTable_40_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<TriggerClass>();
        if off < 16 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

fn team_table_index(ptr: *const TeamTypeClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::TeamTable_41_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<TeamTypeClass>();
        if off < 16 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

impl MapEditDlgTd {
    pub fn new() -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<MapEditClass>() }));
        unsafe {
            // Stub MouseClass/MapEditClass ctor defaults.
            (*raw).ScenPlayer = generated::ScenarioPlayerType_SCEN_PLAYER_GDI;
            (*raw).ScenDir = generated::ScenarioDirType_SCEN_DIR_WEST;
            (*raw).ScenVar = generated::ScenarioVarType_SCEN_VAR_A;
            for i in 0..28 {
                (*raw).Waypoint[i] = -1;
            }
            (*raw).Changed = 0;
            (*raw).CurTrigger = std::ptr::null_mut();
            (*raw).CurTeam = std::ptr::null_mut();
            (*raw).LastHouse = 0; // HOUSE_GOOD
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
        multi: i32,
    ) -> i32 {
        unsafe { MapEditClass::Pick_Scenario(self.raw, caption, scen_num, player, dir, var, multi) }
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

    pub fn edit_trigger(&mut self) -> i32 {
        unsafe { MapEditClass::Edit_Trigger(self.raw) }
    }

    pub fn import_triggers(&mut self) -> i32 {
        unsafe { MapEditClass::Import_Triggers(self.raw) }
    }

    pub fn import_teams(&mut self) -> i32 {
        unsafe { MapEditClass::Import_Teams(self.raw) }
    }

    pub fn cur_trigger_idx(&self) -> i64 {
        unsafe { trigger_table_index((*self.raw).CurTrigger) }
    }

    pub fn cur_team_idx(&self) -> i64 {
        unsafe { team_table_index((*self.raw).CurTeam) }
    }

    pub fn set_cur_trigger(&mut self, idx: i32) {
        init();
        unsafe {
            (*self.raw).CurTrigger = if idx < 0 {
                std::ptr::null_mut()
            } else {
                let table = generated::TriggerTable_40_get_mut();
                &mut table[idx as usize] as *mut TriggerClass
            };
        }
    }

    pub fn set_cur_team(&mut self, idx: i32) {
        init();
        unsafe {
            (*self.raw).CurTeam = if idx < 0 {
                std::ptr::null_mut()
            } else {
                let table = generated::TeamTable_41_get_mut();
                &mut table[idx as usize] as *mut TeamTypeClass
            };
        }
    }

    /// Fields: 0 Changed, 1 LastHouse.
    pub fn set_field(&mut self, field: i32, value: i64) {
        unsafe {
            match field {
                0 => (*self.raw).Changed = value as i32,
                1 => (*self.raw).LastHouse = value as HousesType,
                _ => {}
            }
        }
    }

    /// Fields: 0 Scenario, 1 ScenPlayer, 2 ScenDir, 3 ScenVar,
    /// 4 Waypoint[WAYPT_HOME], 5 Waypoint[WAYPT_REINF], 6 TacticalCoord.
    pub fn set_scen(&mut self, field: i32, value: i64) {
        unsafe {
            match field {
                0 => (*self.raw).Scenario = value as i32,
                1 => (*self.raw).ScenPlayer = value as ScenarioPlayerType,
                2 => (*self.raw).ScenDir = value as ScenarioDirType,
                3 => (*self.raw).ScenVar = value as ScenarioVarType,
                4 => (*self.raw).Waypoint[26] = value as i32,
                5 => (*self.raw).Waypoint[27] = value as i32,
                6 => (*self.raw).TacticalCoord = value as i32,
                _ => {}
            }
        }
    }

    pub fn set_scenario_name(&mut self, name: *const c_char) {
        unsafe {
            if !name.is_null() {
                let s = std::ffi::CStr::from_ptr(name).to_bytes();
                let n = s.len().min(63);
                std::ptr::copy_nonoverlapping(
                    s.as_ptr(),
                    (*self.raw).ScenarioName.as_mut_ptr() as *mut u8,
                    n,
                );
                (*self.raw).ScenarioName[n] = 0;
            }
        }
    }
}

impl Drop for MapEditDlgTd {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut MapeddlgTdStubRecord {
    init();
    unsafe { generated::CNC_MAPEDDLG_TD_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_MAPEDDLG_TD_Record_Reset() }
}

pub fn new_trigger_fails_set(value: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_NewTriggerFails_Set(value) }
}

pub fn fill_in_set(house: i32, event: i32, action: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_FillIn_Set(house, event, action) }
}

pub fn need_mask_set(which: i32, mask: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_NeedMask_Set(which, mask) }
}

pub fn input_set(index: i32, keynum: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_Input_Set(index, keynum) }
}

pub fn input_clear() {
    unsafe { generated::CNC_MAPEDDLG_TD_Input_Clear() }
}

pub fn mouse_set(x: i32, y: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_Mouse_Set(x, y) }
}

pub fn message_box_set(result: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_MessageBox_Set(result) }
}

pub fn read_ini_set(result: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_ReadIni_Set(result) }
}

pub fn list_index_set(value: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_ListIndex_Set(value) }
}

pub fn house_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDDLG_TD_House_Set(idx, field, value) }
}

pub fn house_name_set(idx: i32, name: *const c_char) {
    unsafe { generated::CNC_MAPEDDLG_TD_HouseName_Set(idx, name) }
}

pub fn trigger_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDDLG_TD_Trigger_Set(idx, field, value) }
}

pub fn trigger_name_set(idx: i32, name: *const c_char) {
    unsafe { generated::CNC_MAPEDDLG_TD_TriggerName_Set(idx, name) }
}

pub fn cell_set(cell: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDDLG_TD_Cell_Set(cell, field, value) }
}

pub fn object_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDDLG_TD_Object_Set(idx, field, value) }
}

pub fn terrain_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDDLG_TD_Terrain_Set(idx, field, value) }
}

pub fn template_set(idx: i32, mask: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_Template_Set(idx, mask) }
}

pub fn file_available_set(result: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_FileAvailable_Set(result) }
}

pub fn fopen_set(result: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_Fopen_Set(result) }
}

pub fn ini_set(text: *const c_char) {
    unsafe { generated::CNC_MAPEDDLG_TD_Ini_Set(text) }
}

pub fn checked_mask_set(mask: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_CheckedMask_Set(mask) }
}

pub fn build_mplayer_id_set(result: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_BuildMPlayerID_Set(result) }
}

pub fn surfaces_set(value: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_Surfaces_Set(value) }
}

pub fn set_player_ptr(idx: i32) {
    unsafe { generated::CNC_MAPEDDLG_TD_SetPlayerPtr(idx) }
}

pub fn trigger_ptr(idx: i32) -> *mut TriggerClass {
    init();
    unsafe { generated::CNC_MAPEDDLG_TD_Trigger_Ptr(idx) }
}

pub fn team_ptr(idx: i32) -> *mut TeamTypeClass {
    init();
    unsafe { generated::CNC_MAPEDDLG_TD_Team_Ptr(idx) }
}

pub fn house_ptr(idx: i32) -> *mut HouseClass {
    init();
    unsafe { generated::CNC_MAPEDDLG_TD_House_Ptr(idx) }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_mapeddlg_td_snapshot`).
pub const SNAPSHOT_LEN: usize = 235;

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
        let base = generated::ObjectTable_42_get().as_ptr() as *const u8;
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
        let base = generated::TerrainTable_43_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<TerrainClass>();
        if off < 8 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

/// The numeric snapshot: MapEdit state, globals, then the recorder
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
            out[5] = team_table_index(this.CurTeam);
            out[6] = this.Scenario as i64;
            out[7] = this.ScenPlayer as i64;
            out[8] = this.ScenDir as i64;
            out[9] = this.ScenVar as i64;
            out[10] = hash_buf(&this.ScenarioName);
            out[11] = this.Waypoint[26] as i64;
            out[12] = this.Waypoint[27] as i64;
        }
        out[20] = *generated::Theater_12_get() as i64;
        out[21] = *generated::BuildLevel_16_get() as i64;
        out[22] = *generated::MPlayerLocalID_17_get() as i64;
        out[23] = *generated::MPlayerCount_18_get() as i64;
        out[24] = *generated::ScenarioInit_32_get() as i64;
        out[25] = *generated::MapCellX_33_get() as i64;
        out[26] = *generated::MapCellY_34_get() as i64;
        out[27] = *generated::MapCellWidth_35_get() as i64;
        out[28] = *generated::MapCellHeight_36_get() as i64;
        {
            let pp = *generated::PlayerPtr_22_get();
            out[29] = pp.is_null() as i64;
            out[30] = if pp.is_null() { -1 } else { (*pp).Idx as i64 };
            out[31] = if pp.is_null() {
                0
            } else {
                (*pp).IsHuman as i64
            };
        }
        out[32] = (*generated::Base_37_get()).House as i64;
        {
            let h0 = &generated::HouseTable_39_get()[0];
            out[33] = h0.Credits as i64;
            out[34] = h0.Edge as i64;
            out[35] = h0.IsHuman as i64;
            out[36] = if h0.Class.is_null() {
                -1
            } else {
                (*h0.Class).House as i64
            };
            let h1 = &generated::HouseTable_39_get()[1];
            out[37] = h1.Credits as i64;
            out[38] = h1.Edge as i64;
            out[39] = h1.IsHuman as i64;
        }
        out[40] = generated::HouseTriggers_24_get()[0].Count_ as i64;
        out[41] = generated::HouseTriggers_24_get()[1].Count_ as i64;
        out[42] = generated::HouseTriggers_24_get()[2].Count_ as i64;
        {
            let t0 = &generated::TriggerTable_40_get()[0];
            out[43] = t0.Event as i64;
            out[44] = t0.Action as i64;
            out[45] = t0.Data as i64;
            out[46] = t0.House as i64;
            out[47] = team_table_index(t0.Team);
            out[48] = t0.IsPersistant as i64;
            out[49] = hash_buf(&t0.IniName);
        }
        {
            let cell0 = &generated::CellTable_25_get()[0];
            out[50] = cell0.TType as i64;
            out[51] = cell0.TIcon as i64;
            out[52] = cell0.IsWaypoint as i64;
            out[53] = cell0.LandTypeVal as i64;
            out[54] = object_index(cell0.Occupier);
            out[55] = terrain_index(cell0.Terrain);
        }
        out[100] = r.NewTriggerFails as i64;
        out[101] = r.NewCalls as i64;
        out[102] = r.DeleteCalls as i64;
        out[103] = r.RemoveTriggerCalls as i64;
        out[104] = r.FillInCalls as i64;
        out[105] = r.LastFillInNameHash;
        out[106] = r.FillInHouse as i64;
        out[107] = r.FillInEvent as i64;
        out[108] = r.FillInAction as i64;
        out[109] = r.NameFromEventCalls as i64;
        out[110] = r.NameFromActionCalls as i64;
        out[111] = r.EventFromNameCalls as i64;
        out[112] = r.EventNeedDataMask as i64;
        out[113] = r.EventNeedHouseMask as i64;
        out[114] = r.EventNeedObjectMask as i64;
        out[115] = r.ActionNeedTeamMask as i64;
        out[116] = r.HouseTriggersAddCalls as i64;
        out[117] = r.DynVecAddCalls as i64;
        out[118] = r.DynVecClearCalls as i64;
        out[119] = r.MessageBoxCalls as i64;
        out[120] = r.MessageBoxResult as i64;
        out[121] = hash_cstr(r.LastMessage.as_ptr());
        out[122] = r.HouseCtorCalls as i64;
        out[123] = r.LastHouseCtorIdx as i64;
        out[124] = r.HouseAsPointerCalls as i64;
        out[125] = r.LastHouseArg as i64;
        out[126] = r.ClearScenarioCalls as i64;
        out[127] = r.InitClearCalls as i64;
        out[128] = r.FillInDataCalls as i64;
        out[129] = r.ReadIniCalls as i64;
        out[130] = r.ReadIniResult as i64;
        out[131] = r.LastReadIniHash;
        out[132] = r.WriteIniCalls as i64;
        out[133] = r.LastWriteIniHash;
        out[134] = r.SetScenarioNameCalls as i64;
        out[135] = r.LastSetScenNum as i64;
        out[136] = r.LastSetScenPlayer as i64;
        out[137] = r.LastSetScenDir as i64;
        out[138] = r.LastSetScenVar as i64;
        out[139] = r.InitTheaterCalls as i64;
        out[140] = r.LastInitTheater as i64;
        out[141] = r.TypeInitCalls as i64;
        out[142] = r.TerrainDeleteCalls as i64;
        out[143] = r.LastDeletedTerrainIdx as i64;
        out[144] = r.TemplateAsRefCalls as i64;
        out[145] = r.LockCalls as i64;
        out[146] = r.UnlockCalls as i64;
        out[147] = r.DrawRectCalls as i64;
        out[148] = r.LastRectX1 as i64;
        out[149] = r.LastRectY1 as i64;
        out[150] = r.LastRectX2 as i64;
        out[151] = r.LastRectY2 as i64;
        out[152] = r.LastRectColor as i64;
        out[153] = r.FillRectCalls as i64;
        out[154] = r.LastFillX1 as i64;
        out[155] = r.LastFillY1 as i64;
        out[156] = r.LastFillX2 as i64;
        out[157] = r.LastFillY2 as i64;
        out[158] = r.LastFillColor as i64;
        out[159] = r.PutPixelCalls as i64;
        out[160] = r.LastPutPixelX as i64;
        out[161] = r.LastPutPixelY as i64;
        out[162] = r.LastPutPixelColor as i64;
        out[163] = r.DrawLineCalls as i64;
        out[164] = r.DialogBoxCalls as i64;
        out[165] = r.LastBoxX as i64;
        out[166] = r.LastBoxY as i64;
        out[167] = r.LastBoxW as i64;
        out[168] = r.LastBoxH as i64;
        out[169] = r.DrawCaptionCalls as i64;
        out[170] = r.LastCaptionText as i64;
        out[171] = r.FancyCalls as i64;
        out[172] = r.LastFancyTextHash;
        out[173] = r.LastFancyX as i64;
        out[174] = r.LastFancyY as i64;
        out[175] = r.LastFancyFore as i64;
        out[176] = r.LastFancyBack as i64;
        out[177] = r.LastFancyFlags as i64;
        out[178] = r.SetLogicPageCalls as i64;
        out[179] = r.HidClearCalls as i64;
        out[180] = r.FlagRedrawCalls as i64;
        out[181] = r.FlagCellCalls as i64;
        out[182] = r.LastFlagCell as i64;
        out[183] = r.RenderCalls as i64;
        out[184] = r.CallBackCalls as i64;
        out[185] = r.HideMouseCalls as i64;
        out[186] = r.ShowMouseCalls as i64;
        out[187] = r.InputCalls as i64;
        out[188] = r.InputPos as i64;
        out[189] = r.TextButtonCtorCalls as i64;
        out[190] = r.EditCtorCalls as i64;
        out[191] = r.ListCtorCalls as i64;
        out[192] = r.CheckListCtorCalls as i64;
        out[193] = r.AddTailCalls as i64;
        out[194] = r.AddItemCalls as i64;
        out[195] = r.LastAddItemHash;
        out[196] = r.RemoveItemCalls as i64;
        out[197] = r.GetItemCalls as i64;
        out[198] = r.CheckItemCalls as i64;
        out[199] = r.IsCheckedCalls as i64;
        out[200] = r.SetTabsCalls as i64;
        out[201] = r.LastTabs[0] as i64;
        out[202] = r.LastTabs[1] as i64;
        out[203] = r.LastTabs[2] as i64;
        out[204] = r.LastTabs[3] as i64;
        out[205] = r.ZapCalls as i64;
        out[206] = r.DrawAllCalls as i64;
        out[207] = r.FlagListRedrawCalls as i64;
        out[208] = r.TurnOnCalls as i64;
        out[209] = r.TurnOffCalls as i64;
        out[210] = r.SetSelectedIndexCalls as i64;
        out[211] = r.LastSelectedIndex as i64;
        out[212] = r.ListIndexOverride as i64;
        out[213] = r.SetTextCalls as i64;
        out[214] = r.GetTextCalls as i64;
        out[215] = r.SetHouseButtonsCalls as i64;
        out[216] = r.LastHouseButtonsHouse as i64;
        out[217] = r.LastHouseButtonsBase as i64;
        out[218] = r.HandleTeamsCalls as i64;
        out[219] = r.FileAvailableResult as i64;
        out[220] = r.FileReadCalls as i64;
        out[221] = r.FileCloseCalls as i64;
        out[222] = r.LastFileNameHash;
        out[223] = r.IniGetStringCalls as i64;
        out[224] = r.FopenCalls as i64;
        out[225] = r.FopenResult as i64;
        out[226] = r.FcloseCalls as i64;
        out[227] = r.BuildMPlayerIDCalls as i64;
        out[228] = r.LastBuildMPlayerArg as i64;
        out[229] = r.BuildMPlayerIDResult as i64;
        out[230] = r.SetPaletteCalls as i64;
        out[231] = r.SetTacticalCalls as i64;
        out[232] = r.LastTacticalCoord;
        out[233] = r.SurfacesSet as i64;
        out[234] = r.CheckedMaskOverride as i64;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_new() -> *mut c_void {
    Box::into_raw(Box::new(MapEditDlgTd::new())) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut MapEditDlgTd));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_new_scenario(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditDlgTd)).new_scenario()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_load_scenario(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditDlgTd)).load_scenario()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_save_scenario(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditDlgTd)).save_scenario()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_pick_scenario(
    ptr: *mut c_void,
    caption: *const c_char,
    scen_num: *mut i32,
    player: *mut ScenarioPlayerType,
    dir: *mut ScenarioDirType,
    var: *mut ScenarioVarType,
    multi: i32,
) -> i32 {
    (*(ptr as *mut MapEditDlgTd)).pick_scenario(
        caption,
        &mut *scen_num,
        &mut *player,
        &mut *dir,
        &mut *var,
        multi,
    )
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_size_map(
    ptr: *mut c_void,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> i32 {
    (*(ptr as *mut MapEditDlgTd)).size_map(x, y, w, h)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_scenario_dialog(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditDlgTd)).scenario_dialog()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_handle_triggers(ptr: *mut c_void) {
    (*(ptr as *mut MapEditDlgTd)).handle_triggers()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_select_trigger(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditDlgTd)).select_trigger()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_edit_trigger(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditDlgTd)).edit_trigger()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_import_triggers(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditDlgTd)).import_triggers()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_import_teams(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditDlgTd)).import_teams()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_set_field(ptr: *mut c_void, field: i32, value: i64) {
    (*(ptr as *mut MapEditDlgTd)).set_field(field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_set_scen(ptr: *mut c_void, field: i32, value: i64) {
    (*(ptr as *mut MapEditDlgTd)).set_scen(field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_set_scenario_name(ptr: *mut c_void, name: *const c_char) {
    (*(ptr as *mut MapEditDlgTd)).set_scenario_name(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_set_cur_trigger(ptr: *mut c_void, idx: i32) {
    (*(ptr as *mut MapEditDlgTd)).set_cur_trigger(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_set_cur_team(ptr: *mut c_void, idx: i32) {
    (*(ptr as *mut MapEditDlgTd)).set_cur_team(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_set_player_ptr(idx: i32) {
    set_player_ptr(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_cur_trigger_idx(ptr: *mut c_void) -> i64 {
    (*(ptr as *mut MapEditDlgTd)).cur_trigger_idx()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_cur_team_idx(ptr: *mut c_void) -> i64 {
    (*(ptr as *mut MapEditDlgTd)).cur_team_idx()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_trigger_ptr(idx: i32) -> *mut TriggerClass {
    trigger_ptr(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_team_ptr(idx: i32) -> *mut TeamTypeClass {
    team_ptr(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_house_ptr(idx: i32) -> *mut HouseClass {
    house_ptr(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_record_get() -> *mut MapeddlgTdStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_new_trigger_fails_set(value: i32) {
    new_trigger_fails_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_fill_in_set(house: i32, event: i32, action: i32) {
    fill_in_set(house, event, action)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_need_mask_set(which: i32, mask: i32) {
    need_mask_set(which, mask)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_input_set(index: i32, keynum: i32) {
    input_set(index, keynum)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_input_clear() {
    input_clear()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_mouse_set(x: i32, y: i32) {
    mouse_set(x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_message_box_set(result: i32) {
    message_box_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_read_ini_set(result: i32) {
    read_ini_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_list_index_set(value: i32) {
    list_index_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_house_set(idx: i32, field: i32, value: i64) {
    house_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_house_name_set(idx: i32, name: *const c_char) {
    house_name_set(idx, name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_trigger_set(idx: i32, field: i32, value: i64) {
    trigger_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_trigger_name_set(idx: i32, name: *const c_char) {
    trigger_name_set(idx, name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_cell_set(cell: i32, field: i32, value: i64) {
    cell_set(cell, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_object_set(idx: i32, field: i32, value: i64) {
    object_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_terrain_set(idx: i32, field: i32, value: i64) {
    terrain_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_template_set(idx: i32, mask: i32) {
    template_set(idx, mask)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_file_available_set(result: i32) {
    file_available_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_fopen_set(result: i32) {
    fopen_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_ini_set(text: *const c_char) {
    ini_set(text)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_checked_mask_set(mask: i32) {
    checked_mask_set(mask)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_build_mplayer_id_set(result: i32) {
    build_mplayer_id_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_surfaces_set(value: i32) {
    surfaces_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_snapshot(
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
        (*(ptr as *mut MapEditDlgTd)).raw
    };
    let values = snapshot_values(raw);
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_sizeof() -> i32 {
    std::mem::size_of::<MapEditClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapeddlg_td_unused(_p: *mut c_void) {}

//! `MapEditClass` team-dialog routines from `TIBERIANDAWN/MAPEDTM.CPP`,
//! translated.
//!
//! The scenario-editor team dialogs: `Handle_Teams` (the
//! select/edit/new/delete loop over `Select_Team`), `Select_Team`
//! (team list with Edit/New/Delete/OK buttons), `Edit_Team` (the
//! team options editor: name/priority/house/mission lists),
//! `Team_Members` (the per-class quantity picker over the
//! infantry/aircraft/unit type tables, with mouse-hold repeat),
//! `Draw_Member` (one cameo cell plus its count), and
//! `Build_Mission_List` (fills the mission list box).
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR`, which the
//! shipped build never defines (measured 0 own live lines with
//! `--defines shipped`); per the `cnc_mapedtm` (RA) precedent this
//! unit is translated with the guard defined in the stub header,
//! so the shipped body reaches the translator verbatim.
//!
//! **The closure** (`cpp/extracted/mapedtm_td/mapedtmtdstub.h`)
//! carries the reached slice over a scripted recorder:
//! `TeamTypeClass` / `TeamTypes` with a scriptable failing
//! `operator new`, the `ListClass` team/mission lists, gadget and
//! dialog recorders with a scripted `Input()` queue, the
//! techno-type tables, and the `HiddenPage` staging buffer. The
//! stub TU is translated with the unit; this crate mirrors the
//! record accessors. `tools/patch_mapedtm_td_output.py` flattens
//! the gadget chains, restores the dropped `TeamTypeClass`
//! constructor, routes `new TeamTypeClass()` through the stub's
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
    use crate::cnc_strcat;
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{
    CCMessageBoxClass, EditClass, GadgetClass, GraphicBufferClass, GraphicViewPortClass,
    HousesType, HousesType_HOUSE_BAD, HousesType_HOUSE_GOOD, ListClass, MapEditClass,
    MapedtmTdStubRecord, MouseClass, ObjectTypeClass, RemapControlType, TeamMissionTag,
    TeamTypeClass, TeamTypesClass, TechnoTypeClass, TextButtonClass,
};

use std::ffi::{c_char, c_void, CStr};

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

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- safe wrapper ------------------------------------------------------------

/// One `MapEditClass` editor object (team-dialog state).
pub struct MapEditTmTd {
    raw: *mut MapEditClass,
}

fn team_table_index(ptr: *const TeamTypeClass) -> i64 {
    if ptr.is_null() {
        return -1;
    }
    unsafe {
        let base = generated::TeamTable_15_get().as_ptr() as *const u8;
        let off = (ptr as usize).wrapping_sub(base as usize);
        let sz = std::mem::size_of::<TeamTypeClass>();
        if off < 64 * sz && off % sz == 0 {
            (off / sz) as i64
        } else {
            -2
        }
    }
}

impl MapEditTmTd {
    pub fn new() -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<MapEditClass>() }));
        Self { raw }
    }

    pub fn raw(&self) -> *mut MapEditClass {
        self.raw
    }

    pub fn handle_teams(&mut self, caption: *const c_char) {
        unsafe { MapEditClass::Handle_Teams(self.raw, caption) }
    }

    pub fn select_team(&mut self, caption: *const c_char) -> i32 {
        unsafe { MapEditClass::Select_Team(self.raw, caption) }
    }

    pub fn edit_team(&mut self) -> i32 {
        unsafe { MapEditClass::Edit_Team(self.raw) }
    }

    pub fn team_members(&mut self, house: HousesType) -> i32 {
        unsafe { MapEditClass::Team_Members(self.raw, house) }
    }

    pub fn draw_member(
        &mut self,
        ptr: *const TechnoTypeClass,
        index: i32,
        quant: i32,
        house: HousesType,
        pic_x: i32,
        pic_y: i32,
    ) {
        unsafe { MapEditClass::Draw_Member(self.raw, ptr, index, quant, house, pic_x, pic_y) }
    }

    pub fn build_mission_list(
        &mut self,
        missioncount: i32,
        missions: *mut TeamMissionTag,
        missionbuf: *mut [c_char; 20],
        list: *mut ListClass,
    ) {
        unsafe {
            MapEditClass::Build_Mission_List(self.raw, missioncount, missions, missionbuf, list)
        }
    }

    pub fn cur_team_idx(&self) -> i64 {
        unsafe { team_table_index((*self.raw).CurTeam) }
    }

    pub fn set_cur_team(&mut self, idx: i32) {
        init();
        unsafe {
            (*self.raw).CurTeam = if idx < 0 {
                std::ptr::null_mut()
            } else {
                let table = generated::TeamTable_15_get_mut();
                &mut table[idx as usize] as *mut TeamTypeClass
            };
        }
    }
}

impl Drop for MapEditTmTd {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut MapedtmTdStubRecord {
    init();
    unsafe { generated::CNC_MAPEDTM_TD_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_MAPEDTM_TD_Record_Reset() }
}

pub fn new_fails_set(value: i32) {
    unsafe { generated::CNC_MAPEDTM_TD_NewFails_Set(value) }
}

pub fn input_set(index: i32, keynum: i32) {
    unsafe { generated::CNC_MAPEDTM_TD_Input_Set(index, keynum) }
}

pub fn input_clear() {
    unsafe { generated::CNC_MAPEDTM_TD_Input_Clear() }
}

pub fn tick_set(value: i64) {
    unsafe { generated::CNC_MAPEDTM_TD_Tick_Set(value as i32) }
}

pub fn mouse_set(x: i32, y: i32) {
    unsafe { generated::CNC_MAPEDTM_TD_Mouse_Set(x, y) }
}

pub fn win_set(w: i32, h: i32) {
    unsafe { generated::CNC_MAPEDTM_TD_Win_Set(w, h) }
}

pub fn verify_house_set(result: i32) {
    unsafe { generated::CNC_MAPEDTM_TD_VerifyHouse_Set(result) }
}

pub fn list_index_set(which: i32, idx: i32) {
    unsafe { generated::CNC_MAPEDTM_TD_ListIndex_Set(which, idx) }
}

pub fn surfaces_set(value: i32) {
    unsafe { generated::CNC_MAPEDTM_TD_Surfaces_Set(value) }
}

pub fn scen_player_set(value: i32) {
    unsafe { generated::CNC_MAPEDTM_TD_ScenPlayer_Set(value) }
}

pub fn team_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDTM_TD_Team_Set(idx, field, value) }
}

pub fn team_name_set(idx: i32, name: *const c_char) {
    unsafe { generated::CNC_MAPEDTM_TD_TeamName_Set(idx, name) }
}

pub fn team_get(idx: i32, field: i32) -> i64 {
    unsafe { generated::CNC_MAPEDTM_TD_Team_Get(idx, field) }
}

pub fn type_name_set(global_idx: i32, name: *const c_char) {
    unsafe { generated::CNC_MAPEDTM_TD_TypeName_Set(global_idx, name) }
}

pub fn team_ptr(idx: i32) -> *mut TeamTypeClass {
    init();
    unsafe { generated::CNC_MAPEDTM_TD_Team_Ptr(idx) }
}

pub fn type_ptr(global_idx: i32) -> *const TechnoTypeClass {
    init();
    unsafe {
        let table = generated::TypeTable_16_get();
        table.as_ptr().add(global_idx as usize) as *const TechnoTypeClass
    }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_mapedtm_td_snapshot`).
pub const SNAPSHOT_LEN: usize = 120;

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

/// The numeric snapshot: MapEdit team state, then the recorder
/// counters and last-call arguments (strings hashed).
pub fn snapshot_values(m: *const MapEditClass) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !m.is_null() {
            let this = &*m;
            out[0] = this.CurTeam.is_null() as i64;
            out[1] = team_table_index(this.CurTeam);
            out[2] = this.Changed as i64;
            if !this.CurTeam.is_null() {
                let t = &*this.CurTeam;
                out[87] = t.RecruitPriority as i64;
                out[88] = t.MaxAllowed as i64;
                out[89] = t.InitNum as i64;
                out[90] = t.Fear as i64;
                out[91] = t.House as i64;
                out[92] = t.MissionCount as i64;
                out[93] = t.ClassCount as i64;
                out[94] = t.IsRoundAbout as i64;
                out[95] = t.IsLearning as i64;
                out[96] = t.IsSuicide as i64;
                out[97] = t.IsAutocreate as i64;
                out[98] = t.IsMercenary as i64;
                out[99] = t.IsPrebuilt as i64;
                out[100] = t.IsReinforcable as i64;
                out[101] = t.IsActive as i64;
                out[102] = hash_bytes(
                    &t.IniName[..t
                        .IniName
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(t.IniName.len())]
                        .iter()
                        .map(|&c| c as u8)
                        .collect::<Vec<_>>(),
                );
                for i in 0..3 {
                    out[103 + i * 2] = if t.Class[i].is_null() {
                        -1
                    } else {
                        (*t.Class[i]).Idx as i64
                    };
                    out[104 + i * 2] = t.DesiredNum[i] as i64;
                }
                for i in 0..3 {
                    out[109 + i * 2] = t.MissionList[i].Mission as i64;
                    out[110 + i * 2] = t.MissionList[i].Argument as i64;
                }
            }
        }
        out[3] = r.NewTeamFails as i64;
        out[4] = r.NewCalls as i64;
        out[5] = r.DeleteCalls as i64;
        out[6] = r.RemoveCalls as i64;
        out[7] = r.LastRemoveIdx as i64;
        out[8] = r.SetNameCalls as i64;
        out[9] = r.LastSetNameHash;
        out[10] = r.MessageBoxCalls as i64;
        out[11] = hash_cstr(r.LastMessage.as_ptr());
        out[12] = (*generated::TeamTypes_3_get()).Count_ as i64;
        out[13] = r.InputCalls as i64;
        out[14] = r.InputPos as i64;
        out[15] = r.CallBackCalls as i64;
        out[16] = r.HideMouseCalls as i64;
        out[17] = r.ShowMouseCalls as i64;
        out[18] = r.HidClearCalls as i64;
        out[19] = r.FlagRedrawCalls as i64;
        out[20] = r.RenderCalls as i64;
        out[21] = r.DialogBoxCalls as i64;
        out[22] = r.LastBoxX as i64;
        out[23] = r.LastBoxY as i64;
        out[24] = r.LastBoxW as i64;
        out[25] = r.LastBoxH as i64;
        out[26] = r.DrawCaptionCalls as i64;
        out[27] = r.LastCaptionText as i64;
        out[28] = r.FancyCalls as i64;
        out[29] = r.LastFancyTextHash;
        out[30] = r.LastFancyX as i64;
        out[31] = r.LastFancyY as i64;
        out[32] = r.LastFancyBack as i64;
        out[33] = r.LastFancyFlags as i64;
        out[34] = r.LastFancyQuant as i64;
        out[35] = r.SetLogicPageCalls as i64;
        out[36] = r.TextButtonCtorCalls as i64;
        out[37] = r.EditCtorCalls as i64;
        out[38] = r.ListCtorCalls as i64;
        out[39] = r.AddTailCalls as i64;
        out[40] = r.AddItemCalls as i64;
        out[41] = r.LastAddItemHash;
        out[42] = r.RemoveItemCalls as i64;
        out[43] = r.LastRemovedItemHash;
        out[44] = r.GetItemCalls as i64;
        out[45] = r.SetTabsCalls as i64;
        out[46] = r.LastTabs[0] as i64;
        out[47] = r.LastTabs[1] as i64;
        out[48] = r.LastTabs[2] as i64;
        out[49] = r.LastTabs[3] as i64;
        out[50] = r.DrawAllCalls as i64;
        out[51] = r.TurnOnCalls as i64;
        out[52] = r.TurnOffCalls as i64;
        out[53] = r.DisplayCalls as i64;
        out[54] = r.LastDisplayIdx as i64;
        out[55] = r.LastDisplayX as i64;
        out[56] = r.LastDisplayY as i64;
        out[57] = r.LastDisplayWindow as i64;
        out[58] = r.LastDisplayHouse as i64;
        out[59] = r.DrawBoxCalls as i64;
        out[60] = r.LastDrawBoxX as i64;
        out[61] = r.LastDrawBoxY as i64;
        out[62] = r.LastDrawBoxW as i64;
        out[63] = r.LastDrawBoxH as i64;
        out[64] = r.LastDrawBoxStyle as i64;
        out[65] = r.ChangeWindowCalls as i64;
        out[66] = r.LastChangeWindow as i64;
        out[67] = r.FillRectCalls as i64;
        out[68] = r.LastFillX1 as i64;
        out[69] = r.LastFillY1 as i64;
        out[70] = r.LastFillX2 as i64;
        out[71] = r.LastFillY2 as i64;
        out[72] = r.LastFillColor as i64;
        out[73] = r.HiresCalls as i64;
        out[74] = r.LastHiresHash;
        out[75] = r.EditSetTextCalls as i64;
        out[76] = r.LastEditSetTextId as i64;
        out[77] = r.LastEditSetTextHash;
        out[78] = r.LastEditSetTextLen as i64;
        out[79] = r.VerifyHouseCalls as i64;
        out[80] = r.LastVerifyHouse as i64;
        out[81] = r.LastVerifyObjIdx as i64;
        out[82] = r.VerifyHouseResult as i64;
        out[83] = r.SetHouseButtonsCalls as i64;
        out[84] = r.LastHouseButtonsHouse as i64;
        out[85] = r.LastHouseButtonsBase as i64;
        out[86] = r.TickValue;
        out[115] = r.TeamListIndex as i64;
        out[116] = r.Mission1Index as i64;
        out[117] = r.Mission2Index as i64;
        out[118] = *generated::ScenPlayer_0_get() as i64;
        out[119] = (*generated::AllSurfaces_11_get()).SurfacesRestored as i64;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_new() -> *mut c_void {
    Box::into_raw(Box::new(MapEditTmTd::new())) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut MapEditTmTd));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_handle_teams(ptr: *mut c_void, caption: *const c_char) {
    (*(ptr as *mut MapEditTmTd)).handle_teams(caption)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_select_team(
    ptr: *mut c_void,
    caption: *const c_char,
) -> i32 {
    (*(ptr as *mut MapEditTmTd)).select_team(caption)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_edit_team(ptr: *mut c_void) -> i32 {
    (*(ptr as *mut MapEditTmTd)).edit_team()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_team_members(ptr: *mut c_void, house: i32) -> i32 {
    (*(ptr as *mut MapEditTmTd)).team_members(house as HousesType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_draw_member(
    ptr: *mut c_void,
    ty: *const TechnoTypeClass,
    index: i32,
    quant: i32,
    house: i32,
    pic_x: i32,
    pic_y: i32,
) {
    (*(ptr as *mut MapEditTmTd)).draw_member(ty, index, quant, house as HousesType, pic_x, pic_y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_set_cur_team(ptr: *mut c_void, idx: i32) {
    (*(ptr as *mut MapEditTmTd)).set_cur_team(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_cur_team_idx(ptr: *mut c_void) -> i64 {
    (*(ptr as *mut MapEditTmTd)).cur_team_idx()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_team_ptr(idx: i32) -> *mut TeamTypeClass {
    team_ptr(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_type_ptr(global_idx: i32) -> *const TechnoTypeClass {
    type_ptr(global_idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_record_get() -> *mut MapedtmTdStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_new_fails_set(value: i32) {
    new_fails_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_input_set(index: i32, keynum: i32) {
    input_set(index, keynum)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_input_clear() {
    input_clear()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_tick_set(value: i64) {
    tick_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_mouse_set(x: i32, y: i32) {
    mouse_set(x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_win_set(w: i32, h: i32) {
    win_set(w, h)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_verify_house_set(result: i32) {
    verify_house_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_list_index_set(which: i32, idx: i32) {
    list_index_set(which, idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_surfaces_set(value: i32) {
    surfaces_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_scen_player_set(value: i32) {
    scen_player_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_team_set(idx: i32, field: i32, value: i64) {
    team_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_team_name_set(idx: i32, name: *const c_char) {
    team_name_set(idx, name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_team_get(idx: i32, field: i32) -> i64 {
    team_get(idx, field)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_type_name_set(global_idx: i32, name: *const c_char) {
    type_name_set(global_idx, name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_snapshot(ptr: *mut c_void, out: *mut i64, len: i32) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let raw = if ptr.is_null() {
        std::ptr::null()
    } else {
        (*(ptr as *mut MapEditTmTd)).raw
    };
    let values = snapshot_values(raw);
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..n {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_sizeof() -> i32 {
    std::mem::size_of::<MapEditClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_td_unused(_p: *mut c_void) {}

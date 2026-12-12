//! `MapEditClass` team-dialog routines from `REDALERT/MAPEDTM.CPP`,
//! translated.
//!
//! The scenario-editor team dialogs: `Handle_Teams` (the
//! select/edit/new/delete loop over `Select_Team`), `Select_Team`
//! (sorted team list with Edit/New/Delete/OK buttons),
//! `Team_Members` (the per-class quantity picker over the
//! infantry/aircraft/unit/vessel type tables, with mouse-hold
//! repeat), and `Draw_Member` (one cameo cell plus its count).
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR`, which the
//! shipped build never defines (measured 0 own live lines with
//! `--defines shipped`); per the assignment this unit is translated
//! with the guard defined in the stub header (the `cnc_mcimovie`
//! precedent), so the shipped body reaches the translator verbatim.
//!
//! **The closure** (`cpp/extracted/mapedtm/mapedtmstub.h`) carries
//! the reached slice over a scripted recorder: `TeamTypeClass` /
//! `TeamTypes` with scripted `Edit()` results and a scriptable
//! failing `operator new`, the
//! `TListClass<CCPtr<TeamTypeClass>>` list with name sorting,
//! gadget/dialog recorders with a scripted `Input()` queue, the
//! techno-type tables, and the `SysMemPage` staging buffer. The
//! stub TU is translated with the unit; this crate mirrors the
//! record accessors. `tools/patch_mapedtm_output.py` flattens the
//! gadget chains, restores the dropped `TeamTypeClass`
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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{
    CCPtr_TeamTypeClass_, GadgetClass, GraphicBufferClass, GraphicViewPortClass, HousesType,
    MapEditClass, MapedtmStubRecord, MouseClass, RemapControlType,
    TListClass_CCPtr_TeamTypeClass__, TeamTypeClass, TeamTypeClass_TeamMember, TeamTypesClass,
    TechnoTypeClass, TextButtonClass, WWMessageBoxClass,
};

use std::ffi::{c_char, c_void, CStr};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- safe wrapper ------------------------------------------------------------

/// One `MapEditClass` editor object (team-dialog state).
pub struct MapEditTm {
    raw: *mut MapEditClass,
}

impl MapEditTm {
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

    pub fn team_members(&mut self, house: HousesType) -> i32 {
        unsafe { MapEditClass::Team_Members(self.raw, house) }
    }

    pub fn draw_member(
        &mut self,
        ptr: *const TechnoTypeClass,
        index: i32,
        quant: i32,
        house: HousesType,
    ) {
        unsafe { MapEditClass::Draw_Member(self.raw, ptr, index, quant, house) }
    }

    pub fn cur_team_idx(&self) -> i64 {
        unsafe {
            let cur = (*self.raw).CurTeam;
            if cur.is_null() {
                -1
            } else {
                (*cur).Idx as i64
            }
        }
    }

    pub fn set_cur_team(&mut self, idx: i32) {
        init();
        unsafe {
            (*self.raw).CurTeam = if idx < 0 {
                std::ptr::null_mut()
            } else {
                let table = generated::TeamTable_14_get_mut();
                &mut table[idx as usize] as *mut TeamTypeClass
            };
        }
    }
}

impl Drop for MapEditTm {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut MapedtmStubRecord {
    init();
    unsafe { generated::CNC_MAPEDTM_Record_Get() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_MAPEDTM_Record_Reset() }
}

pub fn edit_set(result: i32) {
    unsafe { generated::CNC_MAPEDTM_Edit_Set(result) }
}

pub fn new_fails_set(value: i32) {
    unsafe { generated::CNC_MAPEDTM_NewFails_Set(value) }
}

pub fn input_set(index: i32, keynum: i32) {
    unsafe { generated::CNC_MAPEDTM_Input_Set(index, keynum) }
}

pub fn input_clear() {
    unsafe { generated::CNC_MAPEDTM_Input_Clear() }
}

pub fn tick_set(value: i64) {
    unsafe { generated::CNC_MAPEDTM_Tick_Set(value as i32) }
}

pub fn mouse_set(x: i32, y: i32) {
    unsafe { generated::CNC_MAPEDTM_Mouse_Set(x, y) }
}

pub fn win_set(w: i32, h: i32) {
    unsafe { generated::CNC_MAPEDTM_Win_Set(w, h) }
}

pub fn team_set(idx: i32, field: i32, value: i64) {
    unsafe { generated::CNC_MAPEDTM_Team_Set(idx, field, value) }
}

pub fn team_name_set(idx: i32, name: *const c_char) {
    unsafe { generated::CNC_MAPEDTM_TeamName_Set(idx, name) }
}

pub fn team_get(idx: i32, field: i32) -> i64 {
    unsafe { generated::CNC_MAPEDTM_Team_Get(idx, field) }
}

pub fn type_name_set(global_idx: i32, name: *const c_char) {
    unsafe { generated::CNC_MAPEDTM_TypeName_Set(global_idx, name) }
}

pub fn team_ptr(idx: i32) -> *mut TeamTypeClass {
    init();
    unsafe { generated::CNC_MAPEDTM_Team_Ptr(idx) }
}

pub fn type_ptr(global_idx: i32) -> *const TechnoTypeClass {
    init();
    unsafe {
        let table = generated::TypeTable_15_get_mut();
        &table[global_idx as usize] as *const TechnoTypeClass
    }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_mapedtm_snapshot`).
pub const SNAPSHOT_LEN: usize = 71;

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
            out[1] = if this.CurTeam.is_null() {
                -1
            } else {
                (*this.CurTeam).Idx as i64
            };
            out[2] = this.Changed as i64;
        }
        out[3] = r.EditResult as i64;
        out[4] = r.NewTeamFails as i64;
        out[5] = r.EditCalls as i64;
        out[6] = r.LastEditIdx as i64;
        out[7] = r.NewCalls as i64;
        out[8] = r.DeleteCalls as i64;
        out[9] = r.DetachAllCalls as i64;
        out[10] = r.LastDetachTarget;
        out[11] = r.MessageBoxCalls as i64;
        out[12] = hash_cstr(r.LastMessage.as_ptr());
        out[13] = (*generated::TeamTypes_2_get()).Count_ as i64;
        out[14] = r.InputCalls as i64;
        out[15] = r.InputPos as i64;
        out[16] = r.CallBackCalls as i64;
        out[17] = r.HideMouseCalls as i64;
        out[18] = r.ShowMouseCalls as i64;
        out[19] = r.HidClearCalls as i64;
        out[20] = r.FlagRedrawCalls as i64;
        out[21] = r.RenderCalls as i64;
        out[22] = r.DialogBoxCalls as i64;
        out[23] = r.LastBoxX as i64;
        out[24] = r.LastBoxY as i64;
        out[25] = r.LastBoxW as i64;
        out[26] = r.LastBoxH as i64;
        out[27] = r.DrawCaptionCalls as i64;
        out[28] = r.LastCaptionText as i64;
        out[29] = r.FancyCalls as i64;
        out[30] = r.LastFancyTextHash;
        out[31] = r.LastFancyX as i64;
        out[32] = r.LastFancyY as i64;
        out[33] = r.LastFancyBack as i64;
        out[34] = r.LastFancyFlags as i64;
        out[35] = r.LastFancyQuant as i64;
        out[36] = r.MFCDCalls as i64;
        out[37] = hash_cstr(r.LastMFCDName.as_ptr());
        out[38] = r.SetLogicPageCalls as i64;
        out[39] = r.TextButtonCtorCalls as i64;
        out[40] = r.ListCtorCalls as i64;
        out[41] = r.AddTailCalls as i64;
        out[42] = r.AddItemCalls as i64;
        out[43] = r.SetTabsCalls as i64;
        out[44] = r.LastTabs[0] as i64;
        out[45] = r.LastTabs[1] as i64;
        out[46] = r.LastTabs[2] as i64;
        out[47] = r.LastTabs[3] as i64;
        out[48] = r.SortCalls as i64;
        out[49] = r.DrawAllCalls as i64;
        out[50] = r.DisplayCalls as i64;
        out[51] = r.LastDisplayIdx as i64;
        out[52] = r.LastDisplayX as i64;
        out[53] = r.LastDisplayY as i64;
        out[54] = r.LastDisplayWindow as i64;
        out[55] = r.LastDisplayHouse as i64;
        out[56] = r.DrawBoxCalls as i64;
        out[57] = r.LastDrawBoxX as i64;
        out[58] = r.LastDrawBoxY as i64;
        out[59] = r.LastDrawBoxW as i64;
        out[60] = r.LastDrawBoxH as i64;
        out[61] = r.LastDrawBoxStyle as i64;
        out[62] = r.ChangeWindowCalls as i64;
        out[63] = r.LastChangeWindow as i64;
        out[64] = r.FillRectCalls as i64;
        out[65] = r.LastFillX1 as i64;
        out[66] = r.LastFillY1 as i64;
        out[67] = r.LastFillX2 as i64;
        out[68] = r.LastFillY2 as i64;
        out[69] = r.LastFillColor as i64;
        out[70] = r.TickValue as i64;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_new() -> *mut c_void {
    Box::into_raw(Box::new(MapEditTm::new())) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut MapEditTm));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_handle_teams(ptr: *mut c_void, caption: *const c_char) {
    (*(ptr as *mut MapEditTm)).handle_teams(caption)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_select_team(ptr: *mut c_void, caption: *const c_char) -> i32 {
    (*(ptr as *mut MapEditTm)).select_team(caption)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_team_members(ptr: *mut c_void, house: i32) -> i32 {
    (*(ptr as *mut MapEditTm)).team_members(house as HousesType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_draw_member(
    ptr: *mut c_void,
    ty: *const TechnoTypeClass,
    index: i32,
    quant: i32,
    house: i32,
) {
    (*(ptr as *mut MapEditTm)).draw_member(ty, index, quant, house as HousesType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_set_cur_team(ptr: *mut c_void, idx: i32) {
    (*(ptr as *mut MapEditTm)).set_cur_team(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_cur_team_idx(ptr: *mut c_void) -> i64 {
    (*(ptr as *mut MapEditTm)).cur_team_idx()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_team_ptr(idx: i32) -> *mut TeamTypeClass {
    team_ptr(idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_type_ptr(global_idx: i32) -> *const TechnoTypeClass {
    type_ptr(global_idx)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_record_get() -> *mut MapedtmStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_edit_set(result: i32) {
    edit_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_new_fails_set(value: i32) {
    new_fails_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_input_set(index: i32, keynum: i32) {
    input_set(index, keynum)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_input_clear() {
    input_clear()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_tick_set(value: i64) {
    tick_set(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_mouse_set(x: i32, y: i32) {
    mouse_set(x, y)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_win_set(w: i32, h: i32) {
    win_set(w, h)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_team_set(idx: i32, field: i32, value: i64) {
    team_set(idx, field, value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_team_name_set(idx: i32, name: *const c_char) {
    team_name_set(idx, name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_team_get(idx: i32, field: i32) -> i64 {
    team_get(idx, field)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_type_name_set(global_idx: i32, name: *const c_char) {
    type_name_set(global_idx, name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_snapshot(ptr: *mut c_void, out: *mut i64, len: i32) -> i32 {
    if out.is_null() || len <= 0 {
        return 0;
    }
    let raw = if ptr.is_null() {
        std::ptr::null()
    } else {
        (*(ptr as *mut MapEditTm)).raw
    };
    let values = snapshot_values(raw);
    let n = (len as usize).min(SNAPSHOT_LEN);
    for i in 0..(n as usize) {
        *out.add(i) = values[i];
    }
    n as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_sizeof() -> i32 {
    std::mem::size_of::<MapEditClass>() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_mapedtm_unused(_p: *mut c_void) {}

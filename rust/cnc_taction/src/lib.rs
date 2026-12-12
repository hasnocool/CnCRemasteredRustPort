//! `TActionClass` from `REDALERT/TACTION.CPP`, translated.
//!
//! Trigger actions: `TActionClass::operator()` executes the action
//! switch (win/lose, production, teams, reinforcements, reveal,
//! timers, media, specials, destroy-object sweeps),
//! `Read_INI`/`Build_INI_Entry` serialize the action quadruple, and
//! the free helpers (`Action_From_Name`, `Name_From_Action`,
//! `Action_Needs`) plus the `ActionChoices` table serve the editor
//! UI.
//!
//! Measured with `tools/measure_units.py --defines shipped`: **446
//! own live lines**; classes `ActionChoiceClass`, `AircraftClass`,
//! `AnimClass`, `BuildingClass`, `GadgetClass`, `HouseClass`,
//! `InfantryClass`, `ObjectClass`, `TActionClass`, `TeamTypeClass`,
//! `TriggerClass`, `UnitClass`.
//!
//! **The closure** (`cpp/extracted/taction/tactionstub.h`) carries
//! the reached slice over scripted tables: house/team/trigger-type
//! lists, the global object lists, Map/Scen/Rule/Session recorder
//! surfaces and the media/UI free-function recorders. The stub TU
//! is translated with the unit; this crate mirrors the record
//! accessors. `TActionClass::Data` is the shipped union overlay
//! (REDALERT/TACTION.H:106-116): Theme/Sound/Speech/House/Special/
//! Quarry/Movie/Bool/Value alias one storage sized by the largest
//! member, so `Read_INI`'s `Data.Value` write is exactly what
//! `operator()` reads back through the matching member. `Value`
//! is the Win32 `long`, pinned to i32.
//! `tools/patch_taction_output.py` restores `strtok`'s saved-cursor
//! semantics and rewrites the one mis-translated CCPtr comparison.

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
    ActionChoiceClass, AircraftClass, AnimClass, BuildingClass, CCPtr_TeamTypeClass_,
    CCPtr_TriggerTypeClass_, CDTimerClass_FrameTimerClass_, GameType, GraphicBufferClass,
    HouseClass, HousesType, InfantryClass, MapClass, NeedType, ObjectClass, ScenarioClass,
    StructType, TActionClass, TActionType, TactionStubRecord, TeamTypeClass, TechnoClass,
    TriggerClass, TriggerTypeClass, UnitClass,
};

use std::ffi::{c_char, c_void};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- safe wrappers -----------------------------------------------------------

/// One `TActionClass`.
pub struct TAction {
    raw: *mut TActionClass,
}

impl TAction {
    pub fn new(action: TActionType) -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<TActionClass>() }));
        unsafe {
            TActionClass::construct_1(raw, std::ptr::null());
            (*raw).Action = action;
            (*raw).Data = Default::default();
        };
        Self { raw }
    }

    pub fn raw(&self) -> *mut TActionClass {
        self.raw
    }

    pub fn call(
        &mut self,
        house: HousesType,
        object: *mut ObjectClass,
        id: i32,
        cell: i16,
    ) -> bool {
        unsafe { TActionClass::operator_call(self.raw, house, object, id, cell) }
    }

    pub fn detach(&mut self, target: i32) {
        unsafe { TActionClass::Detach(self.raw, target) }
    }

    pub fn read_ini(&mut self) {
        unsafe { TActionClass::Read_INI(self.raw) }
    }

    pub fn build_ini_entry(&self, ptr: *mut c_char) {
        unsafe { TActionClass::Build_INI_Entry(self.raw as *const TActionClass, ptr) }
    }
}

impl Drop for TAction {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut TactionStubRecord {
    init();
    unsafe { generated::CNC_TACTION_Record_Get_42() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_TACTION_Record_Reset_43() }
}

pub fn scheme_set(shadow: i32) {
    unsafe { generated::CNC_TACTION_Scheme_Set_44(shadow) }
}

pub fn reinforcements_set(result: i32) {
    unsafe { generated::CNC_TACTION_Reinforcements_Set_45(result) }
}

pub fn istarget_set(team_result: i32, trigger_result: i32) {
    unsafe { generated::CNC_TACTION_IsTarget_Set_46(team_result, trigger_result) }
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_taction_snapshot`).
pub const SNAPSHOT_LEN: usize = 75;

/// The numeric snapshot: action/data fields, Scen/Rule/Session
/// scalars, list counts, then the recorder counters.
pub fn snapshot_values(action_ptr: *const TActionClass) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let scen = &*generated::Scen_9_get();
        let rule = &*generated::Rule_10_get();
        let session = &*generated::Session_11_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !action_ptr.is_null() {
            let a = &*action_ptr;
            out[0] = a.Action as i64;
            out[1] =
                generated::TeamTypeListClass::Logical_ID(generated::TeamTypes_0_get(), a.Team.Ptr_)
                    as i64;
            out[2] = generated::TriggerTypeListClass::Logical_ID(
                generated::TriggerTypes_1_get(),
                a.Trigger.Ptr_,
            ) as i64;
            out[3] = a.Data.Theme as i64;
            out[4] = a.Data.Sound as i64;
            out[5] = a.Data.Speech as i64;
            out[6] = a.Data.House as i64;
            out[7] = a.Data.Special as i64;
            out[8] = a.Data.Quarry as i64;
            out[9] = a.Data.Movie as i64;
            out[10] = a.Data.Bool as i64;
            out[11] = a.Data.Value as i64;
        }
        out[12] = *generated::ScenarioInit_16_get() as i64;
        out[13] = *generated::NewINIFormat_17_get() as i64;
        out[14] = scen.MissionTimer.Value_ as i64;
        out[15] = scen.MissionTimer.Active_ as i64;
        out[16] = scen.Waypoint[0] as i64;
        out[17] = scen.Waypoint[1] as i64;
        out[18] = scen.Waypoint[2] as i64;
        out[19] = rule.MessageDelay as i64;
        out[20] = rule.GapShroudRadius as i64;
        out[21] = session.Type as i64;
        out[22] = (*generated::PlayerPtr_2_get()).is_null() as i64;
        out[23] = r.CreateTeamCalls as i64;
        out[24] = r.DestroyTeamCalls as i64;
        out[25] = r.BeginProductionCalls as i64;
        out[26] = r.DoAllHuntCalls as i64;
        out[27] = r.FlagWinCalls as i64;
        out[28] = r.FlagLoseCalls as i64;
        out[29] = r.SetGlobalCalls as i64;
        out[30] = r.LastGlobalIndex as i64;
        out[31] = r.LastGlobalValue as i64;
        out[32] = r.EncroachCalls as i64;
        out[33] = r.SightCalls as i64;
        out[34] = r.MapCellCalls as i64;
        out[35] = r.RedrawTabCalls as i64;
        out[36] = r.MapFlagRedrawCalls as i64;
        out[37] = r.DestroyBridgeCalls as i64;
        out[38] = r.LastBridgeCell as i64;
        out[39] = r.MapAddCalls as i64;
        out[40] = r.ColumnRedrawCalls as i64;
        out[41] = r.MissionStartCalls as i64;
        out[42] = r.MissionStopCalls as i64;
        out[43] = r.PlayMovieCalls as i64;
        out[44] = r.LastMovie as i64;
        out[45] = r.SoundCalls as i64;
        out[46] = r.QueueSongCalls as i64;
        out[47] = r.SpeakCalls as i64;
        out[48] = r.HideMouseCalls as i64;
        out[49] = r.ShowMouseCalls as i64;
        out[50] = r.SeenClearCalls as i64;
        out[51] = r.PaletteSetCalls as i64;
        out[52] = r.AddMessageCalls as i64;
        out[53] = r.LastMessageId as i64;
        out[54] = r.LastMessageDelay as i64;
        out[55] = r.SidebarGlyphxCalls as i64;
        out[56] = r.TakeDamageCalls as i64;
        out[57] = r.LastDamage as i64;
        out[58] = r.AssignMissionCalls as i64;
        out[59] = r.AnimCalls as i64;
        out[60] = r.LastAnimType as i64;
        out[61] = r.LastAnimCoord as i64;
        out[62] = r.SpringCalls as i64;
        out[63] = r.DetachAllCalls as i64;
        out[64] = r.DoReinforcementsCalls as i64;
        out[65] = r.SuperEnableCalls as i64;
        out[66] = r.FillRectCalls as i64;
        out[67] = r.ClipTextCalls as i64;
        out[68] = r.SchemeShadow as i64;
        out[69] = (*generated::LogicPage_20_get()).is_null() as i64;
        out[70] = generated::Buildings_4_get().Count_ as i64;
        out[71] = generated::Units_5_get().Count_ as i64;
        out[72] = generated::Infantry_6_get().Count_ as i64;
        out[73] = generated::Aircraft_7_get().Count_ as i64;
        out[74] = generated::Triggers_3_get().Count_ as i64;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_new(action: i32) -> *mut c_void {
    let wrapped = std::mem::ManuallyDrop::new(TAction::new(action as TActionType));
    wrapped.raw as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_destroy(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    drop(Box::from_raw(ptr as *mut TActionClass));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_call(
    ptr: *mut c_void,
    house: i32,
    object: *mut c_void,
    id: i32,
    cell: i32,
) -> i32 {
    if ptr.is_null() {
        return 0;
    }
    TActionClass::operator_call(
        ptr as *mut TActionClass,
        house as HousesType,
        object as *mut ObjectClass,
        id,
        cell as i16,
    ) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_detach(ptr: *mut c_void, target: i32) {
    if !ptr.is_null() {
        TActionClass::Detach(ptr as *mut TActionClass, target);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_read_ini(ptr: *mut c_void) {
    if !ptr.is_null() {
        TActionClass::Read_INI(ptr as *mut TActionClass);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_build_ini_entry(ptr: *mut c_void, out: *mut c_char) {
    if ptr.is_null() || out.is_null() {
        return;
    }
    TActionClass::Build_INI_Entry(ptr as *const TActionClass, out);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_action_from_name(name: *const c_char) -> i32 {
    init();
    generated::Action_From_Name_58(name) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_name_from_action(action: i32) -> *const c_char {
    init();
    generated::Name_From_Action_48(action as TActionType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_action_needs(action: i32) -> i32 {
    init();
    generated::Action_Needs_57(action as TActionType) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_record_get() -> *mut TactionStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_scheme_set(shadow: i32) {
    scheme_set(shadow)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_reinforcements_set(result: i32) {
    reinforcements_set(result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_istarget_set(team_result: i32, trigger_result: i32) {
    istarget_set(team_result, trigger_result)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_snapshot(ptr: *mut c_void, out: *mut i64, len: i32) -> i32 {
    let values = snapshot_values(ptr as *const TActionClass);
    if !out.is_null() && len > 0 {
        let n = (SNAPSHOT_LEN as i32).min(len) as usize;
        std::ptr::copy_nonoverlapping(values.as_ptr(), out, n);
    }
    SNAPSHOT_LEN as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_set_data(ptr: *mut c_void, field: i32, value: i64) {
    if ptr.is_null() {
        return;
    }
    let a = ptr as *mut TActionClass;
    match field {
        0 => (*a).Action = value as TActionType,
        1 => (*a).Data.Theme = value as i32,
        2 => (*a).Data.Sound = value as i32,
        3 => (*a).Data.Speech = value as i32,
        4 => (*a).Data.House = value as HousesType,
        5 => (*a).Data.Special = value as i32,
        6 => (*a).Data.Quarry = value as i32,
        7 => (*a).Data.Movie = value as i32,
        8 => (*a).Data.Bool = value != 0,
        9 => (*a).Data.Value = value as i32,
        10 => generated::CCPtr_TeamTypeClass_::Set_Raw(&raw mut (*a).Team, value as i32),
        11 => generated::CCPtr_TriggerTypeClass_::Set_Raw(&raw mut (*a).Trigger, value as i32),
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_set_player_house(house: i32) {
    init();
    *generated::PlayerPtr_2_get_mut() = HouseClass::As_Pointer(house as HousesType);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_house_set(house: i32, field: i32, value: i64) {
    init();
    let h = HouseClass::As_Pointer(house as HousesType);
    if h.is_null() {
        return;
    }
    match field {
        0 => (*h).PreferredTarget = value as i32,
        1 => (*h).IsBaseBuilding = value != 0,
        2 => (*h).IsHuman = value != 0,
        3 => (*h).IsVisionary = value != 0,
        4 => (*h).State = value as i32,
        5 => (*h).IsAlerted = value != 0,
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_house_ptr(house: i32) -> *mut c_void {
    init();
    HouseClass::As_Pointer(house as HousesType) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_set_rule(delay: i32, gap: i32) {
    init();
    let r = generated::Rule_10_get_mut();
    r.MessageDelay = delay;
    r.GapShroudRadius = gap;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_set_session_type(value: i32) {
    init();
    generated::Session_11_get_mut().Type = value as GameType;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_set_waypoint(index: i32, value: i32) {
    init();
    let s = generated::Scen_9_get_mut();
    if index >= 0 && index < 100 {
        s.Waypoint[index as usize] = value as i16;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_set_scen_timer(value: i32, active: i32) {
    init();
    let s = generated::Scen_9_get_mut();
    s.MissionTimer.Value_ = value;
    s.MissionTimer.Active_ = active != 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_set_new_ini_format(value: i32) {
    init();
    *generated::NewINIFormat_17_get_mut() = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_add_teamtype(name: *const c_char) -> i32 {
    init();
    let types = generated::TeamTypes_0_get_mut();
    if types.Count_ >= 16 {
        return -1;
    }
    let boxed = Box::leak(Box::new(std::mem::zeroed::<TeamTypeClass>()));
    if !name.is_null() {
        let src = std::ffi::CStr::from_ptr(name).to_bytes();
        let n = src.len().min(31);
        std::ptr::copy_nonoverlapping(src.as_ptr(), (*boxed).Name.as_mut_ptr() as *mut u8, n);
        (*boxed).Name[n] = 0;
    }
    let id = types.Count_;
    types.Items[id as usize] = boxed;
    types.Count_ += 1;
    id
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_add_triggertype(name: *const c_char) -> i32 {
    init();
    let types = generated::TriggerTypes_1_get_mut();
    if types.Count_ >= 16 {
        return -1;
    }
    let boxed = Box::leak(Box::new(std::mem::zeroed::<TriggerTypeClass>()));
    if !name.is_null() {
        let src = std::ffi::CStr::from_ptr(name).to_bytes();
        let n = src.len().min(31);
        std::ptr::copy_nonoverlapping(src.as_ptr(), (*boxed).Name.as_mut_ptr() as *mut u8, n);
        (*boxed).Name[n] = 0;
    }
    let id = types.Count_;
    types.Items[id as usize] = boxed;
    types.Count_ += 1;
    id
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_new_object() -> *mut ObjectClass {
    let ptr = Box::leak(Box::new(ObjectClass {
        IsActive: true,
        Strength: 0,
    }));
    ptr
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_object_set(obj: *mut c_void, field: i32, value: i64) {
    if obj.is_null() {
        return;
    }
    let o = obj as *mut ObjectClass;
    match field {
        0 => (*o).IsActive = value != 0,
        1 => (*o).Strength = value as i32,
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_new_building(type_: i32, strength: i32) -> *mut BuildingClass {
    let ptr = Box::leak(Box::new(BuildingClass {
        Strength: strength,
        Trigger: std::ptr::null_mut(),
        Type: type_ as StructType,
    }));
    ptr
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_new_unit(
    strength: i32,
    trigger: *mut c_void,
) -> *mut UnitClass {
    Box::leak(Box::new(UnitClass {
        Strength: strength,
        Trigger: trigger as *mut TriggerClass,
    }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_new_infantry(
    strength: i32,
    trigger: *mut c_void,
) -> *mut InfantryClass {
    Box::leak(Box::new(InfantryClass {
        Strength: strength,
        Trigger: trigger as *mut TriggerClass,
    }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_new_aircraft(
    strength: i32,
    trigger: *mut c_void,
) -> *mut AircraftClass {
    Box::leak(Box::new(AircraftClass {
        Strength: strength,
        Trigger: trigger as *mut TriggerClass,
    }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_add_building(ptr: *mut c_void) {
    init();
    if ptr.is_null() {
        return;
    }
    let list = generated::Buildings_4_get_mut();
    if list.Count_ < 64 {
        list.Items[list.Count_ as usize] = ptr as *mut BuildingClass;
        list.Count_ += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_add_unit(ptr: *mut c_void) {
    init();
    if ptr.is_null() {
        return;
    }
    let list = generated::Units_5_get_mut();
    if list.Count_ < 64 {
        list.Items[list.Count_ as usize] = ptr as *mut UnitClass;
        list.Count_ += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_add_infantry(ptr: *mut c_void) {
    init();
    if ptr.is_null() {
        return;
    }
    let list = generated::Infantry_6_get_mut();
    if list.Count_ < 64 {
        list.Items[list.Count_ as usize] = ptr as *mut InfantryClass;
        list.Count_ += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_add_aircraft(ptr: *mut c_void) {
    init();
    if ptr.is_null() {
        return;
    }
    let list = generated::Aircraft_7_get_mut();
    if list.Count_ < 64 {
        list.Items[list.Count_ as usize] = ptr as *mut AircraftClass;
        list.Count_ += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_new_trigger() -> *mut TriggerClass {
    Box::leak(Box::new(std::mem::zeroed::<TriggerClass>()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_trigger_set_class_raw(trig: *mut c_void, id: i32) {
    if trig.is_null() {
        return;
    }
    generated::CCPtr_TriggerTypeClass_::Set_Raw(&raw mut (*(trig as *mut TriggerClass)).Class, id);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_add_trigger(trig: *mut c_void) {
    init();
    if trig.is_null() {
        return;
    }
    let list = generated::Triggers_3_get_mut();
    if list.Count_ < 64 {
        list.Items[list.Count_ as usize] = trig as *mut TriggerClass;
        list.Count_ += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_set_logic_page(page: *mut c_void) {
    init();
    *generated::LogicPage_20_get_mut() = page as *mut generated::GraphicBufferPage;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_new_graphic_buffer() -> *mut generated::GraphicBufferPage {
    Box::leak(Box::new(std::mem::zeroed::<generated::GraphicBufferPage>()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_event_choice_action(index: i32) -> i32 {
    init();
    if index < 0 || index >= 37 {
        return -1;
    }
    generated::ActionChoices_49_get()[index as usize].Action as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_draw_it(
    action: i32,
    index: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    selected: i32,
    flags: i32,
) {
    init();
    let choice = ActionChoiceClass {
        Action: action as TActionType,
    };
    let raw = &raw const choice;
    generated::ActionChoiceClass::Draw_It(raw, index, x, y, width, height, selected != 0, flags);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_taction_strtok_prime(buf: *mut c_char) {
    init();
    let _ = generated::strtok_56(buf, c",".as_ptr());
}

pub use generated::HousesType_HOUSE_BAD as HOUSE_BAD;
pub use generated::HousesType_HOUSE_GOOD as HOUSE_GOOD;
pub use generated::NeedType_NEED_HOUSE as NEED_HOUSE;
pub use generated::NeedType_NEED_NONE as NEED_NONE;
pub use generated::NeedType_NEED_TEAM as NEED_TEAM;
pub use generated::NeedType_NEED_THEME as NEED_THEME;
pub use generated::TActionType_TACTION_ADD_TIMER as TACTION_ADD_TIMER;
pub use generated::TActionType_TACTION_CLEAR_GLOBAL as TACTION_CLEAR_GLOBAL;
pub use generated::TActionType_TACTION_CREATE_TEAM as TACTION_CREATE_TEAM;
pub use generated::TActionType_TACTION_DESTROY_TRIGGER as TACTION_DESTROY_TRIGGER;
pub use generated::TActionType_TACTION_NONE as TACTION_NONE;
pub use generated::TActionType_TACTION_PLAY_MUSIC as TACTION_PLAY_MUSIC;
pub use generated::TActionType_TACTION_SET_GLOBAL as TACTION_SET_GLOBAL;
pub use generated::TActionType_TACTION_SET_TIMER as TACTION_SET_TIMER;
pub use generated::TActionType_TACTION_SUB_TIMER as TACTION_SUB_TIMER;
pub use generated::TActionType_TACTION_WIN as TACTION_WIN;

/// `Name_From_Action` (`TACTION.CPP`).
pub fn name_from_action(action: TActionType) -> *const c_char {
    init();
    unsafe { generated::Name_From_Action_48(action) }
}

/// `Action_From_Name` (`TACTION.CPP`).
pub fn action_from_name(name: *const c_char) -> TActionType {
    init();
    unsafe { generated::Action_From_Name_58(name) }
}

/// `Action_Needs` (`TACTION.CPP`).
pub fn action_needs(action: TActionType) -> NeedType {
    init();
    unsafe { generated::Action_Needs_57(action) }
}

/// `ActionChoices[index].Action`.
pub fn event_choice_action(index: i32) -> TActionType {
    init();
    unsafe { generated::ActionChoices_49_get()[index as usize].Action }
}

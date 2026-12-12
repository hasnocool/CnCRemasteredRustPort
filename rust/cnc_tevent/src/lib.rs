//! `TEventClass` from `REDALERT/TEVENT.CPP`, translated.
//!
//! Trigger events: `TEventClass::operator()` evaluates an event
//! against a `TDEventClass` (global flags, mission timer, house
//! scans, just-built tracking), `Reset` re-arms timer events,
//! `Read_INI`/`Build_INI_Entry` serialize the event triple, and the
//! free helpers (`Event_From_Name`, `Name_From_Event`,
//! `Event_Needs`, `Attaches_To`) plus the `EventChoices` table serve
//! the editor UI.
//!
//! Measured with `tools/measure_units.py --defines shipped`: **388
//! own live lines**; classes `EventChoiceClass`, `GadgetClass`,
//! `HouseClass`, `ObjectClass`, `TDEventClass`, `TEventClass`,
//! `TeamClass`, `TeamTypeClass`.
//!
//! **The closure** (`cpp/extracted/tevent/teventstub.h`) carries the
//! reached slice over scripted tables: `HouseClass` scans and
//! just-built fields, `Teams`/`TeamTypes` lists, `Scen` globals
//! (30 global flags, mission timer, bridge count), the
//! `CDTimerClass` countdown and the `Draw_It` clip-text/fill
//! recorders. The stub TU is translated with the unit; this crate
//! mirrors the record accessors. `TEventClass::Data` is narrowed
//! from the shipped union to a plain struct in the extraction (the
//! unit only ever touches the member matching its event type).
//! `tools/patch_tevent_output.py` restores `strtok`'s saved-cursor
//! semantics for `Read_INI`.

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
    CCPtr_TeamTypeClass_, CDTimerClass_FrameTimerClass_, EventChoiceClass, GraphicBufferClass,
    HouseClass, HousesType, HousesType_HOUSE_NONE, ObjectClass, ScenarioClass, StructType,
    TDEventClass, TEventClass, TEventType, TeamClass, TeamTypeClass, TeventStubRecord,
};

pub use generated::HousesType_HOUSE_GOOD as HOUSE_GOOD;
pub use generated::TEventType_TEVENT_ANY as TEVENT_ANY;
pub use generated::TEventType_TEVENT_BUILD as TEVENT_BUILD;
pub use generated::TEventType_TEVENT_CREDITS as TEVENT_CREDITS;
pub use generated::TEventType_TEVENT_GLOBAL_CLEAR as TEVENT_GLOBAL_CLEAR;
pub use generated::TEventType_TEVENT_GLOBAL_SET as TEVENT_GLOBAL_SET;
pub use generated::TEventType_TEVENT_LEAVES_MAP as TEVENT_LEAVES_MAP;
pub use generated::TEventType_TEVENT_NONE as TEVENT_NONE;
pub use generated::TEventType_TEVENT_PLAYER_ENTERED as TEVENT_PLAYER_ENTERED;
pub use generated::TEventType_TEVENT_TIME as TEVENT_TIME;

use std::ffi::{c_char, c_void};

fn init() {
    unsafe { generated::__cpp2rust_init_globals() };
}

// --- safe wrappers -----------------------------------------------------------

/// One `TEventClass`.
pub struct TEvent {
    raw: *mut TEventClass,
}

impl TEvent {
    pub fn new(event: TEventType) -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<TEventClass>() }));
        unsafe {
            TEventClass::construct_1(raw, event);
            // The narrowed Data struct's NSDMI defaults (the shipped
            // union's Value write zeroes the aliased bytes).
            (*raw).Data.Structure = -1;
            (*raw).Data.House = -1;
        };
        Self { raw }
    }

    pub fn raw(&self) -> *mut TEventClass {
        self.raw
    }

    pub fn reset(&self, td: *mut TDEventClass) {
        unsafe { TEventClass::Reset(self.raw as *const TEventClass, td) }
    }

    pub fn call(
        &mut self,
        td: *mut TDEventClass,
        event: TEventType,
        house: HousesType,
        object: *const ObjectClass,
        forced: bool,
    ) -> bool {
        unsafe { TEventClass::operator_call(self.raw, td, event, house, object, forced) }
    }

    pub fn read_ini(&mut self) {
        unsafe { TEventClass::Read_INI(self.raw) }
    }

    pub fn build_ini_entry(&self, ptr: *mut c_char) {
        unsafe { TEventClass::Build_INI_Entry(self.raw as *const TEventClass, ptr) }
    }
}

impl Drop for TEvent {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

/// One `TDEventClass` (shipped default construction).
pub struct TdEvent {
    raw: *mut TDEventClass,
}

impl TdEvent {
    pub fn new() -> Self {
        init();
        let raw = Box::into_raw(Box::new(unsafe { std::mem::zeroed::<TDEventClass>() }));
        unsafe { TDEventClass::construct_1(raw, std::ptr::null()) };
        Self { raw }
    }

    pub fn raw(&self) -> *mut TDEventClass {
        self.raw
    }
}

impl Drop for TdEvent {
    fn drop(&mut self) {
        unsafe { drop(Box::from_raw(self.raw)) };
    }
}

// --- recorder plumbing -------------------------------------------------------

pub fn record_get() -> *mut TeventStubRecord {
    init();
    unsafe { generated::CNC_TEVENT_Record_Get_10() }
}

pub fn record_reset() {
    init();
    unsafe { generated::CNC_TEVENT_Record_Reset_11() }
}

pub fn scheme_set(shadow: i32) {
    unsafe { generated::CNC_TEVENT_Scheme_Set_12(shadow) }
}

// --- globals accessors -------------------------------------------------------

pub fn scen_mut() -> &'static mut ScenarioClass {
    init();
    unsafe { generated::Scen_2_get_mut() }
}

pub fn teams_mut() -> &'static mut generated::TeamListClass {
    init();
    unsafe { generated::Teams_1_get_mut() }
}

pub fn team_types_mut() -> &'static mut generated::TeamTypeListClass {
    init();
    unsafe { generated::TeamTypes_0_get_mut() }
}

pub fn logic_page_set(page: *mut GraphicBufferClass) {
    init();
    unsafe { *generated::LogicPage_4_get_mut() = page };
}

pub fn new_ini_format_set(value: i32) {
    init();
    unsafe { *generated::NewINIFormat_5_get_mut() = value };
}

// --- snapshot ----------------------------------------------------------------

/// One `i64` per numeric snapshot slot (see `cnc_tevent_snapshot`).
pub const SNAPSHOT_LEN: usize = 24;

fn hash_bytes(bytes: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &b in bytes {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn hash_bools(flags: &[bool; 30]) -> i64 {
    let mut h: u64 = 5381;
    for &f in flags.iter() {
        h = h.wrapping_mul(33).wrapping_add(f as u64);
    }
    h as i64
}

/// The numeric snapshot: event/data fields, TD state, Scen globals,
/// NewINIFormat, then the Draw_It recorder counters.
pub fn snapshot_values(event: *const TEventClass, td: *const TDEventClass) -> [i64; SNAPSHOT_LEN] {
    init();
    unsafe {
        let r = &*record_get();
        let scen = &*generated::Scen_2_get();
        let mut out = [0i64; SNAPSHOT_LEN];
        if !event.is_null() {
            let e = &*event;
            out[0] = e.Event as i64;
            out[1] = generated::TeamTypeListClass::Logical_ID(
                generated::TeamTypes_0_get(),
                (*e).Team.Ptr_,
            ) as i64;
            out[2] = e.Data.Structure as i64;
            out[3] = e.Data.Unit as i64;
            out[4] = e.Data.Infantry as i64;
            out[5] = e.Data.Aircraft as i64;
            out[6] = e.Data.House as i64;
            out[7] = e.Data.Value as i64;
        }
        if !td.is_null() {
            let d = &*td;
            out[8] = d.IsTripped as i64;
            out[9] = d.Timer.Value_ as i64;
            out[10] = d.Timer.Active_ as i64;
        }
        out[11] = scen.BridgeCount as i64;
        out[12] = scen.MissionTimer.Value_ as i64;
        out[13] = scen.MissionTimer.Active_ as i64;
        out[14] = hash_bools(&scen.GlobalFlags);
        out[15] = *generated::NewINIFormat_5_get() as i64;
        out[16] = r.FillRectCalls as i64;
        out[17] = r.LastFillColor as i64;
        out[18] = r.ClipTextCalls as i64;
        out[19] = hash_bytes(
            r.LastClipText
                .iter()
                .take_while(|&&c| c != 0)
                .map(|&c| c as u8)
                .collect::<Vec<u8>>()
                .as_slice(),
        );
        out[20] = r.SchemeShadow as i64;
        out[21] = (*generated::LogicPage_4_get()).is_null() as i64;
        out[22] = generated::Teams_1_get().Count_ as i64;
        out[23] = generated::TeamTypes_0_get().Count_ as i64;
        out
    }
}

// --- C ABI for the differential harness --------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_new(event: i32) -> *mut c_void {
    let wrapped = std::mem::ManuallyDrop::new(TEvent::new(event as TEventType));
    wrapped.raw as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_destroy(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    drop(Box::from_raw(ptr as *mut TEventClass));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_td_new() -> *mut c_void {
    let wrapped = std::mem::ManuallyDrop::new(TdEvent::new());
    wrapped.raw as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_td_destroy(ptr: *mut c_void) {
    if ptr.is_null() {
        return;
    }
    drop(Box::from_raw(ptr as *mut TDEventClass));
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_reset(event: *mut c_void, td: *mut c_void) {
    if event.is_null() || td.is_null() {
        return;
    }
    TEventClass::Reset(event as *const TEventClass, td as *mut TDEventClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_call(
    event_ptr: *mut c_void,
    td: *mut c_void,
    event: i32,
    house: i32,
    object: *const c_void,
    forced: i32,
) -> i32 {
    if event_ptr.is_null() || td.is_null() {
        return 0;
    }
    TEventClass::operator_call(
        event_ptr as *mut TEventClass,
        td as *mut TDEventClass,
        event as TEventType,
        house as HousesType,
        object as *const ObjectClass,
        forced != 0,
    ) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_read_ini(event_ptr: *mut c_void) {
    if !event_ptr.is_null() {
        TEventClass::Read_INI(event_ptr as *mut TEventClass);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_build_ini_entry(event_ptr: *mut c_void, out: *mut c_char) {
    if event_ptr.is_null() || out.is_null() {
        return;
    }
    TEventClass::Build_INI_Entry(event_ptr as *const TEventClass, out);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_event_from_name(name: *const c_char) -> i32 {
    init();
    generated::Event_From_Name_26(name) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_name_from_event(event: i32) -> *const c_char {
    init();
    generated::Name_From_Event_15(event as TEventType)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_event_needs(event: i32) -> i32 {
    init();
    generated::Event_Needs_25(event as TEventType) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_attaches_to(event: i32) -> i32 {
    init();
    generated::Attaches_To_27(event as TEventType) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_record_get() -> *mut TeventStubRecord {
    record_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_record_reset() {
    record_reset()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_scheme_set(shadow: i32) {
    scheme_set(shadow)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_snapshot(
    event_ptr: *mut c_void,
    td: *mut c_void,
    out: *mut i64,
    len: i32,
) -> i32 {
    let values = snapshot_values(event_ptr as *const TEventClass, td as *const TDEventClass);
    if !out.is_null() && len > 0 {
        let n = (SNAPSHOT_LEN as i32).min(len) as usize;
        std::ptr::copy_nonoverlapping(values.as_ptr(), out, n);
    }
    SNAPSHOT_LEN as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_set_event_data(event_ptr: *mut c_void, field: i32, value: i64) {
    if event_ptr.is_null() {
        return;
    }
    let e = event_ptr as *mut TEventClass;
    match field {
        0 => (*e).Event = value as TEventType,
        1 => (*e).Data.Structure = value as StructType,
        2 => (*e).Data.Unit = value as i32,
        3 => (*e).Data.Infantry = value as i32,
        4 => (*e).Data.Aircraft = value as i32,
        5 => (*e).Data.House = value as HousesType,
        6 => (*e).Data.Value = value as i32,
        7 => {
            let id = value as i32;
            generated::CCPtr_TeamTypeClass_::Set_Raw(&raw mut (*e).Team, id);
        }
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_set_td_timer(td: *mut c_void, value: i32, active: i32) {
    if td.is_null() {
        return;
    }
    let d = td as *mut TDEventClass;
    (*d).Timer.Value_ = value;
    (*d).Timer.Active_ = active != 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_set_bridge_count(value: i32) {
    scen_mut().BridgeCount = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_set_global_flag(index: i32, value: i32) {
    let s = scen_mut();
    if index >= 0 && index < 30 {
        s.GlobalFlags[index as usize] = value != 0;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_set_mission_timer(value: i32, active: i32) {
    let s = scen_mut();
    s.MissionTimer.Value_ = value;
    s.MissionTimer.Active_ = active != 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_house_ptr(house: i32) -> *mut c_void {
    init();
    HouseClass::As_Pointer(house as HousesType) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_house_set(house: i32, field: i32, value: i64) {
    init();
    let h = HouseClass::As_Pointer(house as HousesType);
    if h.is_null() {
        return;
    }
    match field {
        0 => (*h).Money = value as i32,
        1 => (*h).BScan = value as u32,
        2 => (*h).ActiveBScan = value as u32,
        3 => (*h).ActiveUScan = value as u32,
        4 => (*h).ActiveIScan = value as u32,
        5 => (*h).ActiveVScan = value as u32,
        6 => (*h).IsCivEvacuated = value != 0,
        7 => (*h).IsThieved = value != 0,
        8 => (*h).IsDiscovered = value != 0,
        9 => (*h).JustBuiltStructure = value as StructType,
        10 => (*h).JustBuiltUnit = value as i32,
        11 => (*h).JustBuiltInfantry = value as i32,
        12 => (*h).JustBuiltAircraft = value as i32,
        13 => (*h).BuildingsLost = value as u32,
        14 => (*h).UnitsLost = value as u32,
        15 => (*h).PowerFractionValue = value as f64 / 1000.0,
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_new_object() -> *mut ObjectClass {
    Box::leak(Box::new(ObjectClass {
        OwnerValue: HousesType_HOUSE_NONE,
    }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_object_set_owner(obj: *mut c_void, house: i32) {
    if !obj.is_null() {
        (*(obj as *mut ObjectClass)).OwnerValue = house as HousesType;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_new_team() -> *mut TeamClass {
    Box::leak(Box::new(std::mem::zeroed::<TeamClass>()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_team_set(team: *mut c_void, field: i32, value: i64) {
    if team.is_null() {
        return;
    }
    let t = team as *mut TeamClass;
    match field {
        0 => generated::CCPtr_TeamTypeClass_::Set_Raw(&raw mut (*t).Class, value as i32),
        1 => (*t).EmptyFlag = value != 0,
        2 => (*t).IsLeaveMap = value != 0,
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_add_team(team: *mut c_void) {
    if team.is_null() {
        return;
    }
    let teams = teams_mut();
    if teams.Count_ < 16 {
        teams.Items[teams.Count_ as usize] = team as *mut TeamClass;
        teams.Count_ += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_add_teamtype(name: *const c_char) -> i32 {
    init();
    let types = team_types_mut();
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
pub unsafe extern "C" fn cnc_tevent_set_new_ini_format(value: i32) {
    new_ini_format_set(value);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_set_logic_page(page: *mut c_void) {
    logic_page_set(page as *mut GraphicBufferClass);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_new_graphic_buffer() -> *mut GraphicBufferClass {
    Box::leak(Box::new(std::mem::zeroed::<GraphicBufferClass>()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_event_choice_event(index: i32) -> i32 {
    init();
    if index < 0 || index >= 33 {
        return -1;
    }
    generated::EventChoices_16_get()[index as usize].Event as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_draw_it(
    event: i32,
    index: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    selected: i32,
    flags: i32,
) {
    init();
    let choice = EventChoiceClass {
        Event: event as TEventType,
    };
    let raw = &raw const choice;
    generated::EventChoiceClass::Draw_It(raw, index, x, y, width, height, selected != 0, flags);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_tevent_strtok_prime(buf: *mut c_char) {
    init();
    let _ = generated::strtok_23(buf, c",".as_ptr());
}

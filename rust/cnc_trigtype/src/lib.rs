//! `TriggerTypeClass` -- `REDALERT/TRIGTYPE.CPP`, translated.
//!
//! A trigger type is a pooled abstract type: 124 own live lines. The
//! bodies are:
//!
//! * `TriggerTypeClass()` -- the shipped rtti/id initialisation over the
//!   pool (`RTTI_TRIGGERTYPE`, `TriggerTypes.ID(this)`, `TXT_NONE`, `"x"`),
//!   `VOLATILE`, `MULTI_ONLY`/`MULTI_ONLY` and `HOUSE_SPAIN`;
//! * `operator new`/`operator delete` over the pool (`IsActive` hand-off),
//!   `As_Target` (`Build_Target(RTTI_TRIGGERTYPE, ID)`), `Detach` (the two
//!   action detaches) and `Attaches_To` (the first event, plus the second
//!   unless `MULTI_ONLY`);
//! * `Read_INI` -- one pooled type per `Trigs` entry, `Fill_In` per entry,
//!   and the `NewINIFormat < 2` fixup that resolves the stored trigger
//!   names through `From_Name` and frees them;
//! * `Fill_In` -- `Set_Name`, the four header tokens, then the event and
//!   action token parsers;
//! * `Write_INI` -- clear `Triggers` and `Trigs`, then one
//!   `Build_INI_Entry` per pooled type;
//! * `Init` -- `TriggerTypes.Free_All()`; `From_Name` -- the case-
//!   insensitive pool scan.
//!
//! `TRIGTYPE.CPP` includes `function.h`, the umbrella; measured, the live
//! lines reach only `AbstractTypeClass` and `CCINIClass` besides the
//! module itself. Those are de-virtualised in
//! `cpp/extracted/trigtype/trigtypestub.h`: the abstract base is flattened
//! to its four fields, the INI class is a deterministic in-memory store,
//! and the event/action token parsers and `Attaches_To(TEventType)` are
//! reproduced against the team/trigger heaps.
//!
//! The shipped values the parity test pins: `RTTI_TEAM` 20,
//! `RTTI_TRIGGERTYPE` 27, `HOUSE_SPAIN` 0, `TEVENT_ANY` 8,
//! `TEVENT_LEAVES_MAP` 23, `TACTION_ALLOWWIN` 15, `ATTACH_MAP` 0x04,
//! `ATTACH_GENERAL` 0x10, `ATTACH_TEAM` 0x20,
//! `MULTI_ONLY`/`AND`/`OR`/`LINKED` 0..3, `VOLATILE`/`SEMIPERSISTANT`/
//! `PERSISTANT` 0..2, and `TXT_NONE` 0.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::{c_char, c_void};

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
    use crate::{cnc_strcat, cnc_strtok};
    include!("generated.rs");
}

pub use generated::*;
pub use generated::{
    AbstractTypeClass, AttachType, CCINIClass, CCPtr_TeamTypeClass_, CCPtr_TriggerTypeClass_,
    HousesType, MultiStyleType, RTTIType, TActionClass, TActionType, TEventClass, TEventType,
    TeamHeap, TeamTypeClass, TriggerHeap, TriggerTypeClass,
};

pub const TXT_NONE: i32 = 0;

pub const RTTI_TEAM: RTTIType = generated::RTTIType_RTTI_TEAM;
pub const RTTI_TRIGGERTYPE: RTTIType = generated::RTTIType_RTTI_TRIGGERTYPE;

pub const HOUSE_SPAIN: HousesType = generated::HousesType_HOUSE_SPAIN;
pub const HOUSE_NONE: HousesType = generated::HousesType_HOUSE_NONE;

pub const MULTI_ONLY: MultiStyleType = generated::MultiStyleType_MULTI_ONLY;
pub const MULTI_AND: MultiStyleType = generated::MultiStyleType_MULTI_AND;
pub const MULTI_OR: MultiStyleType = generated::MultiStyleType_MULTI_OR;
pub const MULTI_LINKED: MultiStyleType = generated::MultiStyleType_MULTI_LINKED;

pub const PERSISTANT_VOLATILE: u8 = generated::TriggerTypeClass_PersistantType_VOLATILE;
pub const PERSISTANT_SEMIPERSISTANT: u8 = generated::TriggerTypeClass_PersistantType_SEMIPERSISTANT;
pub const PERSISTANT_PERSISTANT: u8 = generated::TriggerTypeClass_PersistantType_PERSISTANT;

pub const TEVENT_NONE: TEventType = generated::TEventType_TEVENT_NONE;
pub const TEVENT_ANY: TEventType = generated::TEventType_TEVENT_ANY;
pub const TEVENT_LEAVES_MAP: TEventType = generated::TEventType_TEVENT_LEAVES_MAP;

pub const TACTION_NONE: TActionType = generated::TActionType_TACTION_NONE;
pub const TACTION_ALLOWWIN: TActionType = generated::TActionType_TACTION_ALLOWWIN;

pub const ATTACH_NONE: AttachType = generated::AttachType_ATTACH_NONE;
pub const ATTACH_CELL: AttachType = generated::AttachType_ATTACH_CELL;
pub const ATTACH_OBJECT: AttachType = generated::AttachType_ATTACH_OBJECT;
pub const ATTACH_MAP: AttachType = generated::AttachType_ATTACH_MAP;
pub const ATTACH_HOUSE: AttachType = generated::AttachType_ATTACH_HOUSE;
pub const ATTACH_GENERAL: AttachType = generated::AttachType_ATTACH_GENERAL;
pub const ATTACH_TEAM: AttachType = generated::AttachType_ATTACH_TEAM;

// ---------------------------------------------------------------------------
// libc spellings the generated code calls.
// ---------------------------------------------------------------------------

/// `strcat`, which the normaliser names but `libcshim` does not carry.
pub unsafe fn cnc_strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    unsafe {
        let mut end = dest;
        while *end != 0 {
            end = end.add(1);
        }
        let mut from = src;
        loop {
            let byte = *from;
            *end = byte;
            if byte == 0 {
                break;
            }
            end = end.add(1);
            from = from.add(1);
        }
        dest
    }
}

static mut STRTOK_NEXT: *mut c_char = std::ptr::null_mut();

/// `strtok`, with the C library's process-wide cursor.
pub unsafe fn cnc_strtok(text: *mut c_char, delim: *const c_char) -> *mut c_char {
    unsafe {
        let mut start = if text.is_null() { STRTOK_NEXT } else { text };
        if start.is_null() {
            return std::ptr::null_mut();
        }
        while *start != 0 && strchr(delim, *start) != 0 {
            start = start.add(1);
        }
        if *start == 0 {
            STRTOK_NEXT = std::ptr::null_mut();
            return std::ptr::null_mut();
        }
        let mut end = start;
        while *end != 0 && strchr(delim, *end) == 0 {
            end = end.add(1);
        }
        if *end != 0 {
            *end = 0;
            STRTOK_NEXT = end.add(1);
        } else {
            STRTOK_NEXT = std::ptr::null_mut();
        }
        start
    }
}

unsafe fn strchr(s: *const c_char, c: c_char) -> i32 {
    let mut p = s;
    while *p != 0 {
        if *p == c {
            return 1;
        }
        p = p.add(1);
    }
    0
}

// ---------------------------------------------------------------------------
// The global state the translation reaches. The C++ side is
// `cpp/extracted/trigtype/trigtypestub.cpp`.
// ---------------------------------------------------------------------------

unsafe fn teams() -> *mut TeamHeap {
    std::cell::LazyCell::force_mut(&mut *&raw mut generated::TeamTypes_10)
}

unsafe fn trigger_types() -> *mut TriggerHeap {
    std::cell::LazyCell::force_mut(&mut *&raw mut generated::TriggerTypes_12)
}

pub fn new_ini_format() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut generated::NewINIFormat_1) }
}

pub fn set_new_ini_format(value: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::NewINIFormat_1) = value;
    }
}

// ---------------------------------------------------------------------------
// Fixtures the differential drives.
// ---------------------------------------------------------------------------

/// A pooled trigger type created exactly as the shipped
/// `new TriggerTypeClass()`.
pub fn create() -> *mut TriggerTypeClass {
    unsafe {
        let pointer = TriggerTypeClass::operator_new_4(std::mem::size_of::<TriggerTypeClass>())
            as *mut TriggerTypeClass;
        if !pointer.is_null() {
            TriggerTypeClass::construct_2(pointer);
        }
        pointer
    }
}

/// The shipped `delete type`.
pub unsafe fn delete(pointer: *mut TriggerTypeClass) {
    TriggerTypeClass::operator_delete(pointer as *mut c_void);
}

pub fn init() {
    unsafe { TriggerTypeClass::Init() }
}

pub fn count() -> i32 {
    unsafe { TriggerHeap::Count(trigger_types()) }
}

pub fn ptr(index: i32) -> *mut TriggerTypeClass {
    unsafe { TriggerHeap::Ptr(trigger_types(), index) }
}

pub fn id(pointer: *mut TriggerTypeClass) -> i32 {
    unsafe { TriggerHeap::ID(trigger_types(), pointer) }
}

pub fn logical_id(pointer: *mut TriggerTypeClass) -> i32 {
    unsafe { TriggerHeap::Logical_ID(trigger_types(), pointer) }
}

pub fn team_add(name: *const c_char) -> i32 {
    unsafe { TeamHeap::Fixture_Add(teams(), name) }
}

pub fn team_clear() {
    unsafe { TeamHeap::Fixture_Clear(teams()) }
}

pub fn team_count() -> i32 {
    unsafe { TeamHeap::Count(teams()) }
}

pub fn team_ptr(index: i32) -> *mut TeamTypeClass {
    unsafe { TeamHeap::Ptr(teams(), index) }
}

pub fn team_logical(pointer: *mut TeamTypeClass) -> i32 {
    unsafe { TeamHeap::Logical_ID(teams(), pointer) }
}

pub unsafe fn as_target(pointer: *const TriggerTypeClass) -> i32 {
    TriggerTypeClass::As_Target(pointer)
}

pub unsafe fn attaches_to(pointer: *const TriggerTypeClass) -> AttachType {
    TriggerTypeClass::Attaches_To(pointer)
}

pub unsafe fn attaches_to_event(event: TEventType) -> AttachType {
    generated::Attaches_To_19(event)
}

pub unsafe fn detach(pointer: *mut TriggerTypeClass, target: i32, all: bool) {
    TriggerTypeClass::Detach(pointer, target, all)
}

pub unsafe fn from_name(name: *const c_char) -> *mut TriggerTypeClass {
    TriggerTypeClass::From_Name(name)
}

pub unsafe fn fill_in(pointer: *mut TriggerTypeClass, name: *mut c_char, entry: *mut c_char) {
    TriggerTypeClass::Fill_In(pointer, name, entry)
}

pub unsafe fn build_ini_entry(pointer: *const TriggerTypeClass, buffer: *mut c_char) {
    TriggerTypeClass::Build_INI_Entry(pointer, buffer)
}

pub unsafe fn read_ini(ini: *mut CCINIClass) {
    TriggerTypeClass::Read_INI(ini)
}

pub unsafe fn write_ini(ini: *mut CCINIClass) {
    TriggerTypeClass::Write_INI(ini)
}

pub fn ini_new() -> *mut CCINIClass {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed() }))
}

pub unsafe fn ini_delete(pointer: *mut CCINIClass) {
    drop(Box::from_raw(pointer));
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_trigtype_new() -> *mut TriggerTypeClass {
    create()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_delete(pointer: *mut TriggerTypeClass) {
    delete(pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_get(pointer: *const TriggerTypeClass, field: i32) -> i32 {
    match field {
        0 => (*pointer).IsActive as i32,
        1 => (*pointer).IsPersistant as i32,
        2 => (*pointer).House as i32,
        3 => (*pointer).EventControl as i32,
        4 => (*pointer).ActionControl as i32,
        5 => (*pointer).RTTI as i32,
        6 => (*pointer).ID,
        7 => (*pointer).FullName,
        _ => -999,
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_set(
    pointer: *mut TriggerTypeClass,
    is_persistant: u8,
    house: i8,
    event_control: u8,
    action_control: u8,
) {
    (*pointer).IsPersistant = is_persistant;
    (*pointer).House = house;
    (*pointer).EventControl = event_control;
    (*pointer).ActionControl = action_control;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_name(pointer: *const TriggerTypeClass) -> *const c_char {
    (*pointer).IniName.as_ptr()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_set_name(
    pointer: *mut TriggerTypeClass,
    name: *const c_char,
) {
    TriggerTypeClass::Set_Name(pointer, name);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_event_field(
    pointer: *const TriggerTypeClass,
    which: i32,
    field: i32,
) -> i64 {
    let event = if which == 0 {
        &(*pointer).Event1
    } else {
        &(*pointer).Event2
    };
    match field {
        0 => event.Event as i64,
        1 => CCPtr_TeamTypeClass_::Raw(&raw const event.Team) as i64, // cnc_long pin: Raw/Data i32
        2 => event.Data.Value as i64,
        3 => TeamHeap::Logical_ID(
            teams(),
            CCPtr_TeamTypeClass_::to_pmutTeamTypeClass(&raw const event.Team).cast_const(),
        ) as i64,
        _ => -999,
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_set_event(
    pointer: *mut TriggerTypeClass,
    which: i32,
    event: u8,
    team_raw: i64,
    data: i64,
) {
    let target = if which == 0 {
        &mut (*pointer).Event1
    } else {
        &mut (*pointer).Event2
    };
    target.Event = event;
    CCPtr_TeamTypeClass_::Set_Raw(&raw mut target.Team, team_raw as i32);
    target.Data.Value = data as i32;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_action_field(
    pointer: *const TriggerTypeClass,
    which: i32,
    field: i32,
) -> i64 {
    let action = if which == 0 {
        &(*pointer).Action1
    } else {
        &(*pointer).Action2
    };
    match field {
        0 => action.Action as i64,
        1 => CCPtr_TeamTypeClass_::Raw(&raw const action.Team) as i64,
        2 => CCPtr_TriggerTypeClass_::Raw(&raw const action.Trigger) as i64,
        3 => action.Data.Value as i64,
        4 => TeamHeap::Logical_ID(
            teams(),
            CCPtr_TeamTypeClass_::to_pmutTeamTypeClass(&raw const action.Team).cast_const(),
        ) as i64,
        5 => TriggerHeap::Logical_ID(
            trigger_types(),
            CCPtr_TriggerTypeClass_::to_pmutTriggerTypeClass(&raw const action.Trigger)
                .cast_const(),
        ) as i64,
        _ => -999,
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_set_action(
    pointer: *mut TriggerTypeClass,
    which: i32,
    action: u8,
    team_raw: i64,
    trigger_raw: i64,
    data: i64,
) {
    let target = if which == 0 {
        &mut (*pointer).Action1
    } else {
        &mut (*pointer).Action2
    };
    target.Action = action;
    CCPtr_TeamTypeClass_::Set_Raw(&raw mut target.Team, team_raw as i32);
    CCPtr_TriggerTypeClass_::Set_Raw(&raw mut target.Trigger, trigger_raw as usize); // Stored widened to usize (holds strdup ptr)
    target.Data.Value = data as i32;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_as_target(pointer: *const TriggerTypeClass) -> i32 {
    as_target(pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_attaches_to(pointer: *const TriggerTypeClass) -> i32 {
    attaches_to(pointer) as i32
}

#[no_mangle]
pub extern "C" fn cnc_trigtype_attaches_event(event: u8) -> i32 {
    unsafe { attaches_to_event(event) as i32 }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_detach(
    pointer: *mut TriggerTypeClass,
    target: i32,
    all: i32,
) {
    detach(pointer, target, all != 0)
}

#[no_mangle]
pub extern "C" fn cnc_trigtype_init() {
    init()
}

#[no_mangle]
pub extern "C" fn cnc_trigtype_count() -> i32 {
    count()
}

#[no_mangle]
pub extern "C" fn cnc_trigtype_ptr(index: i32) -> *mut TriggerTypeClass {
    ptr(index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_id(pointer: *mut TriggerTypeClass) -> i32 {
    id(pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_logical_id(pointer: *mut TriggerTypeClass) -> i32 {
    logical_id(pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_from_name(name: *const c_char) -> *mut TriggerTypeClass {
    from_name(name)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_fill_in(
    pointer: *mut TriggerTypeClass,
    name: *mut c_char,
    entry: *mut c_char,
) {
    fill_in(pointer, name, entry)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_build_ini_entry(
    pointer: *const TriggerTypeClass,
    buffer: *mut c_char,
) {
    build_ini_entry(pointer, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_read_ini(ini: *mut CCINIClass) {
    read_ini(ini)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_write_ini(ini: *mut CCINIClass) {
    write_ini(ini)
}

#[no_mangle]
pub extern "C" fn cnc_trigtype_format_get() -> i32 {
    new_ini_format()
}

#[no_mangle]
pub extern "C" fn cnc_trigtype_format_set(value: i32) {
    set_new_ini_format(value)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_team_add(name: *const c_char) -> i32 {
    team_add(name)
}

#[no_mangle]
pub extern "C" fn cnc_trigtype_team_clear() {
    team_clear()
}

#[no_mangle]
pub extern "C" fn cnc_trigtype_team_count() -> i32 {
    team_count()
}

#[no_mangle]
pub extern "C" fn cnc_trigtype_team_ptr(index: i32) -> *mut TeamTypeClass {
    team_ptr(index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_team_logical(pointer: *mut TeamTypeClass) -> i32 {
    team_logical(pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_team_name(pointer: *const TeamTypeClass) -> *const c_char {
    TeamTypeClass::Name(pointer)
}

#[no_mangle]
pub extern "C" fn cnc_trigtype_ini_new() -> *mut CCINIClass {
    ini_new()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_ini_delete(pointer: *mut CCINIClass) {
    ini_delete(pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_ini_put(
    pointer: *mut CCINIClass,
    section: *const c_char,
    entry: *const c_char,
    value: *const c_char,
) -> i32 {
    CCINIClass::Put_String(pointer, section, entry, value) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_ini_get(
    pointer: *const CCINIClass,
    section: *const c_char,
    entry: *const c_char,
    buffer: *mut c_char,
    size: i32,
) -> *mut c_char {
    CCINIClass::Get_String(pointer, section, entry, std::ptr::null(), buffer, size).cast_mut()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_ini_entry_count(
    pointer: *const CCINIClass,
    section: *const c_char,
) -> i32 {
    CCINIClass::Entry_Count(pointer, section)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_ini_get_entry(
    pointer: *const CCINIClass,
    section: *const c_char,
    index: i32,
) -> *const c_char {
    CCINIClass::Get_Entry(pointer, section, index)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_ini_clear(pointer: *mut CCINIClass, section: *const c_char) {
    CCINIClass::Clear(pointer, section)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigtype_ini_fixture_clear(pointer: *mut CCINIClass) {
    CCINIClass::Fixture_Clear(pointer)
}

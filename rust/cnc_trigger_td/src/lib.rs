//! `TriggerClass` -- `TIBERIANDAWN/TRIGGER.CPP`, translated.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
use cnc_support::libcshim::{cnc_atoi, cnc_strchr, cnc_strlen, cnc_strncpy};
pub use cnc_support::postfix;
use std::os::raw::c_char;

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
    use crate::fx::*;
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// Foreign collaborators the shipped unit calls but does not define. The C++
// side is `cpp/extracted/trigger_td/triggerstub.cpp`; these are the same
// recorders, field for field.
// ---------------------------------------------------------------------------

impl HouseClass {
    pub unsafe fn As_Pointer(house: HousesType) -> *mut HouseClass {
        let value = std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16);
        HouseHeap::Ptr(value, house as i32)
    }

    pub unsafe fn Flag_To_Win(this: *mut Self) -> bool {
        (*this).IsToWin = 1;
        true
    }

    pub unsafe fn Flag_To_Lose(this: *mut Self) -> bool {
        (*this).IsToLose = 1;
        true
    }

    pub unsafe fn Begin_Production(_this: *mut Self) {}
}

impl TeamTypeClass {
    pub unsafe fn Create_One_Of(_this: *const Self) -> *mut TeamClass {
        std::ptr::null_mut()
    }

    pub unsafe fn Destroy_All_Of(_this: *const Self) {}

    pub unsafe fn As_Pointer(_name: *const c_char) -> *mut TeamTypeClass {
        std::ptr::null_mut()
    }
}

impl TeamClass {
    pub unsafe fn Remove_2(this: *mut Self, _unit: *mut UnitClass) {
        (*this).Removed += 1;
    }

    pub unsafe fn Remove_3(this: *mut Self, _infantry: *mut InfantryClass) {
        (*this).Removed += 1;
    }
}

pub unsafe fn Cell_Coord_26(cell: i16) -> u32 {
    cell as u16 as u32
}

pub unsafe fn Do_Reinforcements_27(_team: *mut TeamTypeClass) -> bool {
    true
}

pub unsafe fn WWGetPrivateProfileString_29(
    _section: *const c_char,
    _entry: *const c_char,
    def: *const c_char,
    buffer: *mut c_char,
    size: i32,
    _file: *mut c_char,
) -> i32 {
    if size <= 0 {
        return 0;
    }
    if !def.is_null() {
        cnc_strncpy(buffer, def, size as usize);
        *buffer.offset(size as isize - 1) = 0;
        return cnc_strlen(buffer) as i32;
    }
    *buffer = 0;
    0
}

/// The `WWWritePrivateProfileString` recorder, matching the C++ stub's
/// record in `cpp/extracted/trigger_td/triggerstub.cpp` field for field.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteRecord {
    pub Calls: i32,
    pub Section: [c_char; 64],
    pub Entry: [c_char; 64],
    pub Value: [c_char; 256],
}

static mut WRITE_RECORD: WriteRecord = WriteRecord {
    Calls: 0,
    Section: [0; 64],
    Entry: [0; 64],
    Value: [0; 256],
};

unsafe fn record_str(dst: *mut c_char, cap: usize, src: *const c_char) {
    let mut i = 0usize;
    if !src.is_null() {
        while i + 1 < cap && *src.offset(i as isize) != 0 {
            *dst.offset(i as isize) = *src.offset(i as isize);
            i += 1;
        }
    }
    *dst.offset(i as isize) = 0;
}

pub fn write_record() -> WriteRecord {
    unsafe { *(&raw const WRITE_RECORD) }
}

pub fn write_record_reset() {
    unsafe {
        (*(&raw mut WRITE_RECORD)).Calls = 0;
        (*(&raw mut WRITE_RECORD)).Section = [0; 64];
        (*(&raw mut WRITE_RECORD)).Entry = [0; 64];
        (*(&raw mut WRITE_RECORD)).Value = [0; 256];
    }
}

pub unsafe fn WWWritePrivateProfileString_33(
    section: *const c_char,
    entry: *const c_char,
    value: *const c_char,
    _file: *mut c_char,
) -> bool {
    unsafe {
        let record = &mut *&raw mut WRITE_RECORD;
        record.Calls += 1;
        record_str(record.Section.as_mut_ptr(), 64, section);
        record_str(record.Entry.as_mut_ptr(), 64, entry);
        record_str(record.Value.as_mut_ptr(), 256, value);
    }
    true
}

static mut STRTOK_STATE: *mut c_char = std::ptr::null_mut();

pub unsafe fn strtok_30(string: *mut c_char, delimiters: *const c_char) -> *mut c_char {
    let mut current = if string.is_null() {
        STRTOK_STATE
    } else {
        string
    };
    if current.is_null() {
        return std::ptr::null_mut();
    }
    while *current != 0 && cnc_strchr(delimiters, *current as i32) != std::ptr::null_mut() {
        current = current.offset(1);
    }
    if *current == 0 {
        STRTOK_STATE = std::ptr::null_mut();
        return std::ptr::null_mut();
    }
    let start = current;
    while *current != 0 && cnc_strchr(delimiters, *current as i32) == std::ptr::null_mut() {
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

pub unsafe fn atol_31(text: *const c_char) -> i64 {
    cnc_atoi(text) as i64
}

/// Free functions the generated bodies call, re-exported into the module.
pub mod fx {
    pub use super::{
        atol_31, strtok_30, Cell_Coord_26, Do_Reinforcements_27, WWGetPrivateProfileString_29,
        WWWritePrivateProfileString_33,
    };
}
// ---------------------------------------------------------------------------
// Safe API and the C ABI the differential harness drives.
// ---------------------------------------------------------------------------

pub const EVENT_NONE: EventType = EventType_EVENT_NONE;
pub const EVENT_PLAYER_ENTERED: EventType = EventType_EVENT_PLAYER_ENTERED;
pub const EVENT_DISCOVERED: EventType = EventType_EVENT_DISCOVERED;
pub const EVENT_ATTACKED: EventType = EventType_EVENT_ATTACKED;
pub const EVENT_DESTROYED: EventType = EventType_EVENT_DESTROYED;
pub const EVENT_ANY: EventType = EventType_EVENT_ANY;
pub const EVENT_HOUSE_DISCOVERED: EventType = EventType_EVENT_HOUSE_DISCOVERED;
pub const EVENT_UNITS_DESTROYED: EventType = EventType_EVENT_UNITS_DESTROYED;
pub const EVENT_BUILDINGS_DESTROYED: EventType = EventType_EVENT_BUILDINGS_DESTROYED;
pub const EVENT_ALL_DESTROYED: EventType = EventType_EVENT_ALL_DESTROYED;
pub const EVENT_CREDITS: EventType = EventType_EVENT_CREDITS;
pub const EVENT_TIME: EventType = EventType_EVENT_TIME;
pub const EVENT_NBUILDINGS_DESTROYED: EventType = EventType_EVENT_NBUILDINGS_DESTROYED;
pub const EVENT_NUNITS_DESTROYED: EventType = EventType_EVENT_NUNITS_DESTROYED;
pub const EVENT_NOFACTORIES: EventType = EventType_EVENT_NOFACTORIES;
pub const EVENT_EVAC_CIVILIAN: EventType = EventType_EVENT_EVAC_CIVILIAN;
pub const EVENT_BUILD: EventType = EventType_EVENT_BUILD;
pub const EVENT_COUNT: EventType = EventType_EVENT_COUNT;

pub const ACTION_NONE: TriggerClass_ActionType = TriggerClass_ActionType_ACTION_NONE;
pub const ACTION_WIN: TriggerClass_ActionType = TriggerClass_ActionType_ACTION_WIN;
pub const ACTION_LOSE: TriggerClass_ActionType = TriggerClass_ActionType_ACTION_LOSE;
pub const ACTION_BEGIN_PRODUCTION: TriggerClass_ActionType =
    TriggerClass_ActionType_ACTION_BEGIN_PRODUCTION;
pub const ACTION_CREATE_TEAM: TriggerClass_ActionType = TriggerClass_ActionType_ACTION_CREATE_TEAM;
pub const ACTION_DESTROY_TEAM: TriggerClass_ActionType =
    TriggerClass_ActionType_ACTION_DESTROY_TEAM;
pub const ACTION_ALL_HUNT: TriggerClass_ActionType = TriggerClass_ActionType_ACTION_ALL_HUNT;
pub const ACTION_REINFORCEMENTS: TriggerClass_ActionType =
    TriggerClass_ActionType_ACTION_REINFORCEMENTS;
pub const ACTION_DZ: TriggerClass_ActionType = TriggerClass_ActionType_ACTION_DZ;
pub const ACTION_AIRSTRIKE: TriggerClass_ActionType = TriggerClass_ActionType_ACTION_AIRSTRIKE;
pub const ACTION_NUKE: TriggerClass_ActionType = TriggerClass_ActionType_ACTION_NUKE;
pub const ACTION_ION: TriggerClass_ActionType = TriggerClass_ActionType_ACTION_ION;
pub const ACTION_DESTROY_XXXX: TriggerClass_ActionType =
    TriggerClass_ActionType_ACTION_DESTROY_XXXX;
pub const ACTION_DESTROY_YYYY: TriggerClass_ActionType =
    TriggerClass_ActionType_ACTION_DESTROY_YYYY;
pub const ACTION_DESTROY_ZZZZ: TriggerClass_ActionType =
    TriggerClass_ActionType_ACTION_DESTROY_ZZZZ;
pub const ACTION_AUTOCREATE: TriggerClass_ActionType = TriggerClass_ActionType_ACTION_AUTOCREATE;
pub const ACTION_WINLOSE: TriggerClass_ActionType = TriggerClass_ActionType_ACTION_WINLOSE;
pub const ACTION_ALLOWWIN: TriggerClass_ActionType = TriggerClass_ActionType_ACTION_ALLOWWIN;
pub const ACTION_COUNT: TriggerClass_ActionType = TriggerClass_ActionType_ACTION_COUNT;

pub const VOLATILE: TriggerClass_PersistantType = TriggerClass_PersistantType_VOLATILE;
pub const SEMIPERSISTANT: TriggerClass_PersistantType = TriggerClass_PersistantType_SEMIPERSISTANT;
pub const PERSISTANT: TriggerClass_PersistantType = TriggerClass_PersistantType_PERSISTANT;
pub const TICKS_PER_SECOND: i32 = 15;

unsafe fn triggers() -> *mut TriggerHeap {
    std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_12)
}
unsafe fn houses() -> *mut HouseHeap {
    std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)
}
unsafe fn map() -> *mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Map_17)
}
unsafe fn cell_triggers() -> *mut [*mut TriggerClass; 4096] {
    std::cell::LazyCell::force_mut(&mut *&raw mut CellTriggers_13)
}
unsafe fn house_triggers() -> *mut [TriggerList; 10] {
    std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_15)
}
unsafe fn units() -> *mut ObjectCollection_UnitClass__64_ {
    std::cell::LazyCell::force_mut(&mut *&raw mut Units_18)
}
unsafe fn infantry() -> *mut ObjectCollection_InfantryClass__64_ {
    std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_19)
}
unsafe fn buildings() -> *mut ObjectCollection_BuildingClass__64_ {
    std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_20)
}
unsafe fn terrains() -> *mut ObjectCollection_TerrainClass__64_ {
    std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_21)
}

pub fn set_frame(value: i32) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4) = value }
}
pub fn frame() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4) }
}
pub fn set_game_active(value: bool) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_7) = value }
}
pub fn game_active() -> bool {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_7) }
}
pub fn set_scenario_init(value: i32) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_5) = value }
}
pub fn scenario_init() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_5) }
}
pub fn set_shape_buffer_size(value: i32) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_11) = value }
}
pub fn shape_buffer_size() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_11) }
}
pub fn anim_created() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut Created_10) }
}
pub fn set_waypoint(index: usize, value: i16) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_9))[index] = value;
    }
}
pub fn waypoint(index: usize) -> i16 {
    unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_9))[index] }
}
pub fn player() -> *mut HouseClass {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6) }
}
pub fn set_player(pointer: *mut HouseClass) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6) = pointer }
}

/// A leaked house type for `HouseClass::Class` fixtures.
pub fn house_type_new(house: HousesType, ini_name: *const c_char) -> *mut HouseTypeClass {
    Box::into_raw(Box::new(HouseTypeClass {
        House: house,
        IniName: ini_name,
    }))
}

/// A play-as house fixture: a leaked `HouseClass` whose `Class->House`
/// is `house`. Mirrors the harness's static player house on the C++ side.
pub fn make_player(house: HousesType) -> *mut HouseClass {
    let house_ptr = Box::into_raw(Box::new(HouseClass::default()));
    let type_ptr = house_type_new(house, c"".as_ptr());
    unsafe { (*house_ptr).Class = type_ptr };
    set_player(house_ptr);
    house_ptr
}

/// A leaked team type fixture.
pub fn team_type_new(ini_name: *const c_char) -> *mut TeamTypeClass {
    Box::into_raw(Box::new(TeamTypeClass { IniName: ini_name }))
}

/// A leaked team fixture (the `Removed` recorder).
pub fn team_new() -> *mut TeamClass {
    Box::into_raw(Box::new(TeamClass::default()))
}

pub fn reset_world() {
    unsafe {
        TriggerClass::Init();
        for slot in (*houses()).Slots.iter_mut() {
            *slot = HouseClass::default();
        }
        (*houses()).ActiveCount = 0;
        *map() = MapClass::default();
        *cell_triggers() = [std::ptr::null_mut(); 4096];
        for list in (*house_triggers()).iter_mut() {
            *list = TriggerList::default();
        }
        *units() = ObjectCollection_UnitClass__64_::default();
        *infantry() = ObjectCollection_InfantryClass__64_::default();
        *buildings() = ObjectCollection_BuildingClass__64_::default();
        *terrains() = ObjectCollection_TerrainClass__64_::default();
        *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_5) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_7) = false;
        *std::cell::LazyCell::force_mut(&mut *&raw mut ShapeBufferSize_11) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut Created_10) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_9) = [0; 26];
        *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_6) = std::ptr::null_mut();
        STRTOK_STATE = std::ptr::null_mut();
    }
    write_record_reset();
}

/// `new TriggerClass()`: the pool's `operator new` plus the constructor.
pub fn create() -> *mut TriggerClass {
    unsafe {
        let ptr =
            TriggerClass::operator_new(std::mem::size_of::<TriggerClass>()) as *mut TriggerClass;
        if !ptr.is_null() {
            TriggerClass::construct(ptr);
        }
        ptr
    }
}

/// The shipped `delete trigger`: destructor, then the pool's free.
pub unsafe fn delete_trigger(pointer: *mut TriggerClass) {
    if pointer.is_null() {
        return;
    }
    TriggerClass::destroy(pointer);
    TriggerClass::operator_delete(pointer as *mut std::ffi::c_void);
}

pub fn trigger_init() {
    unsafe { TriggerClass::Init() }
}
pub fn trigger_count() -> i32 {
    unsafe { TriggerHeap::Count(triggers()) }
}
pub fn trigger_id(pointer: *mut TriggerClass) -> i32 {
    unsafe { TriggerHeap::ID(triggers(), pointer) }
}
pub fn trigger_ptr(index: i32) -> *mut TriggerClass {
    unsafe { TriggerHeap::Ptr(triggers(), index) }
}
pub fn house_ptr(index: i32) -> *mut HouseClass {
    unsafe { HouseHeap::Ptr(houses(), index) }
}

pub unsafe fn spring_object(
    pointer: *mut TriggerClass,
    event: EventType,
    object: *mut ObjectClass,
) -> bool {
    TriggerClass::Spring_4(pointer, event, object)
}
pub unsafe fn spring_cell(pointer: *mut TriggerClass, event: EventType, cell: i16) -> bool {
    TriggerClass::Spring_5(pointer, event, cell)
}
pub unsafe fn spring_house(
    pointer: *mut TriggerClass,
    event: EventType,
    house: HousesType,
    data: i32, // cnc_long pin: long -> i32
) -> bool {
    TriggerClass::Spring_6(pointer, event, house, data)
}
pub unsafe fn remove(pointer: *mut TriggerClass) -> bool {
    TriggerClass::Remove(pointer)
}
pub unsafe fn as_target(pointer: *const TriggerClass) -> u16 {
    TriggerClass::As_Target(pointer)
}
pub fn as_pointer(name: *const c_char) -> *mut TriggerClass {
    unsafe { TriggerClass::As_Pointer(name) }
}

// Trigger field codes for `trigger_get`/`trigger_set`: 0 IsActive,
// 1 IsPersistant, 2 AttachCount, 3 Event, 4 Action, 5 House, 6 Data,
// 7 DataCopy. House field codes: 0 IsAlerted, 1 IsHuman, 2 IsToWin,
// 3 IsToLose, 4 IsAirstrikePending, 5 Blockage, 6 BorrowedTime,
// 7 IonCannon.Enabled, 8 IonCannon.Charged, 9 AirStrike.Enabled,
// 10 AirStrike.Charged, 11 NukeStrike.Enabled, 12 NukeStrike.Charged.

#[no_mangle]
pub extern "C" fn cnc_trigger_td_reset_world() {
    reset_world()
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_new() -> *mut TriggerClass {
    create()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_delete(pointer: *mut TriggerClass) {
    delete_trigger(pointer)
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_init() {
    trigger_init()
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_count() -> i32 {
    trigger_count()
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_id(pointer: *mut TriggerClass) -> i32 {
    trigger_id(pointer)
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_ptr(index: i32) -> *mut TriggerClass {
    trigger_ptr(index)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_get(pointer: *const TriggerClass, field: i32) -> i64 {
    if pointer.is_null() {
        return 0;
    }
    match field {
        0 => (*pointer).IsActive as i64,
        1 => (*pointer).IsPersistant as i64,
        2 => (*pointer).AttachCount as i64,
        3 => (*pointer).Event as i64,
        4 => (*pointer).Action as i64,
        5 => (*pointer).House as i64,
        6 => (*pointer).Data as i64,
        7 => (*pointer).DataCopy as i64,
        _ => 0,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_set(pointer: *mut TriggerClass, field: i32, value: i64) {
    if pointer.is_null() {
        return;
    }
    match field {
        0 => (*pointer).IsActive = value as u32,
        1 => (*pointer).IsPersistant = value as TriggerClass_PersistantType,
        2 => (*pointer).AttachCount = value as i32,
        3 => (*pointer).Event = value as EventType,
        4 => (*pointer).Action = value as TriggerClass_ActionType,
        5 => (*pointer).House = value as HousesType,
        6 => (*pointer).Data = value as i32,
        7 => (*pointer).DataCopy = value as i32,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_name(pointer: *const TriggerClass) -> *const c_char {
    if pointer.is_null() {
        return std::ptr::null();
    }
    TriggerClass::Get_Name(pointer)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_set_name(pointer: *mut TriggerClass, name: *const c_char) {
    if pointer.is_null() {
        return;
    }
    TriggerClass::Set_Name(pointer, name)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_team(pointer: *const TriggerClass) -> *mut TeamTypeClass {
    (*pointer).Team
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_set_team(
    pointer: *mut TriggerClass,
    team: *mut TeamTypeClass,
) {
    (*pointer).Team = team
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_spring_object(
    pointer: *mut TriggerClass,
    event: i32,
    object: *mut ObjectClass,
) -> i32 {
    spring_object(pointer, event as EventType, object) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_spring_cell(
    pointer: *mut TriggerClass,
    event: i32,
    cell: i16,
) -> i32 {
    spring_cell(pointer, event as EventType, cell) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_spring_house(
    pointer: *mut TriggerClass,
    event: i32,
    house: i32,
    data: i32,
) -> i32 {
    spring_house(pointer, event as EventType, house as HousesType, data) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_remove(pointer: *mut TriggerClass) -> i32 {
    if pointer.is_null() {
        return 0;
    }
    remove(pointer) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_as_target(pointer: *const TriggerClass) -> i32 {
    if pointer.is_null() {
        return 0;
    }
    as_target(pointer) as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_as_pointer(name: *const c_char) -> *mut TriggerClass {
    as_pointer(name)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_read_ini(buffer: *mut c_char) {
    TriggerClass::Read_INI(buffer)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_fill_in(
    pointer: *mut TriggerClass,
    name: *mut c_char,
    entry: *mut c_char,
) {
    TriggerClass::Fill_In(pointer, name, entry)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_write_ini(buffer: *mut c_char, refresh: i32) {
    TriggerClass::Write_INI(buffer, refresh != 0)
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_ini_name() -> *const c_char {
    unsafe { TriggerClass::INI_Name() }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_event_need_object(event: i32) -> i32 {
    (unsafe { TriggerClass::Event_Need_Object(event as EventType) }) as i32
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_event_need_house(event: i32) -> i32 {
    (unsafe { TriggerClass::Event_Need_House(event as EventType) }) as i32
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_event_need_data(event: i32) -> i32 {
    (unsafe { TriggerClass::Event_Need_Data(event as EventType) }) as i32
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_action_need_team(action: i32) -> i32 {
    (unsafe { TriggerClass::Action_Need_Team(action) }) as i32
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_event_from_name(name: *const c_char) -> i32 {
    (unsafe { TriggerClass::Event_From_Name(name) }) as i32
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_name_from_event(event: i32) -> *const c_char {
    unsafe { TriggerClass::Name_From_Event(event as EventType) }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_action_from_name(name: *const c_char) -> i32 {
    unsafe { TriggerClass::Action_From_Name(name) }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_name_from_action(action: i32) -> *const c_char {
    unsafe { TriggerClass::Name_From_Action(action) }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_frame_set(value: i32) {
    set_frame(value)
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_frame_get() -> i32 {
    frame()
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_game_active_set(value: i32) {
    set_game_active(value != 0)
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_game_active_get() -> i32 {
    game_active() as i32
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_scenario_init_get() -> i32 {
    scenario_init()
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_scenario_init_set(value: i32) {
    set_scenario_init(value)
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_shape_buffer_size_set(value: i32) {
    set_shape_buffer_size(value)
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_shape_buffer_size_get() -> i32 {
    shape_buffer_size()
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_anim_created() -> i32 {
    anim_created()
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_waypoint_set(index: i32, value: i16) {
    if (0..26).contains(&index) {
        set_waypoint(index as usize, value)
    }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_waypoint_get(index: i32) -> i16 {
    if (0..26).contains(&index) {
        waypoint(index as usize)
    } else {
        0
    }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_player_new(house: i32) -> *mut HouseClass {
    make_player(house as HousesType)
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_player() -> *mut HouseClass {
    player()
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_player_set(pointer: *mut HouseClass) {
    set_player(pointer)
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_house_ptr(index: i32) -> *mut HouseClass {
    house_ptr(index)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_house_get(pointer: *const HouseClass, field: i32) -> i32 {
    match field {
        0 => (*pointer).IsAlerted as i32,
        1 => (*pointer).IsHuman as i32,
        2 => (*pointer).IsToWin as i32,
        3 => (*pointer).IsToLose as i32,
        4 => (*pointer).IsAirstrikePending as i32,
        5 => (*pointer).Blockage,
        6 => (*pointer).BorrowedTime as i32,
        7 => (*pointer).IonCannon.Enabled,
        8 => (*pointer).IonCannon.Charged,
        9 => (*pointer).AirStrike.Enabled,
        10 => (*pointer).AirStrike.Charged,
        11 => (*pointer).NukeStrike.Enabled,
        12 => (*pointer).NukeStrike.Charged,
        _ => 0,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_house_set(
    pointer: *mut HouseClass,
    field: i32,
    value: i32,
) {
    match field {
        0 => (*pointer).IsAlerted = value as u32,
        1 => (*pointer).IsHuman = value as u32,
        2 => (*pointer).IsToWin = value as u32,
        3 => (*pointer).IsToLose = value as u32,
        4 => (*pointer).IsAirstrikePending = value as u32,
        5 => (*pointer).Blockage = value,
        6 => (*pointer).BorrowedTime = value as u32,
        7 => (*pointer).IonCannon.Enabled = value,
        8 => (*pointer).IonCannon.Charged = value,
        9 => (*pointer).AirStrike.Enabled = value,
        10 => (*pointer).AirStrike.Charged = value,
        11 => (*pointer).NukeStrike.Enabled = value,
        12 => (*pointer).NukeStrike.Charged = value,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_house_set_class(
    pointer: *mut HouseClass,
    class: *mut HouseTypeClass,
) {
    (*pointer).Class = class
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_house_type_new(
    house: i32,
    ini_name: *const c_char,
) -> *mut HouseTypeClass {
    house_type_new(house as HousesType, ini_name)
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_team_type_new(ini_name: *const c_char) -> *mut TeamTypeClass {
    team_type_new(ini_name)
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_team_new() -> *mut TeamClass {
    team_new()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_team_removed(pointer: *const TeamClass) -> i32 {
    (*pointer).Removed
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_object_new() -> *mut ObjectClass {
    Box::into_raw(Box::new(ObjectClass::default()))
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_object_delete(pointer: *mut ObjectClass) {
    if !pointer.is_null() {
        drop(Box::from_raw(pointer))
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_object_trigger(
    pointer: *const ObjectClass,
) -> *mut TriggerClass {
    (*pointer).Trigger
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_object_set_trigger(
    pointer: *mut ObjectClass,
    trigger: *mut TriggerClass,
) {
    (*pointer).Trigger = trigger
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_unit_ptr(index: i32) -> *mut UnitClass {
    unsafe { ObjectCollection_UnitClass__64_::Ptr(units(), index) }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_infantry_ptr(index: i32) -> *mut InfantryClass {
    unsafe { ObjectCollection_InfantryClass__64_::Ptr(infantry(), index) }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_building_ptr(index: i32) -> *mut BuildingClass {
    unsafe { ObjectCollection_BuildingClass__64_::Ptr(buildings(), index) }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_terrain_ptr(index: i32) -> *mut TerrainClass {
    unsafe { ObjectCollection_TerrainClass__64_::Ptr(terrains(), index) }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_collection_set(kind: i32, count: i32) {
    unsafe {
        match kind {
            0 => (*units()).ActiveCount = count,
            1 => (*infantry()).ActiveCount = count,
            2 => (*buildings()).ActiveCount = count,
            3 => (*terrains()).ActiveCount = count,
            _ => {}
        }
    }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_collection_count(kind: i32) -> i32 {
    unsafe {
        match kind {
            0 => ObjectCollection_UnitClass__64_::Count(units()),
            1 => ObjectCollection_InfantryClass__64_::Count(infantry()),
            2 => ObjectCollection_BuildingClass__64_::Count(buildings()),
            3 => ObjectCollection_TerrainClass__64_::Count(terrains()),
            _ => 0,
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_unit_set(pointer: *mut UnitClass, field: i32, value: i32) {
    match field {
        0 => (*pointer).IsDown = value as u32,
        1 => (*pointer).IsInLimbo = value as u32,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_unit_set_house(
    pointer: *mut UnitClass,
    house: *mut HouseClass,
) {
    (*pointer).House = house
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_unit_set_team(
    pointer: *mut UnitClass,
    team: *mut TeamClass,
) {
    (*pointer).Team = team
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_unit_set_trigger(
    pointer: *mut UnitClass,
    trigger: *mut TriggerClass,
) {
    (*pointer).Trigger = trigger
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_unit_trigger(
    pointer: *const UnitClass,
) -> *mut TriggerClass {
    (*pointer).Trigger
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_infantry_set(
    pointer: *mut InfantryClass,
    field: i32,
    value: i32,
) {
    match field {
        0 => (*pointer).IsDown = value as u32,
        1 => (*pointer).IsInLimbo = value as u32,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_infantry_set_house(
    pointer: *mut InfantryClass,
    house: *mut HouseClass,
) {
    (*pointer).House = house
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_infantry_set_team(
    pointer: *mut InfantryClass,
    team: *mut TeamClass,
) {
    (*pointer).Team = team
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_infantry_set_trigger(
    pointer: *mut InfantryClass,
    trigger: *mut TriggerClass,
) {
    (*pointer).Trigger = trigger
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_infantry_trigger(
    pointer: *const InfantryClass,
) -> *mut TriggerClass {
    (*pointer).Trigger
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_building_set_trigger(
    pointer: *mut BuildingClass,
    trigger: *mut TriggerClass,
) {
    (*pointer).Trigger = trigger
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_building_trigger(
    pointer: *const BuildingClass,
) -> *mut TriggerClass {
    (*pointer).Trigger
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_terrain_set_trigger(
    pointer: *mut TerrainClass,
    trigger: *mut TriggerClass,
) {
    (*pointer).Trigger = trigger
}
#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_td_terrain_trigger(
    pointer: *const TerrainClass,
) -> *mut TriggerClass {
    (*pointer).Trigger
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_map_cell_is_trigger(cell: i16) -> i32 {
    unsafe { (*MapClass::operator_index(map(), cell)).IsTrigger as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_map_cell_set_is_trigger(cell: i16, value: i32) {
    unsafe { (*MapClass::operator_index(map(), cell)).IsTrigger = value as u32 }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_cell_trigger(cell: i16) -> *mut TriggerClass {
    unsafe { (*cell_triggers())[(cell as u16) as usize] }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_cell_trigger_set(cell: i16, trigger: *mut TriggerClass) {
    unsafe { (*cell_triggers())[(cell as u16) as usize] = trigger }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_map_added() -> i32 {
    unsafe { (*map()).Added }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_map_redraw(index: i32) -> i32 {
    unsafe { (*map()).Column[index as usize].Redraw }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_house_trigger_count(house: i32) -> i32 {
    unsafe { TriggerList::Count(&(*house_triggers())[(house) as usize]) }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_house_trigger_ptr(house: i32, index: i32) -> *mut TriggerClass {
    unsafe { TriggerList::Ptr(&(*house_triggers())[(house) as usize], index) }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_house_trigger_add(house: i32, trigger: *mut TriggerClass) {
    unsafe { TriggerList::Add(&mut (*house_triggers())[(house) as usize], trigger) }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_ini_write_calls() -> i32 {
    write_record().Calls
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_ini_write_section() -> *const c_char {
    unsafe { (*(&raw const WRITE_RECORD)).Section.as_ptr() }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_ini_write_entry() -> *const c_char {
    unsafe { (*(&raw const WRITE_RECORD)).Entry.as_ptr() }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_ini_write_value() -> *const c_char {
    unsafe { (*(&raw const WRITE_RECORD)).Value.as_ptr() }
}
#[no_mangle]
pub extern "C" fn cnc_trigger_td_ini_write_reset() {
    write_record_reset()
}

//! `TriggerClass` -- `REDALERT/TRIGGER.CPP`, translated.
//!
//! A trigger is a pooled object attached to objects and cells: 143 own live
//! lines. The bodies are:
//!
//! * `TriggerClass(TriggerTypeClass *)` -- the shipped rtti/id initialisation
//!   over the pool, and the two per-trigger event resets;
//! * `~TriggerClass` -- the two trigger-ID decrements and the house-blockage
//!   arm (`BorrowedTime = TICKS_PER_SECOND * 4`);
//! * `Init` -- `Triggers.Free_All()`;
//! * `Spring` -- the event pair, the `EventControl` switch, the
//!   semi-persistant detach, the `ActionControl` dispatch, the `!IsActive`
//!   early answer, the volatile/semi-persistant delete and the reset pair;
//! * `operator new`/`operator delete` over the pool, `As_Target`
//!   (`Build_Target(RTTI_TRIGGER, ID)`), `Find_Or_Make`, and `Detach` (the
//!   target-kind test).
//!
//! `TRIGGER.CPP` includes `function.h`, the 17,523-line umbrella; measured,
//! the live lines reach only `TriggerTypeClass`'s fields and `Attaches_To`,
//! `ObjectClass::Trigger`, the event/action evaluators, the three trigger
//! pools, the house heap, the map, the two trigger-ID counters and
//! `Detach_This_From_All`. Those are de-virtualised in
//! `cpp/extracted/trigger/triggerstub.h`: the event and action evaluators are
//! recorders (their 766 and 902 lines are outside this unit), and the pools
//! keep the shipped compacted-pointer iteration.
//!
//! The shipped values the parity test pins: `RTTI_TRIGGER` 26,
//! `RTTI_TRIGGERTYPE` 27, `TEVENT_ANY` 8, `TACTION_ALLOWWIN` 15,
//! `ATTACH_MAP` 0x04, `ATTACH_GENERAL` 0x10, `MULTI_ONLY`/`AND`/`OR`/`LINKED`
//! 0..3, `VOLATILE`/`SEMIPERSISTANT`/`PERSISTANT` 0..2, and
//! `TICKS_PER_SECOND` 15.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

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

pub use generated::*;
pub use generated::{
    AttachType, CCPtr_TriggerTypeClass_, CellClass, HouseClass, HouseHeap, MapClass,
    MultiStyleType, ObjectClass, RTTIType, TActionClass, TActionType, TDEventClass, TEventClass,
    TEventType, TriggerClass, TriggerHeap, TriggerTypeClass, TriggerVector,
};

/// `DEFINES.H:2146-2147`'s clock.
pub const TICKS_PER_SECOND: i32 = 15;
pub const TICKS_PER_MINUTE: i32 = TICKS_PER_SECOND * 60;

pub const RTTI_TRIGGER: RTTIType = generated::RTTIType_RTTI_TRIGGER;
pub const RTTI_TRIGGERTYPE: RTTIType = generated::RTTIType_RTTI_TRIGGERTYPE;

pub const ATTACH_NONE: AttachType = generated::AttachType_ATTACH_NONE;
pub const ATTACH_MAP: AttachType = generated::AttachType_ATTACH_MAP;
pub const ATTACH_GENERAL: AttachType = generated::AttachType_ATTACH_GENERAL;

pub const MULTI_ONLY: MultiStyleType = generated::MultiStyleType_MULTI_ONLY;
pub const MULTI_AND: MultiStyleType = generated::MultiStyleType_MULTI_AND;
pub const MULTI_OR: MultiStyleType = generated::MultiStyleType_MULTI_OR;
pub const MULTI_LINKED: MultiStyleType = generated::MultiStyleType_MULTI_LINKED;

pub const PERSISTANT_VOLATILE: u8 = generated::TriggerTypeClass_PersistantType_VOLATILE;
pub const PERSISTANT_SEMIPERSISTANT: u8 = generated::TriggerTypeClass_PersistantType_SEMIPERSISTANT;
pub const PERSISTANT_PERSISTANT: u8 = generated::TriggerTypeClass_PersistantType_PERSISTANT;

pub const TEVENT_NONE: TEventType = generated::TEventType_TEVENT_NONE;
pub const TEVENT_ANY: TEventType = generated::TEventType_TEVENT_ANY;

pub const TACTION_NONE: TActionType = generated::TActionType_TACTION_NONE;
pub const TACTION_ALLOWWIN: TActionType = generated::TActionType_TACTION_ALLOWWIN;

pub const HOUSE_NONE: i8 = generated::HousesType_HOUSE_NONE;

// ---------------------------------------------------------------------------
// The global state the translation reaches. The C++ side is
// `cpp/extracted/trigger/triggerstub.cpp`.
// ---------------------------------------------------------------------------

unsafe fn triggers() -> *mut TriggerHeap {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Triggers_8);
    &raw mut *value
}

unsafe fn logic_triggers() -> *mut TriggerVector {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::LogicTriggers_9);
    &raw mut *value
}

unsafe fn map_triggers() -> *mut TriggerVector {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::MapTriggers_10);
    &raw mut *value
}

unsafe fn houses() -> *mut HouseHeap {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Houses_11);
    &raw mut *value
}

unsafe fn map() -> *mut MapClass {
    let value = std::cell::LazyCell::force_mut(&mut *&raw mut generated::Map_12);
    &raw mut *value
}

pub fn set_frame(value: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::Frame_0) = value;
    }
}

pub fn frame() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut generated::Frame_0) }
}

pub fn set_game_active(value: bool) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::GameActive_13) = value;
    }
}

pub fn game_active() -> bool {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut generated::GameActive_13) }
}

pub fn logic_trigger_id() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut generated::LogicTriggerID_7) }
}

pub fn set_logic_trigger_id(value: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::LogicTriggerID_7) = value;
    }
}

pub fn map_trigger_id() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut generated::MapTriggerID_6) }
}

pub fn set_map_trigger_id(value: i32) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::MapTriggerID_6) = value;
    }
}

/// The `Detach_This_From_All` recorder, matching the C++ stub's record.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct DetachRecord {
    pub Calls: i32,
    pub LastTarget: i32,
    pub LastAll: i32,
}

static mut DETACH: DetachRecord = DetachRecord {
    Calls: 0,
    LastTarget: 0,
    LastAll: 0,
};

pub unsafe fn fx_detach(target: i32, all: bool) {
    let record = &mut *(&raw mut DETACH);
    record.Calls += 1;
    record.LastTarget = target;
    record.LastAll = all as i32;
}

pub fn detach_record() -> DetachRecord {
    unsafe { *(&raw const DETACH) }
}

pub fn detach_reset() {
    unsafe {
        let record = &mut *(&raw mut DETACH);
        record.Calls = 0;
        record.LastTarget = 0;
        record.LastAll = 0;
    }
}

// ---------------------------------------------------------------------------
// Fixtures the differential drives.
// ---------------------------------------------------------------------------

/// A fresh `TriggerTypeClass` at the shipped constructor defaults.
pub fn new_type() -> Box<TriggerTypeClass> {
    let mut value: TriggerTypeClass = unsafe { std::mem::zeroed() };
    value.House = HOUSE_NONE;
    value.Event1.Event = TEVENT_NONE;
    value.Event2.Event = TEVENT_NONE;
    value.Action1.Action = TACTION_NONE;
    value.Action2.Action = TACTION_NONE;
    // The shipped `TEventClass`/`TActionClass` default constructors start the
    // recorder house at `HOUSE_NONE`; the normaliser dropped them, so the
    // fixture restores the same bytes.
    value.Event1.LastHouse = HOUSE_NONE;
    value.Event2.LastHouse = HOUSE_NONE;
    value.Action1.LastHouse = HOUSE_NONE;
    value.Action2.LastHouse = HOUSE_NONE;
    Box::new(value)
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

pub fn trigger_init() {
    unsafe {
        TriggerHeap::Free_All(triggers());
    }
}

pub fn logic_triggers_set(index: i32, pointer: *mut TriggerClass) {
    unsafe {
        TriggerVector::Fixture_Set(logic_triggers(), index, pointer);
    }
}

pub fn logic_triggers_clear() {
    unsafe {
        TriggerVector::Fixture_Clear(logic_triggers());
    }
}

pub fn logic_triggers_count() -> i32 {
    unsafe { TriggerVector::Count(logic_triggers()) }
}

pub fn logic_triggers_id(pointer: *mut TriggerClass) -> i32 {
    unsafe { TriggerVector::ID(logic_triggers(), pointer) }
}

pub fn map_triggers_set(index: i32, pointer: *mut TriggerClass) {
    unsafe {
        TriggerVector::Fixture_Set(map_triggers(), index, pointer);
    }
}

pub fn map_triggers_clear() {
    unsafe {
        TriggerVector::Fixture_Clear(map_triggers());
    }
}

pub fn map_triggers_count() -> i32 {
    unsafe { TriggerVector::Count(map_triggers()) }
}

pub fn map_triggers_id(pointer: *mut TriggerClass) -> i32 {
    unsafe { TriggerVector::ID(map_triggers(), pointer) }
}

pub fn house_ptr(index: i32) -> *mut HouseClass {
    unsafe { HouseHeap::Ptr(houses(), index) }
}

pub fn map_cell_trigger(cell: i16) -> *mut TriggerClass {
    unsafe { (*MapClass::operator_index(map(), cell)).Trigger }
}

pub fn set_map_cell_trigger(cell: i16, pointer: *mut TriggerClass) {
    unsafe {
        (*MapClass::operator_index(map(), cell)).Trigger = pointer;
    }
}

pub fn map_clear() {
    unsafe {
        let map = &mut *map();
        for cell in map.Cells.iter_mut() {
            cell.Trigger = std::ptr::null_mut();
        }
    }
}

/// `Find_Or_Make`.
pub fn find_or_make(trigtype: *mut TriggerTypeClass) -> *mut TriggerClass {
    unsafe { generated::Find_Or_Make_15(trigtype) }
}

/// A pooled trigger created exactly as the shipped `new TriggerClass(...)`.
pub fn create(trigtype: *mut TriggerTypeClass) -> *mut TriggerClass {
    unsafe {
        let pointer =
            TriggerClass::operator_new_15(std::mem::size_of::<TriggerClass>()) as *mut TriggerClass;
        if !pointer.is_null() {
            TriggerClass::construct_1(pointer, trigtype);
        }
        pointer
    }
}

/// The shipped `delete trigger`.
pub unsafe fn delete(pointer: *mut TriggerClass) {
    if pointer.is_null() {
        return;
    }
    TriggerClass::destroy(pointer);
    TriggerClass::operator_delete(pointer as *mut std::ffi::c_void);
}

pub unsafe fn spring(
    pointer: *mut TriggerClass,
    event: TEventType,
    object: *mut ObjectClass,
    cell: i16,
    forced: bool,
) -> bool {
    TriggerClass::Spring(pointer, event, object, cell, forced)
}

pub unsafe fn as_target(pointer: *const TriggerClass) -> i32 {
    TriggerClass::As_Target(pointer)
}

pub unsafe fn detach(pointer: *mut TriggerClass, target: i32, all: bool) {
    TriggerClass::Detach(pointer, target, all)
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_trigger_object_new() -> *mut ObjectClass {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed() }))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_object_delete(pointer: *mut ObjectClass) {
    if !pointer.is_null() {
        drop(Box::from_raw(pointer));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_object_trigger(
    pointer: *const ObjectClass,
) -> *mut TriggerClass {
    (*pointer).Trigger
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_object_set_trigger(
    pointer: *mut ObjectClass,
    trigger: *mut TriggerClass,
) {
    (*pointer).Trigger = trigger;
}

#[no_mangle]
pub extern "C" fn cnc_trigger_type_new() -> *mut TriggerTypeClass {
    Box::into_raw(new_type())
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_type_delete(pointer: *mut TriggerTypeClass) {
    if !pointer.is_null() {
        drop(Box::from_raw(pointer));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_type_set(
    pointer: *mut TriggerTypeClass,
    is_persistant: u8,
    house: i8,
    event_control: u8,
    action_control: u8,
    attach: u8,
) {
    (*pointer).IsPersistant = is_persistant;
    (*pointer).House = house;
    (*pointer).EventControl = event_control;
    (*pointer).ActionControl = action_control;
    (*pointer).Attach = attach;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_type_set_desc(
    pointer: *mut TriggerTypeClass,
    desc: *const std::ffi::c_char,
) {
    (*pointer).Desc = desc;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_type_set_event_result(
    pointer: *mut TriggerTypeClass,
    which: i32,
    value: u32,
) {
    if which == 0 {
        (*pointer).Event1.Result = value;
    } else {
        (*pointer).Event2.Result = value;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_type_set_action_result(
    pointer: *mut TriggerTypeClass,
    which: i32,
    value: u32,
) {
    if which == 0 {
        (*pointer).Action1.Result = value;
    } else {
        (*pointer).Action2.Result = value;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_type_set_action1_action(
    pointer: *mut TriggerTypeClass,
    action: u8,
) {
    (*pointer).Action1.Action = action;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_type_get(pointer: *const TriggerTypeClass, field: i32) -> i32 {
    match field {
        0 => (*pointer).IsPersistant as i32,
        1 => (*pointer).House as i32,
        2 => (*pointer).EventControl as i32,
        3 => (*pointer).ActionControl as i32,
        4 => (*pointer).Attach as i32,
        5 => (*pointer).IsActive as i32,
        _ => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_event_field(
    pointer: *const TriggerTypeClass,
    which: i32,
    field: i32,
) -> i32 {
    let event = if which == 0 {
        &(*pointer).Event1
    } else {
        &(*pointer).Event2
    };
    match field {
        0 => event.Calls,
        1 => event.LastEvent as i32,
        2 => event.LastHouse as i32,
        3 => event.LastObject,
        4 => event.LastForced,
        5 => event.LastTripped,
        6 => event.Result as i32,
        _ => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_action_field(
    pointer: *const TriggerTypeClass,
    which: i32,
    field: i32,
) -> i32 {
    let action = if which == 0 {
        &(*pointer).Action1
    } else {
        &(*pointer).Action2
    };
    match field {
        0 => action.Calls,
        1 => action.LastHouse as i32,
        2 => action.LastObject,
        3 => action.LastId,
        4 => action.LastCell,
        5 => action.Result as i32,
        _ => 0,
    }
}

#[no_mangle]
pub extern "C" fn cnc_trigger_new(trigtype: *mut TriggerTypeClass) -> *mut TriggerClass {
    create(trigtype)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_delete(pointer: *mut TriggerClass) {
    delete(pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_get(pointer: *const TriggerClass, field: i32) -> i32 {
    match field {
        0 => (*pointer).ID,
        1 => (*pointer).IsActive as i32,
        2 => (*pointer).AttachCount,
        3 => (*pointer).Cell as i32,
        4 => (*pointer).RTTI as i32,
        5 => CCPtr_TriggerTypeClass_::Is_Valid(&raw const (*pointer).Class) as i32,
        _ => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_set(pointer: *mut TriggerClass, field: i32, value: i32) {
    if pointer.is_null() {
        return;
    }
    match field {
        0 => (*pointer).ID = value,
        1 => (*pointer).IsActive = value as u32,
        2 => (*pointer).AttachCount = value,
        3 => (*pointer).Cell = value as i16,
        _ => {}
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_spring(
    pointer: *mut TriggerClass,
    event: u8,
    object: *mut ObjectClass,
    cell: i16,
    forced: i32,
) -> i32 {
    spring(pointer, event, object, cell, forced != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_as_target(pointer: *const TriggerClass) -> i32 {
    as_target(pointer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_detach(pointer: *mut TriggerClass, target: i32, all: i32) {
    if pointer.is_null() {
        // C++ TriggerClass::Detach has no null-check on 'this'; guard before deref.
        return;
    }
    detach(pointer, target, all != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_trigger_find_or_make(
    trigtype: *mut TriggerTypeClass,
) -> *mut TriggerClass {
    find_or_make(trigtype)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_init() {
    trigger_init()
}

#[no_mangle]
pub extern "C" fn cnc_trigger_count() -> i32 {
    trigger_count()
}

#[no_mangle]
pub extern "C" fn cnc_trigger_id(pointer: *mut TriggerClass) -> i32 {
    trigger_id(pointer)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_ptr(index: i32) -> *mut TriggerClass {
    trigger_ptr(index)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_frame_set(value: i32) {
    set_frame(value)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_frame_get() -> i32 {
    frame()
}

#[no_mangle]
pub extern "C" fn cnc_trigger_game_active_set(value: i32) {
    set_game_active(value != 0)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_game_active_get() -> i32 {
    game_active() as i32
}

#[no_mangle]
pub extern "C" fn cnc_trigger_logic_id_get() -> i32 {
    logic_trigger_id()
}

#[no_mangle]
pub extern "C" fn cnc_trigger_logic_id_set(value: i32) {
    set_logic_trigger_id(value)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_map_id_get() -> i32 {
    map_trigger_id()
}

#[no_mangle]
pub extern "C" fn cnc_trigger_map_id_set(value: i32) {
    set_map_trigger_id(value)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_logic_set(index: i32, pointer: *mut TriggerClass) {
    logic_triggers_set(index, pointer)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_logic_clear() {
    logic_triggers_clear()
}

#[no_mangle]
pub extern "C" fn cnc_trigger_logic_count() -> i32 {
    logic_triggers_count()
}

#[no_mangle]
pub extern "C" fn cnc_trigger_logic_id(pointer: *mut TriggerClass) -> i32 {
    logic_triggers_id(pointer)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_map_set(index: i32, pointer: *mut TriggerClass) {
    map_triggers_set(index, pointer)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_map_clear() {
    map_triggers_clear()
}

#[no_mangle]
pub extern "C" fn cnc_trigger_map_count() -> i32 {
    map_triggers_count()
}

#[no_mangle]
pub extern "C" fn cnc_trigger_map_id(pointer: *mut TriggerClass) -> i32 {
    map_triggers_id(pointer)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_house(pointer: *mut HouseClass, field: i32) -> i32 {
    if pointer.is_null() {
        return 0;
    }
    unsafe {
        match field {
            0 => (*pointer).Blockage,
            1 => (*pointer).BorrowedTime as i32,
            _ => 0,
        }
    }
}

#[no_mangle]
pub extern "C" fn cnc_trigger_house_set(pointer: *mut HouseClass, blockage: i32) {
    if pointer.is_null() {
        return;
    }
    unsafe {
        (*pointer).Blockage = blockage;
    }
}

#[no_mangle]
pub extern "C" fn cnc_trigger_house_ptr(index: i32) -> *mut HouseClass {
    house_ptr(index)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_map_cell(cell: i16) -> *mut TriggerClass {
    map_cell_trigger(cell)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_map_cell_set(cell: i16, pointer: *mut TriggerClass) {
    set_map_cell_trigger(cell, pointer)
}

#[no_mangle]
pub extern "C" fn cnc_trigger_map_cells_clear() {
    map_clear()
}

#[no_mangle]
pub extern "C" fn cnc_trigger_detach_calls() -> i32 {
    detach_record().Calls
}

#[no_mangle]
pub extern "C" fn cnc_trigger_detach_target() -> i32 {
    detach_record().LastTarget
}

#[no_mangle]
pub extern "C" fn cnc_trigger_detach_all() -> i32 {
    detach_record().LastAll
}

#[no_mangle]
pub extern "C" fn cnc_trigger_detach_reset() {
    detach_reset()
}

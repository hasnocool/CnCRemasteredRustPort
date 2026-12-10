//! `EventClass` -- `TIBERIANDAWN/EVENT.CPP`, translated.
//!
//! The unit is the ten constructors, the `EventLength`/`EventNames`
//! tables and `Execute`. The shipped file includes `function.h` and
//! `ccdde.h`; the extraction routes both at `event.h`, whose stub
//! (`cpp/extracted/event_td/eventstub.h`) de-virtualises the house, object,
//! map, theme and voice surface the live bodies reach, with the shipped
//! widths: `TARGET` the unsigned short, `CELL` the signed short,
//! `HousesType` the signed char.
//!
//! Layout notes, mirroring the shipped shapes where the translator allows:
//!
//! * `SpecialClass` is packed back to its shipped one-word bitfield by
//!   `tools/patch_event_td_output.py` (the translator widens each bit to a
//!   `u32`); the two reached bits are mask tests on `Bits`.
//! * `EventClass`'s own bitfields (`Frame:27`, `ID:4`, `IsExecuted:1`)
//!   become plain `u32` fields in the translation, so values are not
//!   truncated the way the shipped bitfields truncate them; callers keep
//!   `Frame < 2^27` and `ID < 16`, which the shipped protocol already
//!   guarantees. `operator==` is the shipped whole-object `memcmp` over
//!   each side's own layout.
//! * `CRC` is the Linux host's `unsigned long` (8 bytes), as in the
//!   `trigger_td` stub's widened `long`; the shipped Win32 word is 4.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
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
// side is `cpp/extracted/event_td/eventstub.cpp`; these are the same
// recorders, field for field.
// ---------------------------------------------------------------------------

static mut TIME_CALLS: i32 = 0;
static mut DEBUG_CALLS: i32 = 0;
static mut DEBUG_LAST: [c_char; 256] = [0; 256];
static mut TEXT_STRING_LAST: i32 = 0;
static mut SPEAK_CALLS: i32 = 0;
static mut LAST_VOX: i32 = 0;
static mut STOP_CALLS: i32 = 0;
static mut CALLBACK_CALLS: i32 = 0;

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

/// `GetSystemTimeAsFileTime`: the stub's fixed reading, so the ANIMATION
/// beacon kill time is deterministic on both sides.
pub unsafe fn GetSystemTimeAsFileTime_66(ft: *mut FILETIME) -> i32 {
    TIME_CALLS += 1;
    if !ft.is_null() {
        (*ft).dwLowDateTime = 1_000_000;
        (*ft).dwHighDateTime = 3;
    }
    1
}

/// `CCDebugString`: the recorder.
pub unsafe fn CCDebugString_64(string: *mut c_char) {
    DEBUG_CALLS += 1;
    record_str(
        (*std::ptr::addr_of_mut!(DEBUG_LAST)).as_mut_ptr(),
        256,
        string.cast_const(),
    );
}

/// `Text_String`: returns the shipped warning's shape.
pub unsafe fn Text_String_65(string: i32) -> *const c_char {
    TEXT_STRING_LAST = string;
    c"%s changed game options!".as_ptr()
}

/// `Speak`: the recorder.
pub unsafe fn Speak_68(_voice: VoxType, _house: *mut HouseClass, _coord: u32) {
    SPEAK_CALLS += 1;
    LAST_VOX = _voice as i32;
}

/// `Stop_Speaking`: the recorder.
pub unsafe fn Stop_Speaking_67() {
    STOP_CALLS += 1;
}

/// `Is_Speaking`: the stub never reports speech, so the EXIT loop exits.
pub unsafe fn Is_Speaking_69() -> bool {
    false
}

/// `Call_Back`: the recorder.
pub unsafe fn Call_Back_70() {
    CALLBACK_CALLS += 1;
}

/// Free functions the generated bodies call, re-exported into the module.
pub mod fx {
    pub use super::{
        CCDebugString_64, Call_Back_70, GetSystemTimeAsFileTime_66, Is_Speaking_69, Speak_68,
        Stop_Speaking_67, Text_String_65,
    };
}

// ---------------------------------------------------------------------------
// Safe API and the C ABI the differential harness drives.
// ---------------------------------------------------------------------------

pub const EMPTY: EventClass_EventType = EventClass_EventType_EMPTY;
pub const ALLY: EventClass_EventType = EventClass_EventType_ALLY;
pub const MEGAMISSION: EventClass_EventType = EventClass_EventType_MEGAMISSION;
pub const IDLE: EventClass_EventType = EventClass_EventType_IDLE;
pub const SCATTER: EventClass_EventType = EventClass_EventType_SCATTER;
pub const DESTRUCT: EventClass_EventType = EventClass_EventType_DESTRUCT;
pub const DEPLOY: EventClass_EventType = EventClass_EventType_DEPLOY;
pub const PLACE: EventClass_EventType = EventClass_EventType_PLACE;
pub const OPTIONS: EventClass_EventType = EventClass_EventType_OPTIONS;
pub const GAMESPEED: EventClass_EventType = EventClass_EventType_GAMESPEED;
pub const PRODUCE: EventClass_EventType = EventClass_EventType_PRODUCE;
pub const SUSPEND: EventClass_EventType = EventClass_EventType_SUSPEND;
pub const ABANDON: EventClass_EventType = EventClass_EventType_ABANDON;
pub const PRIMARY: EventClass_EventType = EventClass_EventType_PRIMARY;
pub const SPECIAL_PLACE: EventClass_EventType = EventClass_EventType_SPECIAL_PLACE;
pub const EXIT: EventClass_EventType = EventClass_EventType_EXIT;
pub const ANIMATION: EventClass_EventType = EventClass_EventType_ANIMATION;
pub const REPAIR: EventClass_EventType = EventClass_EventType_REPAIR;
pub const SELL: EventClass_EventType = EventClass_EventType_SELL;
pub const SPECIAL: EventClass_EventType = EventClass_EventType_SPECIAL;
pub const FRAMESYNC: EventClass_EventType = EventClass_EventType_FRAMESYNC;
pub const MESSAGE: EventClass_EventType = EventClass_EventType_MESSAGE;
pub const RESPONSE_TIME: EventClass_EventType = EventClass_EventType_RESPONSE_TIME;
pub const FRAMEINFO: EventClass_EventType = EventClass_EventType_FRAMEINFO;
pub const ARCHIVE: EventClass_EventType = EventClass_EventType_ARCHIVE;
pub const TIMING: EventClass_EventType = EventClass_EventType_TIMING;
pub const PROCESS_TIME: EventClass_EventType = EventClass_EventType_PROCESS_TIME;
pub const LAST_EVENT: EventClass_EventType = EventClass_EventType_LAST_EVENT;

pub const HOUSE_NONE: HousesType = HousesType_HOUSE_NONE;
pub const HOUSE_GOOD: HousesType = HousesType_HOUSE_GOOD;
pub const HOUSE_BAD: HousesType = HousesType_HOUSE_BAD;
pub const HOUSE_COUNT: HousesType = HousesType_HOUSE_COUNT;

pub const SDLG_OPTIONS: SpecialDialogType = SpecialDialogType_SDLG_OPTIONS;
pub const ANIM_BEACON: AnimType = AnimType_ANIM_BEACON;
pub const MISSION_ENTER: MissionType = MissionType_MISSION_ENTER;
pub const MISSION_GUARD_AREA: MissionType = MissionType_MISSION_GUARD_AREA;
pub const MISSION_NONE: MissionType = MissionType_MISSION_NONE;
pub const RADIO_HELLO: i32 = RadioMessageType_RADIO_HELLO as i32;
pub const RADIO_OVER_OUT: i32 = RadioMessageType_RADIO_OVER_OUT as i32;
pub const THEME_NONE: ThemeType = ThemeType_THEME_NONE;
pub const KIND_CELL: KindType = KindType_KIND_CELL;
pub const KIND_TRIGGER: KindType = KindType_KIND_TRIGGER;
pub const TARGET_NONE_C: u16 = 0;

/// Bit positions in `SpecialClass::Bits`, shipped declaration order.
pub const SPECIAL_IS_VISIBLE_TARGET: u32 = 1 << 8;
pub const SPECIAL_IS_FROM_WCHAT: u32 = 1 << 27;

pub fn special_from_bits(bits: u32) -> SpecialClass {
    SpecialClass { Bits: bits }
}

unsafe fn houses() -> *mut HouseHeap {
    std::cell::LazyCell::force_mut(&mut *&raw mut Houses_16)
}
unsafe fn special_global() -> *mut SpecialClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Special_6)
}
unsafe fn messages() -> *mut MessageList {
    std::cell::LazyCell::force_mut(&mut *&raw mut Messages_25)
}
unsafe fn map() -> *mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Map_27)
}
unsafe fn theme() -> *mut ThemeControl {
    std::cell::LazyCell::force_mut(&mut *&raw mut Theme_28)
}
unsafe fn dde() -> *mut DDEServerClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut DDEServer_29)
}
unsafe fn options() -> *mut OptionsClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Options_30)
}
unsafe fn technos() -> *mut [*mut TechnoClass; 64] {
    std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Event_Technos_38)
}
unsafe fn buildings() -> *mut [*mut BuildingClass; 64] {
    std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Event_Buildings_39)
}
unsafe fn objects() -> *mut [*mut ObjectClass; 64] {
    std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Event_Objects_40)
}

pub fn reset_world() {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_3) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4) = std::ptr::null_mut();
        *std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_5) = false;
        *special_global() = SpecialClass::default();
        *std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_7) = 0;
        *houses() = HouseHeap::default();
        *std::cell::LazyCell::force_mut(&mut *&raw mut Created_17) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut LastType_18) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut LastCoord_19) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut LastOwner_20) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut LastVisible_21) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut LastKillTime_22) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut KillCalls_23) = 0;
        *messages() = MessageList::default();
        *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_26) = [0; 6];
        *map() = MapClass::default();
        *theme() = ThemeControl::default();
        *dde() = DDEServerClass::default();
        *options() = OptionsClass::default();
        *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame1_32) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame2_33) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_34) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_35) = 0;
        *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_36) = [0; 6];
        *std::cell::LazyCell::force_mut(&mut *&raw mut TheirProcessTime_37) = [0; 5];
        *technos() = [std::ptr::null_mut(); 64];
        *buildings() = [std::ptr::null_mut(); 64];
        *objects() = [std::ptr::null_mut(); 64];
        TIME_CALLS = 0;
        DEBUG_CALLS = 0;
        DEBUG_LAST = [0; 256];
        TEXT_STRING_LAST = 0;
        SPEAK_CALLS = 0;
        LAST_VOX = 0;
        STOP_CALLS = 0;
        CALLBACK_CALLS = 0;
    }
}

pub fn set_frame(value: i32) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_3) = value }
}
pub fn frame() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut Frame_3) }
}
pub fn set_game_active(value: bool) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_5) = value }
}
pub fn game_active() -> bool {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut GameActive_5) }
}

/// Point `PlayerPtr` at house slot `index` (the constructors stamp
/// `Houses.ID(PlayerPtr)`), marking the slot's `Index` and growing the
/// heap's active count past it.
pub fn set_player_house(index: i32) -> *mut HouseClass {
    unsafe {
        let heap = houses();
        let slot = &mut (*heap).Slots[index as usize];
        *slot = HouseClass::default();
        (*slot).Index = index;
        if (*heap).ActiveCount <= index {
            (*heap).ActiveCount = index + 1;
        }
        *std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_4) = slot;
        slot
    }
}

pub fn house_ptr(index: i32) -> *mut HouseClass {
    unsafe { HouseHeap::Raw_Ptr_3(houses(), index) }
}

fn alloc_event() -> *mut EventClass {
    Box::into_raw(Box::new(unsafe { std::mem::zeroed::<EventClass>() }))
}

/// `EventClass(void) {Type = EMPTY;}` -- the shipped inline default.
pub fn new_default() -> *mut EventClass {
    let p = alloc_event();
    unsafe { EventClass::construct_default(p) };
    p
}
/// `EventClass(SpecialClass data)`.
pub fn new_special(data: SpecialClass) -> *mut EventClass {
    let p = alloc_event();
    unsafe { EventClass::construct_1(p, data) };
    p
}
/// `EventClass(EventType type)`.
pub fn new_type(type_: EventClass_EventType) -> *mut EventClass {
    let p = alloc_event();
    unsafe { EventClass::construct_2(p, type_) };
    p
}
/// `EventClass(EventType type, TARGET target)`.
pub fn new_target(type_: EventClass_EventType, target: u16) -> *mut EventClass {
    let p = alloc_event();
    unsafe { EventClass::construct_3(p, type_, target) };
    p
}
/// `EventClass(EventType type, int val)`.
pub fn new_general(type_: EventClass_EventType, val: i32) -> *mut EventClass {
    let p = alloc_event();
    unsafe { EventClass::construct_4(p, type_, val) };
    p
}
/// `EventClass(EventType type, TARGET src, TARGET dest)`.
pub fn new_navcom(type_: EventClass_EventType, src: u16, dest: u16) -> *mut EventClass {
    let p = alloc_event();
    unsafe { EventClass::construct_5(p, type_, src, dest) };
    p
}
/// `EventClass(TARGET src, MissionType mission, TARGET target, TARGET destination)`.
pub fn new_megamission(
    src: u16,
    mission: MissionType,
    target: u16,
    destination: u16,
) -> *mut EventClass {
    let p = alloc_event();
    unsafe { EventClass::construct_6(p, src, mission, target, destination) };
    p
}
/// `EventClass(EventType type, RTTIType object, int id)`.
pub fn new_specific(type_: EventClass_EventType, object: RTTIType, id: i32) -> *mut EventClass {
    let p = alloc_event();
    unsafe { EventClass::construct_7(p, type_, object, id) };
    p
}
/// `EventClass(EventType type, RTTIType object, CELL cell)`.
pub fn new_place(type_: EventClass_EventType, object: RTTIType, cell: i16) -> *mut EventClass {
    let p = alloc_event();
    unsafe { EventClass::construct_8(p, type_, object, cell) };
    p
}
/// `EventClass(EventType type, int id, CELL cell)`.
pub fn new_special_place(type_: EventClass_EventType, id: i32, cell: i16) -> *mut EventClass {
    let p = alloc_event();
    unsafe { EventClass::construct_9(p, type_, id, cell) };
    p
}
/// `EventClass(AnimType anim, HousesType owner, COORDINATE coord, int visible)`.
pub fn new_anim(anim: AnimType, owner: HousesType, coord: u32, visible: i32) -> *mut EventClass {
    let p = alloc_event();
    unsafe { EventClass::construct_10(p, anim, owner, coord, visible) };
    p
}

pub fn destroy_event(pointer: *mut EventClass) {
    if !pointer.is_null() {
        unsafe { drop(Box::from_raw(pointer)) };
    }
}

pub unsafe fn execute(pointer: *mut EventClass) {
    EventClass::Execute(pointer);
}

pub unsafe fn events_equal(a: *mut EventClass, b: *mut EventClass) -> bool {
    EventClass::operator_eq(a, b) != 0
}

pub fn event_length(index: usize) -> u8 {
    unsafe { EventLength_46_get()[index] }
}
pub fn event_name(index: usize) -> *const c_char {
    unsafe { EventNames_47_get()[index] }
}
pub fn event_size() -> usize {
    std::mem::size_of::<EventClass>()
}

// -- fixture constructors ----------------------------------------------------

pub fn techno_new() -> *mut TechnoClass {
    let p = Box::into_raw(Box::new(TechnoClass::default()));
    // Mirror the C++ stub constructor's non-zero initialisers (the
    // generated `Default` is a plain zeroing).
    unsafe { (*p).LastMission = MissionType_MISSION_NONE as i32 };
    p
}
pub fn building_new() -> *mut BuildingClass {
    let p = Box::into_raw(Box::new(BuildingClass::default()));
    unsafe {
        (*p).Rtti = RTTIType_RTTI_BUILDING;
        (*p).Type = StructType_STRUCT_NONE;
        (*p).LastClickedBy = HousesType_HOUSE_NONE;
    }
    p
}
pub fn object_new() -> *mut ObjectClass {
    let p = Box::into_raw(Box::new(ObjectClass::default()));
    unsafe { (*p).LastClickedBy = HousesType_HOUSE_NONE };
    p
}
pub fn team_new() -> *mut TeamClass {
    Box::into_raw(Box::new(TeamClass::default()))
}

pub fn register_techno(id: i32, pointer: *mut TechnoClass) {
    unsafe { (*technos())[id as usize] = pointer };
}
pub fn register_building(id: i32, pointer: *mut BuildingClass) {
    unsafe { (*buildings())[id as usize] = pointer };
}
pub fn register_object(id: i32, pointer: *mut ObjectClass) {
    unsafe { (*objects())[id as usize] = pointer };
}

// -- C ABI -------------------------------------------------------------------
// Event fields: 0 Type, 1 Frame, 2 ID, 3 IsExecuted, 4 MPlayerID.
// House fields: 0 RemapColor, 1 Index, 2 AllyMask, 3 Resigned,
//   4 MakeAllyCalls, 5 LastMakeAlly, 6 MakeEnemyCalls, 7 LastMakeEnemy,
//   8 FlagDieCalls, 9 SellWallCalls, 10 LastSellCell, 11 PlaceObjectCalls,
//   12 LastPlaceType, 13 LastPlaceCell, 14 BeginProdCalls, 15 LastBeginType,
//   16 LastBeginId, 17 SuspendCalls, 18 LastSuspendType, 19 AbandonCalls,
//   20 LastAbandonType, 21 PlaceBlastCalls, 22 LastBlastId, 23 LastBlastCell.

#[no_mangle]
pub extern "C" fn cnc_event_td_reset_world() {
    reset_world();
}
#[no_mangle]
pub extern "C" fn cnc_event_td_new_default() -> *mut EventClass {
    new_default()
}
#[no_mangle]
pub extern "C" fn cnc_event_td_new_special(bits: u32) -> *mut EventClass {
    new_special(special_from_bits(bits))
}
#[no_mangle]
pub extern "C" fn cnc_event_td_new_type(type_: i32) -> *mut EventClass {
    new_type(type_ as EventClass_EventType)
}
#[no_mangle]
pub extern "C" fn cnc_event_td_new_target(type_: i32, target: u16) -> *mut EventClass {
    new_target(type_ as EventClass_EventType, target)
}
#[no_mangle]
pub extern "C" fn cnc_event_td_new_general(type_: i32, val: i32) -> *mut EventClass {
    new_general(type_ as EventClass_EventType, val)
}
#[no_mangle]
pub extern "C" fn cnc_event_td_new_navcom(type_: i32, src: u16, dest: u16) -> *mut EventClass {
    new_navcom(type_ as EventClass_EventType, src, dest)
}
#[no_mangle]
pub extern "C" fn cnc_event_td_new_megamission(
    src: u16,
    mission: i32,
    target: u16,
    destination: u16,
) -> *mut EventClass {
    new_megamission(src, mission as MissionType, target, destination)
}
#[no_mangle]
pub extern "C" fn cnc_event_td_new_specific(type_: i32, object: i32, id: i32) -> *mut EventClass {
    new_specific(type_ as EventClass_EventType, object as RTTIType, id)
}
#[no_mangle]
pub extern "C" fn cnc_event_td_new_place(type_: i32, object: i32, cell: i16) -> *mut EventClass {
    new_place(type_ as EventClass_EventType, object as RTTIType, cell)
}
#[no_mangle]
pub extern "C" fn cnc_event_td_new_special_place(
    type_: i32,
    id: i32,
    cell: i16,
) -> *mut EventClass {
    new_special_place(type_ as EventClass_EventType, id, cell)
}
#[no_mangle]
pub extern "C" fn cnc_event_td_new_anim(
    anim: i32,
    owner: i32,
    coord: u32,
    visible: i32,
) -> *mut EventClass {
    new_anim(anim as AnimType, owner as HousesType, coord, visible)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_destroy(pointer: *mut EventClass) {
    destroy_event(pointer);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_execute(pointer: *mut EventClass) {
    execute(pointer);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_eq(a: *mut EventClass, b: *mut EventClass) -> i32 {
    events_equal(a, b) as i32
}
#[no_mangle]
pub extern "C" fn cnc_event_td_event_length(index: i32) -> i32 {
    event_length(index as usize) as i32
}
#[no_mangle]
pub extern "C" fn cnc_event_td_event_name(index: i32) -> *const c_char {
    event_name(index as usize)
}
#[no_mangle]
pub extern "C" fn cnc_event_td_event_size() -> i32 {
    event_size() as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_get(pointer: *const EventClass, field: i32) -> i64 {
    if pointer.is_null() {
        return 0;
    }
    match field {
        0 => (*pointer).Type as i64,
        1 => (*pointer).Frame as i64,
        2 => (*pointer).ID as i64,
        3 => (*pointer).IsExecuted as i64,
        4 => (*pointer).MPlayerID as i64,
        _ => 0,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_set(pointer: *mut EventClass, field: i32, value: i64) {
    if pointer.is_null() {
        return;
    }
    match field {
        0 => (*pointer).Type = value as EventClass_EventType,
        1 => (*pointer).Frame = value as u32,
        2 => (*pointer).ID = value as u32,
        3 => (*pointer).IsExecuted = value as u32,
        4 => (*pointer).MPlayerID = value as u8,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_general(pointer: *const EventClass) -> i32 {
    (*pointer).Data.General.Value
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_target(pointer: *const EventClass) -> i32 {
    (*pointer).Data.Target.Whom as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_options_bits(pointer: *const EventClass) -> u32 {
    (*pointer).Data.Options.Data.Bits
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_specific_type(pointer: *const EventClass) -> i32 {
    (*pointer).Data.Specific.Type as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_specific_id(pointer: *const EventClass) -> i32 {
    (*pointer).Data.Specific.ID
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_place_type(pointer: *const EventClass) -> i32 {
    (*pointer).Data.Place.Type as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_place_cell(pointer: *const EventClass) -> i32 {
    (*pointer).Data.Place.Cell as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_special_id(pointer: *const EventClass) -> i32 {
    (*pointer).Data.Special.ID
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_special_cell(pointer: *const EventClass) -> i32 {
    (*pointer).Data.Special.Cell as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_anim_what(pointer: *const EventClass) -> i32 {
    (*pointer).Data.Anim.What as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_anim_owner(pointer: *const EventClass) -> i32 {
    (*pointer).Data.Anim.Owner as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_anim_where(pointer: *const EventClass) -> u32 {
    (*pointer).Data.Anim.Where
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_anim_visible(pointer: *const EventClass) -> i32 {
    (*pointer).Data.Anim.Visible
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_mega_whom(pointer: *const EventClass) -> i32 {
    (*pointer).Data.MegaMission.Whom as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_mega_mission(pointer: *const EventClass) -> i32 {
    (*pointer).Data.MegaMission.Mission as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_mega_target(pointer: *const EventClass) -> i32 {
    (*pointer).Data.MegaMission.Target as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_mega_destination(pointer: *const EventClass) -> i32 {
    (*pointer).Data.MegaMission.Destination as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_navcom_whom(pointer: *const EventClass) -> i32 {
    (*pointer).Data.NavCom.Whom as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_navcom_where(pointer: *const EventClass) -> i32 {
    (*pointer).Data.NavCom.Where as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_timing_desired(pointer: *const EventClass) -> i32 {
    (*pointer).Data.Timing.DesiredFrameRate as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_timing_max_ahead(pointer: *const EventClass) -> i32 {
    (*pointer).Data.Timing.MaxAhead as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_process_time(pointer: *const EventClass) -> i32 {
    (*pointer).Data.ProcessTime.AverageTicks as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_data_frameinfo_delay(pointer: *const EventClass) -> i32 {
    (*pointer).Data.FrameInfo.Delay as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_set_data_general(pointer: *mut EventClass, value: i32) {
    (*pointer).Data.General.Value = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_set_data_target(pointer: *mut EventClass, value: u16) {
    (*pointer).Data.Target.Whom = value;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_set_data_navcom(
    pointer: *mut EventClass,
    whom: u16,
    where_: u16,
) {
    (*pointer).Data.NavCom.Whom = whom;
    (*pointer).Data.NavCom.Where = where_;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_set_data_frameinfo_delay(
    pointer: *mut EventClass,
    value: i32,
) {
    (*pointer).Data.FrameInfo.Delay = value as u8;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_set_data_timing(
    pointer: *mut EventClass,
    desired: i32,
    max_ahead: i32,
) {
    (*pointer).Data.Timing.DesiredFrameRate = desired as u16;
    (*pointer).Data.Timing.MaxAhead = max_ahead as u16;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_set_data_process_time(pointer: *mut EventClass, value: i32) {
    (*pointer).Data.ProcessTime.AverageTicks = value as u16;
}

#[no_mangle]
pub extern "C" fn cnc_event_td_frame_set(value: i32) {
    set_frame(value);
}
#[no_mangle]
pub extern "C" fn cnc_event_td_frame_get() -> i32 {
    frame()
}
#[no_mangle]
pub extern "C" fn cnc_event_td_player_house(index: i32) -> *mut HouseClass {
    set_player_house(index)
}
#[no_mangle]
pub extern "C" fn cnc_event_td_house_ptr(index: i32) -> *mut HouseClass {
    house_ptr(index)
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_house_get(pointer: *const HouseClass, field: i32) -> i32 {
    match field {
        0 => (*pointer).RemapColor,
        1 => (*pointer).Index,
        2 => (*pointer).AllyMask,
        3 => (*pointer).Resigned as i32,
        4 => (*pointer).MakeAllyCalls,
        5 => (*pointer).LastMakeAlly,
        6 => (*pointer).MakeEnemyCalls,
        7 => (*pointer).LastMakeEnemy,
        8 => (*pointer).FlagDieCalls,
        9 => (*pointer).SellWallCalls,
        10 => (*pointer).LastSellCell,
        11 => (*pointer).PlaceObjectCalls,
        12 => (*pointer).LastPlaceType,
        13 => (*pointer).LastPlaceCell,
        14 => (*pointer).BeginProdCalls,
        15 => (*pointer).LastBeginType,
        16 => (*pointer).LastBeginId,
        17 => (*pointer).SuspendCalls,
        18 => (*pointer).LastSuspendType,
        19 => (*pointer).AbandonCalls,
        20 => (*pointer).LastAbandonType,
        21 => (*pointer).PlaceBlastCalls,
        22 => (*pointer).LastBlastId,
        23 => (*pointer).LastBlastCell,
        _ => 0,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_house_set(pointer: *mut HouseClass, field: i32, value: i32) {
    match field {
        0 => (*pointer).RemapColor = value,
        1 => (*pointer).Index = value,
        2 => (*pointer).AllyMask = value,
        3 => (*pointer).Resigned = value as u32,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_house_set_name(
    pointer: *mut HouseClass,
    name: *const c_char,
) {
    record_str((*pointer).Name.as_mut_ptr(), 32, name);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_house_name(pointer: *const HouseClass) -> *const c_char {
    (*pointer).Name.as_ptr()
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_house_is_ally_house(
    pointer: *const HouseClass,
    other: *const HouseClass,
) -> i32 {
    HouseClass::Is_Ally_2(pointer, other) as i32
}

#[no_mangle]
pub extern "C" fn cnc_event_td_techno_new() -> *mut TechnoClass {
    techno_new()
}
#[no_mangle]
pub extern "C" fn cnc_event_td_building_new() -> *mut BuildingClass {
    building_new()
}
#[no_mangle]
pub extern "C" fn cnc_event_td_object_new() -> *mut ObjectClass {
    object_new()
}
#[no_mangle]
pub extern "C" fn cnc_event_td_team_new() -> *mut TeamClass {
    team_new()
}
#[no_mangle]
pub extern "C" fn cnc_event_td_register_techno(id: i32, pointer: *mut TechnoClass) {
    register_techno(id, pointer);
}
#[no_mangle]
pub extern "C" fn cnc_event_td_register_building(id: i32, pointer: *mut BuildingClass) {
    register_building(id, pointer);
}
#[no_mangle]
pub extern "C" fn cnc_event_td_register_object(id: i32, pointer: *mut ObjectClass) {
    register_object(id, pointer);
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_techno_set(
    pointer: *mut TechnoClass,
    field: i32,
    value: i64,
) {
    match field {
        0 => (*pointer).Rtti = value as RTTIType,
        1 => (*pointer).IsActive = value as u32,
        2 => (*pointer).IsInLimbo = value as u32,
        3 => (*pointer).IsTethered = value as u32,
        4 => (*pointer).ArchiveTarget = value as u16,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_techno_get(pointer: *const TechnoClass, field: i32) -> i64 {
    match field {
        0 => (*pointer).Rtti as i64,
        1 => (*pointer).IsActive as i64,
        2 => (*pointer).IsInLimbo as i64,
        3 => (*pointer).IsTethered as i64,
        4 => (*pointer).ArchiveTarget as i64,
        5 => (*pointer).RepairCalls as i64,
        6 => (*pointer).SellBackCalls as i64,
        7 => (*pointer).AssignMissionCalls as i64,
        8 => (*pointer).LastMission as i64,
        9 => (*pointer).AssignTargetCalls as i64,
        10 => (*pointer).LastTarget as i64,
        11 => (*pointer).AssignDestinationCalls as i64,
        12 => (*pointer).LastDestination as i64,
        13 => (*pointer).EnterIdleCalls as i64,
        14 => (*pointer).ScatterCalls as i64,
        15 => (*pointer).LastScatterSource as i64,
        16 => (*pointer).LastScatterForced as i64,
        17 => (*pointer).TransmitCalls as i64,
        18 => (*pointer).LastRadio as i64,
        _ => 0,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_techno_set_house(
    pointer: *mut TechnoClass,
    house: *mut HouseClass,
) {
    (*pointer).House = house;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_techno_house(pointer: *const TechnoClass) -> *mut HouseClass {
    (*pointer).House
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_techno_transmit_target(pointer: *const TechnoClass) -> usize {
    (*pointer).LastRadioTarget as usize
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_techno_as_foot(pointer: *mut TechnoClass) -> *mut FootClass {
    pointer as *mut FootClass
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_foot_set_team(pointer: *mut FootClass, team: *mut TeamClass) {
    (*pointer).Team = team;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_team_removed(pointer: *const TeamClass) -> i32 {
    (*pointer).Removed
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_building_set(
    pointer: *mut BuildingClass,
    field: i32,
    value: i64,
) {
    match field {
        0 => (*pointer).Rtti = value as RTTIType,
        1 => (*pointer).IsActive = value as u32,
        2 => (*pointer).Type = value as StructType,
        _ => {}
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_building_get(
    pointer: *const BuildingClass,
    field: i32,
) -> i64 {
    match field {
        0 => (*pointer).Rtti as i64,
        1 => (*pointer).IsActive as i64,
        2 => (*pointer).Type as i64,
        3 => (*pointer).ToggleCalls as i64,
        _ => 0,
    }
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_object_set_rtti(pointer: *mut ObjectClass, value: i32) {
    (*pointer).Rtti = value as RTTIType;
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_object_clicked_calls(pointer: *const ObjectClass) -> i32 {
    (*pointer).ClickedCalls
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_object_last_clicked_by(pointer: *const ObjectClass) -> i32 {
    (*pointer).LastClickedBy as i32
}
#[no_mangle]
pub unsafe extern "C" fn cnc_event_td_building_as_object(
    pointer: *mut BuildingClass,
) -> *mut ObjectClass {
    pointer as *mut ObjectClass
}

#[no_mangle]
pub extern "C" fn cnc_event_td_special_bits() -> u32 {
    unsafe { (*special_global()).Bits }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_special_set_bits(bits: u32) {
    unsafe { (*special_global()).Bits = bits };
}
#[no_mangle]
pub extern "C" fn cnc_event_td_game_active_set(value: i32) {
    set_game_active(value != 0);
}
#[no_mangle]
pub extern "C" fn cnc_event_td_game_active_get() -> i32 {
    game_active() as i32
}
#[no_mangle]
pub extern "C" fn cnc_event_td_special_dialog_get() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut SpecialDialog_7) as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_options_game_speed_get() -> u32 {
    unsafe { (*options()).GameSpeed }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_options_game_speed_set(value: u32) {
    unsafe { (*options()).GameSpeed = value };
}
#[no_mangle]
pub extern "C" fn cnc_event_td_mplayer_max_ahead_get() -> u32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31) }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_mplayer_max_ahead_set(value: u32) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerMaxAhead_31) = value };
}
#[no_mangle]
pub extern "C" fn cnc_event_td_new_max_ahead1_get() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame1_32) }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_new_max_ahead2_get() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut NewMaxAheadFrame2_33) }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_desired_frame_rate_get() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut DesiredFrameRate_34) }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_mplayer_count_set(value: i32) {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerCount_35) = value };
}
#[no_mangle]
pub extern "C" fn cnc_event_td_mplayer_id_set(index: i32, value: i32) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerID_36))[index as usize] =
            value as u8;
    }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_their_process_time(index: i32) -> i32 {
    unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut TheirProcessTime_37))[index as usize] }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_mplayer_color_set(index: i32, value: i32) {
    unsafe {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut MPlayerTColors_26))[index as usize] = value;
    }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_dde_heartbeat_set(value: i32) {
    unsafe { (*dde()).Heartbeat = value };
}
#[no_mangle]
pub extern "C" fn cnc_event_td_messages_calls() -> i32 {
    unsafe { (*messages()).Calls }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_messages_last_color() -> i32 {
    unsafe { (*messages()).LastColor }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_messages_last_style() -> i32 {
    unsafe { (*messages()).LastStyle }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_messages_last_timeout() -> i32 {
    unsafe { (*messages()).LastTimeout }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_messages_last_text() -> *const c_char {
    unsafe { (*messages()).LastText.as_ptr() }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_map_redraw_calls() -> i32 {
    unsafe { (*map()).RedrawCalls }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_map_last_redraw() -> i32 {
    unsafe { (*map()).LastRedraw }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_theme_queue_calls() -> i32 {
    unsafe { (*theme()).QueueCalls }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_theme_last_song() -> i32 {
    unsafe { (*theme()).LastSong as i32 }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_debug_calls() -> i32 {
    unsafe { DEBUG_CALLS }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_debug_last() -> *const c_char {
    unsafe { (*std::ptr::addr_of_mut!(DEBUG_LAST)).as_ptr() }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_text_string_last() -> i32 {
    unsafe { TEXT_STRING_LAST }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_speak_calls() -> i32 {
    unsafe { SPEAK_CALLS }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_last_vox() -> i32 {
    unsafe { LAST_VOX }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_stop_calls() -> i32 {
    unsafe { STOP_CALLS }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_callback_calls() -> i32 {
    unsafe { CALLBACK_CALLS }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_time_calls() -> i32 {
    unsafe { TIME_CALLS }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_anim_created() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut Created_17) }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_anim_last_type() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut LastType_18) }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_anim_last_coord() -> u32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut LastCoord_19) }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_anim_last_owner() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut LastOwner_20) }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_anim_last_visible() -> u32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut LastVisible_21) }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_anim_kill_calls() -> i32 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut KillCalls_23) }
}
#[no_mangle]
pub extern "C" fn cnc_event_td_anim_last_kill_time() -> u64 {
    unsafe { *std::cell::LazyCell::force_mut(&mut *&raw mut LastKillTime_22) }
}

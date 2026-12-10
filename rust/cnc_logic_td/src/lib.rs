//! `LogicClass` from `TIBERIANDAWN/LOGIC.CPP` / `LOGIC.H` -- the Tiberian Dawn
//! game-logic dispatcher.
//!
//! `LOGIC.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **84 own live lines**, and its live
//! bodies are `LogicClass::AI` (crate regeneration, team AI, object AI, the
//! second house-scan pass, map logic, factory AI and house AI dispatch) and
//! `LogicClass::Clear_Recently_Created_Bits`. `Debug_Dump` is inside
//! `#ifdef CHEAT_KEYS`, which this build never defines, so it has no own live
//! line.
//!
//! The module's only base is `LayerClass : DynamicVectorClass<ObjectClass *>`
//! (`LAYER.H:45-55`); the unit reaches `Count` and `operator[]` from it. The
//! closure is de-virtualised in `logicstub.h`: the four concrete object
//! subclasses share the flattened `ObjectClass` surface (`IsLocked`,
//! `IsDiscoveredByPlayer`, `IsInLimbo`, `IsRecentlyCreated`, `House`,
//! `Class->Type`), and `HouseClass` carries the eight scan words and the
//! `IsActive`/`IsHuman` flags. The external calls are recorders here so the
//! differential harness observes the shipped operation order without a game.
//!
//! The shipped values are the Tiberian Dawn ones: `GAME_NORMAL` 0;
//! `HOUSE_GOOD` 0, `HOUSE_NEUTRAL` 2, `HOUSE_JP` 3, `HOUSE_MULTI1` 4,
//! `HOUSE_COUNT` 10; `TICKS_PER_SECOND` 15 and `TICKS_PER_MINUTE` 15 * 60.
//! `Recalc_Attributes` is behind `#ifdef USE_RA_AI` and is not in the closure.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]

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
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{
    DynamicVectorClass_ObjectClass_ptr_, FactoryClass, HouseClass, LogicClass, MapClass,
    ObjectClass, ObjectTypeClass, TCountDownTimerClass, TFixedIHeapClass_FactoryClass_,
    TFixedIHeapClass_TeamClass_, TeamClass, UnitClass,
};

/// `DEFINES.H:2503-2510`'s `GameEnum`, at the shipped `GAME_NORMAL`.
pub const GAME_NORMAL: i32 = 0;

/// `DEFINES.H:658-669`'s `HousesType`, the values the unit spells.
pub const HOUSE_GOOD: i32 = 0;
pub const HOUSE_BAD: i32 = 1;
pub const HOUSE_NEUTRAL: i32 = 2;
pub const HOUSE_JP: i32 = 3;
pub const HOUSE_MULTI1: i32 = 4;
pub const HOUSE_MULTI6: i32 = 9;
pub const HOUSE_COUNT: i32 = 10;
pub const HOUSE_FIRST: i32 = 0;

/// `DEFINES.H:2146-2147`.
pub const TICKS_PER_SECOND: i32 = 15;
pub const TICKS_PER_MINUTE: i32 = 15 * 60;

/// What the closure was asked to do. The layout is identical to the C++
/// recorder in `cpp/extracted/logic_td/logicstub.cpp`; the harness compares
/// them field by field.
#[repr(C)]
#[derive(Copy, Clone)]
#[allow(non_snake_case)]
pub struct LogicRecord {
    pub TeamAICalls: i32,
    pub TeamAI: [i32; 16],

    pub ObjectAICalls: i32,
    pub ObjectAI: [i32; 32],

    pub CrateCalls: i32,
    pub MapLogicCalls: i32,

    pub FactoryAICalls: i32,
    pub FactoryAI: [i32; 16],

    pub HouseAICalls: i32,
    pub HouseAI: [i32; 16],

    pub RandomCalls: i32,
    pub RandomLow: [i32; 8],
    pub RandomHigh: [i32; 8],

    pub EventCalls: i32,
    pub Event: [i32; 64],
}

impl Default for LogicRecord {
    fn default() -> Self {
        LogicRecord {
            TeamAICalls: 0,
            TeamAI: [0; 16],
            ObjectAICalls: 0,
            ObjectAI: [0; 32],
            CrateCalls: 0,
            MapLogicCalls: 0,
            FactoryAICalls: 0,
            FactoryAI: [0; 16],
            HouseAICalls: 0,
            HouseAI: [0; 16],
            RandomCalls: 0,
            RandomLow: [0; 8],
            RandomHigh: [0; 8],
            EventCalls: 0,
            Event: [0; 64],
        }
    }
}

static mut RECORD: LogicRecord = LogicRecord {
    TeamAICalls: 0,
    TeamAI: [0; 16],
    ObjectAICalls: 0,
    ObjectAI: [0; 32],
    CrateCalls: 0,
    MapLogicCalls: 0,
    FactoryAICalls: 0,
    FactoryAI: [0; 16],
    HouseAICalls: 0,
    HouseAI: [0; 16],
    RandomCalls: 0,
    RandomLow: [0; 8],
    RandomHigh: [0; 8],
    EventCalls: 0,
    Event: [0; 64],
};

const EMPTY_OBJECT: ObjectClass = ObjectClass {
    IsLocked: 0,
    IsDiscoveredByPlayer: 0,
    IsInLimbo: 0,
    IsRecentlyCreated: 0,
    House: std::ptr::null_mut(),
    Class: std::ptr::null(),
    FixtureId: -1,
};

const EMPTY_HOUSE: HouseClass = HouseClass {
    IsActive: 0,
    IsHuman: 0,
    NewUScan: 0,
    NewActiveUScan: 0,
    NewIScan: 0,
    NewActiveIScan: 0,
    NewAScan: 0,
    NewActiveAScan: 0,
    NewBScan: 0,
    NewActiveBScan: 0,
    FixtureId: -1,
};

const EMPTY_TYPE: ObjectTypeClass = ObjectTypeClass { Type: 0 };

/* Fixture storage, bounded the way the shipped heaps are bounded at 64. */
static mut OBJECTS: [ObjectClass; 128] = [EMPTY_OBJECT; 128];
static mut OBJECT_CURSOR: usize = 0;
static mut TYPES: [ObjectTypeClass; 16] = [EMPTY_TYPE; 16];
static mut HOUSES: [HouseClass; HOUSE_COUNT as usize] = [EMPTY_HOUSE; HOUSE_COUNT as usize];
static mut HOUSE_PRESENT: [bool; HOUSE_COUNT as usize] = [false; HOUSE_COUNT as usize];
static mut FIXTURE_RANDOM: i32 = 0;
static mut ACTIVE_LOGIC: *mut LogicClass = std::ptr::null_mut();
static mut REMOVE_ON_AI: i32 = -1;

unsafe fn game_mut() -> &'static mut u8 {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::GameToPlay_3))
}

unsafe fn crate_maker_mut() -> &'static mut bool {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::CrateMaker_4))
}

unsafe fn frame_mut() -> &'static mut i64 {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Frame_0))
}

unsafe fn timer_mut() -> &'static mut TCountDownTimerClass {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::CrateTimer_6))
}

unsafe fn map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Map_5))
}

unsafe fn units_mut() -> &'static mut generated::TFixedIHeapClass_UnitClass_ {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Units_7))
}

unsafe fn infantry_mut() -> &'static mut generated::TFixedIHeapClass_InfantryClass_ {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Infantry_8))
}

unsafe fn aircraft_mut() -> &'static mut generated::TFixedIHeapClass_AircraftClass_ {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Aircraft_9))
}

unsafe fn buildings_mut() -> &'static mut generated::TFixedIHeapClass_BuildingClass_ {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Buildings_10))
}

unsafe fn teams_mut() -> &'static mut TFixedIHeapClass_TeamClass_ {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Teams_11))
}

unsafe fn factories_mut() -> &'static mut TFixedIHeapClass_FactoryClass_ {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Factories_12))
}

/// One recorded AI dispatch: the object's fixture id, in call order.
pub fn record() -> *const LogicRecord {
    &raw const RECORD
}

/// Reset every fixture input and the recorder.
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn reset_fixture() {
    RECORD = LogicRecord::default();
    *game_mut() = 0;
    *crate_maker_mut() = false;
    *frame_mut() = 0;
    *timer_mut() = TCountDownTimerClass {
        Started: 0,
        DelayTime: 0,
    };
    *map_mut() = MapClass {};
    FIXTURE_RANDOM = 0;
    ACTIVE_LOGIC = std::ptr::null_mut();
    REMOVE_ON_AI = -1;
    OBJECT_CURSOR = 0;
    for slot in (*std::ptr::addr_of_mut!(OBJECTS)).iter_mut() {
        *slot = EMPTY_OBJECT;
    }
    for slot in (*std::ptr::addr_of_mut!(TYPES)).iter_mut() {
        *slot = EMPTY_TYPE;
    }
    for index in 0..HOUSE_COUNT as usize {
        HOUSES[index] = EMPTY_HOUSE;
        HOUSE_PRESENT[index] = false;
    }
    units_mut().ActiveCount = 0;
    infantry_mut().ActiveCount = 0;
    aircraft_mut().ActiveCount = 0;
    buildings_mut().ActiveCount = 0;
    teams_mut().ActiveCount = 0;
    factories_mut().ActiveCount = 0;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_game(game: i32) {
    *game_mut() = game as u8;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_crate_maker(on: bool) {
    *crate_maker_mut() = on;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_frame(frame: i64) {
    *frame_mut() = frame;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_crate_timer(delay: i64) {
    let timer = timer_mut();
    timer.Started = *frame_mut();
    timer.DelayTime = delay;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_random(value: i32) {
    FIXTURE_RANDOM = value;
}

/// The fixture's stand-in for the game's destructor: the object with this id
/// removes itself from the active layer during its own `AI`, which is the only
/// way the shipped `count_diff < 0` correction is observable.
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_remove_on_ai(id: i32) {
    REMOVE_ON_AI = id;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_house(house: i32, present: bool, active: bool, human: bool) {
    if !(0..HOUSE_COUNT).contains(&house) {
        return;
    }
    let index = house as usize;
    HOUSE_PRESENT[index] = present;
    HOUSES[index] = EMPTY_HOUSE;
    HOUSES[index].FixtureId = house;
    HOUSES[index].IsActive = active as u32;
    HOUSES[index].IsHuman = human as u32;
}

/// The `ObjectClass` closure for one fixture object.
unsafe fn make_object(
    id: i32,
    locked: bool,
    discovered: bool,
    limbo: bool,
    house: i32,
    type_index: i32,
) -> *mut ObjectClass {
    let index = OBJECT_CURSOR;
    OBJECT_CURSOR += 1;
    let object = &mut OBJECTS[index];
    *object = EMPTY_OBJECT;
    object.FixtureId = id;
    object.IsLocked = locked as u32;
    object.IsDiscoveredByPlayer = discovered as u32;
    object.IsInLimbo = limbo as u32;
    if house >= 0 {
        object.House = fx_as_pointer(house as i8);
    }
    if type_index >= 0 && (type_index as usize) < (*std::ptr::addr_of_mut!(TYPES)).len() {
        TYPES[type_index as usize].Type = type_index;
        object.Class = &TYPES[type_index as usize] as *const ObjectTypeClass;
    }
    object
}

unsafe fn push_generic<T>(items: &mut [*mut T; 64], count: &mut i32, object: *mut ObjectClass) {
    if (*count as usize) < items.len() {
        items[*count as usize] = object as *mut T;
    }
    *count += 1;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn add_unit(
    id: i32,
    locked: bool,
    discovered: bool,
    limbo: bool,
    house: i32,
    type_index: i32,
) {
    let object = make_object(id, locked, discovered, limbo, house, type_index);
    let list = units_mut();
    push_generic(&mut list.Items, &mut list.ActiveCount, object);
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn add_infantry(
    id: i32,
    locked: bool,
    discovered: bool,
    limbo: bool,
    house: i32,
    type_index: i32,
) {
    let object = make_object(id, locked, discovered, limbo, house, type_index);
    let list = infantry_mut();
    push_generic(&mut list.Items, &mut list.ActiveCount, object);
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn add_aircraft(
    id: i32,
    locked: bool,
    discovered: bool,
    limbo: bool,
    house: i32,
    type_index: i32,
) {
    let object = make_object(id, locked, discovered, limbo, house, type_index);
    let list = aircraft_mut();
    push_generic(&mut list.Items, &mut list.ActiveCount, object);
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn add_building(
    id: i32,
    locked: bool,
    discovered: bool,
    limbo: bool,
    house: i32,
    type_index: i32,
) {
    let object = make_object(id, locked, discovered, limbo, house, type_index);
    let list = buildings_mut();
    push_generic(&mut list.Items, &mut list.ActiveCount, object);
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn add_team(id: i32) {
    let index = OBJECT_CURSOR;
    let _ = index;
    let list = teams_mut();
    if (list.ActiveCount as usize) < list.Items.len() {
        // A team fixture does not need the object storage; reuse a bounded
        // static by allocating through `Box` would leak, so the recorder keeps
        // only the identity and the list holds a stable scratch slot.
        static mut TEAM_SCRATCH: [TeamClass; 64] = [TeamClass { FixtureId: 0 }; 64];
        let slot = &mut TEAM_SCRATCH[list.ActiveCount as usize];
        slot.FixtureId = id;
        list.Items[list.ActiveCount as usize] = slot;
    }
    list.ActiveCount += 1;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn add_factory(id: i32) {
    let list = factories_mut();
    if (list.ActiveCount as usize) < list.Items.len() {
        static mut FACTORY_SCRATCH: [FactoryClass; 64] = [FactoryClass { FixtureId: 0 }; 64];
        let slot = &mut FACTORY_SCRATCH[list.ActiveCount as usize];
        slot.FixtureId = id;
        list.Items[list.ActiveCount as usize] = slot;
    }
    list.ActiveCount += 1;
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn add_logic_object(
    logic: *mut LogicClass,
    id: i32,
    recently_created: bool,
    house: i32,
    type_index: i32,
) -> *mut ObjectClass {
    let object = make_object(id, false, false, false, house, type_index);
    (*object).IsRecentlyCreated = recently_created as u32;
    let list = &mut *logic;
    if (list.ActiveCount as usize) < list.Items.len() {
        list.Items[list.ActiveCount as usize] = object;
    }
    list.ActiveCount += 1;
    object
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn logic_count(logic: *const LogicClass) -> i32 {
    (*logic).ActiveCount
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn object_recently_created(logic: *const LogicClass, index: i32) -> i32 {
    let list = &*logic;
    if index < 0 || index >= list.ActiveCount {
        return -1;
    }
    (*(list.Items[index as usize])).IsRecentlyCreated as i32
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn house_scan(house: i32, which: i32) -> u64 {
    if !(0..HOUSE_COUNT).contains(&house) {
        return 0;
    }
    let pointer = &HOUSES[house as usize];
    match which {
        0 => pointer.NewUScan,
        1 => pointer.NewActiveUScan,
        2 => pointer.NewIScan,
        3 => pointer.NewActiveIScan,
        4 => pointer.NewAScan,
        5 => pointer.NewActiveAScan,
        6 => pointer.NewBScan,
        _ => pointer.NewActiveBScan,
    }
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn timer_value() -> i64 {
    let timer = timer_mut();
    let remain = timer.DelayTime - (*frame_mut() - timer.Started);
    if remain < 0 {
        0
    } else {
        remain
    }
}

// ---------------------------------------------------------------------------
// The closure the generated translation calls. These are the same entry points
// `cpp/extracted/logic_td/logicstub.cpp` supplies on the C++ side.
// ---------------------------------------------------------------------------

pub fn fx_random(_minval: i32, _maxval: i32) -> i32 {
    unsafe {
        let i = RECORD.RandomCalls;
        if i < 8 {
            RECORD.RandomLow[i as usize] = _minval;
            RECORD.RandomHigh[i as usize] = _maxval;
        }
        RECORD.RandomCalls += 1;
        record_event(7, FIXTURE_RANDOM);
        FIXTURE_RANDOM
    }
}

fn record_event(kind: i32, id: i32) {
    record_event_unchecked(kind, id);
}

fn record_event_unchecked(kind: i32, id: i32) {
    unsafe {
        let index = RECORD.EventCalls;
        if index < 64 {
            RECORD.Event[index as usize] = (kind << 16) | (id & 0xFFFF);
        }
        RECORD.EventCalls += 1;
    }
}

pub fn fx_place_random_crate() {
    unsafe {
        RECORD.CrateCalls += 1;
        record_event(3, 0);
    }
}

pub fn fx_map_logic() {
    unsafe {
        RECORD.MapLogicCalls += 1;
        record_event(4, 0);
    }
}

pub fn fx_object_ai(id: i32) {
    unsafe {
        let i = RECORD.ObjectAICalls;
        if i < 32 {
            RECORD.ObjectAI[i as usize] = id;
        }
        RECORD.ObjectAICalls += 1;
        record_event_unchecked(2, id);

        if id == REMOVE_ON_AI && !ACTIVE_LOGIC.is_null() {
            let list = &mut *ACTIVE_LOGIC;
            for index in 0..list.ActiveCount {
                if (*(list.Items[index as usize])).FixtureId == id {
                    for move_index in index..list.ActiveCount - 1 {
                        list.Items[move_index as usize] = list.Items[(move_index + 1) as usize];
                    }
                    list.ActiveCount -= 1;
                    break;
                }
            }
        }
    }
}

pub fn fx_team_ai(id: i32) {
    unsafe {
        let i = RECORD.TeamAICalls;
        if i < 16 {
            RECORD.TeamAI[i as usize] = id;
        }
        RECORD.TeamAICalls += 1;
        record_event_unchecked(1, id);
    }
}

pub fn fx_factory_ai(id: i32) {
    unsafe {
        let i = RECORD.FactoryAICalls;
        if i < 16 {
            RECORD.FactoryAI[i as usize] = id;
        }
        RECORD.FactoryAICalls += 1;
        record_event_unchecked(5, id);
    }
}

pub fn fx_house_ai(id: i32) {
    unsafe {
        let i = RECORD.HouseAICalls;
        if i < 16 {
            RECORD.HouseAI[i as usize] = id;
        }
        RECORD.HouseAICalls += 1;
        record_event_unchecked(6, id);
    }
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn fx_as_pointer(house: i8) -> *mut HouseClass {
    let index = house as i32;
    if !(0..HOUSE_COUNT).contains(&index) {
        return std::ptr::null_mut();
    }
    if HOUSE_PRESENT[index as usize] {
        &mut HOUSES[index as usize]
    } else {
        std::ptr::null_mut()
    }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness links against.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_logic_td_create() -> *mut LogicClass {
    Box::into_raw(Box::new(LogicClass::default()))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_td_destroy(logic: *mut LogicClass) {
    if !logic.is_null() {
        drop(Box::from_raw(logic));
    }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_td_ai(logic: *mut LogicClass) {
    ACTIVE_LOGIC = logic;
    LogicClass::AI(logic);
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_td_clear_recently_created_bits(logic: *mut LogicClass) {
    LogicClass::Clear_Recently_Created_Bits(logic);
}

#[no_mangle]
pub extern "C" fn cnc_logic_td_reset() {
    unsafe { reset_fixture() }
}

#[no_mangle]
pub extern "C" fn cnc_logic_td_set_game(game: i32) {
    unsafe { set_game(game) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_td_set_crate_maker(on: i32) {
    unsafe { set_crate_maker(on != 0) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_td_set_frame(frame: i64) {
    unsafe { set_frame(frame) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_td_set_crate_timer(delay: i64) {
    unsafe { set_crate_timer(delay) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_td_set_random(value: i32) {
    unsafe { set_random(value) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_td_set_remove_on_ai(id: i32) {
    unsafe { set_remove_on_ai(id) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_td_set_house(house: i32, present: i32, active: i32, human: i32) {
    unsafe { set_house(house, present != 0, active != 0, human != 0) }
}

#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn cnc_logic_td_add_unit(
    id: i32,
    locked: i32,
    discovered: i32,
    limbo: i32,
    house: i32,
    type_index: i32,
) {
    unsafe {
        add_unit(
            id,
            locked != 0,
            discovered != 0,
            limbo != 0,
            house,
            type_index,
        )
    }
}

#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn cnc_logic_td_add_infantry(
    id: i32,
    locked: i32,
    discovered: i32,
    limbo: i32,
    house: i32,
    type_index: i32,
) {
    unsafe {
        add_infantry(
            id,
            locked != 0,
            discovered != 0,
            limbo != 0,
            house,
            type_index,
        )
    }
}

#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn cnc_logic_td_add_aircraft(
    id: i32,
    locked: i32,
    discovered: i32,
    limbo: i32,
    house: i32,
    type_index: i32,
) {
    unsafe {
        add_aircraft(
            id,
            locked != 0,
            discovered != 0,
            limbo != 0,
            house,
            type_index,
        )
    }
}

#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn cnc_logic_td_add_building(
    id: i32,
    locked: i32,
    discovered: i32,
    limbo: i32,
    house: i32,
    type_index: i32,
) {
    unsafe {
        add_building(
            id,
            locked != 0,
            discovered != 0,
            limbo != 0,
            house,
            type_index,
        )
    }
}

#[no_mangle]
pub extern "C" fn cnc_logic_td_add_team(id: i32) {
    unsafe { add_team(id) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_td_add_factory(id: i32) {
    unsafe { add_factory(id) }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_td_add_logic_object(
    logic: *mut LogicClass,
    id: i32,
    recently_created: i32,
    house: i32,
    type_index: i32,
) -> *mut ObjectClass {
    unsafe { add_logic_object(logic, id, recently_created != 0, house, type_index) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_td_record() -> *const LogicRecord {
    record()
}

#[no_mangle]
pub extern "C" fn cnc_logic_td_house_scan(house: i32, which: i32) -> u64 {
    unsafe { house_scan(house, which) }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_td_object_recently_created(
    logic: *const LogicClass,
    index: i32,
) -> i32 {
    unsafe { object_recently_created(logic, index) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_td_timer_value() -> i64 {
    unsafe { timer_value() }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_td_logic_count(logic: *const LogicClass) -> i32 {
    unsafe { logic_count(logic) }
}

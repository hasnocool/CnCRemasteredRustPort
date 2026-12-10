//! `LogicClass` from `REDALERT/LOGIC.CPP` / `LOGIC.H` -- the Red Alert
//! game-logic dispatcher.
//!
//! `LOGIC.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured with
//! `tools/measure_units.py --defines shipped REDALERT/LOGIC.CPP`: the unit is
//! **113 own live lines**, and the class set its own lines spell is
//! `['HouseClass', 'LogicClass', 'ObjectClass', 'TriggerClass']`. The live
//! bodies are `LogicClass::AI` (the mission-timer voice reminders, the trigger
//! scan, shadow growth, team/object AI, the time-quake damage pass, map logic,
//! factory AI and the house scan), `LogicClass::Detach` (the trigger-list
//! purge) and `LogicClass::Clear_Recently_Created_Bits`. `Debug_Dump` is inside
//! `#ifdef CHEAT_KEYS`, which this build never defines, so it has no own live
//! line.
//!
//! The module's only base is `LayerClass : DynamicVectorClass<ObjectClass *>`
//! (`LAYER.H:45-55`); the unit reaches `Count`, `operator[]` and `Delete` from
//! it. The closure is de-virtualised in `logicstub.h`: the `AbstractClass`
//! flags are plain words, `HouseClass` carries `IsActive`/`IsHuman`,
//! `TriggerClass` carries `Spring`, `ScenarioClass` carries the two countdowns
//! and the two change flags, `SessionClass` carries the player vector, and
//! `MapClass` carries the four display entries. The external calls are
//! recorders here so the differential harness observes the shipped operation
//! order without a game.
//!
//! The shipped values are the Red Alert ones: `HOUSE_GOOD` 8, `HOUSE_BAD` 9,
//! `HOUSE_NEUTRAL` 10, `HOUSE_JP` 11, `HOUSE_MULTI1` 12, `HOUSE_MULTI6` 17,
//! `HOUSE_COUNT` 20, `HOUSE_FIRST` 0; `GAME_NORMAL` 0 and
//! `GAME_GLYPHX_MULTIPLAYER` 8; `TEVENT_GLOBAL_SET` 27,
//! `TEVENT_GLOBAL_CLEAR` 28, `TEVENT_ALL_BRIDGES_DESTROYED` 31,
//! `TEVENT_TIME` 13, `TEVENT_MISSION_TIMER_EXPIRED` 14; `VOX_TIME_1` 85 down
//! to `VOX_TIME_40` 77; `VOC_KABOOM15` 51; `WARHEAD_AP` 2;
//! `TICKS_PER_SECOND` 15 and `TICKS_PER_MINUTE` 15 * 60. The umbrella-stripped
//! measurement leaves out the `FIXIT_VERSION_3` auto-sonar tail and the
//! `FIXIT_CSII` time-quake-centre branch, and this translation keeps that
//! measured state.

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
    fixed, Build_Target_3, CDTimerClass_FrameTimerClass_, ChronalVortexClass,
    DynamicVectorClass_NodeNameType_ptr_, DynamicVectorClass_ObjectClass_ptr_,
    DynamicVectorClass_TriggerClass_ptr_, FactoryClass, FrameTimerClass, GameEnum,
    GameEnum_GAME_GLYPHX_MULTIPLAYER, GameEnum_GAME_NORMAL, HouseClass, HousesType,
    HousesType_HOUSE_BAD, HousesType_HOUSE_COUNT, HousesType_HOUSE_FIRST, HousesType_HOUSE_GOOD,
    HousesType_HOUSE_JP, HousesType_HOUSE_MULTI1, HousesType_HOUSE_MULTI2, HousesType_HOUSE_MULTI6,
    HousesType_HOUSE_NEUTRAL, Is_Target_Trigger_5, LogicClass, MapClass, NodeNameType, ObjectClass,
    ObjectTypeClass, RTTIType_RTTI_TRIGGER, RTTIType_RTTI_UNIT, RulesClass, ScenarioClass,
    SessionClass, SpecialClass, TEventType, TEventType_TEVENT_ALL_BRIDGES_DESTROYED,
    TEventType_TEVENT_GLOBAL_CLEAR, TEventType_TEVENT_GLOBAL_SET,
    TEventType_TEVENT_MISSION_TIMER_EXPIRED, TEventType_TEVENT_TIME,
    TFixedIHeapClass_FactoryClass_, TFixedIHeapClass_TeamClass_, Target_Kind_4, TeamClass,
    TriggerClass, VocType, VocType_VOC_KABOOM15, VoxType, VoxType_VOX_NONE, VoxType_VOX_TIME_1,
    VoxType_VOX_TIME_10, VoxType_VOX_TIME_2, VoxType_VOX_TIME_20, VoxType_VOX_TIME_3,
    VoxType_VOX_TIME_30, VoxType_VOX_TIME_4, VoxType_VOX_TIME_40, VoxType_VOX_TIME_5, WarheadType,
    WarheadType_WARHEAD_AP,
};

/// `DEFINES.H:2146-2147`.
pub const TICKS_PER_SECOND: i32 = 15;
pub const TICKS_PER_MINUTE: i32 = 15 * 60;

/// `DEFINES.H:589`.
pub const TARGET_MANTISSA: i32 = 24;

/// What the closure was asked to do. The layout is identical to the C++
/// recorder in `cpp/extracted/logic/logicstub.cpp`; the harness compares them
/// field by field.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LogicRecord {
    pub fade_ai: i32,
    pub trigger_springs: i32,
    pub trigger_deletes: i32,
    pub speak_calls: i32,
    pub speak_last: i32,
    pub sound_effect: i32,
    pub shake: i32,
    pub map_logic: i32,
    pub map_redraw: i32,
    pub map_encroach: i32,
    pub recalc: i32,
    pub object_ai: i32,
    pub team_ai: i32,
    pub factory_ai: i32,
    pub house_ai: i32,
    pub take_damage_calls: i32,
    pub take_damage_total: i32,
    pub vortex_ai: i32,
    pub event_count: i32,
    pub events: [i32; 512],
}

impl Default for LogicRecord {
    fn default() -> Self {
        LogicRecord {
            fade_ai: 0,
            trigger_springs: 0,
            trigger_deletes: 0,
            speak_calls: 0,
            speak_last: 0,
            sound_effect: 0,
            shake: 0,
            map_logic: 0,
            map_redraw: 0,
            map_encroach: 0,
            recalc: 0,
            object_ai: 0,
            team_ai: 0,
            factory_ai: 0,
            house_ai: 0,
            take_damage_calls: 0,
            take_damage_total: 0,
            vortex_ai: 0,
            event_count: 0,
            events: [0; 512],
        }
    }
}

static mut RECORD: LogicRecord = LogicRecord {
    fade_ai: 0,
    trigger_springs: 0,
    trigger_deletes: 0,
    speak_calls: 0,
    speak_last: 0,
    sound_effect: 0,
    shake: 0,
    map_logic: 0,
    map_redraw: 0,
    map_encroach: 0,
    recalc: 0,
    object_ai: 0,
    team_ai: 0,
    factory_ai: 0,
    house_ai: 0,
    take_damage_calls: 0,
    take_damage_total: 0,
    vortex_ai: 0,
    event_count: 0,
    events: [0; 512],
};

const EMPTY_OBJECT: ObjectClass = ObjectClass {
    IsActive: 0,
    IsInLimbo: 0,
    IsRecentlyCreated: 0,
    Strength: 0,
    Type: ObjectTypeClass { MaxStrength: 0 },
    FixtureId: 0,
};

const EMPTY_HOUSE: HouseClass = HouseClass {
    IsActive: 0,
    IsHuman: 0,
    FixtureId: 0,
};

const EMPTY_TRIGGER: TriggerClass = TriggerClass { FixtureId: 0 };

const EMPTY_TEAM: TeamClass = TeamClass { FixtureId: 0 };

const EMPTY_FACTORY: FactoryClass = FactoryClass { FixtureId: 0 };

const EMPTY_NODE: NodeNameType = NodeNameType {
    Player: generated::NodeNameType_PlayerStruct { ID: 0 },
};

/* Fixture storage, bounded the way the shipped heaps are bounded at 64. */
static mut OBJECTS: [ObjectClass; 128] = [EMPTY_OBJECT; 128];
static mut OBJECT_CURSOR: usize = 0;
static mut HOUSES: [HouseClass; 20] = [EMPTY_HOUSE; 20];
static mut HOUSE_PRESENT: [bool; 20] = [false; 20];
static mut TRIGGERS: [TriggerClass; 64] = [EMPTY_TRIGGER; 64];
static mut TRIGGER_PRESENT: [bool; 64] = [false; 64];
static mut TEAMS: [TeamClass; 64] = [EMPTY_TEAM; 64];
static mut FACTORIES: [FactoryClass; 64] = [EMPTY_FACTORY; 64];
static mut NODES: [NodeNameType; 16] = [EMPTY_NODE; 16];
static mut NODE_CURSOR: usize = 0;
static mut ACTIVE_LOGIC: *mut LogicClass = std::ptr::null_mut();
static mut REMOVE_ON_AI: i32 = -1;
static mut SPRING_TRUE_TRIGGER: i32 = -1;
static mut SPRING_TRUE_EVENT: i32 = -1;

const EV_OBJECT_AI: i32 = 1;
const EV_TEAM_AI: i32 = 2;
const EV_FACTORY_AI: i32 = 3;
const EV_HOUSE_AI: i32 = 4;
const EV_SPRING: i32 = 5;
const EV_SPEAK: i32 = 6;
const EV_SOUND: i32 = 7;
const EV_SHAKE: i32 = 8;
const EV_MAP_LOGIC: i32 = 9;
const EV_MAP_REDRAW: i32 = 10;
const EV_ENCROACH: i32 = 11;
const EV_RECALC: i32 = 12;
const EV_TAKE_DAMAGE: i32 = 13;
const EV_TRIGGER_DELETE: i32 = 14;
const EV_FADE: i32 = 15;
const EV_VORTEX: i32 = 16;

unsafe fn frame_mut() -> &'static mut i32 {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Frame_2))
}

unsafe fn trigger_id_mut() -> &'static mut i32 {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::LogicTriggerID_6))
}

unsafe fn scen_mut() -> &'static mut ScenarioClass {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Scen_7))
}

unsafe fn special_mut() -> &'static mut SpecialClass {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Special_8))
}

unsafe fn rule_mut() -> &'static mut RulesClass {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Rule_9))
}

unsafe fn triggers_mut() -> &'static mut DynamicVectorClass_TriggerClass_ptr_ {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::LogicTriggers_10))
}

unsafe fn time_quake_mut() -> &'static mut bool {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::TimeQuake_11))
}

unsafe fn session_mut() -> &'static mut SessionClass {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Session_14))
}

unsafe fn map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Map_15))
}

unsafe fn teams_mut() -> &'static mut TFixedIHeapClass_TeamClass_ {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Teams_16))
}

unsafe fn factories_mut() -> &'static mut TFixedIHeapClass_FactoryClass_ {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::Factories_17))
}

unsafe fn player_ptr_mut() -> &'static mut *mut HouseClass {
    std::cell::LazyCell::force_mut(&mut *std::ptr::addr_of_mut!(generated::PlayerPtr_13))
}

fn record_event(kind: i32, id: i32) {
    unsafe {
        if RECORD.event_count < 512 {
            RECORD.events[RECORD.event_count as usize] = kind * 100000 + id;
        }
        RECORD.event_count += 1;
    }
}

pub fn record() -> *const LogicRecord {
    &raw const RECORD
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn reset_fixture() {
    RECORD = LogicRecord::default();
    *frame_mut() = 0;
    *trigger_id_mut() = 0;
    let scen = scen_mut();
    scen.MissionTimer.Timer = FrameTimerClass {};
    scen.MissionTimer.Started = 0xFFFFFFFF;
    scen.MissionTimer.DelayTime = 0;
    scen.MissionTimer.WasStarted = false;
    scen.ShroudTimer.Timer = FrameTimerClass {};
    scen.ShroudTimer.Started = 0xFFFFFFFF;
    scen.ShroudTimer.DelayTime = 0;
    scen.ShroudTimer.WasStarted = false;
    scen.IsBridgeChanged = 0;
    scen.IsGlobalChanged = 0;
    *special_mut() = SpecialClass { IsShadowGrow: 0 };
    *rule_mut() = RulesClass {
        QuakeDamagePercent: fixed::default(),
        ShroudRate: fixed::default(),
    };
    *triggers_mut() = DynamicVectorClass_TriggerClass_ptr_::default();
    *time_quake_mut() = false;
    *session_mut() = SessionClass {
        Type: GameEnum_GAME_NORMAL,
        Players: DynamicVectorClass_NodeNameType_ptr_::default(),
    };
    *map_mut() = MapClass { FlasherTimer: 0 };
    *teams_mut() = TFixedIHeapClass_TeamClass_::default();
    *factories_mut() = TFixedIHeapClass_FactoryClass_::default();
    *player_ptr_mut() = std::ptr::null_mut();
    OBJECT_CURSOR = 0;
    NODE_CURSOR = 0;
    ACTIVE_LOGIC = std::ptr::null_mut();
    REMOVE_ON_AI = -1;
    SPRING_TRUE_TRIGGER = -1;
    SPRING_TRUE_EVENT = -1;
    for i in 0..20 {
        HOUSES[i] = EMPTY_HOUSE;
        HOUSES[i].FixtureId = i as i32;
        HOUSE_PRESENT[i] = false;
    }
    for i in 0..64 {
        TRIGGERS[i] = EMPTY_TRIGGER;
        TRIGGERS[i].FixtureId = i as i32;
        TRIGGER_PRESENT[i] = false;
    }
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_frame(frame: i32) {
    *frame_mut() = frame;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_game(game: i32) {
    session_mut().Type = game as u32;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_flags(global: bool, bridge: bool) {
    let scen = scen_mut();
    scen.IsGlobalChanged = global as u32;
    scen.IsBridgeChanged = bridge as u32;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_shadow(grow: bool, rate_raw: u32) {
    special_mut().IsShadowGrow = grow as u32;
    rule_mut().ShroudRate = fixed { Raw: rate_raw };
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_quake(on: bool, percent_raw: u32) {
    *time_quake_mut() = on;
    rule_mut().QuakeDamagePercent = fixed { Raw: percent_raw };
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_timer(which: i32, delay: u32, started: u32) {
    let scen = scen_mut();
    let timer = if which == 0 {
        &mut scen.MissionTimer
    } else {
        &mut scen.ShroudTimer
    };
    timer.DelayTime = delay;
    timer.Started = started;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_house(house: i32, present: bool, active: bool, human: bool) {
    if !(0..20).contains(&house) {
        return;
    }
    HOUSE_PRESENT[house as usize] = present;
    HOUSES[house as usize].IsActive = active as u32;
    HOUSES[house as usize].IsHuman = human as u32;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_player_ptr(house: i32) {
    *player_ptr_mut() = fx_as_pointer(house as HousesType);
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn add_player(house: i32) {
    if NODE_CURSOR >= 16 {
        return;
    }
    NODES[NODE_CURSOR].Player.ID = house as HousesType;
    let players = &mut session_mut().Players;
    players.Items[players.ActiveCount as usize] = &raw mut NODES[NODE_CURSOR];
    players.ActiveCount += 1;
    NODE_CURSOR += 1;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn add_team(id: i32) {
    let teams = teams_mut();
    if teams.ActiveCount >= 64 {
        return;
    }
    TEAMS[teams.ActiveCount as usize].FixtureId = id;
    teams.Items[teams.ActiveCount as usize] = &raw mut TEAMS[teams.ActiveCount as usize];
    teams.ActiveCount += 1;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn add_factory(id: i32) {
    let factories = factories_mut();
    if factories.ActiveCount >= 64 {
        return;
    }
    FACTORIES[factories.ActiveCount as usize].FixtureId = id;
    factories.Items[factories.ActiveCount as usize] =
        &raw mut FACTORIES[factories.ActiveCount as usize];
    factories.ActiveCount += 1;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn add_trigger(id: i32) {
    if !(0..64).contains(&id) {
        return;
    }
    let triggers = triggers_mut();
    TRIGGERS[id as usize].FixtureId = id;
    TRIGGER_PRESENT[id as usize] = true;
    triggers.Items[triggers.ActiveCount as usize] = &raw mut TRIGGERS[id as usize];
    triggers.ActiveCount += 1;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_spring_true(trigger: i32, event: i32) {
    SPRING_TRUE_TRIGGER = trigger;
    SPRING_TRUE_EVENT = event;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn set_remove_on_ai(id: i32) {
    REMOVE_ON_AI = id;
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn set_active_logic(logic: *mut LogicClass) {
    ACTIVE_LOGIC = logic;
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn add_object(
    logic: *mut LogicClass,
    id: i32,
    active: bool,
    limbo: bool,
    recently: bool,
    strength: i32,
    max_strength: i32,
) {
    if OBJECT_CURSOR >= 128 {
        return;
    }
    let object = &raw mut OBJECTS[OBJECT_CURSOR];
    OBJECT_CURSOR += 1;
    (*object).FixtureId = id;
    (*object).IsActive = active as u32;
    (*object).IsInLimbo = limbo as u32;
    (*object).IsRecentlyCreated = recently as u32;
    (*object).Strength = strength as i16;
    (*object).Type.MaxStrength = max_strength as u16;
    (*logic).Items[(*logic).ActiveCount as usize] = object;
    (*logic).ActiveCount += 1;
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn map_flasher() -> i32 {
    map_mut().FlasherTimer
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn timer_value(which: i32) -> u32 {
    let scen = scen_mut();
    let timer = if which == 0 {
        &scen.MissionTimer
    } else {
        &scen.ShroudTimer
    };
    CDTimerClass_FrameTimerClass_::Value(timer)
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn timer_active(which: i32) -> i32 {
    let scen = scen_mut();
    let timer = if which == 0 {
        &scen.MissionTimer
    } else {
        &scen.ShroudTimer
    };
    CDTimerClass_FrameTimerClass_::Is_Active(timer) as i32
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn logic_count(logic: *const LogicClass) -> i32 {
    (*logic).ActiveCount
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn trigger_count() -> i32 {
    triggers_mut().ActiveCount
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn trigger_id(index: i32) -> i32 {
    let triggers = triggers_mut();
    if index < 0 || index >= triggers.ActiveCount {
        return -1;
    }
    (*triggers.Items[index as usize]).FixtureId
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn object_recently(logic: *const LogicClass, index: i32) -> i32 {
    if index < 0 || index >= (*logic).ActiveCount {
        return -1;
    }
    (*(*logic).Items[index as usize]).IsRecentlyCreated as i32
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn object_id(logic: *const LogicClass, index: i32) -> i32 {
    if index < 0 || index >= (*logic).ActiveCount {
        return -1;
    }
    (*(*logic).Items[index as usize]).FixtureId
}

// ---------------------------------------------------------------------------
// The closure the generated translation calls. These are the same entry points
// `cpp/extracted/logic/logicstub.cpp` supplies on the C++ side.
// ---------------------------------------------------------------------------

pub fn fx_fade() {
    unsafe {
        RECORD.fade_ai += 1;
    }
    record_event(EV_FADE, 0);
}

pub fn fx_spring(id: i32, event: TEventType) -> bool {
    unsafe {
        RECORD.trigger_springs += 1;
        RECORD.events[RECORD.event_count as usize] = EV_SPRING * 100000 + event as i32;
        RECORD.event_count += 1;
        id == SPRING_TRUE_TRIGGER && event as i32 == SPRING_TRUE_EVENT
    }
}

pub fn fx_team_ai(id: i32) {
    unsafe {
        RECORD.team_ai += 1;
    }
    record_event(EV_TEAM_AI, id);
}

pub fn fx_factory_ai(id: i32) {
    unsafe {
        RECORD.factory_ai += 1;
    }
    record_event(EV_FACTORY_AI, id);
}

pub fn fx_house_ai(id: i32) {
    unsafe {
        RECORD.house_ai += 1;
    }
    record_event(EV_HOUSE_AI, id);
}

pub fn fx_recalc() {
    unsafe {
        RECORD.recalc += 1;
    }
    record_event(EV_RECALC, 0);
}

pub fn fx_map_redraw(complete: bool) {
    unsafe {
        RECORD.map_redraw += 1;
    }
    record_event(EV_MAP_REDRAW, complete as i32);
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn fx_encroach(house: *mut HouseClass) {
    unsafe {
        RECORD.map_encroach += 1;
    }
    let id = if house.is_null() {
        -1
    } else {
        unsafe { (*house).FixtureId }
    };
    record_event(EV_ENCROACH, id);
}

pub fn fx_map_logic() {
    unsafe {
        RECORD.map_logic += 1;
    }
    record_event(EV_MAP_LOGIC, 0);
}

pub fn fx_vortex() {
    unsafe {
        RECORD.vortex_ai += 1;
    }
    record_event(EV_VORTEX, 0);
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn fx_object_ai(object: *mut ObjectClass) {
    RECORD.object_ai += 1;
    let id = (*object).FixtureId;
    record_event(EV_OBJECT_AI, id);
    if !ACTIVE_LOGIC.is_null() && id == REMOVE_ON_AI {
        let logic = ACTIVE_LOGIC;
        let count = (*logic).ActiveCount;
        for index in 0..count {
            if (*logic).Items[index as usize] == object {
                let count = (*logic).ActiveCount;
                for i in index..count - 1 {
                    (*logic).Items[i as usize] = (*logic).Items[(i + 1) as usize];
                }
                (*logic).ActiveCount -= 1;
                break;
            }
        }
    }
}

/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe fn fx_take_damage(damage: i32) -> i32 {
    RECORD.take_damage_calls += 1;
    RECORD.take_damage_total += damage;
    record_event(EV_TAKE_DAMAGE, damage);
    0
}

pub fn fx_speak(voice: VoxType) {
    unsafe {
        RECORD.speak_calls += 1;
        RECORD.speak_last = voice as i32;
    }
    record_event(EV_SPEAK, voice as i32);
}

pub fn fx_sound(voc: VocType) -> i32 {
    unsafe {
        RECORD.sound_effect += 1;
    }
    record_event(EV_SOUND, voc as i32);
    0
}

pub fn fx_shake(shakes: i32) {
    unsafe {
        RECORD.shake += 1;
    }
    record_event(EV_SHAKE, shakes);
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn fx_as_trigger(target: i32) -> *mut TriggerClass {
    if Target_Kind_4(target) as i32 != generated::RTTIType_RTTI_TRIGGER as i32 {
        return std::ptr::null_mut();
    }
    let value = target & 0x00FFFFFF;
    if !(0..64).contains(&value) || !TRIGGER_PRESENT[value as usize] {
        return std::ptr::null_mut();
    }
    &raw mut TRIGGERS[value as usize]
}

/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe fn fx_as_pointer(house: HousesType) -> *mut HouseClass {
    let index = house as i32;
    if !(0..20).contains(&index) || !HOUSE_PRESENT[index as usize] {
        return std::ptr::null_mut();
    }
    &raw mut HOUSES[index as usize]
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness links against.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_logic_create() -> *mut LogicClass {
    Box::into_raw(Box::new(LogicClass::default()))
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_destroy(logic: *mut LogicClass) {
    drop(Box::from_raw(logic));
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_ai(logic: *mut LogicClass) {
    LogicClass::AI(logic);
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_detach(logic: *mut LogicClass, kind: i32, value: i32) {
    LogicClass::Detach(logic, Build_Target_3(kind as u8, value), true);
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_clear_recently(logic: *mut LogicClass) {
    LogicClass::Clear_Recently_Created_Bits(logic);
}

#[no_mangle]
pub extern "C" fn cnc_logic_reset() {
    unsafe { reset_fixture() }
}

#[no_mangle]
pub extern "C" fn cnc_logic_set_frame(frame: i32) {
    unsafe { set_frame(frame) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_set_game(game: i32) {
    unsafe { set_game(game) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_set_flags(global: i32, bridge: i32) {
    unsafe { set_flags(global != 0, bridge != 0) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_set_shadow(grow: i32, rate_raw: u32) {
    unsafe { set_shadow(grow != 0, rate_raw) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_set_quake(on: i32, percent_raw: u32) {
    unsafe { set_quake(on != 0, percent_raw) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_set_timer(which: i32, delay: u32, started: u32) {
    unsafe { set_timer(which, delay, started) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_set_house(house: i32, present: i32, active: i32, human: i32) {
    unsafe { set_house(house, present != 0, active != 0, human != 0) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_set_player_ptr(house: i32) {
    unsafe { set_player_ptr(house) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_add_player(house: i32) {
    unsafe { add_player(house) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_add_team(id: i32) {
    unsafe { add_team(id) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_add_factory(id: i32) {
    unsafe { add_factory(id) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_add_trigger(id: i32) {
    unsafe { add_trigger(id) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_set_spring_true(trigger: i32, event: i32) {
    unsafe { set_spring_true(trigger, event) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_set_remove_on_ai(id: i32) {
    unsafe { set_remove_on_ai(id) }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_set_active_logic(logic: *mut LogicClass) {
    unsafe { set_active_logic(logic) }
}

#[no_mangle]
#[allow(clippy::too_many_arguments)]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_add_object(
    logic: *mut LogicClass,
    id: i32,
    active: i32,
    limbo: i32,
    recently: i32,
    strength: i32,
    max_strength: i32,
) {
    unsafe {
        add_object(
            logic,
            id,
            active != 0,
            limbo != 0,
            recently != 0,
            strength,
            max_strength,
        )
    }
}

#[no_mangle]
pub extern "C" fn cnc_logic_record() -> *const LogicRecord {
    record()
}

#[no_mangle]
pub extern "C" fn cnc_logic_map_flasher() -> i32 {
    unsafe { map_flasher() }
}

#[no_mangle]
pub extern "C" fn cnc_logic_timer_value(which: i32) -> u32 {
    unsafe { timer_value(which) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_timer_active(which: i32) -> i32 {
    unsafe { timer_active(which) }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_logic_count(logic: *const LogicClass) -> i32 {
    unsafe { logic_count(logic) }
}

#[no_mangle]
pub extern "C" fn cnc_logic_trigger_count() -> i32 {
    unsafe { trigger_count() }
}

#[no_mangle]
pub extern "C" fn cnc_logic_trigger_id(index: i32) -> i32 {
    unsafe { trigger_id(index) }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_object_recently(logic: *const LogicClass, index: i32) -> i32 {
    unsafe { object_recently(logic, index) }
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_logic_object_id(logic: *const LogicClass, index: i32) -> i32 {
    unsafe { object_id(logic, index) }
}

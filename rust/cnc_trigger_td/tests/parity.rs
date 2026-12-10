//! Parity tests for `TriggerClass` (TIBERIANDAWN/TRIGGER.CPP), read off the
//! shipped TD unit and its stub closure.
//!
//! Everything goes through the C ABI the differential harness drives, so the
//! values pinned here are the same values `cpp/harness/trigger_td_diff.cpp`
//! compares against the C++ extraction.

use cnc_trigger_td::*;
use std::ffi::CString;

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serialized() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

const HOUSE_NONE: HousesType = HousesType_HOUSE_NONE;
const HOUSE_GOOD: HousesType = HousesType_HOUSE_GOOD;
const HOUSE_BAD: HousesType = HousesType_HOUSE_BAD;

fn cstr(s: &str) -> *const std::os::raw::c_char {
    CString::new(s).unwrap().into_raw()
}

fn field(p: *mut TriggerClass, f: i32) -> i64 {
    unsafe { cnc_trigger_td_get(p, f) }
}
fn set(p: *mut TriggerClass, f: i32, v: i64) {
    unsafe { cnc_trigger_td_set(p, f, v) }
}
// Trigger fields: 0 IsActive, 1 IsPersistant, 2 AttachCount, 3 Event,
// 4 Action, 5 House, 6 Data, 7 DataCopy.

#[test]
fn shipped_constants() {
    let _guard = serialized();
    assert_eq!(EVENT_NONE, -1);
    assert_eq!(EVENT_COUNT, 16);
    assert_eq!(EVENT_TIME, 10);
    assert_eq!(EVENT_BUILD, 15);
    assert_eq!(ACTION_NONE, -1);
    assert_eq!(ACTION_WIN, 0);
    assert_eq!(ACTION_ALLOWWIN, 16);
    assert_eq!(ACTION_COUNT, 17);
    assert_eq!(VOLATILE, 0);
    assert_eq!(SEMIPERSISTANT, 1);
    assert_eq!(PERSISTANT, 2);
    assert_eq!(TICKS_PER_SECOND, 15);
}

#[test]
fn constructor_defaults_and_pool() {
    let _guard = serialized();
    reset_world();
    let t = create();
    assert!(!t.is_null());
    assert_eq!(field(t, 0), 1, "pool operator new marks IsActive");
    assert_eq!(field(t, 1), VOLATILE as i64);
    assert_eq!(field(t, 2), 0);
    assert_eq!(field(t, 3), -1);
    assert_eq!(field(t, 4), -1);
    assert_eq!(field(t, 5), -1);
    assert_eq!(field(t, 6), 0);
    assert_eq!(field(t, 7), 0);
    assert_eq!(trigger_count(), 1);
    assert_eq!(trigger_id(t), 0);
    assert_eq!(trigger_ptr(0), t);
    // As_Target: Build_Target(KIND_TRIGGER=10, id) with mantissa 12.
    assert_eq!(unsafe { as_target(t) }, (10 << 12) | 0);
    let t2 = create();
    assert_eq!(trigger_count(), 2);
    assert_eq!(trigger_id(t2), 1);
    assert_eq!(unsafe { as_target(t2) }, (10 << 12) | 1);
    trigger_init();
    assert_eq!(trigger_count(), 0);
}

#[test]
fn need_tables() {
    let _guard = serialized();
    // Event_Need_Object: PLAYER_ENTERED, DISCOVERED, ATTACKED, DESTROYED, ANY.
    for e in -1..16 {
        let want = matches!(e, 0..=4);
        assert_eq!(
            cnc_trigger_td_event_need_object(e),
            want as i32,
            "object {e}"
        );
    }
    // Event_Need_House: PLAYER_ENTERED + HOUSE_DISCOVERED..BUILD.
    for e in -1..16 {
        let want = e == 0 || (5..=15).contains(&e);
        assert_eq!(cnc_trigger_td_event_need_house(e), want as i32, "house {e}");
    }
    // Event_Need_Data: CREDITS, TIME, NBUILDINGS, NUNITS, BUILD.
    for e in -1..16 {
        let want = matches!(e, 9..=12) || e == 15;
        assert_eq!(cnc_trigger_td_event_need_data(e), want as i32, "data {e}");
    }
    // Action_Need_Team: CREATE_TEAM(3), DESTROY_TEAM(4), REINFORCEMENTS(6).
    for a in -1..17 {
        let want = matches!(a, 3 | 4 | 6);
        assert_eq!(cnc_trigger_td_action_need_team(a), want as i32, "team {a}");
    }
}

#[test]
fn name_tables_round_trip() {
    let _guard = serialized();
    for e in -1..16 {
        let name = unsafe { TriggerClass::Name_From_Event(e as EventType) };
        assert!(!name.is_null());
        assert_eq!(cnc_trigger_td_event_from_name(name), e, "event {e}");
    }
    for a in -1..17 {
        let name = unsafe { TriggerClass::Name_From_Action(a) };
        assert!(!name.is_null());
        assert_eq!(cnc_trigger_td_action_from_name(name), a, "action {a}");
    }
    // Exact shipped spellings.
    let ev = |e: i32| unsafe {
        std::ffi::CStr::from_ptr(TriggerClass::Name_From_Event(e as EventType))
            .to_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(ev(-1), "None");
    assert_eq!(ev(0), "Player Enters");
    assert_eq!(ev(15), "Built It");
    let act = |a: i32| unsafe {
        std::ffi::CStr::from_ptr(TriggerClass::Name_From_Action(a))
            .to_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(act(-1), "None");
    assert_eq!(act(16), "Allow Win");
    // Unknown and null names fall back to NONE; lookup is case-insensitive.
    assert_eq!(cnc_trigger_td_event_from_name(cstr("bogus")), -1);
    assert_eq!(cnc_trigger_td_event_from_name(cstr("credits")), 9);
    assert_eq!(cnc_trigger_td_event_from_name(std::ptr::null()), -1);
    assert_eq!(cnc_trigger_td_action_from_name(std::ptr::null()), -1);
}

#[test]
fn spring_object_win_volatile_removes() {
    let _guard = serialized();
    reset_world();
    let player = make_player(HOUSE_GOOD);
    let t = create();
    set(t, 3, EVENT_PLAYER_ENTERED as i64);
    set(t, 4, ACTION_WIN as i64);
    let obj = unsafe { cnc_trigger_td_object_new() };
    // Mismatch: no spring, no removal.
    assert_eq!(unsafe { spring_object(t, EVENT_DISCOVERED, obj) }, false);
    assert_eq!(trigger_count(), 1);
    // Match: player flagged to win, volatile trigger removes itself.
    assert_eq!(unsafe { spring_object(t, EVENT_PLAYER_ENTERED, obj) }, true);
    assert_eq!(unsafe { cnc_trigger_td_house_get(player, 2) }, 1, "IsToWin");
    assert_eq!(trigger_count(), 0);
    unsafe { cnc_trigger_td_object_delete(obj) };
}

#[test]
fn spring_object_persistant_stays_and_any_matches() {
    let _guard = serialized();
    reset_world();
    let player = make_player(HOUSE_GOOD);
    let t = create();
    set(t, 1, PERSISTANT as i64);
    set(t, 3, EVENT_ANY as i64);
    set(t, 4, ACTION_LOSE as i64);
    let obj = unsafe { cnc_trigger_td_object_new() };
    assert_eq!(unsafe { spring_object(t, EVENT_ATTACKED, obj) }, true);
    assert_eq!(
        unsafe { cnc_trigger_td_house_get(player, 3) },
        1,
        "IsToLose"
    );
    assert_eq!(trigger_count(), 1, "persistant trigger is not removed");
    assert_eq!(field(t, 1), PERSISTANT as i64);
    unsafe { cnc_trigger_td_object_delete(obj) };
}

#[test]
fn spring_time_counts_down_then_rearms() {
    let _guard = serialized();
    reset_world();
    let _player = make_player(HOUSE_GOOD);
    let t = create();
    set(t, 1, PERSISTANT as i64);
    set(t, 3, EVENT_TIME as i64);
    set(t, 4, ACTION_NONE as i64);
    set(t, 6, 2);
    set(t, 7, 2);
    let obj = unsafe { cnc_trigger_td_object_new() };
    assert_eq!(unsafe { spring_object(t, EVENT_TIME, obj) }, false);
    assert_eq!(field(t, 6), 1);
    assert_eq!(unsafe { spring_object(t, EVENT_TIME, obj) }, true);
    assert_eq!(field(t, 6), 2, "Data re-armed from DataCopy");
    unsafe { cnc_trigger_td_object_delete(obj) };
}

#[test]
fn spring_house_credits_gate() {
    let _guard = serialized();
    reset_world();
    let player = make_player(HOUSE_GOOD);
    let t = create();
    set(t, 1, PERSISTANT as i64);
    set(t, 3, EVENT_CREDITS as i64);
    set(t, 4, ACTION_WIN as i64);
    set(t, 5, HOUSE_GOOD as i64);
    set(t, 6, 5000);
    assert_eq!(
        unsafe { spring_house(t, EVENT_CREDITS, HOUSE_GOOD, 4999) },
        false
    );
    assert_eq!(unsafe { cnc_trigger_td_house_get(player, 2) }, 0);
    assert_eq!(
        unsafe { spring_house(t, EVENT_CREDITS, HOUSE_BAD, 9000) },
        false
    );
    assert_eq!(
        unsafe { spring_house(t, EVENT_CREDITS, HOUSE_GOOD, 5000) },
        true
    );
    assert_eq!(unsafe { cnc_trigger_td_house_get(player, 2) }, 1);
}

#[test]
fn spring_cell_semipersistant_detaches_over_attachments() {
    let _guard = serialized();
    reset_world();
    let _player = make_player(HOUSE_GOOD);
    let t = create();
    set(t, 1, SEMIPERSISTANT as i64);
    set(t, 2, 2);
    set(t, 3, EVENT_PLAYER_ENTERED as i64);
    set(t, 4, ACTION_NONE as i64);
    cnc_trigger_td_map_cell_set_is_trigger(7, 1);
    assert_eq!(unsafe { spring_cell(t, EVENT_PLAYER_ENTERED, 7) }, false);
    assert_eq!(field(t, 2), 1);
    assert_eq!(cnc_trigger_td_map_cell_is_trigger(7), 0);
    assert_eq!(unsafe { spring_cell(t, EVENT_PLAYER_ENTERED, 7) }, true);
    // Last attachment: becomes volatile, springs, and removes itself.
    assert_eq!(trigger_count(), 0);
}

#[test]
fn remove_sweeps_cells_objects_and_house_lists() {
    let _guard = serialized();
    reset_world();
    let _player = make_player(HOUSE_GOOD);
    let t = create();
    cnc_trigger_td_map_cell_set_is_trigger(3, 1);
    cnc_trigger_td_cell_trigger_set(3, t);
    cnc_trigger_td_house_trigger_add(HOUSE_GOOD as i32, t);
    cnc_trigger_td_collection_set(0, 1);
    cnc_trigger_td_collection_set(1, 1);
    cnc_trigger_td_collection_set(2, 1);
    cnc_trigger_td_collection_set(3, 1);
    let u = cnc_trigger_td_unit_ptr(0);
    let i = cnc_trigger_td_infantry_ptr(0);
    let b = cnc_trigger_td_building_ptr(0);
    let te = cnc_trigger_td_terrain_ptr(0);
    unsafe { cnc_trigger_td_unit_set_trigger(u, t) };
    unsafe { cnc_trigger_td_infantry_set_trigger(i, t) };
    unsafe { cnc_trigger_td_building_set_trigger(b, t) };
    unsafe { cnc_trigger_td_terrain_set_trigger(te, t) };
    assert_eq!(unsafe { remove(t) }, true);
    assert_eq!(trigger_count(), 0);
    assert_eq!(cnc_trigger_td_map_cell_is_trigger(3), 0);
    assert!(cnc_trigger_td_cell_trigger(3).is_null());
    assert_eq!(cnc_trigger_td_house_trigger_count(HOUSE_GOOD as i32), 0);
    assert!(unsafe { cnc_trigger_td_unit_trigger(u) }.is_null());
    assert!(unsafe { cnc_trigger_td_infantry_trigger(i) }.is_null());
    assert!(unsafe { cnc_trigger_td_building_trigger(b) }.is_null());
    assert!(unsafe { cnc_trigger_td_terrain_trigger(te) }.is_null());
}

#[test]
fn fill_in_parses_the_ini_entry() {
    let _guard = serialized();
    reset_world();
    let _player = make_player(HOUSE_GOOD);
    let t = create();
    let mut entry = CString::new("Credits,Win,5000,None,None,2")
        .unwrap()
        .into_bytes_with_nul();
    unsafe {
        TriggerClass::Fill_In(
            t,
            cstr("ABCD").cast_mut(),
            entry.as_mut_ptr() as *mut std::os::raw::c_char,
        )
    };
    assert_eq!(field(t, 3), EVENT_CREDITS as i64);
    assert_eq!(field(t, 4), ACTION_WIN as i64);
    assert_eq!(field(t, 6), 5000);
    assert_eq!(field(t, 7), 5000);
    assert_eq!(field(t, 5), HOUSE_NONE as i64);
    assert_eq!(field(t, 1), PERSISTANT as i64);
    let name = unsafe { std::ffi::CStr::from_ptr(cnc_trigger_td_name(t)) }
        .to_str()
        .unwrap()
        .to_owned();
    assert_eq!(name, "ABCD");
    // As_Pointer is case-insensitive over the pool names.
    assert_eq!(as_pointer(cstr("abcd")), t);
    assert!(as_pointer(cstr("ZZZZ")).is_null());
    assert!(as_pointer(std::ptr::null()).is_null());
}

#[test]
fn destructor_allowwin_releases_the_blockage() {
    let _guard = serialized();
    reset_world();
    let _player = make_player(HOUSE_GOOD);
    let house = cnc_trigger_td_house_ptr(HOUSE_GOOD as i32);
    unsafe { cnc_trigger_td_house_set(house, 5, 1) }; // Blockage
    let t = create();
    set(t, 4, ACTION_ALLOWWIN as i64);
    set(t, 5, HOUSE_GOOD as i64);
    set_game_active(true);
    unsafe { delete_trigger(t) };
    assert_eq!(unsafe { cnc_trigger_td_house_get(house, 5) }, 0);
    assert_eq!(
        unsafe { cnc_trigger_td_house_get(house, 6) },
        60,
        "BorrowedTime = 15*4"
    );
    assert_eq!(trigger_count(), 0);
}

#[test]
fn write_ini_records_the_shipped_spelling() {
    let _guard = serialized();
    reset_world();
    let _player = make_player(HOUSE_GOOD);
    let t = create();
    set(t, 3, EVENT_CREDITS as i64);
    set(t, 4, ACTION_WIN as i64);
    set(t, 6, 5000);
    unsafe { TriggerClass::Set_Name(t, cstr("ABCD")) };
    let mut buffer = vec![0 as std::os::raw::c_char; 4096];
    unsafe { TriggerClass::Write_INI(buffer.as_mut_ptr(), false) };
    assert_eq!(cnc_trigger_td_ini_write_calls(), 1);
    let section = unsafe { std::ffi::CStr::from_ptr(cnc_trigger_td_ini_write_section()) }
        .to_str()
        .unwrap()
        .to_owned();
    let entry = unsafe { std::ffi::CStr::from_ptr(cnc_trigger_td_ini_write_entry()) }
        .to_str()
        .unwrap()
        .to_owned();
    let value = unsafe { std::ffi::CStr::from_ptr(cnc_trigger_td_ini_write_value()) }
        .to_str()
        .unwrap()
        .to_owned();
    assert_eq!(section, "Triggers");
    assert_eq!(entry, "ABCD");
    assert_eq!(value, "Credits,Win,5000,None,None,0");
    // Refresh first clears the section with a null entry/value write.
    cnc_trigger_td_ini_write_reset();
    unsafe { TriggerClass::Write_INI(buffer.as_mut_ptr(), true) };
    assert_eq!(cnc_trigger_td_ini_write_calls(), 2);
}

#[test]
fn spring_all_hunt_sweeps_teams() {
    let _guard = serialized();
    reset_world();
    let _player = make_player(HOUSE_GOOD);
    let t = create();
    set(t, 1, PERSISTANT as i64);
    set(t, 3, EVENT_HOUSE_DISCOVERED as i64);
    set(t, 4, ACTION_ALL_HUNT as i64);
    set(t, 5, HOUSE_GOOD as i64);
    // One down, non-limbo unit owned by a computer house with a team;
    // one human-owned unit that must be skipped.
    cnc_trigger_td_collection_set(0, 2);
    let team = team_new();
    let computer = cnc_trigger_td_house_ptr(HOUSE_BAD as i32);
    let human = cnc_trigger_td_house_ptr(HOUSE_GOOD as i32);
    unsafe { cnc_trigger_td_house_set(human, 1, 1) }; // IsHuman: skipped by the hunt
    let u0 = cnc_trigger_td_unit_ptr(0);
    let u1 = cnc_trigger_td_unit_ptr(1);
    unsafe { cnc_trigger_td_unit_set(u0, 0, 1) };
    unsafe { cnc_trigger_td_unit_set(u1, 0, 1) };
    unsafe { cnc_trigger_td_unit_set_house(u0, computer) };
    unsafe { cnc_trigger_td_unit_set_house(u1, human) };
    unsafe { cnc_trigger_td_unit_set_team(u0, team) };
    unsafe { cnc_trigger_td_unit_set_team(u1, team) };
    assert_eq!(
        unsafe { spring_house(t, EVENT_HOUSE_DISCOVERED, HOUSE_GOOD, 0) },
        true
    );
    assert_eq!(unsafe { cnc_trigger_td_team_removed(team) }, 1);
}

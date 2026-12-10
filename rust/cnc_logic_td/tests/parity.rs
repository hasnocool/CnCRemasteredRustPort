// read off the shipped function, not guessed
//
// `TIBERIANDAWN/LOGIC.CPP:120-260` (`LogicClass::AI`) and `:293-307`
// (`LogicClass::Clear_Recently_Created_Bits`), with the closure read off
// `OBJECT.H`, `TECHNO.H`, `ABSTRACT.H`, `HOUSE.H`, `LAYER.H` and `FTIMER.H`.
// Every expected value below is the shipped arithmetic: the house bit is
// `1L << Class->Type`, the normal-game gate is
// `GameToPlay != GAME_NORMAL || !House->IsHuman || IsDiscoveredByPlayer`, the
// active scan is raised only when `!IsInLimbo`, the crate delay is
// `TICKS_PER_MINUTE * Random_Pick(7, 15)`, and the house dispatch is
// `HOUSE_MULTI1..HOUSE_COUNT` plus neutral and JP in a multiplayer game and
// `HOUSE_FIRST..HOUSE_COUNT` otherwise.

use std::sync::Mutex;

use cnc_logic_td::*;

/// The fixture inputs and recorder are process-global (the differential needs
/// that), so every test holds this for its whole body.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn new_logic() -> Box<LogicClass> {
    Box::new(LogicClass::default())
}

fn run(logic: &mut LogicClass) {
    unsafe { cnc_logic_td_ai(logic as *mut LogicClass) }
}

fn record() -> LogicRecord {
    unsafe { *cnc_logic_td_record() }
}

fn events(record: &LogicRecord) -> &[i32] {
    &record.Event[..record.EventCalls as usize]
}

fn event(kind: i32, id: i32) -> i32 {
    (kind << 16) | (id & 0xFFFF)
}

#[test]
fn the_shipped_constants_are_pinned() {
    let _serial = serial();
    assert_eq!(GAME_NORMAL, 0);
    assert_eq!(HOUSE_GOOD, 0);
    assert_eq!(HOUSE_NEUTRAL, 2);
    assert_eq!(HOUSE_JP, 3);
    assert_eq!(HOUSE_MULTI1, 4);
    assert_eq!(HOUSE_MULTI6, 9);
    assert_eq!(HOUSE_COUNT, 10);
    assert_eq!(HOUSE_FIRST, 0);
    // `DEFINES.H:2146-2147`.
    assert_eq!(TICKS_PER_SECOND, 15);
    assert_eq!(TICKS_PER_MINUTE, 900);
}

#[test]
fn normal_game_dispatches_teams_objects_map_factories_and_houses() {
    let _serial = serial();
    unsafe {
        reset_fixture();
        set_game(GAME_NORMAL);
        add_team(11);
        add_team(12);
        add_factory(21);
        add_factory(22);
        set_house(HOUSE_GOOD, true, true, true);
        set_house(HOUSE_BAD, true, false, false);

        let mut logic = new_logic();
        add_logic_object(&mut *logic as *mut LogicClass, 31, false, HOUSE_GOOD, 1);
        add_logic_object(&mut *logic as *mut LogicClass, 32, false, HOUSE_GOOD, 2);
        run(&mut logic);

        let record = record();
        assert_eq!(record.TeamAICalls, 2);
        assert_eq!(&record.TeamAI[..2], &[11, 12]);
        assert_eq!(record.ObjectAICalls, 2);
        assert_eq!(&record.ObjectAI[..2], &[31, 32]);
        assert_eq!(record.CrateCalls, 0);
        assert_eq!(record.MapLogicCalls, 1);
        assert_eq!(record.FactoryAICalls, 2);
        assert_eq!(&record.FactoryAI[..2], &[21, 22]);
        assert_eq!(record.HouseAICalls, 1);
        assert_eq!(&record.HouseAI[..1], &[HOUSE_GOOD]);

        // The shipped order: teams, objects, map, factories, houses.
        assert_eq!(
            events(&record),
            &[
                event(1, 11),
                event(1, 12),
                event(2, 31),
                event(2, 32),
                event(4, 0),
                event(5, 21),
                event(5, 22),
                event(6, HOUSE_GOOD),
            ]
        );
    }
}

#[test]
fn multiplayer_crate_regeneration_sets_the_shipped_delay() {
    let _serial = serial();
    unsafe {
        reset_fixture();
        set_game(1);
        set_crate_maker(true);
        set_frame(10);
        set_crate_timer(0);
        set_random(10);

        let mut logic = new_logic();
        run(&mut logic);

        let record = record();
        assert_eq!(record.CrateCalls, 1);
        assert_eq!(record.RandomCalls, 1);
        // `Random_Pick(7, 15)` -> `IRandom(7, 15)`.
        assert_eq!((record.RandomLow[0], record.RandomHigh[0]), (7, 15));
        // `TICKS_PER_MINUTE * 10` = 9000, started at the current frame.
        assert_eq!(cnc_logic_td_timer_value(), 9000);
        assert_eq!(events(&record), &[event(3, 0), event(7, 10), event(4, 0)]);
    }
}

#[test]
fn an_unexpired_crate_timer_makes_no_crate() {
    let _serial = serial();
    unsafe {
        reset_fixture();
        set_game(1);
        set_crate_maker(true);
        set_frame(0);
        set_crate_timer(5);

        let mut logic = new_logic();
        run(&mut logic);
        let record = record();
        assert_eq!(record.CrateCalls, 0);
        assert_eq!(record.RandomCalls, 0);
        assert_eq!(cnc_logic_td_timer_value(), 5);
        assert_eq!(events(&record), &[event(4, 0)]);
    }
}

#[test]
fn a_normal_game_scans_a_locked_ai_object_and_sets_both_bits() {
    let _serial = serial();
    unsafe {
        reset_fixture();
        set_game(GAME_NORMAL);
        set_house(HOUSE_BAD, true, false, false);
        add_unit(41, true, false, false, HOUSE_BAD, 5);

        let mut logic = new_logic();
        run(&mut logic);

        // `1L << 5` = 32, in both the new and the active scan.
        assert_eq!(cnc_logic_td_house_scan(HOUSE_BAD, 0), 1 << 5);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_BAD, 1), 1 << 5);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_BAD, 2), 0);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_BAD, 3), 0);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_BAD, 4), 0);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_BAD, 5), 0);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_BAD, 6), 0);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_BAD, 7), 0);
    }
}

#[test]
fn a_human_house_needs_player_discovery_in_a_normal_game() {
    let _serial = serial();
    unsafe {
        reset_fixture();
        set_game(GAME_NORMAL);
        set_house(HOUSE_GOOD, true, true, true);
        // Locked, human, not discovered: the shipped gate is false.
        add_unit(51, true, false, false, HOUSE_GOOD, 3);
        // Locked, human, discovered: the shipped gate is true.
        add_infantry(52, true, true, false, HOUSE_GOOD, 4);

        let mut logic = new_logic();
        run(&mut logic);

        // Only the infantry's bit 4 is raised; the undiscovered unit's
        // `IsLocked && (!IsHuman || IsDiscoveredByPlayer)` gate is false.
        assert_eq!(cnc_logic_td_house_scan(HOUSE_GOOD, 0), 0);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_GOOD, 1), 0);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_GOOD, 2), 1 << 4);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_GOOD, 3), 1 << 4);
    }
}

#[test]
fn a_multiplayer_game_scans_every_locked_object_regardless_of_house() {
    let _serial = serial();
    unsafe {
        reset_fixture();
        set_game(1);
        set_house(HOUSE_GOOD, true, true, true);
        add_unit(61, true, false, false, HOUSE_GOOD, 1);

        let mut logic = new_logic();
        run(&mut logic);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_GOOD, 0), 1 << 1);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_GOOD, 1), 1 << 1);
    }
}

#[test]
fn a_limbo_object_raises_only_the_new_scan_bit() {
    let _serial = serial();
    unsafe {
        reset_fixture();
        set_game(GAME_NORMAL);
        set_house(HOUSE_BAD, true, false, false);
        add_building(71, true, false, true, HOUSE_BAD, 6);

        let mut logic = new_logic();
        run(&mut logic);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_BAD, 6), 1 << 6);
        assert_eq!(cnc_logic_td_house_scan(HOUSE_BAD, 7), 0);
    }
}

#[test]
fn every_object_class_uses_its_own_scan_word() {
    let _serial = serial();
    unsafe {
        reset_fixture();
        set_game(GAME_NORMAL);
        for house in 0..HOUSE_COUNT {
            set_house(house, true, false, false);
        }
        add_unit(81, true, false, false, 1, 1);
        add_infantry(82, true, false, false, 1, 2);
        add_aircraft(83, true, false, false, 1, 3);
        add_building(84, true, false, false, 1, 4);

        let mut logic = new_logic();
        run(&mut logic);
        assert_eq!(cnc_logic_td_house_scan(1, 0), 1 << 1);
        assert_eq!(cnc_logic_td_house_scan(1, 2), 1 << 2);
        assert_eq!(cnc_logic_td_house_scan(1, 4), 1 << 3);
        assert_eq!(cnc_logic_td_house_scan(1, 6), 1 << 4);
    }
}

#[test]
fn clear_recently_created_bits_clears_every_object() {
    let _serial = serial();
    unsafe {
        reset_fixture();
        let mut logic = new_logic();
        add_logic_object(&mut *logic as *mut LogicClass, 91, true, -1, -1);
        add_logic_object(&mut *logic as *mut LogicClass, 92, true, -1, -1);
        assert_eq!(cnc_logic_td_object_recently_created(&*logic, 0), 1);
        assert_eq!(cnc_logic_td_object_recently_created(&*logic, 1), 1);

        cnc_logic_td_clear_recently_created_bits(&mut *logic as *mut LogicClass);
        assert_eq!(cnc_logic_td_object_recently_created(&*logic, 0), 0);
        assert_eq!(cnc_logic_td_object_recently_created(&*logic, 1), 0);
    }
}

#[test]
fn the_deleted_object_correction_does_not_skip_the_next_object() {
    let _serial = serial();
    unsafe {
        reset_fixture();
        let mut logic = new_logic();
        add_logic_object(&mut *logic as *mut LogicClass, 100, false, -1, -1);
        add_logic_object(&mut *logic as *mut LogicClass, 101, false, -1, -1);
        add_logic_object(&mut *logic as *mut LogicClass, 102, false, -1, -1);
        set_remove_on_ai(100);

        run(&mut logic);

        // The shipped `index += Count() - count` correction lands on the next
        // object, so none is skipped.
        let record = record();
        assert_eq!(&record.ObjectAI[..3], &[100, 101, 102]);
        assert_eq!(cnc_logic_td_logic_count(&*logic), 2);
    }
}

#[test]
fn multiplayer_house_dispatch_is_multi1_to_multi6_plus_neutral_and_jp() {
    let _serial = serial();
    unsafe {
        reset_fixture();
        set_game(1);
        for house in 0..HOUSE_COUNT {
            set_house(house, true, true, false);
        }

        let mut logic = new_logic();
        run(&mut logic);

        // HOUSE_GOOD(0) and HOUSE_BAD(1) are not dispatched in a multiplayer
        // game; MULTI1..MULTI6 (4..9) then neutral (2) and JP (3) are.
        let record = record();
        assert_eq!(record.HouseAICalls, 8);
        assert_eq!(
            &record.HouseAI[..8],
            &[4, 5, 6, 7, 8, 9, HOUSE_NEUTRAL, HOUSE_JP]
        );
    }
}

#[test]
fn normal_house_dispatch_is_first_to_count() {
    let _serial = serial();
    unsafe {
        reset_fixture();
        set_game(GAME_NORMAL);
        for house in 0..HOUSE_COUNT {
            set_house(house, true, true, false);
        }

        let mut logic = new_logic();
        run(&mut logic);

        let record = record();
        assert_eq!(record.HouseAICalls, HOUSE_COUNT);
        assert_eq!(
            &record.HouseAI[..HOUSE_COUNT as usize],
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]
        );
    }
}

#[test]
fn an_inactive_house_is_not_dispatched() {
    let _serial = serial();
    unsafe {
        reset_fixture();
        set_game(GAME_NORMAL);
        set_house(HOUSE_GOOD, true, false, true);
        set_house(HOUSE_BAD, true, true, false);

        let mut logic = new_logic();
        run(&mut logic);

        let record = record();
        assert_eq!(record.HouseAICalls, 1);
        assert_eq!(&record.HouseAI[..1], &[HOUSE_BAD]);
    }
}

//! Parity tests for `cnc_logic` against the shipped `REDALERT/LOGIC.CPP`
//! bodies. The line citations are the shipped locations the translation keeps:
//! `AI` at :195-410, `Detach` at :441-455, `Clear_Recently_Created_Bits` at
//! :470-476.

use std::sync::Mutex;

use cnc_logic::*;

static LOCK: Mutex<()> = Mutex::new(());

fn rec() -> &'static LogicRecord {
    unsafe { &*record() }
}

fn events() -> Vec<i32> {
    let r = rec();
    let count = r.event_count.max(0) as usize;
    r.events[..count.min(512)].to_vec()
}

unsafe fn run(logic: &mut LogicClass) {
    set_active_logic(logic);
    LogicClass::AI(logic);
}

#[test]
fn shipped_constants_are_pinned() {
    assert_eq!(HousesType_HOUSE_GOOD as i32, 8);
    assert_eq!(HousesType_HOUSE_BAD as i32, 9);
    assert_eq!(HousesType_HOUSE_NEUTRAL as i32, 10);
    assert_eq!(HousesType_HOUSE_JP as i32, 11);
    assert_eq!(HousesType_HOUSE_MULTI1 as i32, 12);
    assert_eq!(HousesType_HOUSE_MULTI6 as i32, 17);
    assert_eq!(HousesType_HOUSE_COUNT as i32, 20);
    assert_eq!(HousesType_HOUSE_FIRST as i32, 0);
    assert_eq!(GameEnum_GAME_NORMAL as i32, 0);
    assert_eq!(GameEnum_GAME_GLYPHX_MULTIPLAYER as i32, 8);
    assert_eq!(TEventType_TEVENT_TIME as i32, 13);
    assert_eq!(TEventType_TEVENT_MISSION_TIMER_EXPIRED as i32, 14);
    assert_eq!(TEventType_TEVENT_GLOBAL_SET as i32, 27);
    assert_eq!(TEventType_TEVENT_GLOBAL_CLEAR as i32, 28);
    assert_eq!(TEventType_TEVENT_ALL_BRIDGES_DESTROYED as i32, 31);
    assert_eq!(VoxType_VOX_TIME_1 as i32, 85);
    assert_eq!(VoxType_VOX_TIME_40 as i32, 77);
    assert_eq!(VocType_VOC_KABOOM15 as i32, 51);
    assert_eq!(WarheadType_WARHEAD_AP as i32, 2);
    assert_eq!(TICKS_PER_SECOND, 15);
    assert_eq!(TICKS_PER_MINUTE, 900);
}

/// `LOGIC.CPP:209-238`: the five-event trigger scan and the `continue` on a
/// true `Spring`.
#[test]
fn trigger_scan_orders_the_shipped_events() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        reset_fixture();
        set_frame(100);
        set_flags(true, true);
        set_timer(0, 0, 100);
        add_trigger(0);
        add_trigger(1);
        add_trigger(2);
        set_spring_true(1, TEventType_TEVENT_GLOBAL_CLEAR as i32);

        let mut logic = LogicClass::default();
        run(&mut logic);

        // LOGIC.CPP: the five-event scan per trigger, with trigger 1 skipping
        // the rest after TEVENT_GLOBAL_CLEAR springs true.
        assert_eq!(rec().trigger_springs, 12);
        let spring = |event: i32| 5 * 100000 + event;
        let expected = vec![
            15 * 100000,                 // Scen.Do_Fade_AI
            spring(TEventType_TEVENT_GLOBAL_SET as i32),
            spring(TEventType_TEVENT_GLOBAL_CLEAR as i32),
            spring(TEventType_TEVENT_ALL_BRIDGES_DESTROYED as i32),
            spring(TEventType_TEVENT_TIME as i32),
            spring(TEventType_TEVENT_MISSION_TIMER_EXPIRED as i32),
            spring(TEventType_TEVENT_GLOBAL_SET as i32),
            spring(TEventType_TEVENT_GLOBAL_CLEAR as i32),
            spring(TEventType_TEVENT_GLOBAL_SET as i32),
            spring(TEventType_TEVENT_GLOBAL_CLEAR as i32),
            spring(TEventType_TEVENT_ALL_BRIDGES_DESTROYED as i32),
            spring(TEventType_TEVENT_TIME as i32),
            spring(TEventType_TEVENT_MISSION_TIMER_EXPIRED as i32),
            10 * 100000 + 1,             // Map.Flag_To_Redraw(true)
            16 * 100000,                 // ChronalVortex.AI
            12 * 100000,                 // HouseClass::Recalc_Attributes
            9 * 100000,                  // Map.Logic
        ];
        assert_eq!(events(), expected);
    }
}

/// `LOGIC.CPP:241-265`: the nine one-minute multiples and
/// `Map.FlasherTimer = 7`.
#[test]
fn mission_timer_speaks_the_shipped_reminders() {
    let _guard = LOCK.lock().unwrap();
    let cases = [
        (1 * TICKS_PER_MINUTE, VoxType_VOX_TIME_1),
        (2 * TICKS_PER_MINUTE, VoxType_VOX_TIME_2),
        (3 * TICKS_PER_MINUTE, VoxType_VOX_TIME_3),
        (4 * TICKS_PER_MINUTE, VoxType_VOX_TIME_4),
        (5 * TICKS_PER_MINUTE, VoxType_VOX_TIME_5),
        (10 * TICKS_PER_MINUTE, VoxType_VOX_TIME_10),
        (20 * TICKS_PER_MINUTE, VoxType_VOX_TIME_20),
        (30 * TICKS_PER_MINUTE, VoxType_VOX_TIME_30),
        (40 * TICKS_PER_MINUTE, VoxType_VOX_TIME_40),
    ];
    for (value, voice) in cases {
        unsafe {
            reset_fixture();
            set_frame(50);
            set_timer(0, value as u32, 50);
            let mut logic = LogicClass::default();
            run(&mut logic);
            assert_eq!(rec().speak_calls, 1, "timer {value}");
            assert_eq!(rec().speak_last, voice as i32, "timer {value}");
            assert_eq!(map_flasher(), 7, "timer {value}");
            assert_eq!(timer_active(0), 1, "timer {value}");
        }
    }
    unsafe {
        reset_fixture();
        set_frame(50);
        set_timer(0, 1234, 50);
        let mut logic = LogicClass::default();
        run(&mut logic);
        assert_eq!(rec().speak_calls, 0);
        assert_eq!(map_flasher(), 0);
    }
}

/// `LOGIC.CPP:271-274`: the stop and `Flag_To_Redraw(true)`.
#[test]
fn active_timer_at_zero_stops_and_redraws() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        reset_fixture();
        set_frame(200);
        set_timer(0, 0, 200);
        let mut logic = LogicClass::default();
        run(&mut logic);
        assert_eq!(timer_active(0), 0);
        assert_eq!(rec().map_redraw, 1);
        assert!(events().contains(&(10 * 100000 + 1)));
    }
}

/// `LOGIC.CPP:280-284`: `TICKS_PER_MINUTE * Rule.ShroudRate` and the
/// normal-game encroach.
#[test]
fn shadow_growth_encroaches_the_shipped_house() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        reset_fixture();
        set_frame(10);
        set_shadow(true, 0x00008000);
        set_timer(1, 0, 10);
        set_game(GameEnum_GAME_NORMAL as i32);
        set_house(HousesType_HOUSE_GOOD as i32, true, true, true);
        set_player_ptr(HousesType_HOUSE_GOOD as i32);
        let mut logic = LogicClass::default();
        run(&mut logic);
        assert_eq!(rec().map_encroach, 1);
        assert!(events().contains(&(11 * 100000 + HousesType_HOUSE_GOOD as i32)));
        // TICKS_PER_MINUTE * fixed 0.5
        assert_eq!(timer_value(1), 450);
    }
}

/// `LOGIC.CPP:285-296`: the GlyphX player loop and the `IsHuman` gate.
#[test]
fn shadow_growth_in_multiplayer_encroaches_only_humans() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        reset_fixture();
        set_frame(10);
        set_shadow(true, 0x00010000);
        set_timer(1, 0, 10);
        set_game(GameEnum_GAME_GLYPHX_MULTIPLAYER as i32);
        set_house(HousesType_HOUSE_GOOD as i32, true, true, true);
        set_house(HousesType_HOUSE_MULTI1 as i32, true, true, true);
        set_house(HousesType_HOUSE_MULTI2 as i32, true, true, false);
        add_player(HousesType_HOUSE_GOOD as i32);
        add_player(HousesType_HOUSE_MULTI1 as i32);
        add_player(HousesType_HOUSE_MULTI2 as i32);
        let mut logic = LogicClass::default();
        run(&mut logic);
        assert_eq!(rec().map_encroach, 2);
        let event = events();
        assert!(event.contains(&(11 * 100000 + HousesType_HOUSE_GOOD as i32)));
        assert!(event.contains(&(11 * 100000 + HousesType_HOUSE_MULTI1 as i32)));
        assert!(!event.contains(&(11 * 100000 + HousesType_HOUSE_MULTI2 as i32)));
    }
}

/// `LOGIC.CPP:308-360`: the sound/shake and the
/// `Class_Of().MaxStrength * QuakeDamagePercent` damage gate.
#[test]
fn time_quake_damages_the_active_objects() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        reset_fixture();
        set_frame(0);
        set_quake(true, 0x00008000);
        let mut logic = LogicClass::default();
        add_object(&mut logic, 0, true, false, false, 100, 200);
        add_object(&mut logic, 1, false, false, false, 100, 200);
        add_object(&mut logic, 2, true, true, false, 100, 200);
        add_object(&mut logic, 3, true, false, false, 0, 200);
        add_object(&mut logic, 4, true, false, false, 50, 101);
        run(&mut logic);
        assert_eq!(rec().take_damage_calls, 2);
        // 200 * 0.5 = 100 and 101 * 0.5 rounds to 51.
        assert_eq!(rec().take_damage_total, 151);
        assert!(events().contains(&(13 * 100000 + 100)));
        assert!(events().contains(&(13 * 100000 + 51)));
        assert!(events().contains(&(7 * 100000 + VocType_VOC_KABOOM15 as i32)));
        assert!(events().contains(&(8 * 100000 + 8)));
    }
}

/// `LOGIC.CPP:345-361`: the object AI call and the `count_diff` correction.
#[test]
fn object_removal_corrects_the_index() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        reset_fixture();
        let mut logic = LogicClass::default();
        add_object(&mut logic, 10, true, false, false, 10, 10);
        add_object(&mut logic, 11, true, false, false, 10, 10);
        add_object(&mut logic, 12, true, false, false, 10, 10);
        set_remove_on_ai(11);
        run(&mut logic);
        assert_eq!(logic_count(&mut logic), 2);
        assert_eq!(object_id(&mut logic, 0), 10);
        assert_eq!(object_id(&mut logic, 1), 12);
        let object_events: Vec<i32> = events()
            .into_iter()
            .filter(|event| *event / 100000 == 1)
            .collect();
        assert_eq!(
            object_events,
            vec![1 * 100000 + 10, 1 * 100000 + 11, 1 * 100000 + 12]
        );
    }
}

/// `LOGIC.CPP:441-455`: the trigger-list purge.
#[test]
fn detach_purges_only_the_matching_trigger() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        reset_fixture();
        add_trigger(0);
        add_trigger(1);
        add_trigger(2);
        let mut logic = LogicClass::default();
        LogicClass::Detach(
            &mut logic,
            Build_Target_3(RTTIType_RTTI_TRIGGER, 1),
            true,
        );
        assert_eq!(trigger_count(), 2);
        assert_eq!(trigger_id(0), 0);
        assert_eq!(trigger_id(1), 2);
        LogicClass::Detach(
            &mut logic,
            Build_Target_3(RTTIType_RTTI_UNIT, 0),
            true,
        );
        assert_eq!(trigger_count(), 2);
    }
}

/// `LOGIC.CPP:470-476`: the recent-bit clear.
#[test]
fn clear_recently_created_bits_clears_the_flags() {
    let _guard = LOCK.lock().unwrap();
    unsafe {
        reset_fixture();
        let mut logic = LogicClass::default();
        add_object(&mut logic, 0, true, false, true, 10, 10);
        add_object(&mut logic, 1, true, false, false, 10, 10);
        LogicClass::Clear_Recently_Created_Bits(&mut logic);
        assert_eq!(object_recently(&logic, 0), 0);
        assert_eq!(object_recently(&logic, 1), 0);
    }
}

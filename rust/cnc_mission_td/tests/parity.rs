// read off the shipped function, not guessed
//
// `TIBERIANDAWN/MISSION.CPP:46-474` and `MISSION.H:43-140`. The mission
// numbering is `DEFINES.H:485-513`, the clock `DEFINES.H:2146-2147`, the
// countdown timer `FTIMER.H:41-87`, and the base surface `OBJECT.H:58-127`.
// The base `ObjectClass::AI` is the object-model runtime; the differential
// records the call instead, and these tests pin the shipped ordering.

use cnc_mission_td::{
    Mission, MISSION_AMBUSH, MISSION_ATTACK, MISSION_CAPTURE, MISSION_CONSTRUCTION, MISSION_COUNT,
    MISSION_DECONSTRUCTION, MISSION_ENTER, MISSION_FIRST, MISSION_GUARD, MISSION_GUARD_AREA,
    MISSION_HARVEST, MISSION_HUNT, MISSION_MISSILE, MISSION_MOVE, MISSION_NONE, MISSION_REPAIR,
    MISSION_RESCUE, MISSION_RETREAT, MISSION_RETURN, MISSION_SABOTAGE, MISSION_SLEEP,
    MISSION_STICKY, MISSION_STOP, MISSION_TIMED_HUNT, MISSION_UNLOAD, TICKS_PER_MINUTE,
    TICKS_PER_SECOND,
};

/// The frame clock is process-global (the differential needs that), so every
/// test that advances it holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn the_mission_enumeration_is_the_shipped_one() {
    assert_eq!(MISSION_NONE, -1);
    assert_eq!(MISSION_FIRST, 0);
    assert_eq!(MISSION_SLEEP, 0);
    assert_eq!(MISSION_ATTACK, 1);
    assert_eq!(MISSION_MOVE, 2);
    assert_eq!(MISSION_RETREAT, 3);
    assert_eq!(MISSION_GUARD, 4);
    assert_eq!(MISSION_STICKY, 5);
    assert_eq!(MISSION_ENTER, 6);
    assert_eq!(MISSION_CAPTURE, 7);
    assert_eq!(MISSION_HARVEST, 8);
    assert_eq!(MISSION_GUARD_AREA, 9);
    assert_eq!(MISSION_RETURN, 10);
    assert_eq!(MISSION_STOP, 11);
    assert_eq!(MISSION_AMBUSH, 12);
    assert_eq!(MISSION_HUNT, 13);
    assert_eq!(MISSION_TIMED_HUNT, 14);
    assert_eq!(MISSION_UNLOAD, 15);
    assert_eq!(MISSION_SABOTAGE, 16);
    assert_eq!(MISSION_CONSTRUCTION, 17);
    assert_eq!(MISSION_DECONSTRUCTION, 18);
    assert_eq!(MISSION_REPAIR, 19);
    assert_eq!(MISSION_RESCUE, 20);
    assert_eq!(MISSION_MISSILE, 21);
    assert_eq!(MISSION_COUNT, 22);

    assert_eq!(TICKS_PER_SECOND, 15);
    assert_eq!(TICKS_PER_MINUTE, 900);
}

#[test]
fn the_flattened_layout_is_the_shipped_one() {
    // `ObjectClass` is a `short` and the recorder; `MissionClass` appends
    // three `char` missions, the `char` status, and the two four-byte timer
    // counters.
    assert_eq!(std::mem::size_of::<cnc_mission_td::ObjectClass>(), 8);
    assert_eq!(
        std::mem::size_of::<cnc_mission_td::TCountDownTimerClass>(),
        8
    );
    // short + i32 + three i8 + char + padding + 8 = 20 bytes.
    assert_eq!(std::mem::size_of::<cnc_mission_td::MissionClass>(), 20);
}

#[test]
fn the_default_constructor_zeroes_and_nones() {
    let _serial = serial();
    cnc_mission_td::set_frame(0);

    let mission = Mission::new();
    assert_eq!(mission.mission(), MISSION_NONE);
    assert_eq!(mission.suspended_mission(), MISSION_NONE);
    assert_eq!(mission.mission_queue(), MISSION_NONE);
    assert_eq!(mission.status(), 0);
    assert_eq!(mission.strength(), 0);
    assert_eq!(mission.ai_calls(), 0);
    assert_eq!(mission.timer_delay(), 0);
    assert_eq!(mission.timer_value(), 0);
    assert_eq!(mission.timer_started(), 0);
}

#[test]
fn get_mission_falls_back_to_the_queue() {
    let _serial = serial();
    let mut mission = Mission::new();

    mission.set_mission(MISSION_GUARD);
    assert_eq!(mission.get_mission(), MISSION_GUARD);
    assert_eq!(mission.mission_queue(), MISSION_NONE);

    // `MISSION.CPP:115-118`: a `MISSION_NONE` current mission answers the
    // queue.
    mission.set_mission(MISSION_NONE);
    mission.assign_mission(MISSION_ATTACK);
    assert_eq!(mission.get_mission(), MISSION_ATTACK);
}

#[test]
fn assign_mission_only_queues_a_different_non_none_mission() {
    let _serial = serial();
    let mut mission = Mission::new();

    mission.assign_mission(MISSION_NONE);
    assert_eq!(mission.mission_queue(), MISSION_NONE);

    mission.assign_mission(MISSION_MOVE);
    assert_eq!(mission.mission_queue(), MISSION_MOVE);

    // Assigning the current mission does nothing.
    mission.set_mission(MISSION_MOVE);
    mission.assign_mission(MISSION_MOVE);
    assert_eq!(mission.mission_queue(), MISSION_NONE);
}

#[test]
fn commence_takes_the_queue_and_resets_the_timer_and_status() {
    let _serial = serial();
    cnc_mission_td::set_frame(100);

    let mut mission = Mission::new();
    assert!(!mission.commence());

    mission.assign_mission(MISSION_HARVEST);
    mission.set_timer(450);

    assert!(mission.commence());
    assert_eq!(mission.mission(), MISSION_HARVEST);
    assert_eq!(mission.mission_queue(), MISSION_NONE);
    assert_eq!(mission.timer_delay(), 0);
    assert_eq!(mission.status(), 0);
}

#[test]
fn the_ai_runs_the_base_first_and_rearms_the_mission_timer() {
    let _serial = serial();
    cnc_mission_td::set_frame(0);

    let mut mission = Mission::new();
    mission.set_strength(1);
    mission.set_mission(MISSION_GUARD);
    mission.set_timer(0);

    mission.ai();
    assert_eq!(mission.ai_calls(), 1, "the base AI ran first");
    assert_eq!(mission.timer_delay(), 450);

    // The timer is now armed: a second AI on the same frame does nothing.
    mission.ai();
    assert_eq!(mission.ai_calls(), 2);
    assert_eq!(mission.timer_delay(), 450);

    // 450 frames later it expires and re-arms.
    cnc_mission_td::set_frame(450);
    mission.ai();
    assert_eq!(mission.ai_calls(), 3);
    assert_eq!(mission.timer_delay(), 450);
}

#[test]
fn the_ai_does_nothing_without_strength() {
    let _serial = serial();
    cnc_mission_td::set_frame(0);

    let mut mission = Mission::new();
    mission.set_strength(0);
    mission.set_mission(MISSION_ATTACK);
    mission.set_timer(0);

    mission.ai();
    assert_eq!(mission.ai_calls(), 1);
    assert_eq!(mission.timer_delay(), 0, "no mission ran");
}

#[test]
fn every_mission_stub_is_thirty_seconds() {
    let _serial = serial();
    let mut mission = Mission::new();
    for mission_type in MISSION_FIRST..MISSION_COUNT {
        assert_eq!(
            mission.mission_delay(mission_type),
            TICKS_PER_SECOND * 30,
            "mission {} delay",
            mission_type
        );
    }
    // `MISSION_NONE` is the `default` arm, which answers `Mission_Sleep`.
    assert_eq!(mission.mission_delay(MISSION_NONE), TICKS_PER_SECOND * 30);
}

#[test]
fn the_name_table_is_the_shipped_twenty_two_slots() {
    let _serial = serial();
    let names = [
        "Sleep",
        "Attack",
        "Move",
        "Retreat",
        "Guard",
        "Sticky",
        "Enter",
        "Capture",
        "Harvest",
        "Area Guard",
        "Return",
        "Stop",
        "Ambush",
        "Hunt",
        "Timed Hunt",
        "Unload",
        "Sabotage",
        "Construction",
        "Selling",
        "Repair",
        "Rescue",
        "Missile",
    ];
    for (index, name) in names.iter().enumerate() {
        let mission_type = index as i8;
        assert_eq!(Mission::mission_name(mission_type), *name);
        assert_eq!(Mission::mission_from_name(Some(name)), mission_type);
    }
    assert_eq!(Mission::mission_name(MISSION_NONE), "None");
    assert_eq!(Mission::mission_from_name(None), MISSION_NONE);
    assert_eq!(
        Mission::mission_from_name(Some("not a mission")),
        MISSION_NONE
    );
    // The compare is case-insensitive, like the shipped `stricmp`.
    assert_eq!(Mission::mission_from_name(Some("gUaRd")), MISSION_GUARD);
}

#[test]
fn override_suspends_the_queue_then_the_current_mission() {
    let _serial = serial();
    let mut mission = Mission::new();

    mission.set_mission(MISSION_GUARD);
    mission.assign_mission(MISSION_HARVEST);
    mission.override_mission(MISSION_ATTACK);
    assert_eq!(mission.suspended_mission(), MISSION_HARVEST);
    assert_eq!(mission.mission_queue(), MISSION_ATTACK);

    assert!(mission.restore_mission());
    assert_eq!(mission.suspended_mission(), MISSION_NONE);
    assert_eq!(mission.mission_queue(), MISSION_HARVEST);
    assert!(!mission.restore_mission());

    // With no queued mission the current one is suspended. `Assign_Mission`
    // only queues a *different* mission (`MISSION.CPP:329-338`), so restoring
    // before the override has commenced leaves the override queued and does
    // not re-queue the suspended mission -- the shipped quirk.
    let mut mission = Mission::new();
    mission.set_mission(MISSION_STOP);
    mission.override_mission(MISSION_RETREAT);
    assert_eq!(mission.suspended_mission(), MISSION_STOP);
    assert_eq!(mission.mission_queue(), MISSION_RETREAT);
    assert!(mission.restore_mission());
    assert_eq!(mission.mission_queue(), MISSION_RETREAT);

    // Once the override has commenced, the current mission differs and the
    // restore queues the suspended one.
    let mut mission = Mission::new();
    mission.set_mission(MISSION_STOP);
    mission.override_mission(MISSION_RETREAT);
    assert!(mission.commence());
    assert_eq!(mission.mission(), MISSION_RETREAT);
    assert!(mission.restore_mission());
    assert_eq!(mission.mission_queue(), MISSION_STOP);
}

#[test]
fn the_timer_counts_down_against_the_frame_clock() {
    let _serial = serial();
    cnc_mission_td::set_frame(10);

    let mut mission = Mission::new();
    mission.set_timer(450);
    assert_eq!(mission.timer_started(), 10);
    assert_eq!(mission.timer_value(), 450);

    cnc_mission_td::set_frame(200);
    assert_eq!(mission.timer_value(), 260);

    cnc_mission_td::set_frame(1000);
    assert_eq!(mission.timer_value(), 0, "clamped, never negative");
}

// read off the shipped function, not guessed
//
// `REDALERT/MISSION.CPP:48-570` and `MISSION.H:48-197`. The mission numbering
// is `DEFINES.H:485-513`, the rtti numbering `DEFINES.H:421-456`, the clock
// `DEFINES.H:2146-2147`, the timer `FTIMER.H:101-575`, `fixed`
// `FIXED.H:81-206`, the name table `CONST.CPP:80-103`, and the base surface
// `OBJECT.H:58-140`. The base `ObjectClass::AI` is the object-model runtime;
// the differential records the call instead, and these tests pin the shipped
// ordering.

use cnc_mission::{
    control, control_reset, is_recruitable, ini_reset, ini_set, Mission, RTTI_COUNT,
    RTTI_INFANTRY, RTTI_NONE, RTTI_UNIT, RTTI_VESSEL, TICKS_PER_MINUTE,
    TICKS_PER_SECOND, MISSION_AMBUSH, MISSION_ATTACK, MISSION_CAPTURE,
    MISSION_CONSTRUCTION, MISSION_COUNT, MISSION_DECONSTRUCTION, MISSION_ENTER,
    MISSION_FIRST, MISSION_GUARD, MISSION_GUARD_AREA, MISSION_HARMLESS,
    MISSION_HARVEST, MISSION_HUNT, MISSION_MISSILE, MISSION_MOVE, MISSION_NONE,
    MISSION_QMOVE, MISSION_REPAIR, MISSION_RESCUE, MISSION_RETREAT,
    MISSION_RETURN, MISSION_SABOTAGE, MISSION_SLEEP, MISSION_STICKY,
    MISSION_STOP, MISSION_UNLOAD,
};

/// The frame clock and the control table are process-global (the differential
/// needs that), so every test that touches them holds this.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh(rtti: u8) -> Mission {
    Mission::new(rtti, 1)
}

#[test]
fn the_mission_enumeration_is_the_shipped_one() {
    assert_eq!(MISSION_NONE, -1);
    assert_eq!(MISSION_FIRST, 0);
    assert_eq!(MISSION_SLEEP, 0);
    assert_eq!(MISSION_ATTACK, 1);
    assert_eq!(MISSION_MOVE, 2);
    assert_eq!(MISSION_QMOVE, 3);
    assert_eq!(MISSION_RETREAT, 4);
    assert_eq!(MISSION_GUARD, 5);
    assert_eq!(MISSION_STICKY, 6);
    assert_eq!(MISSION_ENTER, 7);
    assert_eq!(MISSION_CAPTURE, 8);
    assert_eq!(MISSION_HARVEST, 9);
    assert_eq!(MISSION_GUARD_AREA, 10);
    assert_eq!(MISSION_RETURN, 11);
    assert_eq!(MISSION_STOP, 12);
    assert_eq!(MISSION_AMBUSH, 13);
    assert_eq!(MISSION_HUNT, 14);
    assert_eq!(MISSION_UNLOAD, 15);
    assert_eq!(MISSION_SABOTAGE, 16);
    assert_eq!(MISSION_CONSTRUCTION, 17);
    assert_eq!(MISSION_DECONSTRUCTION, 18);
    assert_eq!(MISSION_REPAIR, 19);
    assert_eq!(MISSION_RESCUE, 20);
    assert_eq!(MISSION_MISSILE, 21);
    assert_eq!(MISSION_HARMLESS, 22);
    assert_eq!(MISSION_COUNT, 23);

    assert_eq!(TICKS_PER_SECOND, 15);
    assert_eq!(TICKS_PER_MINUTE, 900);
}

#[test]
fn the_rtti_enumeration_is_the_shipped_one() {
    assert_eq!(RTTI_NONE, 0);
    assert_eq!(RTTI_INFANTRY, 13);
    assert_eq!(RTTI_UNIT, 28);
    assert_eq!(RTTI_VESSEL, 30);
    assert_eq!(RTTI_COUNT, 32);
}

#[test]
fn the_constructor_stores_the_rtti_and_nones_the_mission() {
    let _serial = serial();
    cnc_mission::set_frame(0);

    let mission = fresh(RTTI_INFANTRY);
    assert_eq!(mission.rtti(), RTTI_INFANTRY);
    assert_eq!(mission.what_am_i(), RTTI_INFANTRY);
    assert_eq!(mission.mission(), MISSION_NONE);
    assert_eq!(mission.suspended_mission(), MISSION_NONE);
    assert_eq!(mission.mission_queue(), MISSION_NONE);
    assert_eq!(mission.status(), 0);
    assert_eq!(mission.strength(), 0);
    assert_eq!(mission.height(), 0);
    assert_eq!(mission.ai_calls(), 0);
    assert_eq!(mission.timer_delay(), 0);
    assert_eq!(mission.timer_value(), 0);
    assert_eq!(mission.timer_started(), 0);
}

#[test]
fn get_mission_falls_back_to_the_queue() {
    let _serial = serial();
    let mut mission = fresh(RTTI_NONE);

    mission.set_mission(MISSION_GUARD);
    assert_eq!(mission.get_mission(), MISSION_GUARD);

    mission.set_mission(MISSION_NONE);
    mission.assign_mission(MISSION_ATTACK);
    assert_eq!(mission.get_mission(), MISSION_ATTACK);
}

#[test]
fn assign_mission_translates_qmove_and_skips_none_and_same() {
    let _serial = serial();
    let mut mission = fresh(RTTI_NONE);

    mission.assign_mission(MISSION_NONE);
    assert_eq!(mission.mission_queue(), MISSION_NONE);

    // `MISSION.CPP:355-357`: QMOVE becomes MOVE before the difference test.
    mission.assign_mission(MISSION_QMOVE);
    assert_eq!(mission.mission_queue(), MISSION_MOVE);

    // `Set_Mission` clears the queue; assigning the current mission then
    // does nothing (`MISSION.CPP:363-365`).
    mission.set_mission(MISSION_MOVE);
    mission.assign_mission(MISSION_MOVE);
    assert_eq!(mission.mission_queue(), MISSION_NONE);
}

#[test]
fn commence_takes_the_queue_and_resets_the_timer_and_status() {
    let _serial = serial();
    cnc_mission::set_frame(100);

    let mut mission = fresh(RTTI_NONE);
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
fn the_ai_paralyses_the_three_ground_types_above_ground() {
    let _serial = serial();
    cnc_mission::set_frame(0);

    for rtti in [RTTI_INFANTRY, RTTI_UNIT, RTTI_VESSEL] {
        let mut mission = fresh(rtti);
        mission.set_strength(1);
        mission.set_height(1);
        mission.set_mission(MISSION_ATTACK);
        mission.set_timer(0);
        mission.ai();
        assert_eq!(mission.ai_calls(), 1, "the base AI ran first");
        assert_eq!(mission.timer_delay(), 0, "the mission did not run");

        // At ground level the mission runs.
        mission.set_height(0);
        mission.ai();
        assert_eq!(mission.timer_delay(), 450);
    }

    // Any other rtti ignores the height.
    let mut other = fresh(RTTI_NONE);
    other.set_strength(1);
    other.set_height(10);
    other.set_mission(MISSION_ATTACK);
    other.set_timer(0);
    other.ai();
    assert_eq!(other.timer_delay(), 450);
}

#[test]
fn the_ai_gates_on_strength_and_rearms_the_timer() {
    let _serial = serial();
    cnc_mission::set_frame(0);

    let mut mission = fresh(RTTI_NONE);
    mission.set_strength(0);
    mission.set_mission(MISSION_ATTACK);
    mission.set_timer(0);
    mission.ai();
    assert_eq!(mission.ai_calls(), 1);
    assert_eq!(mission.timer_delay(), 0);

    mission.set_strength(1);
    mission.ai();
    assert_eq!(mission.timer_delay(), 450);

    // The timer is live: a second AI on the same frame does nothing.
    mission.ai();
    assert_eq!(mission.ai_calls(), 3);
    assert_eq!(mission.timer_delay(), 450);

    cnc_mission::set_frame(450);
    mission.ai();
    assert_eq!(mission.ai_calls(), 4);
    assert_eq!(mission.timer_delay(), 450);
}

#[test]
fn every_mission_stub_is_thirty_seconds() {
    let _serial = serial();
    let mut mission = fresh(RTTI_NONE);
    for mission_type in MISSION_FIRST..MISSION_COUNT {
        assert_eq!(
            mission.mission_delay(mission_type),
            TICKS_PER_SECOND * 30,
            "mission {} delay",
            mission_type
        );
    }
    assert_eq!(mission.mission_delay(MISSION_NONE), TICKS_PER_SECOND * 30);
}

#[test]
fn the_name_table_is_the_shipped_twenty_three_slots() {
    let _serial = serial();
    let names = [
        "Sleep",
        "Attack",
        "Move",
        "QMove",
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
        "Unload",
        "Sabotage",
        "Construction",
        "Selling",
        "Repair",
        "Rescue",
        "Missile",
        "Harmless",
    ];
    for (index, name) in names.iter().enumerate() {
        let mission_type = index as i8;
        assert_eq!(Mission::mission_name(mission_type), *name);
        assert_eq!(Mission::mission_from_name(Some(name)), mission_type);
    }
    assert_eq!(Mission::mission_name(MISSION_NONE), "None");
    assert_eq!(Mission::mission_from_name(None), MISSION_NONE);
    assert_eq!(Mission::mission_from_name(Some("nope")), MISSION_NONE);
    assert_eq!(Mission::mission_from_name(Some("qMoVe")), MISSION_QMOVE);
}

#[test]
fn override_suspends_the_queue_then_the_current_mission() {
    let _serial = serial();
    let mut mission = fresh(RTTI_NONE);

    mission.set_mission(MISSION_GUARD);
    mission.assign_mission(MISSION_HARVEST);
    mission.override_mission(MISSION_ATTACK);
    assert_eq!(mission.suspended_mission(), MISSION_HARVEST);
    assert_eq!(mission.mission_queue(), MISSION_ATTACK);
    assert!(mission.restore_mission());
    assert_eq!(mission.suspended_mission(), MISSION_NONE);
    assert_eq!(mission.mission_queue(), MISSION_HARVEST);
    assert!(!mission.restore_mission());

    let mut mission = fresh(RTTI_NONE);
    mission.set_mission(MISSION_STOP);
    mission.override_mission(MISSION_RETREAT);
    assert_eq!(mission.suspended_mission(), MISSION_STOP);
    // The shipped `Assign_Mission` only queues a different mission, so
    // restoring before the override commenced leaves the override queued.
    assert_eq!(mission.mission_queue(), MISSION_RETREAT);
    assert!(mission.restore_mission());
    assert_eq!(mission.mission_queue(), MISSION_RETREAT);

    let mut mission = fresh(RTTI_NONE);
    mission.set_mission(MISSION_STOP);
    mission.override_mission(MISSION_RETREAT);
    assert!(mission.commence());
    assert!(mission.restore_mission());
    assert_eq!(mission.mission_queue(), MISSION_STOP);
}

#[test]
fn the_mission_control_defaults_are_the_shipped_ones() {
    let _serial = serial();
    for index in 0..MISSION_COUNT as usize {
        control_reset(index);
        let entry = control(index);
        assert_eq!(entry.Mission, MISSION_NONE);
        assert_eq!(entry.IsNoThreat, 0);
        assert_eq!(entry.IsZombie, 0);
        assert_eq!(entry.IsRecruitable, 1);
        assert_eq!(entry.IsParalyzed, 0);
        assert_eq!(entry.IsRetaliate, 1);
        assert_eq!(entry.IsScatter, 1);
        // `.016` is 16/1000 in the shipped 16.16 word: 16 * 65536 / 1000.
        assert_eq!(entry.Rate.Raw, 16 * 65536 / 1000);
        assert_eq!(entry.AARate.Raw, 16 * 65536 / 1000);
    }
    // `TICKS_PER_MINUTE * .016` rounds to 14.
    assert_eq!(
        unsafe { cnc_mission::MissionControlClass::Normal_Delay(&raw const *control(0)) },
        14
    );
}

#[test]
fn is_recruitable_reads_the_table() {
    let _serial = serial();
    for index in 0..MISSION_COUNT as usize {
        control_reset(index);
    }
    assert!(is_recruitable(MISSION_NONE));
    for mission in MISSION_FIRST..MISSION_COUNT {
        assert!(is_recruitable(mission), "default recruitable");
    }

    control(MISSION_ATTACK as usize).IsRecruitable = 0;
    assert!(!is_recruitable(MISSION_ATTACK));
    assert!(is_recruitable(MISSION_GUARD));
    // `MISSION_NONE` is always recruitable, before the table lookup.
    control_reset(MISSION_ATTACK as usize);
}

#[test]
fn read_ini_reads_the_present_section_and_falls_back_to_rate() {
    let _serial = serial();
    control_reset(0);
    {
        let entry = control(0);
        entry.Mission = MISSION_GUARD;
    }

    // `MISSION.CPP:557-583`: absent section answers false.
    ini_reset();
    let mut absent: cnc_mission::CCINIClass = unsafe { std::mem::zeroed() };
    assert_eq!(
        unsafe {
            cnc_mission::MissionControlClass::Read_INI(
                &raw mut *control(0),
                &raw mut absent,
            )
        },
        false
    );

    // Present section: the six booleans and the two fixed readers.
    ini_reset();
    ini_set("Guard", "NoThreat", "Y");
    ini_set("Guard", "Zombie", "T");
    ini_set("Guard", "Recruitable", "N");
    ini_set("Guard", "Paralyzed", "1");
    ini_set("Guard", "Retaliate", "F");
    ini_set("Guard", "Scatter", "0");
    ini_set("Guard", "Rate", ".020");

    let mut ini: cnc_mission::CCINIClass = unsafe { std::mem::zeroed() };
    let read = unsafe {
        cnc_mission::MissionControlClass::Read_INI(&raw mut *control(0), &raw mut ini)
    };
    assert!(read);
    {
        let entry = control(0);
        assert_eq!(entry.IsNoThreat, 1);
        assert_eq!(entry.IsZombie, 1);
        assert_eq!(entry.IsRecruitable, 0);
        assert_eq!(entry.IsParalyzed, 1);
        assert_eq!(entry.IsRetaliate, 0);
        assert_eq!(entry.IsScatter, 0);
        assert_eq!(entry.Rate.Raw, 20 * 65536 / 1000);
        // `AARate` is absent: the default zero then falls back to `Rate`.
        assert_eq!(entry.AARate.Raw, entry.Rate.Raw);
    }

    // An explicit `AARate` is kept.
    ini_reset();
    ini_set("Guard", "Rate", ".020");
    ini_set("Guard", "AARate", ".040");
    let read = unsafe {
        cnc_mission::MissionControlClass::Read_INI(&raw mut *control(0), &raw mut ini)
    };
    assert!(read);
    assert_eq!(control(0).AARate.Raw, 40 * 65536 / 1000);
    control_reset(0);
}

#[test]
fn the_timer_counts_down_against_the_frame_clock() {
    let _serial = serial();
    cnc_mission::set_frame(10);

    let mut mission = fresh(RTTI_NONE);
    mission.set_timer(450);
    assert_eq!(mission.timer_started(), 10);
    assert_eq!(mission.timer_value(), 450);

    cnc_mission::set_frame(200);
    assert_eq!(mission.timer_value(), 260);

    cnc_mission::set_frame(1000);
    assert_eq!(mission.timer_value(), 0, "clamped, never negative");
}

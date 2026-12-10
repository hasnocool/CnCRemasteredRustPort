// read off the shipped functions, not guessed
//
// `TIBERIANDAWN/TARGET.CPP:54-529` and `TARGET.H:44-80`. The kind numbering
// is `TARGET.H:44-58`, the word layout `TARGET.H:48-53`, the predicates
// `TARGET.H:55-66`, `Build_Target`/`As_Target` `TARGET.H:74-75`, the pools
// `EXTERNS.H:141-154`, the runtime surface `OBJECT.H:155,170-171` and
// `ABSTRACT.H:61`, and the coordinate helpers `MISCASM.CPP:875-887` and
// `FUNCTION.H:757`.

use cnc_target_td::{
    as_aircraft, as_animation, as_building, as_bullet, as_cell, as_coord, as_infantry,
    as_movement_coord, as_object, as_target, as_team, as_teamtype, as_techno, as_trigger, as_unit,
    build_target, cell_coord, coord_cell, is_target_aircraft, is_target_animation,
    is_target_building, is_target_bullet, is_target_cell, is_target_infantry, is_target_team,
    is_target_teamtype, is_target_template, is_target_terrain, is_target_trigger, is_target_unit,
    reset_pools, set_slot, slot, slot_counts, target_kind, target_legal, target_value,
    KIND_AIRCRAFT, KIND_ANIMATION, KIND_BUILDING, KIND_BULLET, KIND_CELL, KIND_INFANTRY, KIND_NONE,
    KIND_TEAM, KIND_TEAMTYPE, KIND_TEMPLATE, KIND_TERRAIN, KIND_TRIGGER, KIND_UNIT,
    TARGET_MANTISSA, TARGET_NONE,
};

/// The pools are process-global (the differential needs that), so every test
/// that fills them holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn the_kind_numbering_is_the_shipped_one() {
    assert_eq!(KIND_NONE, 0);
    assert_eq!(KIND_CELL, 1);
    assert_eq!(KIND_UNIT, 2);
    assert_eq!(KIND_INFANTRY, 3);
    assert_eq!(KIND_BUILDING, 4);
    assert_eq!(KIND_TERRAIN, 5);
    assert_eq!(KIND_AIRCRAFT, 6);
    assert_eq!(KIND_TEMPLATE, 7);
    assert_eq!(KIND_BULLET, 8);
    assert_eq!(KIND_ANIMATION, 9);
    assert_eq!(KIND_TRIGGER, 10);
    assert_eq!(KIND_TEAM, 11);
    assert_eq!(KIND_TEAMTYPE, 12);
    assert_eq!(TARGET_MANTISSA, 12);
    assert_eq!(std::mem::size_of::<cnc_target_td::TARGET>(), 2);
    assert_eq!(TARGET_NONE, 0);
}

#[test]
fn the_target_word_packs_a_four_bit_kind_over_twelve_bits() {
    let _serial = serial();

    assert_eq!(build_target(KIND_NONE, 0), 0);
    assert_eq!(build_target(KIND_CELL, 5), 0x1005);
    assert_eq!(build_target(KIND_UNIT, 0x0ABC), 0x2ABC);
    assert_eq!(build_target(KIND_TEAMTYPE, 1), 0xC001);

    assert_eq!(as_target(0), 0x1000);
    assert_eq!(as_target(63), 0x103F);
    assert_eq!(as_target(-1), 0xFFFF);

    assert_eq!(target_kind(0x2ABC), KIND_UNIT);
    assert_eq!(target_value(0x2ABC), 0x0ABC);
    assert_eq!(target_kind(0xC001), KIND_TEAMTYPE);
    assert_eq!(target_value(0xC001), 1);
    assert_eq!(target_kind(TARGET_NONE), KIND_NONE);
    assert_eq!(target_value(TARGET_NONE), 0);

    // The shipped predicates are the kind test and nothing else.
    for kind in 0..=12u8 {
        let target = build_target(kind, 7);
        assert_eq!(is_target_cell(target), kind == KIND_CELL);
        assert_eq!(is_target_unit(target), kind == KIND_UNIT);
        assert_eq!(is_target_infantry(target), kind == KIND_INFANTRY);
        assert_eq!(is_target_building(target), kind == KIND_BUILDING);
        assert_eq!(is_target_terrain(target), kind == KIND_TERRAIN);
        assert_eq!(is_target_aircraft(target), kind == KIND_AIRCRAFT);
        assert_eq!(is_target_template(target), kind == KIND_TEMPLATE);
        assert_eq!(is_target_bullet(target), kind == KIND_BULLET);
        assert_eq!(is_target_animation(target), kind == KIND_ANIMATION);
        assert_eq!(is_target_trigger(target), kind == KIND_TRIGGER);
        assert_eq!(is_target_team(target), kind == KIND_TEAM);
        assert_eq!(is_target_teamtype(target), kind == KIND_TEAMTYPE);
    }
}

#[test]
fn every_object_kind_resolves_through_its_own_pool() {
    let _serial = serial();
    unsafe {
        reset_pools();
    }

    for (kind, _name) in [
        (KIND_UNIT, "unit"),
        (KIND_INFANTRY, "infantry"),
        (KIND_BUILDING, "building"),
        (KIND_AIRCRAFT, "aircraft"),
        (KIND_TERRAIN, "terrain"),
        (KIND_BULLET, "bullet"),
        (KIND_ANIMATION, "animation"),
    ] {
        let target = build_target(kind, 3);
        unsafe {
            set_slot(kind as i32, 3, true, false, 0, 0);
        }
        assert_eq!(
            unsafe { as_object(target, true) },
            unsafe { slot(kind as i32, 3) },
            "kind {} resolves to its pool slot",
            kind
        );
        // `As_Object`'s `check_active` filter.
        unsafe {
            set_slot(kind as i32, 3, false, false, 0, 0);
        }
        assert!(
            unsafe { as_object(target, true) }.is_null(),
            "kind {} inactive target is filtered",
            kind
        );
        assert!(
            !unsafe { as_object(target, false) }.is_null(),
            "kind {} inactive target survives check_active false",
            kind
        );
    }
}

#[test]
fn the_concrete_conversions_answer_their_kind_only() {
    let _serial = serial();
    unsafe {
        reset_pools();
        set_slot(KIND_UNIT as i32, 2, true, false, 0, 0);
        set_slot(KIND_INFANTRY as i32, 2, true, false, 0, 0);
        set_slot(KIND_BUILDING as i32, 2, true, false, 0, 0);
        set_slot(KIND_AIRCRAFT as i32, 2, true, false, 0, 0);
        set_slot(KIND_TERRAIN as i32, 2, true, false, 0, 0);
        set_slot(KIND_BULLET as i32, 2, true, false, 0, 0);
        set_slot(KIND_ANIMATION as i32, 2, true, false, 0, 0);
    }

    let unit = build_target(KIND_UNIT, 2);
    let infantry = build_target(KIND_INFANTRY, 2);
    let building = build_target(KIND_BUILDING, 2);
    let aircraft = build_target(KIND_AIRCRAFT, 2);
    let terrain = build_target(KIND_TERRAIN, 2);
    let bullet = build_target(KIND_BULLET, 2);
    let animation = build_target(KIND_ANIMATION, 2);

    assert_eq!(unsafe { as_unit(unit, true) }, unsafe {
        slot(KIND_UNIT as i32, 2) as *mut cnc_target_td::UnitClass
    });
    assert!(unsafe { as_unit(infantry, true) }.is_null());
    assert!(unsafe { as_infantry(unit, true) }.is_null());
    assert!(!unsafe { as_infantry(infantry, true) }.is_null());
    assert!(!unsafe { as_building(building, true) }.is_null());
    assert!(!unsafe { as_aircraft(aircraft, true) }.is_null());
    assert!(!unsafe { as_bullet(bullet, true) }.is_null());
    assert!(!unsafe { as_animation(animation, true) }.is_null());
    assert!(!unsafe { as_object(terrain, true) }.is_null());

    // A value outside the pool capacity answers NULL, like `Raw_Ptr`.
    let out_of_range = build_target(KIND_UNIT, 64);
    assert!(unsafe { as_unit(out_of_range, false) }.is_null());
    assert!(unsafe { as_object(out_of_range, false) }.is_null());
}

#[test]
fn as_techno_keeps_the_is_techno_gate() {
    let _serial = serial();
    unsafe {
        reset_pools();
        set_slot(KIND_BUILDING as i32, 1, true, true, 0, 0);
        set_slot(KIND_UNIT as i32, 1, true, false, 0, 0);
    }

    let building = build_target(KIND_BUILDING, 1);
    let unit = build_target(KIND_UNIT, 1);
    assert!(!unsafe { as_techno(building, true) }.is_null());
    assert!(unsafe { as_techno(unit, true) }.is_null());

    // The predicate is called once for the Techno test.
    assert_eq!(
        unsafe { slot_counts(KIND_BUILDING as i32, 1) }.unwrap().0,
        1
    );

    unsafe {
        set_slot(KIND_BUILDING as i32, 1, false, true, 0, 0);
    }
    assert!(unsafe { as_techno(building, true) }.is_null());
    assert!(!unsafe { as_techno(building, false) }.is_null());
}

#[test]
fn the_non_object_pools_keep_their_active_filter() {
    let _serial = serial();
    unsafe {
        reset_pools();
        set_slot(KIND_TRIGGER as i32, 5, true, false, 0, 0);
        set_slot(KIND_TEAM as i32, 6, true, false, 0, 0);
    }

    let trigger = build_target(KIND_TRIGGER, 5);
    let team = build_target(KIND_TEAM, 6);
    let teamtype = build_target(KIND_TEAMTYPE, 7);

    assert!(!unsafe { as_trigger(trigger, true) }.is_null());
    assert!(!unsafe { as_team(team, true) }.is_null());
    assert!(!unsafe { as_teamtype(teamtype) }.is_null());
    assert!(unsafe { as_trigger(team, true) }.is_null());
    assert!(unsafe { as_team(trigger, true) }.is_null());
    assert!(unsafe { as_teamtype(trigger) }.is_null());

    unsafe {
        set_slot(KIND_TRIGGER as i32, 5, false, false, 0, 0);
        set_slot(KIND_TEAM as i32, 6, false, false, 0, 0);
    }
    assert!(unsafe { as_trigger(trigger, true) }.is_null());
    assert!(!unsafe { as_trigger(trigger, false) }.is_null());
    assert!(unsafe { as_team(team, true) }.is_null());
    assert!(!unsafe { as_team(team, false) }.is_null());
    // Team types have no active test in the shipped function.
    assert!(!unsafe { as_teamtype(teamtype) }.is_null());
}

#[test]
fn target_legal_is_the_shipped_test() {
    let _serial = serial();
    unsafe {
        reset_pools();
        set_slot(KIND_UNIT as i32, 0, true, false, 0, 0);
        set_slot(KIND_INFANTRY as i32, 1, false, false, 0, 0);
    }

    assert!(!target_legal(TARGET_NONE));
    assert!(target_legal(build_target(KIND_CELL, 9)));
    assert!(target_legal(build_target(KIND_UNIT, 0)));
    assert!(!target_legal(build_target(KIND_INFANTRY, 1)));
    // A kind with no object arm is legal: `As_Object` answers NULL.
    assert!(target_legal(build_target(KIND_TEMPLATE, 9)));
    // The value only matters to the object lookups.
    assert!(target_legal(build_target(KIND_CELL, 0)));
}

#[test]
fn the_coordinate_queries_are_recorded() {
    let _serial = serial();
    unsafe {
        reset_pools();
        set_slot(KIND_UNIT as i32, 4, true, false, 0x11223344, 0x55667788);
    }

    let target = build_target(KIND_UNIT, 4);
    assert_eq!(as_coord(target), 0x11223344);
    assert_eq!(as_movement_coord(target), 0x55667788);
    let (techno, target_calls, docking_calls) =
        unsafe { slot_counts(KIND_UNIT as i32, 4) }.unwrap();
    assert_eq!(techno, 0);
    assert_eq!(target_calls, 1);
    assert_eq!(docking_calls, 1);

    // An inactive object is filtered by `Target_Legal` before the query.
    unsafe {
        set_slot(KIND_UNIT as i32, 4, false, false, 0x11223344, 0x55667788);
    }
    assert_eq!(as_coord(target), 0);
    assert_eq!(as_movement_coord(target), 0);
    let (_, target_calls, docking_calls) = unsafe { slot_counts(KIND_UNIT as i32, 4) }.unwrap();
    assert_eq!(target_calls, 1, "the query did not run");
    assert_eq!(docking_calls, 1, "the query did not run");

    // A cell target answers the cell centre, not the object path.
    let cell_target = build_target(KIND_CELL, 64);
    assert_eq!(as_coord(cell_target), cell_coord(64));
    assert_eq!(as_movement_coord(cell_target), cell_coord(64));

    // An unknown target answers zero.
    assert_eq!(as_coord(build_target(KIND_TEMPLATE, 1)), 0);
    assert_eq!(as_movement_coord(build_target(KIND_TEMPLATE, 1)), 0);
}

#[test]
fn as_cell_is_the_coordinate_conversion() {
    let _serial = serial();
    unsafe {
        reset_pools();
        set_slot(KIND_UNIT as i32, 0, true, false, 0x01800080, 0);
    }

    let target = build_target(KIND_UNIT, 0);
    assert_eq!(as_cell(target), coord_cell(0x01800080));
    assert_eq!(as_cell(build_target(KIND_CELL, 64)), 64);
    assert_eq!(as_cell(TARGET_NONE), 0);
}

#[test]
fn coord_cell_inverts_cell_coord() {
    for cell in 0..4096i16 {
        assert_eq!(coord_cell(cell_coord(cell)), cell, "cell {}", cell);
    }
}

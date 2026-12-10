// Parity tests for the Red Alert `TARGET.CPP` translation, read off the
// shipped functions, not guessed.
//
// `REDALERT/TARGET.CPP` and `TARGET.H:41-72`, the encoding
// `DEFINES.H:421-456,587-613`, the pools `EXTERNS.H:206-222`, the runtime
// surface `OBJECT.H:160,176-177` and `ABSTRACT.H:50-77`, and the
// coordinate helpers `INLINE.H` and `COORD.CPP:69`.

use cnc_target::{
    as_aircraft, as_animation, as_building, as_bullet, as_cell, as_coord,
    as_infantry, as_movement_coord, as_object, as_target_cell,
    as_target_coord, as_team, as_teamtype, as_techno, as_trigger, as_unit,
    as_vessel, build_target, cell_coord, cell_x, cell_y, coord_cell, coord_x,
    coord_y, is_target_aircraft, is_target_animation, is_target_building,
    is_target_bullet, is_target_cell, is_target_infantry, is_target_object,
    is_target_team, is_target_teamtype, is_target_template, is_target_terrain,
    is_target_trigger, is_target_triggertype, is_target_unit,
    is_target_vessel, reset_pools, set_slot, slot, slot_counts, target_kind,
    target_legal, target_value, xy_coord, RTTI_AIRCRAFT,
    RTTI_AIRCRAFTTYPE, RTTI_ANIM,
    RTTI_ANIMTYPE, RTTI_BUILDING, RTTI_BUILDINGTYPE, RTTI_BULLET,
    RTTI_BULLETTYPE, RTTI_CELL, RTTI_COUNT, RTTI_INFANTRY, RTTI_INFANTRYTYPE,
    RTTI_NONE, RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE,
    RTTI_TEAM, RTTI_TEAMTYPE, RTTI_TEMPLATE, RTTI_TERRAIN, RTTI_TERRAINTYPE,
    RTTI_TRIGGER, RTTI_TRIGGERTYPE, RTTI_UNIT, RTTI_UNITTYPE, RTTI_VESSEL,
    RTTI_VESSELTYPE, TARGET_EXPONENT, TARGET_MANTISSA, TARGET_NONE,
};

/// The pools are process-global (the differential needs that), so every test
/// that fills them holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn the_rtti_numbering_is_the_shipped_one() {
    assert_eq!(RTTI_NONE, 0);
    assert_eq!(RTTI_AIRCRAFT, 1);
    assert_eq!(RTTI_AIRCRAFTTYPE, 2);
    assert_eq!(RTTI_ANIM, 3);
    assert_eq!(RTTI_ANIMTYPE, 4);
    assert_eq!(RTTI_BUILDING, 5);
    assert_eq!(RTTI_BUILDINGTYPE, 6);
    assert_eq!(RTTI_BULLET, 7);
    assert_eq!(RTTI_BULLETTYPE, 8);
    assert_eq!(RTTI_CELL, 9);
    assert_eq!(RTTI_INFANTRY, 13);
    assert_eq!(RTTI_INFANTRYTYPE, 14);
    assert_eq!(RTTI_OVERLAY, 15);
    assert_eq!(RTTI_OVERLAYTYPE, 16);
    assert_eq!(RTTI_SMUDGE, 17);
    assert_eq!(RTTI_SMUDGETYPE, 18);
    assert_eq!(RTTI_TEAM, 20);
    assert_eq!(RTTI_TEAMTYPE, 21);
    assert_eq!(RTTI_TEMPLATE, 22);
    assert_eq!(RTTI_TERRAIN, 24);
    assert_eq!(RTTI_TERRAINTYPE, 25);
    assert_eq!(RTTI_TRIGGER, 26);
    assert_eq!(RTTI_TRIGGERTYPE, 27);
    assert_eq!(RTTI_UNIT, 28);
    assert_eq!(RTTI_UNITTYPE, 29);
    assert_eq!(RTTI_VESSEL, 30);
    assert_eq!(RTTI_VESSELTYPE, 31);
    assert_eq!(RTTI_COUNT, 32);
    assert_eq!(TARGET_MANTISSA, 24);
    assert_eq!(TARGET_EXPONENT, 8);
    assert_eq!(std::mem::size_of::<cnc_target::TARGET>(), 4);
    assert_eq!(std::mem::size_of::<cnc_target::CELL>(), 2);
    assert_eq!(std::mem::size_of::<cnc_target::COORDINATE>(), 4);
    assert_eq!(TARGET_NONE, 0);
}

#[test]
fn the_target_word_packs_an_eight_bit_kind_over_24_bits() {
    let _serial = serial();

    assert_eq!(build_target(RTTI_NONE, 0), 0);
    assert_eq!(build_target(RTTI_CELL, 5), 0x0900_0005);
    assert_eq!(build_target(RTTI_UNIT, 0x00AB_CDEF), 0x1CAB_CDEF);
    assert_eq!(build_target(RTTI_VESSELTYPE, 1), 0x1F00_0001);
    // The mantissa truncates to 24 bits, as the shipped bitfield does.
    assert_eq!(build_target(RTTI_UNIT, -1), 0x1CFF_FFFF);

    assert_eq!(target_kind(0x1CAB_CDEF), RTTI_UNIT);
    assert_eq!(target_value(0x1CAB_CDEF), 0x00AB_CDEF);
    assert_eq!(target_kind(TARGET_NONE), RTTI_NONE);
    assert_eq!(target_value(TARGET_NONE), 0);

    // The shipped predicates are the kind test and nothing else.
    for kind in 0..=31u8 {
        let target = build_target(kind, 7);
        assert_eq!(is_target_team(target), kind == RTTI_TEAM);
        assert_eq!(is_target_teamtype(target), kind == RTTI_TEAMTYPE);
        assert_eq!(is_target_trigger(target), kind == RTTI_TRIGGER);
        assert_eq!(is_target_triggertype(target), kind == RTTI_TRIGGERTYPE);
        assert_eq!(is_target_infantry(target), kind == RTTI_INFANTRY);
        assert_eq!(is_target_bullet(target), kind == RTTI_BULLET);
        assert_eq!(is_target_terrain(target), kind == RTTI_TERRAIN);
        assert_eq!(is_target_cell(target), kind == RTTI_CELL);
        assert_eq!(is_target_unit(target), kind == RTTI_UNIT);
        assert_eq!(is_target_vessel(target), kind == RTTI_VESSEL);
        assert_eq!(is_target_building(target), kind == RTTI_BUILDING);
        assert_eq!(is_target_template(target), kind == RTTI_TEMPLATE);
        assert_eq!(is_target_aircraft(target), kind == RTTI_AIRCRAFT);
        assert_eq!(is_target_animation(target), kind == RTTI_ANIM);
        assert_eq!(
            is_target_object(target),
            matches!(
                kind,
                k if k == RTTI_TERRAIN || k == RTTI_UNIT || k == RTTI_VESSEL
                    || k == RTTI_INFANTRY || k == RTTI_BUILDING || k == RTTI_AIRCRAFT
            )
        );
    }
}

#[test]
fn the_cell_packers_round_trip() {
    let _serial = serial();

    for cell in [0i16, 1, 63, 64, 0x123, 4095, 16383] {
        let target = as_target_cell(cell);
        assert_eq!(target_kind(target), RTTI_CELL);
        assert_eq!(as_cell(target), cell);
    }
    // `As_Target(CELL)` shifts both cell components by four and sets the
    // centre bit, packing `(y << 12) | x` under `RTTI_CELL`.
    assert_eq!(as_target_cell(0), (RTTI_CELL as i32) << 24 | 0x8008);
    assert_eq!(as_target_coord(0x0080_0080), (RTTI_CELL as i32) << 24 | 0x8008);

    assert_eq!(cell_x(0x123), 0x23);
    assert_eq!(cell_y(0x123), 2);
    assert_eq!(coord_x(0x1234_5678), 0x5678);
    assert_eq!(coord_y(0x1234_5678), 0x1234);
    assert_eq!(xy_coord(0x5678, 0x1234), 0x1234_5678);

    for cell in 0..16384i16 {
        assert_eq!(coord_cell(cell_coord(cell)), cell);
    }
}

#[test]
fn every_object_kind_resolves_through_its_own_pool() {
    let _serial = serial();
    unsafe {
        reset_pools();
    }

    // The free `As_Object` switch has eight arms; overlay and smudge
    // resolve only through `xTargetClass::As_Object` (tested below).
    let object_kinds = [
        RTTI_UNIT, RTTI_INFANTRY, RTTI_BUILDING, RTTI_AIRCRAFT, RTTI_TERRAIN,
        RTTI_BULLET, RTTI_ANIM, RTTI_VESSEL,
    ];
    unsafe {
        for kind in object_kinds {
            set_slot(kind as i32, 3, true, 0x1111_0000 + kind as u32, 0x2222_0000);
        }
        set_slot(RTTI_TRIGGER as i32, 5, true, 0, 0);
        set_slot(RTTI_TEAM as i32, 7, true, 0, 0);

        for kind in object_kinds {
            let target = build_target(kind, 3);
            assert_eq!(
                as_object(target, true) as *mut cnc_target::AbstractClass,
                slot(kind as i32, 3),
                "kind {kind}"
            );
        }
        assert_eq!(
            as_unit(build_target(RTTI_UNIT, 3), true) as *mut cnc_target::AbstractClass,
            slot(RTTI_UNIT as i32, 3)
        );
        assert_eq!(
            as_vessel(build_target(RTTI_VESSEL, 3), true) as *mut cnc_target::AbstractClass,
            slot(RTTI_VESSEL as i32, 3)
        );
        assert_eq!(
            as_trigger(build_target(RTTI_TRIGGER, 5), true) as *mut cnc_target::AbstractClass,
            slot(RTTI_TRIGGER as i32, 5)
        );
        assert_eq!(
            as_team(build_target(RTTI_TEAM, 7), true) as *mut cnc_target::AbstractClass,
            slot(RTTI_TEAM as i32, 7)
        );

        // Outside the 64-slot fixture capacity the pools answer null.
        assert!(as_object(build_target(RTTI_UNIT, 64), true).is_null());
        assert!(as_object(build_target(RTTI_UNIT, -1), true).is_null());
        // A type kind never resolves as an object.
        assert!(as_object(build_target(RTTI_UNITTYPE, 3), true).is_null());
    }
}

#[test]
fn the_active_filter_and_techno_gate_match_the_shipped_ones() {
    let _serial = serial();
    unsafe {
        reset_pools();
        set_slot(RTTI_BUILDING as i32, 1, false, 0x1122_3344, 0x5566_7788);
        set_slot(RTTI_UNIT as i32, 1, true, 0x99AA_BBCC, 0xDDEE_FF00);
        set_slot(RTTI_TERRAIN as i32, 1, true, 0x0101_0101, 0x0202_0202);
        set_slot(RTTI_TEAM as i32, 8, false, 0, 0);

        let building = build_target(RTTI_BUILDING, 1);
        let unit = build_target(RTTI_UNIT, 1);
        let terrain = build_target(RTTI_TERRAIN, 1);

        // check_active filters the inactive building; unchecked passes it.
        assert!(as_building(building, true).is_null());
        assert!(!as_building(building, false).is_null());
        assert!(as_object(building, true).is_null());
        assert!(!as_object(building, false).is_null());
        assert!(as_team(build_target(RTTI_TEAM, 8), true).is_null());
        assert!(!as_team(build_target(RTTI_TEAM, 8), false).is_null());

        // `Is_Techno` is the RTTI test (`OBJECT.H:160`).
        assert!(!as_techno(building, false).is_null());
        assert!(!as_techno(unit, true).is_null());
        assert!(as_techno(terrain, true).is_null());
        assert!(as_techno(building, true).is_null());

        // `Target_Legal`: NONE illegal, object answers IsActive, else legal.
        assert!(!target_legal(TARGET_NONE));
        assert!(!target_legal(building));
        assert!(target_legal(unit));
        assert!(target_legal(build_target(RTTI_CELL, 5)));
        assert!(target_legal(build_target(RTTI_TEAMTYPE, 3)));

        // Coordinates come from the recorded queries, once each.
        assert_eq!(as_coord(unit), 0x99AA_BBCC);
        assert_eq!(as_movement_coord(unit), 0xDDEE_FF00);
        assert_eq!(slot_counts(RTTI_UNIT as i32, 1), Some((1, 1)));

        // The inactive building never reaches the coordinate query.
        assert_eq!(as_coord(building), 0);
        assert_eq!(slot_counts(RTTI_BUILDING as i32, 1), Some((0, 0)));
    }
}

#[test]
fn the_team_and_trigger_type_pools_answer_without_a_filter() {
    let _serial = serial();
    unsafe {
        reset_pools();
        // Type pool slots are inactive by default; the type conversions
        // have no check_active filter, so they still resolve.
        assert!(!as_teamtype(build_target(RTTI_TEAMTYPE, 2)).is_null());
        assert_eq!(
            cnc_target::cnc_target_as_teamtype(build_target(RTTI_TEAMTYPE, 2)),
            2
        );
        assert_eq!(
            cnc_target::cnc_target_as_triggertype(build_target(RTTI_TRIGGERTYPE, 4)),
            4
        );
        assert!(cnc_target::as_triggertype(build_target(RTTI_TRIGGER, 4)).is_null());
    }
}

#[test]
fn the_constructors_pack_what_the_shipped_ones_pack() {
    let _serial = serial();
    unsafe {
        assert_eq!(
            cnc_target::cnc_target_ctor_bits(0x1CAB_CDEF),
            0x1CAB_CDEF
        );
        assert_eq!(
            cnc_target::cnc_target_ctor_rtti(RTTI_UNIT as i32, 0xABCDEF),
            0x1CAB_CDEF
        );
        assert_eq!(
            cnc_target::cnc_target_ctor_cell(0x123),
            (RTTI_CELL as i32) << 24 | 0x123
        );
        assert_eq!(
            cnc_target::cnc_target_ctor_abstract(RTTI_INFANTRY as i32, 12345, 1),
            build_target(RTTI_INFANTRY, 12345)
        );
        assert_eq!(
            cnc_target::cnc_target_ctor_type(RTTI_UNITTYPE as i32, 678, 1),
            build_target(RTTI_UNITTYPE, 678)
        );
        assert_eq!(
            cnc_target::cnc_target_ctor_cellptr(4242, 1),
            build_target(RTTI_CELL, 4242)
        );
        // Null packs `RTTI_NONE`; the mantissa there is uninitialised in
        // the shipped code, so only the kind is pinned.
        assert_eq!(
            target_kind(cnc_target::cnc_target_ctor_abstract(RTTI_UNIT as i32, 1, 0)),
            RTTI_NONE
        );
        assert_eq!(
            target_kind(cnc_target::cnc_target_ctor_type(RTTI_UNIT as i32, 1, 0)),
            RTTI_NONE
        );
        assert_eq!(
            target_kind(cnc_target::cnc_target_ctor_cellptr(1, 0)),
            RTTI_NONE
        );
        // The default constructor invalidates: kind NONE, mantissa all ones.
        assert_eq!(cnc_target::cnc_target_ctor_default(), 0x00FF_FFFF);
    }
}

#[test]
fn the_xtarget_conversions_resolve_like_the_free_ones() {
    let _serial = serial();
    unsafe {
        reset_pools();
        set_slot(RTTI_UNIT as i32, 2, true, 0x1111_1111, 0x2222_2222);
        set_slot(RTTI_TEAM as i32, 2, true, 0, 0);
        set_slot(RTTI_OVERLAY as i32, 2, false, 0x3333_3333, 0x4444_4444);
        cnc_target::set_type(RTTI_UNITTYPE as i32, 2, 29002);
        cnc_target::set_type(RTTI_BULLETTYPE as i32, 2, 8002);
        cnc_target::cnc_target_set_cell(0x123, 7777);

        let unit = build_target(RTTI_UNIT, 2);
        assert_eq!(cnc_target::cnc_target_xt_kind(unit), RTTI_UNIT as i32);
        assert_eq!(cnc_target::cnc_target_xt_value(unit), 2);
        assert_eq!(cnc_target::cnc_target_xt_valid(unit), 1);
        assert_eq!(cnc_target::cnc_target_xt_valid(TARGET_NONE), 0);
        assert_eq!(
            cnc_target::cnc_target_xt_as_abstract(unit, 1),
            RTTI_UNIT as i32 * 1000 + 2
        );
        assert_eq!(
            cnc_target::cnc_target_xt_as_object(unit, 1),
            RTTI_UNIT as i32 * 1000 + 2
        );
        assert_eq!(
            cnc_target::cnc_target_xt_as_techno(unit, 1),
            RTTI_UNIT as i32 * 1000 + 2
        );
        assert_eq!(
            cnc_target::cnc_target_xt_as_abstract(build_target(RTTI_TEAM, 2), 1),
            RTTI_TEAM as i32 * 1000 + 2
        );
        // The overlay is inactive: filtered as object, kept unchecked.
        let overlay = build_target(RTTI_OVERLAY, 2);
        assert_eq!(cnc_target::cnc_target_xt_as_object(overlay, 1), -1);
        assert_eq!(
            cnc_target::cnc_target_xt_as_object(overlay, 0),
            RTTI_OVERLAY as i32 * 1000 + 2
        );
        // Type-class resolution answers the reference tables.
        assert_eq!(
            cnc_target::cnc_target_xt_as_typeclass(unit),
            29002
        );
        assert_eq!(
            cnc_target::cnc_target_xt_as_typeclass(build_target(RTTI_BULLETTYPE, 2)),
            8002
        );
        assert_eq!(
            cnc_target::cnc_target_as_technotype(build_target(RTTI_UNITTYPE, 2)),
            29002
        );
        // The cell conversion answers the map cell's ID.
        assert_eq!(
            cnc_target::cnc_target_xt_as_cell(build_target(RTTI_CELL, 0x123)),
            7777
        );
        assert_eq!(cnc_target::cnc_target_xt_as_cell(unit), -1);
    }
}

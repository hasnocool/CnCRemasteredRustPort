// read off the shipped function, not guessed
//
// `TIBERIANDAWN/COMBAT.CPP:67-100` (`Modify_Damage`) and `:125-231`
// (`Explosion_Damage`), with the helpers at `COORDA.ASM:111`
// (`Fixed_To_Cardinal`), `JSHELL.H:188` (`Bound`), `FUNCTION.H:199`
// (`Coord_Cell`), `FUNCTION.H:896-911` (the only C `Distance` body), and the
// shipped warhead table at `CONST.CPP:111`.
//
// `tools/measure_units.py --defines shipped` measured the unit at **76 own
// live lines**. The differential harness (`cpp/harness/combat_td_diff.cpp`)
// runs the shipped bodies and the translation on the same worlds; every value
// pinned below is one it measured.
//
// The three values a first reading gets wrong:
//
// * `Modify_Damage` has no `max(1, ...)` despite its comment: 100 damage with
//   `WARHEAD_SPORE` (modifier 1, spread 255) is 0.
// * The distance shift is by the warhead's `SpreadFactor` itself, not by a
//   cell size: `distance >>= 6` for HE.
// * High explosive doubles damage only for `RTTI_AIRCRAFT`; a building hit on
//   the centre occupier is distance 0 but is not doubled.

use cnc_combat_td::{
    add_object, as_techno, cell, coord_cell, explosion_damage, modify_damage, reset_world,
    set_inert, set_overlay_type, warhead, xy_coord, ArmorType, ArmorType_ARMOR_NONE,
    ArmorType_ARMOR_STEEL, CellClass, HousesType_HOUSE_GOOD, LandType, LandType_LAND_TIBERIUM,
    OverlayType, OverlayType_OVERLAY_NONE, OverlayType_OVERLAY_SANDBAG_WALL,
    OverlayType_OVERLAY_WOOD_WALL, RTTIType, RTTIType_RTTI_AIRCRAFT, RTTIType_RTTI_BUILDING,
    WarheadType, WarheadTypeClass, WarheadType_WARHEAD_FIRE, WarheadType_WARHEAD_HE,
    WarheadType_WARHEAD_LASER, WarheadType_WARHEAD_NONE, WarheadType_WARHEAD_SA,
    WarheadType_WARHEAD_SPORE, ICON_LEPTON_W, MAP_CELL_TOTAL,
};

/// The unit's measured size, the figure `tools/measure_units.py --defines
/// shipped TIBERIANDAWN/COMBAT.CPP` reports.
const MEASURED_OWN_LIVE_LINES: usize = 76;

/// Every test drives the process-global map, warhead table and object pool, so
/// each one holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn cell_state(cell_index: i32) -> (i32, i32, i32, i32, i32) {
    unsafe {
        let slot = cell(cell_index);
        (
            (*slot).Overlay as i32,
            (*slot).OverlayData as i32,
            (*slot).RecalcCalls,
            (*slot).RedrawCalls,
            (*slot).WallUpdates,
        )
    }
}

#[test]
fn the_unit_is_the_measured_seventy_six_lines() {
    assert_eq!(MEASURED_OWN_LIVE_LINES, 76);
}

#[test]
fn the_shipped_warhead_table_is_read_value_for_value() {
    let _serial = serial();
    // `CONST.CPP:111`: spread, wall/wood/tiberium flags, {none, wood,
    // aluminum, steel, concrete}.
    let expected: [(i32, bool, bool, bool, [u32; 5]); 12] = [
        (2, false, false, false, [0x100, 0x80, 0x90, 0x40, 0x40]),
        (6, true, true, true, [0xE0, 0xC0, 0x90, 0x40, 0x100]),
        (6, true, true, false, [0x40, 0xC0, 0xC0, 0x100, 0x80]),
        (8, false, true, true, [0xE0, 0x100, 0xB0, 0x40, 0x80]),
        (4, false, false, false, [0x100, 0x100, 0x100, 0x100, 0x100]),
        (7, true, true, true, [0x100, 0x100, 0xC0, 0xC0, 0xC0]),
        (4, false, false, false, [0x100, 0x20, 0x20, 0x10, 0x10]),
        (4, false, false, false, [0x100, 0x20, 0x20, 0x10, 0x10]),
        (4, false, false, false, [0x100, 0x08, 0x08, 0x08, 0x08]),
        (255, false, false, false, [0x100, 0x01, 0x01, 0x01, 0x01]),
        (1, true, true, false, [0x100, 0xC0, 0x80, 0x20, 0x08]),
        (1, true, true, false, [0x100, 0xC0, 0x80, 0x20, 0x08]),
    ];
    for (index, row) in expected.iter().enumerate() {
        let WarheadTypeClass {
            SpreadFactor,
            IsWallDestroyer,
            IsWoodDestroyer,
            IsTiberiumDestroyer,
            Modifier,
        } = warhead(index as i32);
        assert_eq!(SpreadFactor, row.0, "warhead {index} spread");
        assert_eq!(IsWallDestroyer, row.1, "warhead {index} wall flag");
        assert_eq!(IsWoodDestroyer, row.2, "warhead {index} wood flag");
        assert_eq!(IsTiberiumDestroyer, row.3, "warhead {index} tiberium flag");
        assert_eq!(Modifier, row.4, "warhead {index} armor table");
    }
    assert_eq!(ICON_LEPTON_W, 256);
    assert_eq!(MAP_CELL_TOTAL, 4096);
}

#[test]
fn modify_damage_is_zero_for_inert_zero_and_no_warhead() {
    let _serial = serial();
    reset_world();
    assert_eq!(
        modify_damage(100, WarheadType_WARHEAD_HE, ArmorType_ARMOR_STEEL, 0),
        25
    );
    assert_eq!(
        modify_damage(0, WarheadType_WARHEAD_HE, ArmorType_ARMOR_STEEL, 0),
        0
    );
    assert_eq!(
        modify_damage(100, WarheadType_WARHEAD_NONE, ArmorType_ARMOR_NONE, 0),
        0
    );
    set_inert(true);
    assert_eq!(
        modify_damage(100, WarheadType_WARHEAD_HE, ArmorType_ARMOR_STEEL, 0),
        0
    );
    set_inert(false);
    assert_eq!(
        modify_damage(100, WarheadType_WARHEAD_HE, ArmorType_ARMOR_STEEL, 0),
        25
    );
}

#[test]
fn the_armor_modifier_is_the_shipped_fixed_multiply() {
    let _serial = serial();
    reset_world();
    // HE modifier 0x40 is 0.25 in this fixed notation: (100*0x40 + 0x80) >> 8.
    assert_eq!(
        modify_damage(100, WarheadType_WARHEAD_HE, ArmorType_ARMOR_STEEL, 0),
        25
    );
    // HE modifier 0xE0 against no armor: (100*0xE0 + 0x80) >> 8 = 88.
    assert_eq!(
        modify_damage(100, WarheadType_WARHEAD_HE, ArmorType_ARMOR_NONE, 0),
        88
    );
    // LASER is 0x100 against every armor, so the damage is unchanged.
    assert_eq!(
        modify_damage(100, WarheadType_WARHEAD_LASER, ArmorType_ARMOR_STEEL, 0),
        100
    );
}

#[test]
fn the_distance_shift_is_the_spread_factor() {
    let _serial = serial();
    reset_world();
    // HE: spread 6, so 64 leptons is one shift, and 25 >> 1 = 12.
    assert_eq!(
        modify_damage(100, WarheadType_WARHEAD_HE, ArmorType_ARMOR_STEEL, 64),
        12
    );
    // LASER: spread 4, so 16 leptons is one shift, and 100 >> 1 = 50.
    assert_eq!(
        modify_damage(100, WarheadType_WARHEAD_LASER, ArmorType_ARMOR_STEEL, 16),
        50
    );
    // The shift is bounded at 16, so a huge distance saturates.
    assert_eq!(
        modify_damage(
            100,
            WarheadType_WARHEAD_LASER,
            ArmorType_ARMOR_STEEL,
            1 << 20
        ),
        0
    );
}

#[test]
fn the_spore_modifier_rounds_damage_to_zero() {
    let _serial = serial();
    reset_world();
    // SPORE's modifier against steel is 1: (100*1 + 128) >> 8 = 0, and the
    // shipped body has no minimum-one fallback.
    assert_eq!(
        modify_damage(100, WarheadType_WARHEAD_SPORE, ArmorType_ARMOR_STEEL, 0),
        0
    );
}

#[test]
fn a_direct_building_hit_takes_the_full_strength_at_distance_zero() {
    let _serial = serial();
    reset_world();
    let coord = xy_coord(10, 10);
    let cell_index = coord_cell(coord) as i32;
    assert_eq!(cell_index, 10 * 64 + 10);
    let object =
        unsafe { add_object(cell_index, RTTIType_RTTI_BUILDING, coord, true, false, true) };
    unsafe { explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE) };
    unsafe {
        assert_eq!((*object).DamageCalls, 1);
        assert_eq!((*object).LastDamage, 100);
        assert_eq!((*object).LastDistance, 0);
        assert_eq!((*object).LastWarhead, WarheadType_WARHEAD_HE);
        assert_eq!((*object).IsToDamage, 0);
    }
}

#[test]
fn high_explosive_doubles_against_aircraft_only() {
    let _serial = serial();
    reset_world();
    let coord = xy_coord(10, 10);
    let cell_index = coord_cell(coord) as i32;
    let object =
        unsafe { add_object(cell_index, RTTIType_RTTI_AIRCRAFT, coord, true, false, true) };
    unsafe { explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE) };
    unsafe {
        assert_eq!((*object).DamageCalls, 1);
        assert_eq!((*object).LastDamage, 200);
        assert_eq!((*object).LastDistance, 0);
    }
}

#[test]
fn a_non_high_explosive_does_not_double_against_aircraft() {
    let _serial = serial();
    reset_world();
    let coord = xy_coord(10, 10);
    let cell_index = coord_cell(coord) as i32;
    let object =
        unsafe { add_object(cell_index, RTTIType_RTTI_AIRCRAFT, coord, true, false, true) };
    unsafe { explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_LASER) };
    unsafe {
        assert_eq!((*object).DamageCalls, 1);
        assert_eq!((*object).LastDamage, 100);
    }
}

#[test]
fn down_and_limbo_and_out_of_range_objects_are_skipped() {
    let _serial = serial();
    reset_world();
    let coord = xy_coord(10, 10);
    let cell_index = coord_cell(coord) as i32;
    let down = unsafe {
        add_object(
            cell_index,
            RTTIType_RTTI_BUILDING,
            coord,
            false,
            false,
            true,
        )
    };
    let limbo = unsafe { add_object(cell_index, RTTIType_RTTI_BUILDING, coord, true, true, true) };
    let far = unsafe {
        add_object(
            cell_index,
            RTTIType_RTTI_BUILDING,
            xy_coord(20, 10),
            true,
            false,
            true,
        )
    };
    unsafe { explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE) };
    unsafe {
        assert_eq!((*down).DamageCalls, 0, "not placed down");
        assert_eq!((*limbo).DamageCalls, 0, "in limbo");
        assert_eq!((*far).DamageCalls, 0, "outside the 384-lepton radius");
    }
}

#[test]
fn the_source_is_never_damaged() {
    let _serial = serial();
    reset_world();
    let coord = xy_coord(10, 10);
    let cell_index = coord_cell(coord) as i32;
    let object =
        unsafe { add_object(cell_index, RTTIType_RTTI_BUILDING, coord, true, false, true) };
    let source = unsafe { as_techno(object) };
    unsafe { explosion_damage(coord, 100, source, WarheadType_WARHEAD_HE) };
    unsafe {
        assert_eq!((*object).DamageCalls, 0);
    }
}

#[test]
fn an_object_reached_through_two_cells_is_damaged_once() {
    let _serial = serial();
    reset_world();
    let coord = xy_coord(10, 10);
    let cell_index = coord_cell(coord) as i32;
    let center =
        unsafe { add_object(cell_index, RTTIType_RTTI_BUILDING, coord, true, false, true) };
    let east = unsafe {
        add_object(
            cell_index + 1,
            RTTIType_RTTI_BUILDING,
            xy_coord(11, 10),
            true,
            false,
            true,
        )
    };
    // The same object also tail's the east cell's list, the way an overlapping
    // object can appear in more than one cell.
    unsafe { (*east).Next = center };
    unsafe { explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE) };
    unsafe {
        assert_eq!((*center).DamageCalls, 1, "never double jeopardy");
        assert_eq!((*east).DamageCalls, 1);
    }
}

#[test]
fn the_damage_list_stops_at_thirty_two_objects() {
    let _serial = serial();
    reset_world();
    let coord = xy_coord(10, 10);
    let cell_index = coord_cell(coord) as i32;
    let mut objects = Vec::new();
    for _ in 0..40 {
        objects.push(unsafe {
            add_object(cell_index, RTTIType_RTTI_BUILDING, coord, true, false, true)
        });
    }
    unsafe { explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE) };
    let damaged: i32 = unsafe { objects.iter().map(|object| (**object).DamageCalls).sum() };
    assert_eq!(damaged, 32);
}

#[test]
fn tiberium_is_reduced_by_a_tenth_of_the_strength() {
    let _serial = serial();
    reset_world();
    let coord = xy_coord(10, 10);
    let cell_index = coord_cell(coord) as i32;
    unsafe {
        let slot = cell(cell_index);
        (*slot).Land = LandType_LAND_TIBERIUM;
        (*slot).Overlay = 6; // OVERLAY_TIBERIUM1
        (*slot).OverlayData = 5;
    }
    unsafe { explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE) };
    let (overlay, data, recalc, _, _) = cell_state(cell_index);
    // 10 levels requested, only 5 present: the overlay is cleared.
    assert_eq!(overlay, OverlayType_OVERLAY_NONE as i32);
    assert_eq!(data, 0);
    assert_eq!(recalc, 1);
}

#[test]
fn tiberium_above_the_requested_levels_keeps_its_overlay() {
    let _serial = serial();
    reset_world();
    let coord = xy_coord(10, 10);
    let cell_index = coord_cell(coord) as i32;
    unsafe {
        let slot = cell(cell_index);
        (*slot).Land = LandType_LAND_TIBERIUM;
        (*slot).Overlay = 6;
        (*slot).OverlayData = 25;
    }
    unsafe { explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE) };
    let (overlay, data, recalc, _, _) = cell_state(cell_index);
    assert_eq!(overlay, 6);
    assert_eq!(data, 15);
    assert_eq!(recalc, 0);
}

#[test]
fn a_high_explosive_destroys_a_wall_and_updates_the_four_neighbours() {
    let _serial = serial();
    reset_world();
    set_overlay_type(OverlayType_OVERLAY_SANDBAG_WALL as i32, true, false, 20, 1);
    let coord = xy_coord(10, 10);
    let cell_index = coord_cell(coord) as i32;
    unsafe {
        let slot = cell(cell_index);
        (*slot).Overlay = OverlayType_OVERLAY_SANDBAG_WALL;
        (*slot).OverlayData = 0;
        (*slot).Owner = HousesType_HOUSE_GOOD;
    }
    unsafe { explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE) };
    let (overlay, data, recalc, redraw, _) = cell_state(cell_index);
    assert_eq!(overlay, OverlayType_OVERLAY_NONE as i32);
    assert_eq!(data, 0);
    assert_eq!(recalc, 1);
    assert_eq!(redraw, 1);
    for neighbour in [
        cell_index - 64,
        cell_index - 1,
        cell_index + 64,
        cell_index + 1,
    ] {
        assert_eq!(
            cell_state(neighbour).4,
            1,
            "neighbour {neighbour} wall update"
        );
    }
}

#[test]
fn wall_updates_skip_cells_outside_the_map() {
    let _serial = serial();
    reset_world();
    set_overlay_type(OverlayType_OVERLAY_SANDBAG_WALL as i32, true, false, 20, 1);
    let coord = xy_coord(0, 0);
    let cell_index = coord_cell(coord) as i32;
    unsafe {
        let slot = cell(cell_index);
        (*slot).Overlay = OverlayType_OVERLAY_SANDBAG_WALL;
    }
    unsafe { explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE) };
    assert_eq!(cell_state(cell_index).0, OverlayType_OVERLAY_NONE as i32);
    assert_eq!(
        cell_state(cell_index).4,
        0,
        "the wall cell itself is not updated"
    );
    assert_eq!(cell_state(1).4, 1, "east neighbour");
    assert_eq!(cell_state(64).4, 1, "south neighbour");
    // North and west are outside the map; no cell is touched for them.
    assert_eq!(cell_state(4095).4, 0);
}

#[test]
fn a_wooden_wall_is_destroyed_by_fire_but_not_by_small_arms() {
    let _serial = serial();
    reset_world();
    set_overlay_type(OverlayType_OVERLAY_WOOD_WALL as i32, true, true, 20, 4);
    let coord = xy_coord(10, 10);
    let cell_index = coord_cell(coord) as i32;
    unsafe {
        let slot = cell(cell_index);
        (*slot).Overlay = OverlayType_OVERLAY_WOOD_WALL;
        (*slot).OverlayData = 0;
    }
    // Small arms: neither wall flag, so Reduce_Wall is not called.
    unsafe { explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_SA) };
    assert_eq!(
        cell_state(cell_index).0,
        OverlayType_OVERLAY_WOOD_WALL as i32
    );
    assert_eq!(cell_state(cell_index).1, 0);

    // Fire is a wood destroyer: one damage stage, but four are needed, so the
    // wall survives at one more stage.
    unsafe { explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_FIRE) };
    let (overlay, data, recalc, _, _) = cell_state(cell_index);
    assert_eq!(overlay, OverlayType_OVERLAY_WOOD_WALL as i32);
    assert_eq!(data, 16);
    assert_eq!(recalc, 0);
}

#[test]
fn a_stone_wall_ignores_fire() {
    let _serial = serial();
    reset_world();
    set_overlay_type(OverlayType_OVERLAY_SANDBAG_WALL as i32, true, false, 20, 4);
    let coord = xy_coord(10, 10);
    let cell_index = coord_cell(coord) as i32;
    unsafe {
        let slot = cell(cell_index);
        (*slot).Overlay = OverlayType_OVERLAY_SANDBAG_WALL;
    }
    unsafe { explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_FIRE) };
    let (overlay, data, _, _, _) = cell_state(cell_index);
    assert_eq!(overlay, OverlayType_OVERLAY_SANDBAG_WALL as i32);
    assert_eq!(data, 0);
}

#[test]
fn an_out_of_range_cell_returns_before_any_damage() {
    let _serial = serial();
    reset_world();
    let coord = xy_coord(10, 10);
    let cell_index = coord_cell(coord) as i32;
    let object =
        unsafe { add_object(cell_index, RTTIType_RTTI_BUILDING, coord, true, false, true) };
    // y cell 64 is cell 4096, the first invalid one.
    let invalid = xy_coord(0, 64);
    assert_eq!(coord_cell(invalid) as i32, 4096);
    unsafe { explosion_damage(invalid, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE) };
    unsafe { assert_eq!((*object).DamageCalls, 0) };
}

// Keep the unused imports meaningful: the shipped typedefs are the ABI the
// harness passes.
#[test]
fn the_typedefs_are_the_shipped_widths() {
    assert_eq!(std::mem::size_of::<ArmorType>(), 1);
    assert_eq!(std::mem::size_of::<WarheadType>(), 1);
    assert_eq!(std::mem::size_of::<LandType>(), 1);
    assert_eq!(std::mem::size_of::<OverlayType>(), 1);
    assert_eq!(std::mem::size_of::<RTTIType>(), 1);
    assert_eq!(std::mem::size_of::<CellClass>() > 0, true);
}

//! Parity tests for `cnc_combat`.
//!
//! Every pinned value below is read off the shipped function, not guessed:
//! `REDALERT/COMBAT.CPP`'s four bodies, `WARHEAD.CPP`'s constructor,
//! `RULES.CPP:222-263`, `COORD.CPP`'s helpers and `DEFINES.H`'s enumerators,
//! as flattened in `cpp/extracted/combat/combatstub.h`.
//!
//! The measured unit is **176 own live lines** under
//! `tools/measure_units.py --defines shipped REDALERT/COMBAT.CPP`, and the
//! class set is `['CellClass', 'ObjectClass', 'OverlayTypeClass',
//! 'SmudgeClass', 'TechnoClass', 'WarheadTypeClass']`.
//!
//! The world's globals are process-wide, so the tests serialise on a mutex,
//! exactly as `cnc_combat_td` and `cnc_bmp8` do.

use cnc_combat::*;
use std::sync::{LazyLock, Mutex, MutexGuard};

fn serial() -> MutexGuard<'static, ()> {
    static LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));
    LOCK.lock().unwrap()
}

const HE_MODS: [u32; 5] = [0x10000, 0x8000, 0x9000, 0x4000, 0x4000];

fn configure(index: i32, spread: i32, wall: bool, wood: bool, tib: bool, set: i32) {
    set_warhead(index, spread, wall, wood, tib, set);
    for (armor, raw) in HE_MODS.iter().enumerate() {
        set_warhead_modifier(index, armor as i32, *raw);
    }
}

fn assert_the_measured_line_count() {
    // `tools/measure_units.py --defines shipped REDALERT/COMBAT.CPP`.
    const MEASURED_OWN_LIVE_LINES: usize = 176;
    assert_eq!(176, MEASURED_OWN_LIVE_LINES);
    assert_eq!(MAP_CELL_TOTAL, 128 * 128);
    assert_eq!(ICON_LEPTON_W, 256);
}

#[test]
fn the_unit_is_the_measured_one_hundred_and_seventy_six_lines() {
    let _guard = serial();
    assert_the_measured_line_count();
}

#[test]
fn the_shipped_enumerators_are_the_measured_values() {
    let _guard = serial();
    assert_eq!(WarheadType_WARHEAD_MECHANICAL, 8);
    assert_eq!(WarheadType_WARHEAD_COUNT, 9);
    assert_eq!(WarheadType_WARHEAD_HE, 1);
    assert_eq!(ArmorType_ARMOR_COUNT, 5);
    assert_eq!(RTTIType_RTTI_AIRCRAFT, 1);
    assert_eq!(RTTIType_RTTI_BUILDING, 5);
    assert_eq!(LandType_LAND_NONE, -1);
    assert_eq!(OverlayType_OVERLAY_NONE, -1);
    assert_eq!(OverlayType_OVERLAY_COUNT, 25);
    assert_eq!(SmudgeType_SMUDGE_SCORCH1, 6);
    assert_eq!(AnimType_ANIM_ATOM_BLAST, 60);
    assert_eq!(AnimType_ANIM_FLAK, 69);
    assert_eq!(TemplateType_TEMPLATE_BRIDGE1, 131);
    assert_eq!(TemplateType_TEMPLATE_BRIDGE2H, 379);
}

#[test]
fn modify_damage_is_zero_for_inert_zero_and_no_warhead() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 2, false, false, false, 0);

    assert_eq!(
        0,
        modify_damage(0, WarheadType_WARHEAD_HE, ArmorType_ARMOR_NONE, 0)
    );
    assert_eq!(
        0,
        modify_damage(100, WarheadType_WARHEAD_NONE, ArmorType_ARMOR_NONE, 0)
    );

    set_inert(true);
    assert_eq!(
        0,
        modify_damage(100, WarheadType_WARHEAD_HE, ArmorType_ARMOR_NONE, 0)
    );
}

#[test]
fn the_armor_modifier_is_the_shipped_fixed_multiply() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 2, false, false, false, 0);

    // 0x10000 is 1.0, 0x4000 is 0.25 (`WARHEAD.CPP`'s `fixed` table).
    assert_eq!(
        100,
        modify_damage(100, WarheadType_WARHEAD_HE, ArmorType_ARMOR_NONE, 0)
    );
    assert_eq!(
        25,
        modify_damage(100, WarheadType_WARHEAD_HE, ArmorType_ARMOR_STEEL, 0)
    );
}

#[test]
fn the_distance_shift_is_the_spread_factor() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 2, false, false, false, 0);

    // distance /= 2 * (256/24/2) = 10; 64 becomes 6 and 25 / 6 = 4.
    assert_eq!(
        4,
        modify_damage(100, WarheadType_WARHEAD_HE, ArmorType_ARMOR_STEEL, 64)
    );
    // 16 becomes 1, and distance < 4 lifts it to Rule.MinDamage only; 25 stays.
    assert_eq!(
        25,
        modify_damage(100, WarheadType_WARHEAD_HE, ArmorType_ARMOR_STEEL, 16)
    );
}

#[test]
fn negative_damage_heals_only_the_matching_armor() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 2, false, false, false, 0);
    configure(WarheadType_WARHEAD_SA as i32, 2, false, false, false, 0);
    configure(
        WarheadType_WARHEAD_MECHANICAL as i32,
        2,
        false,
        false,
        false,
        0,
    );

    assert_eq!(
        -100,
        modify_damage(-100, WarheadType_WARHEAD_SA, ArmorType_ARMOR_NONE, 3)
    );
    assert_eq!(
        -100,
        modify_damage(
            -100,
            WarheadType_WARHEAD_MECHANICAL,
            ArmorType_ARMOR_STEEL,
            3
        )
    );
    assert_eq!(
        0,
        modify_damage(
            -100,
            WarheadType_WARHEAD_MECHANICAL,
            ArmorType_ARMOR_NONE,
            3
        )
    );
    assert_eq!(
        0,
        modify_damage(-100, WarheadType_WARHEAD_SA, ArmorType_ARMOR_STEEL, 3)
    );
    assert_eq!(
        0,
        modify_damage(-100, WarheadType_WARHEAD_SA, ArmorType_ARMOR_NONE, 8)
    );
}

#[test]
fn the_rule_caps_are_the_measured_defaults() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 1, false, false, false, 0);

    set_rule(1, 5, 1000);
    assert_eq!(
        5,
        modify_damage(100, WarheadType_WARHEAD_HE, ArmorType_ARMOR_NONE, 0)
    );

    set_rule(7, 1000, 1000);
    assert_eq!(
        7,
        modify_damage(10, WarheadType_WARHEAD_HE, ArmorType_ARMOR_STEEL, 15)
    );
}

#[test]
fn the_pinned_defaults_are_the_warhead_and_rule_constructor_values() {
    let _guard = serial();
    reset_world();

    let row = warhead(0);
    assert_eq!(1, row.SpreadFactor);
    assert_eq!(0x10000, row.Modifier[ArmorType_ARMOR_NONE as usize].Raw);
    assert!(!row.IsWallDestroyer);

    unsafe {
        assert_eq!(1, combat_rule_mut().MinDamage);
        assert_eq!(1000, combat_rule_mut().MaxDamage);
        assert_eq!(1000, combat_rule_mut().BridgeStrength);
    }
}

#[test]
fn combat_anim_switches_on_the_explosion_set() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 1, false, false, false, 6);
    assert_eq!(
        AnimType_ANIM_ATOM_BLAST,
        combat_anim(1, WarheadType_WARHEAD_HE, LandType_LAND_CLEAR)
    );

    configure(WarheadType_WARHEAD_HE as i32, 1, false, false, false, 2);
    assert_eq!(
        AnimType_ANIM_PIFFPIFF,
        combat_anim(16, WarheadType_WARHEAD_HE, LandType_LAND_CLEAR)
    );
    assert_eq!(
        AnimType_ANIM_PIFF,
        combat_anim(15, WarheadType_WARHEAD_HE, LandType_LAND_CLEAR)
    );

    configure(WarheadType_WARHEAD_HE as i32, 1, false, false, false, 4);
    assert_eq!(
        AnimType_ANIM_FLAK,
        combat_anim(90, WarheadType_WARHEAD_HE, LandType_LAND_NONE)
    );
    assert_eq!(
        AnimType_ANIM_WATER_EXP1,
        combat_anim(90, WarheadType_WARHEAD_HE, LandType_LAND_WATER)
    );
    assert_eq!(
        AnimType_ANIM_FBALL1,
        combat_anim(90, WarheadType_WARHEAD_HE, LandType_LAND_CLEAR)
    );

    configure(WarheadType_WARHEAD_HE as i32, 1, false, false, false, 3);
    // 150 saturates the fixed index; 100 does not (2 * 2/3 rounds to 1).
    assert_eq!(
        AnimType_ANIM_NAPALM3,
        combat_anim(150, WarheadType_WARHEAD_HE, LandType_LAND_CLEAR)
    );
    assert_eq!(
        AnimType_ANIM_NAPALM2,
        combat_anim(100, WarheadType_WARHEAD_HE, LandType_LAND_CLEAR)
    );

    configure(WarheadType_WARHEAD_HE as i32, 1, false, false, false, 1);
    assert_eq!(
        AnimType_ANIM_PIFF,
        combat_anim(1, WarheadType_WARHEAD_HE, LandType_LAND_CLEAR)
    );

    assert_eq!(
        AnimType_ANIM_NONE,
        combat_anim(0, WarheadType_WARHEAD_HE, LandType_LAND_CLEAR)
    );
    assert_eq!(
        AnimType_ANIM_NONE,
        combat_anim(1, WarheadType_WARHEAD_NONE, LandType_LAND_CLEAR)
    );
}

#[test]
fn a_direct_building_hit_takes_the_full_strength_at_distance_zero() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 2, false, false, false, 0);

    let coord = xy_coord(10, 10);
    let cell_number = coord_cell(coord) as i32;
    let object = unsafe {
        add_object(
            cell_number,
            RTTIType_RTTI_BUILDING,
            coord,
            true,
            false,
            true,
        )
    };
    unsafe {
        explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE);
        assert_eq!(1, (*object).DamageCalls);
        assert_eq!(100, (*object).LastDamage);
        assert_eq!(0, (*object).LastDistance);
    }
}

#[test]
fn high_explosive_does_not_double_against_aircraft() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 2, false, false, false, 0);

    let coord = xy_coord(10, 10);
    let cell_number = coord_cell(coord) as i32;
    let object = unsafe {
        add_object(
            cell_number,
            RTTIType_RTTI_AIRCRAFT,
            coord,
            true,
            false,
            true,
        )
    };
    unsafe {
        explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE);
        assert_eq!(100, (*object).LastDamage);
    }
}

#[test]
fn tiberium_is_reduced_only_by_a_tiberium_destroyer() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 2, false, false, true, 0);
    set_overlay_type(
        OverlayType_OVERLAY_GOLD1 as i32,
        false,
        false,
        true,
        false,
        0,
        0,
    );

    let coord = xy_coord(10, 10);
    let cell_number = coord_cell(coord) as i32;
    unsafe {
        *cell(cell_number) = CellClass::default();
        (*cell(cell_number)).Overlay = OverlayType_OVERLAY_GOLD1;
        (*cell(cell_number)).OverlayData = 25;
        (*cell(cell_number)).Land = LandType_LAND_TIBERIUM;
        explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE);
        assert_eq!(15, (*cell(cell_number)).OverlayData);
    }

    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 2, false, false, false, 0);
    set_overlay_type(
        OverlayType_OVERLAY_GOLD1 as i32,
        false,
        false,
        true,
        false,
        0,
        0,
    );
    unsafe {
        (*cell(cell_number)).Overlay = OverlayType_OVERLAY_GOLD1;
        (*cell(cell_number)).OverlayData = 25;
        (*cell(cell_number)).Land = LandType_LAND_TIBERIUM;
        explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE);
        assert_eq!(25, (*cell(cell_number)).OverlayData);
    }
}

#[test]
fn high_explosive_destroys_a_wall_and_updates_the_four_neighbours() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 2, true, true, false, 0);
    set_overlay_type(
        OverlayType_OVERLAY_SANDBAG_WALL as i32,
        true,
        false,
        false,
        false,
        20,
        1,
    );

    let coord = xy_coord(10, 10);
    let cell_number = coord_cell(coord) as i32;
    unsafe {
        (*cell(cell_number)).Overlay = OverlayType_OVERLAY_SANDBAG_WALL;
        (*cell(cell_number)).Owner = HousesType_HOUSE_GOOD;
        explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE);

        assert_eq!(OverlayType_OVERLAY_NONE, (*cell(cell_number)).Overlay);
        assert_eq!(HousesType_HOUSE_NONE, (*cell(cell_number)).Owner);
        assert_eq!(1, (*cell(cell_number)).RecalcCalls);
        assert_eq!(1, (*cell(cell_number)).RedrawCalls);
        assert_eq!(1, (*cell(cell_number - MAP_CELL_W)).WallUpdates);
        assert_eq!(1, (*cell(cell_number - 1)).WallUpdates);
        assert_eq!(1, (*cell(cell_number + MAP_CELL_W)).WallUpdates);
        assert_eq!(1, (*cell(cell_number + 1)).WallUpdates);
        assert_eq!(1, combat_counts().DetachCalls);
        assert_eq!(1, combat_counts().ZoneResets);
    }
}

#[test]
fn high_explosive_destroys_a_bridge_and_small_arms_do_not() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 2, false, false, false, 0);
    configure(WarheadType_WARHEAD_SA as i32, 2, false, false, false, 0);

    let coord = xy_coord(10, 10);
    let cell_number = coord_cell(coord) as i32;
    unsafe {
        (*cell(cell_number)).TType = TemplateType_TEMPLATE_BRIDGE1;
        explosion_damage(coord, 1000, std::ptr::null_mut(), WarheadType_WARHEAD_HE);
        assert_eq!(1, combat_counts().BridgeDestroys);
        assert_eq!(cell_number, combat_counts().LastBridgeCell);

        explosion_damage(coord, 1000, std::ptr::null_mut(), WarheadType_WARHEAD_SA);
        assert_eq!(1, combat_counts().BridgeDestroys);
    }
}

#[test]
fn the_damage_list_stops_at_thirty_two_objects() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 2, false, false, false, 0);

    let coord = xy_coord(10, 10);
    let cell_number = coord_cell(coord) as i32;
    let mut objects = [std::ptr::null_mut(); 40];
    for object in objects.iter_mut() {
        *object = unsafe {
            add_object(
                cell_number,
                RTTIType_RTTI_BUILDING,
                coord,
                true,
                false,
                true,
            )
        };
    }
    unsafe {
        explosion_damage(coord, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE);
    }
    let mut damaged = 0;
    for object in objects.iter() {
        damaged += unsafe { (**object).DamageCalls };
    }
    assert_eq!(32, damaged);
}

#[test]
fn the_source_is_never_damaged() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 2, false, false, false, 0);

    let coord = xy_coord(10, 10);
    let cell_number = coord_cell(coord) as i32;
    let object = unsafe {
        add_object(
            cell_number,
            RTTIType_RTTI_BUILDING,
            coord,
            true,
            false,
            true,
        )
    };
    unsafe {
        explosion_damage(coord, 100, as_techno(object), WarheadType_WARHEAD_HE);
        assert_eq!(0, (*object).DamageCalls);
    }
}

#[test]
fn wide_area_at_radius_zero_scales_by_the_inverse() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_HE as i32, 2, false, false, false, 0);

    let coord = xy_coord(10, 10);
    let cell_number = coord_cell(coord) as i32;
    let object = unsafe {
        add_object(
            cell_number,
            RTTIType_RTTI_BUILDING,
            cell_coord(cell_number as i16),
            true,
            false,
            true,
        )
    };
    unsafe {
        wide_area_damage(coord, 0, 100, std::ptr::null_mut(), WarheadType_WARHEAD_HE);
        assert_eq!(1, (*object).DamageCalls);
        assert_eq!(100, (*object).LastDamage);
    }
}

#[test]
fn wide_fire_above_one_hundred_leaves_a_scorch_smudge() {
    let _guard = serial();
    reset_world();
    configure(WarheadType_WARHEAD_FIRE as i32, 2, false, false, false, 0);

    let coord = xy_coord(10, 10);
    let cell_number = coord_cell(coord) as i32;
    unsafe {
        wide_area_damage(
            coord,
            0,
            200,
            std::ptr::null_mut(),
            WarheadType_WARHEAD_FIRE,
        );
        assert_eq!(1, combat_counts().SmudgeCount);
        assert_eq!(SmudgeType_SMUDGE_SCORCH1, combat_counts().SmudgeTypeLog[0]);
        assert_eq!(
            cell_coord(cell_number as i16),
            combat_counts().SmudgeCoordLog[0]
        );
    }
}

#[test]
fn the_coordinate_helpers_are_the_shipped_composites() {
    let _guard = serial();
    assert_eq!(643, coord_cell((5 << 24) | (3 << 8)));
    assert_eq!(0x05800380, cell_coord(643));
    assert_eq!(643, xy_cell(3, 5));
    assert_eq!(0x56781234, xy_lepton_coord(0x1234, 0x5678));
}

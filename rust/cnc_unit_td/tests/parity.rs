//! Rust-side parity suite for `cnc_unit_td` (one sequential test: the
//! shipped bodies share the object-model statics).
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]

use std::os::raw::c_char;

use cnc_unit_td::*;

#[test]
fn unit_parity_suite() {
    // The generated Tiberium_Check frame overflows the default test
    // thread stack in debug builds; run the suite on a large stack.
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}

fn suite_body() {
    unsafe {
        // Recoil_Adjust / Turret_Adjust pinned table entries.
        let dirs = [0, 32, 64, 96, 128, 160, 192, 224];
        let recoil = [
            (10, 21),
            (9, 21),
            (9, 20),
            (9, 19),
            (10, 19),
            (11, 19),
            (11, 20),
            (11, 21),
        ];
        let turret = [
            (-4, 9),
            (-8, 7),
            (-10, 4),
            (-8, 2),
            (-5, 2),
            (-2, 2),
            (1, 4),
            (-3, 7),
        ];
        for i in 0..8 {
            let (mut x, mut y) = (10, 20);
            cnc_unit_td_recoil_adjust(dirs[i], &mut x, &mut y);
            assert_eq!((x, y), recoil[i], "recoil dir {}", dirs[i]);
            let (mut x, mut y) = (-5, 7);
            cnc_unit_td_turret_adjust(dirs[i], &mut x, &mut y);
            assert_eq!((x, y), turret[i], "turret dir {}", dirs[i]);
        }

        // Constructor copies Ammo/IsCloakable from the type entry.
        let tidx = 3;
        cnc_unit_td_set_unittype_type(tidx, 2); // UNIT_APC
        cnc_unit_td_set_unittype_maxammo(tidx, 7);
        cnc_unit_td_set_unittype_is_cloakable(tidx, 1);
        cnc_unit_td_set_unittype_primary(tidx, -1); // WEAPON_NONE
        cnc_unit_td_set_unittype_is_transporter(tidx, 0);
        cnc_unit_td_set_unittype_is_to_harvest(tidx, 0);
        let unit = cnc_unit_td_new(tidx, 0);
        assert_eq!(cnc_unit_td_get_ammo(unit), 7);
        assert_eq!(cnc_unit_td_get_is_cloakable(unit), 1);
        assert_eq!(cnc_unit_td_to_type(unit), 2);
        assert_eq!(cnc_unit_td_what_am_i(unit), 3); // RTTI_UNIT
        assert_eq!(cnc_unit_td_get_flagged(unit), -1); // HOUSE_NONE

        cnc_unit_td_units_clear();
        assert_eq!(cnc_unit_td_validate(unit), 0);
        let target_before = cnc_unit_td_as_target(unit);
        cnc_unit_td_units_add(unit);
        assert_eq!(cnc_unit_td_units_count(), 1);
        assert_eq!(cnc_unit_td_validate(unit), 0);
        assert_eq!(cnc_unit_td_as_target(unit), target_before);

        cnc_unit_td_set_coord(unit, 0x1234_5678);
        assert_eq!(
            cnc_unit_td_sort_y(unit),
            0x1234_5678u32.wrapping_add(0x0080_0000)
        );
        assert_eq!(cnc_unit_td_target_coord(unit), 0x1234_5678);
        cnc_unit_td_set_unittype_type(tidx, 13); // UNIT_HOVER
        cnc_unit_td_set_is_tethered(unit, 1);
        assert_eq!(
            cnc_unit_td_sort_y(unit),
            0x1234_5678u32.wrapping_add(0xFF80_0000)
        );
        cnc_unit_td_set_is_tethered(unit, 0);
        cnc_unit_td_set_unittype_type(tidx, 2);

        assert_eq!(cnc_unit_td_pip_count(unit), 0);
        cnc_unit_td_set_unittype_is_transporter(tidx, 1);
        assert_eq!(cnc_unit_td_pip_count(unit), 0);
        cnc_unit_td_set_unittype_is_transporter(tidx, 0);
        cnc_unit_td_set_unittype_is_to_harvest(tidx, 1);
        assert_eq!(cnc_unit_td_pip_count(unit), 0);
        cnc_unit_td_set_unittype_is_to_harvest(tidx, 0);

        assert_eq!(cnc_unit_td_crew_type(unit), 7); // INFANTRY_C1
        cnc_unit_td_set_unittype_primary(tidx, 0);
        assert_eq!(cnc_unit_td_crew_type(unit), 0);
        assert!(!cnc_unit_td_can_player_move(unit));

        assert!(cnc_unit_td_flag_attach(unit, 0));
        assert_eq!(cnc_unit_td_get_flagged(unit), 0);
        assert!(!cnc_unit_td_flag_attach(unit, 1));
        assert!(cnc_unit_td_flag_remove(unit));
        assert_eq!(cnc_unit_td_get_flagged(unit), -1);
        assert!(!cnc_unit_td_flag_remove(unit));
        assert!(!cnc_unit_td_flag_attach(unit, -1));

        cnc_unit_td_set_is_in_limbo(unit, 1);
        assert!(cnc_unit_td_limbo(unit));

        assert_eq!(cnc_unit_td_mission_harvest(unit), 15 * 30);
        assert_eq!(cnc_unit_td_mission_attack(unit), 0);

        cnc_unit_td_set_game_to_play(1);
        cnc_unit_td_set_map_bounds(0, 0, 64, 64);
        let target_cell: i16 = ((22 << 6) | 11) as i16;
        cnc_unit_td_set_cell_land(target_cell, 5); // LAND_TIBERIUM
        cnc_unit_td_set_cell_overlay_data(target_cell, 4);
        let mut center: i16 = ((20 << 6) | 10) as i16;
        assert_eq!(cnc_unit_td_tiberium_check(unit, &mut center, 1, 2), 5);
        assert_eq!(center, target_cell);
        let mut oob: i16 = ((20 << 6) | 10) as i16;
        assert_eq!(cnc_unit_td_tiberium_check(unit, &mut oob, -100, 0), 0);
        assert_eq!(oob, ((20 << 6) | 10) as i16);

        cnc_unit_td_units_clear();
        let mut buf = [0u8; 8192];
        buf[..5].copy_from_slice(b"UNITS");
        cnc_unit_td_read_ini(buf.as_mut_ptr() as *mut c_char);
        assert_eq!(cnc_unit_td_units_count(), 0);

        cnc_unit_td_destroy(unit);
    }
}

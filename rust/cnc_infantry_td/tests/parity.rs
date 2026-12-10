//! Rust-side parity suite for `cnc_infantry_td` (one sequential test: the
//! shipped bodies share the object-model statics).
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]

use std::os::raw::c_char;

use cnc_infantry_td::*;

#[test]
fn infantry_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}

fn suite_body() {
    unsafe {
        // Constructor copies Strength/Ammo from the type entry and
        // IsSecondShot is the negation of IsTwoShooter.
        let tidx = 3;
        cnc_infantry_td_set_infantrytype_type(tidx, 0); // INFANTRY_E1
        cnc_infantry_td_set_infantrytype_max_strength(tidx, 120);
        cnc_infantry_td_set_infantrytype_max_ammo(tidx, 7);
        cnc_infantry_td_set_infantrytype_is_two_shooter(tidx, 0);
        cnc_infantry_td_set_infantrytype_is_civilian(tidx, 0);
        cnc_infantry_td_set_infantrytype_is_capture(tidx, 0);
        cnc_infantry_td_set_infantrytype_primary(tidx, -1); // WEAPON_NONE
        let inf = cnc_infantry_td_new(tidx, 0);
        assert_eq!(cnc_infantry_td_get_strength(inf), 120);
        assert_eq!(cnc_infantry_td_get_ammo(inf), 7);
        assert_eq!(cnc_infantry_td_get_is_second_shot(inf), 1);
        assert_eq!(cnc_infantry_td_to_type(inf), 0);
        assert_eq!(cnc_infantry_td_what_am_i(inf), 1); // RTTI_INFANTRY
        assert!(cnc_infantry_td_is_infantry(inf));
        assert_eq!(cnc_infantry_td_get_doing(inf), -1); // DO_NOTHING
        assert_eq!(cnc_infantry_td_get_fear(inf), 0);
        assert_eq!(cnc_infantry_td_full_name(inf), 0);
        cnc_infantry_td_set_is_technician(inf, 1);
        assert_eq!(cnc_infantry_td_full_name(inf), 650); // TXT_TECHNICIAN
        cnc_infantry_td_set_is_technician(inf, 0);

        // Two-shooter type entries clear IsSecondShot.
        cnc_infantry_td_set_infantrytype_is_two_shooter(tidx, 1);
        let inf2 = cnc_infantry_td_new(tidx, 0);
        assert_eq!(cnc_infantry_td_get_is_second_shot(inf2), 0);
        cnc_infantry_td_destroy(inf2);
        cnc_infantry_td_set_infantrytype_is_two_shooter(tidx, 0);

        // Validate/As_Target go through Infantry.ID (slot-address compare
        // answers -1 on both sides, so Validate is 0 and the target is
        // stable across Add).
        cnc_infantry_td_infantry_clear();
        assert_eq!(cnc_infantry_td_validate(inf), 0);
        let target_before = cnc_infantry_td_as_target(inf);
        cnc_infantry_td_infantry_add(inf);
        assert_eq!(cnc_infantry_td_infantry_count(), 1);
        assert_eq!(cnc_infantry_td_validate(inf), 0);
        assert_eq!(cnc_infantry_td_as_target(inf), target_before);

        // Fire_Coord: flame-thrower type answers Coord, others add
        // XYP_COORD(0,-5) = 0xFFFB.
        cnc_infantry_td_set_coord(inf, 0x0010_0020);
        assert_eq!(cnc_infantry_td_fire_coord(inf, 0), 0x0010_0020 + 0xFFFB);
        cnc_infantry_td_set_infantrytype_type(tidx, 3); // INFANTRY_E4
        assert_eq!(cnc_infantry_td_fire_coord(inf, 0), 0x0010_0020);
        cnc_infantry_td_set_infantrytype_type(tidx, 0);

        // Can_Fire: Target_Legal recorder answers false -> FIRE_ILLEGAL (5).
        // (Primary must be a valid Weapons index: the shipped body indexes
        // Weapons[Primary] before the legality check.)
        cnc_infantry_td_set_infantrytype_primary(tidx, 0);
        assert_eq!(cnc_infantry_td_can_fire(inf, 0, 0), 5);
        cnc_infantry_td_set_infantrytype_primary(tidx, -1);
        // Rearm_Delay defers to the Foot recorder (BOXING undefined).
        assert_eq!(cnc_infantry_td_rearm_delay(inf, false), 0);
        assert_eq!(cnc_infantry_td_rearm_delay(inf, true), 0);
        // Greatest_Threat: unarmed non-engineer answers TARGET_NONE.
        assert_eq!(cnc_infantry_td_greatest_threat(inf, 0), 0);

        // Do_Action state machine over MasterDoControls interrupt bits.
        assert!(cnc_infantry_td_do_action(inf, 0, false)); // DO_STAND_READY
        assert_eq!(cnc_infantry_td_get_doing(inf), 0);
        assert!(cnc_infantry_td_do_action(inf, 2, false)); // DO_PRONE
        assert_eq!(cnc_infantry_td_get_doing(inf), 2);
        assert!(cnc_infantry_td_do_action(inf, 5, false)); // DO_LIE_DOWN
        assert_eq!(cnc_infantry_td_get_doing(inf), 5);
        assert_eq!(cnc_infantry_td_get_is_prone(inf), 1);
        // DO_LIE_DOWN is not interruptable: unforced DO_GET_UP refused.
        assert!(!cnc_infantry_td_do_action(inf, 7, false));
        assert_eq!(cnc_infantry_td_get_doing(inf), 5);
        assert!(cnc_infantry_td_do_action(inf, 7, true));
        assert_eq!(cnc_infantry_td_get_doing(inf), 7);
        assert_eq!(cnc_infantry_td_get_is_prone(inf), 0);

        // Stop_Driver from DO_WALK returns to DO_STAND_READY and answers
        // the Foot recorder's false.
        assert!(cnc_infantry_td_do_action(inf, 3, true)); // DO_WALK
        cnc_infantry_td_set_coord(inf, 0x000A_000A);
        assert!(!cnc_infantry_td_stop_driver(inf));
        assert_eq!(cnc_infantry_td_get_doing(inf), 0);

        // Limbo clears occupation and answers the Techno recorder's true.
        assert!(cnc_infantry_td_limbo(inf));
        assert_eq!(cnc_infantry_td_get_is_in_limbo(inf), 1);

        // Made_A_Kill: Foot recorder increments Kills; the second kill
        // (Random_Pick low 0         // Made_A_Kill: Foot recorder increments Kills; the second kill
        // (Random_Pick low 0 < Kills 1) stokes the infantry.
        assert_eq!(cnc_infantry_td_made_a_kill(inf), 1);
        assert_eq!(cnc_infantry_td_get_kills(inf), 1);
        assert_eq!(cnc_infantry_td_made_a_kill(inf), 2);
        assert_eq!(cnc_infantry_td_get_kills(inf), 2);
        assert_eq!(cnc_infantry_td_get_is_stoked(inf), 1);

        // Assign_Mission clears boxing mode.
        cnc_infantry_td_set_is_boxing(inf, 1);
        cnc_infantry_td_assign_mission(inf, MissionType_MISSION_GUARD as i32);
        assert_eq!(cnc_infantry_td_get_is_boxing(inf), 0);

        // Mission_Attack on a non-engineer defers to Foot (0).
        assert_eq!(cnc_infantry_td_mission_attack(inf), 0);

        // Read_INI driven only to its empty-profile early-out.
        cnc_infantry_td_infantry_clear();
        let mut buf = [0u8; 8192];
        buf[..8].copy_from_slice(b"INFANTRY");
        cnc_infantry_td_read_ini(buf.as_mut_ptr() as *mut c_char);
        assert_eq!(cnc_infantry_td_infantry_count(), 0);

        cnc_infantry_td_destroy(inf);
    }
}

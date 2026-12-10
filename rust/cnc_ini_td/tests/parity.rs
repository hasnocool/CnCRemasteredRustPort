//! Parity checks for the ini_td translation against hand-computed shipped
//! values. The differential harness (`cpp/harness/ini_td_diff.cpp`) sweeps
//! both sides against each other; these pin the values a reader can verify
//! from `TIBERIANDAWN/INI.CPP`, its headers and the stub RNG seam.

use cnc_ini_td::*;
use std::sync::Mutex;

// The translation's recorder state is process-wide (as the shipped globals
// are), so the stateful tests serialise.
static LOCK: Mutex<()> = Mutex::new(());

fn xy(x: i32, y: i32) -> i16 {
    unsafe { XY_Cell_6(x, y) }
}

#[test]
fn cell_helpers_and_distance() {
    let _g = LOCK.lock().unwrap();
    unsafe {
        assert_eq!(Cell_X_7(xy(10, 20)), 10);
        assert_eq!(Cell_Y_8(xy(10, 20)), 20);
        assert_eq!(Coord_Cell_10(Cell_Coord_9(xy(10, 20))), xy(10, 20));
        // Dragon Strike: |dy|=4 > |dx|=3 -> 4 + (3>>1) = 5.
        assert_eq!(Distance_11(xy(0, 0), xy(3, 4)), 5);
        assert_eq!(Distance_11(xy(5, 5), xy(5, 5)), 0);
    }
}

#[test]
fn fixed_conversions() {
    let _g = LOCK.lock().unwrap();
    unsafe {
        // (50<<8)/100 = 128; back: (100*128 + 0x80) >> 8 = 50.
        assert_eq!(Cardinal_To_Fixed_13(100, 50), 128);
        assert_eq!(Fixed_To_Cardinal_14(100, 128), 50);
        assert_eq!(Cardinal_To_Fixed_13(0, 5), 0xFFFF);
        // Product top byte set -> 0xFFFF.
        assert_eq!(Fixed_To_Cardinal_14(65535, 65535), 0xFFFF);
        assert_eq!(Fixed_To_Cardinal_14(1000, 1000), 3906);
    }
}

#[test]
fn add_crc_sequence() {
    let _g = LOCK.lock().unwrap();
    let mut crc: u64 = 0;
    for b in b"SCG01EA.INI" {
        unsafe { Add_CRC_12(&mut crc, *b as u64) };
    }
    assert_eq!(crc, 150889);
}

#[test]
fn set_scenario_name_pins() {
    let _g = LOCK.lock().unwrap();
    reset_world();
    let mut buf = [0i8; 64];
    unsafe {
        Set_Scenario_Name_140(
            buf.as_mut_ptr(),
            7,
            ScenarioPlayerType_SCEN_PLAYER_GDI,
            ScenarioDirType_SCEN_DIR_EAST,
            ScenarioVarType_SCEN_VAR_A,
        );
    }
    let s = cnc_ini_td::movie_text(0); // (unused placeholder to keep imports honest)
    let _ = s;
    let name: String = buf
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8 as char)
        .collect();
    assert_eq!(name, "SCG07EA");
    // No variation files registered: the probe breaks at 'A' -> 'X'.
    let mut buf2 = [0i8; 64];
    unsafe {
        Set_Scenario_Name_140(
            buf2.as_mut_ptr(),
            7,
            ScenarioPlayerType_SCEN_PLAYER_GDI,
            ScenarioDirType_SCEN_DIR_EAST,
            ScenarioVarType_SCEN_VAR_NONE,
        );
    }
    let name2: String = buf2
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8 as char)
        .collect();
    assert_eq!(name2, "SCG07EX");
}

#[test]
fn clip_move_pins() {
    let _g = LOCK.lock().unwrap();
    reset_world();
    unsafe {
        assert_eq!(Clip_Move_162(xy(0, 0), FacingType_FACING_NW, 5), xy(0, 0));
        assert_eq!(
            Clip_Move_162(xy(32, 32), FacingType_FACING_SE, 5),
            xy(37, 37)
        );
        assert_eq!(Clip_Move_162(xy(0, 0), FacingType_FACING_E, 100), xy(63, 0));
        assert_eq!(Clip_Move_162(xy(0, 0), FacingType_FACING_S, 100), xy(0, 63));
    }
}

#[test]
fn clip_scatter_seeded() {
    let _g = LOCK.lock().unwrap();
    reset_world();
    set_random_state(1);
    let got = unsafe { Clip_Scatter_161(xy(32, 32), 4) };
    assert_eq!(got, 1891); // (35,29) under the stub LCG from seed 1
}

#[test]
fn sort_cells_seeded() {
    let _g = LOCK.lock().unwrap();
    reset_world();
    set_random_state(999);
    let mut cells = [xy(0, 0), xy(10, 10), xy(20, 5), xy(5, 20), 0, 0, 0, 0];
    let mut out = [0i16; 8];
    unsafe { Sort_Cells_163(cells.as_mut_ptr(), 4, out.as_mut_ptr()) };
    assert_eq!(&out[..4], &[xy(0, 0), xy(5, 20), xy(20, 5), xy(10, 10)]);
    let _ = &mut cells;
}

#[test]
fn furthest_cell_pin() {
    let _g = LOCK.lock().unwrap();
    reset_world();
    let group = [xy(0, 0), xy(10, 0)];
    let tcells = [xy(1, 1), xy(9, 1), xy(5, 5), xy(0, 10)];
    let got = unsafe {
        Furthest_Cell_164(
            group.as_ptr() as *mut i16,
            2,
            tcells.as_ptr() as *mut i16,
            4,
        )
    };
    assert_eq!(got, 3);
}

#[test]
fn assign_houses_seeded() {
    let _g = LOCK.lock().unwrap();
    reset_world();
    set_random_state(8080);
    set_mplayer_count(2);
    set_mplayer_max(4);
    set_mplayer_credits(5000);
    set_mplayer_local_id(33);
    set_mplayer_id(0, 16);
    set_mplayer_id(1, 33);
    set_mplayer_name(0, "ALICE");
    set_mplayer_name(1, "BOB");
    unsafe { Assign_Houses_147() };
    // Seed 8080 under the stub LCG: ALICE->house7 (pref GOOD, color 1),
    // BOB->house5 (pref BAD, color 2, local); computer houses 4 and 6
    // get colors 3 and 4, pref GOOD.
    assert_eq!(mplayer_house(0), 7);
    assert_eq!(mplayer_house(1), 5);
    assert_eq!(player_house_index(), 5);
    assert_eq!(house_get(7, 0), 1);
    assert_eq!(house_get(7, 10), 1);
    assert_eq!(house_get(7, 11), 0);
    assert_eq!(house_get(5, 10), 2);
    assert_eq!(house_get(5, 11), 1);
    assert_eq!(house_name(7), "ALICE");
    assert_eq!(house_name(5), "BOB");
    assert_eq!(house_get(4, 0), 0);
    assert_eq!(house_get(4, 10), 3);
    assert_eq!(house_get(6, 10), 4);
    // Computer houses are allies of each other, not of the humans.
    // The shipped loop allies each computer house with every computer
    // house including itself.
    assert_eq!(house_get(4, 16), (1 << 4) | (1 << 6));
    assert_eq!(house_get(6, 16), (1 << 4) | (1 << 6));
    assert_eq!(house_get(7, 16), 0);
}

#[test]
fn remove_ai_players_pin() {
    let _g = LOCK.lock().unwrap();
    reset_world();
    for h in 4..10usize {
        house_set(h, 0, if h == 5 { 1 } else { 0 });
    }
    unsafe { Remove_AI_Players_148() };
    for h in 4..10usize {
        assert_eq!(house_get(h, 15), if h == 5 { 0 } else { 1 }, "house {h}");
    }
}

#[test]
fn create_units_direct_pin() {
    let _g = LOCK.lock().unwrap();
    reset_world();
    set_random_state(60606);
    set_mplayer_max(2);
    set_mplayer_count(2);
    set_mplayer_unit_count(6);
    set_mplayer_bases(1);
    set_build_level(5);
    set_waypoint(0, xy(10, 10));
    set_waypoint(1, xy(50, 50));
    set_heap_length(1, 64);
    set_heap_length(2, 64);
    house_set(4, 0, 1);
    house_set(4, 3, 0);
    house_set(4, 7, 0);
    house_set(5, 0, 0);
    house_set(5, 3, 1);
    house_set(5, 7, 1);
    unsafe { Create_Units_143() };
    let units: Vec<i32> = (0..created_unit_count())
        .map(|i| created_unit_type(i as usize))
        .collect();
    assert_eq!(
        units,
        vec![
            UnitType_UNIT_MCV as i32,
            UnitType_UNIT_MTANK as i32,
            UnitType_UNIT_JEEP as i32,
            UnitType_UNIT_MLRS as i32,
            UnitType_UNIT_APC as i32,
            UnitType_UNIT_MCV as i32,
            UnitType_UNIT_LTANK as i32,
            UnitType_UNIT_LTANK as i32,
            UnitType_UNIT_BUGGY as i32,
            UnitType_UNIT_ARTY as i32,
            UnitType_UNIT_BUGGY as i32,
            UnitType_UNIT_BUGGY as i32,
        ]
    );
    let inf: Vec<i32> = (0..created_infantry_count())
        .map(|i| created_infantry_type(i as usize))
        .collect();
    assert_eq!(
        inf,
        vec![
            InfantryType_INFANTRY_E1 as i32,
            InfantryType_INFANTRY_E2 as i32,
            InfantryType_INFANTRY_E1 as i32,
            InfantryType_INFANTRY_E3 as i32,
        ]
    );
    assert_eq!(house_get(4, 8), 6);
    assert_eq!(house_get(5, 8), 6);
}

#[test]
fn ww_profile_pins() {
    let _g = LOCK.lock().unwrap();
    reset_world();
    let mut buf: Vec<i8> = b"[Basic]\r\nIntro=INTRO.VQA\r\nBuildLevel=7\r\n\0"
        .iter()
        .map(|&b| b as i8)
        .collect();
    let mut out = [0i8; 64];
    let n = unsafe {
        WWGetPrivateProfileString_68(
            c"Basic".as_ptr(),
            c"Intro".as_ptr(),
            c"x".as_ptr(),
            out.as_mut_ptr(),
            64,
            buf.as_ptr(),
        )
    };
    assert_eq!(n, 9);
    let s: String = out
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8 as char)
        .collect();
    assert_eq!(s, "INTRO.VQA");
    let v = unsafe {
        WWGetPrivateProfileInt_69(c"Basic".as_ptr(), c"BuildLevel".as_ptr(), 98, buf.as_ptr())
    };
    assert_eq!(v, 7);
    unsafe {
        WWWritePrivateProfileInt_74(
            c"Basic".as_ptr(),
            c"BuildLevel".as_ptr(),
            9,
            buf.as_mut_ptr(),
        );
    }
    let v2 = unsafe {
        WWGetPrivateProfileInt_69(c"Basic".as_ptr(), c"BuildLevel".as_ptr(), 98, buf.as_ptr())
    };
    assert_eq!(v2, 9);
}

#[test]
fn read_missing_file_pin() {
    let _g = LOCK.lock().unwrap();
    reset_world();
    set_scenario(5);
    let mut root: [u8; 5] = *b"NOPE\0";
    let ok = unsafe { Read_Scenario_Ini_141(root.as_mut_ptr() as *mut i8, true) };
    assert!(!ok);
    // Shipped: the early return leaves ScenarioInit incremented.
    assert_eq!(scenario_init(), 1);
    assert_eq!(debug_print_calls(), 2);
}

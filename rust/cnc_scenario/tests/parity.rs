//! Parity pins for `ScenarioClass` (`REDALERT/SCENARIO.CPP`), read off
//! the shipped source. The C++ differential harness
//! (`cpp/harness/scenario_diff.cpp`) compares the same behaviour
//! against the extraction over the recorder stub; the file-static
//! `Clip_Move`/`Clip_Scatter` are pinned here directly (the harness
//! reaches them through `Scan_Place_Object`).

use cnc_scenario::*;
use std::ffi::c_char;

fn xy(x: i16, y: i16) -> i16 {
    ((y as i16) << 7) | (x as i16)
}

fn name_string(s: *const ScenarioClass) -> String {
    let bytes: Vec<u8> = unsafe { (*s).ScenarioName }
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8)
        .collect();
    String::from_utf8(bytes).unwrap()
}

// Globals (Map, Rule) are process-wide; run as one sequential test.
#[test]
fn scenario_parity() {
    // Constructor defaults (SCENARIO.CPP:130-185).
    let s = create_scenario();
    unsafe {
        assert_eq!((*s).Scenario, 1);
        assert_eq!((*s).Difficulty, DiffType_DIFF_NORMAL);
        assert_eq!((*s).CDifficulty, DiffType_DIFF_NORMAL);
        assert_eq!((*s).ShroudTimer.Value, 3600); // TICKS_PER_MINUTE * Rule.ShroudRate(4)
        assert_eq!((*s).Theater, TheaterType_THEATER_TEMPERATE);
        assert_eq!((*s).IntroMovie, VQType_VQ_NONE);
        assert_eq!((*s).ActionMovie, VQType_VQ_NONE);
        assert_eq!((*s).TransitTheme, ThemeType_THEME_NONE);
        assert_eq!((*s).PlayerHouse, HousesType_HOUSE_GREECE);
        assert_eq!((*s).FadeTimer.Value, 0);
        assert!(ScenarioClass::Set_Global_To(s, 5, true) == false);
        assert!((*s).GlobalFlags[5]);
        assert_eq!((*s).IsGlobalChanged, 1);
        assert!(ScenarioClass::Set_Global_To(s, 5, true));
        assert!(ScenarioClass::Set_Global_To(s, 30, true) == false);
        assert!(ScenarioClass::Set_Global_To(s, -1, true) == false);
    }

    // Set_Scenario_Name(int, ...) spelling (SCENARIO.CPP:1859-1987).
    // Stub Percent_Chance is false (-> 'E') and CCFileClass files are
    // unavailable (-> variation 'X' when none requested).
    let cases: &[(i32, i32, i32, i32, &str)] = &[
        (1, 1, 0, 0, "SCG01EA.INI"),  // Greece, East, A
        (5, 0, 1, 1, "SCS05WB.INI"),  // Spain, West, B
        (13, 2, 0, 2, "SCU13EC.INI"), // USSR, East, C
        (7, 3, 1, 3, "SCJ07WD.INI"),  // JP, West, D
        (2, 6, 0, 0, "SCM02EA.INI"),  // multiplayer default prefix M
        (4, 1, 0, -1, "SCG04EX.INI"), // no variation available -> X
    ];
    for &(scen, player, dir, var, expect) in cases {
        cnc_scenario_set_name_int(s as *mut _, scen, player, dir, var);
        assert_eq!(name_string(s), expect);
        assert_eq!(cnc_scenario_get_scenario(s as *const _), scen);
    }

    // Set_Scenario_Name(char const *) + Disect_Scenario_Name round trip.
    let cname = b"SCG05EB.INI\0";
    cnc_scenario_set_name_str(s as *mut _, cname.as_ptr() as *const c_char);
    assert_eq!(name_string(s), "SCG05EB.INI");
    assert_eq!(cnc_scenario_get_scenario(s as *const _), 5);
    let (mut scen, mut player, mut dir, mut var) = (0, 0, 0, 0);
    cnc_scenario_disect(
        cname.as_ptr() as *const c_char,
        &mut scen,
        &mut player,
        &mut dir,
        &mut var,
    );
    assert_eq!((scen, player, dir, var), (5, 1, 0, 1)); // Greece, East, B

    // Do_BW_Fade sets flags + GRAYFADETIME (15); expiry flips to colour.
    cnc_scenario_do_bw_fade(s as *mut _);
    unsafe {
        assert_eq!((*s).IsFadingBW, 1);
        assert_eq!((*s).IsFadingColor, 0);
        assert_eq!((*s).FadeTimer.Value, 15);
    }
    cnc_scenario_set_fade_timer(s as *mut _, 0);
    cnc_scenario_do_fade_ai(s as *mut _);
    unsafe {
        assert_eq!((*s).IsFadingBW, 0);
        assert_eq!((*s).IsFadingColor, 1);
        assert_eq!((*s).FadeTimer.Value, 15);
    }
    destroy_scenario(s);

    // Clip_Move: eight facings from (20,20) by 5, plus map clipping.
    // FACING_N=0 NE=1 E=2 SE=3 S=4 SW=5 W=6 NW=7 (DEFINES.H FacingType).
    let expect = [
        xy(20, 15),
        xy(25, 15),
        xy(25, 20),
        xy(25, 25),
        xy(20, 25),
        xy(15, 25),
        xy(15, 20),
        xy(15, 15),
    ];
    for facing in 0..8 {
        assert_eq!(
            cnc_scenario_clip_move(xy(20, 20), facing, 5),
            expect[facing as usize]
        );
    }
    assert_eq!(cnc_scenario_clip_move(xy(2, 2), 6, 5), xy(0, 2)); // W clipped
    assert_eq!(cnc_scenario_clip_move(xy(20, 20), 0, 30), xy(20, 0)); // N clipped
    assert_eq!(cnc_scenario_clip_move(xy(126, 126), 3, 5), xy(127, 127)); // SE clipped

    // Clip_Scatter over the stub RNG (Random_Pick lo, Percent_Chance
    // false) subtracts a zero distance: the cell is unchanged.
    assert_eq!(cnc_scenario_clip_scatter(xy(20, 20), 3), xy(20, 20));
    assert_eq!(cnc_scenario_clip_scatter(xy(20, 20), 0), xy(20, 20));

    // _build_tech table (SCENARIO.CPP:88-100).
    let tech = [2, 2, 4, 5, 7, 8, 9, 10, 11, 12, 13];
    for (i, &v) in tech.iter().enumerate() {
        assert_eq!(cnc_scenario_build_tech(i as i32), v);
    }
}

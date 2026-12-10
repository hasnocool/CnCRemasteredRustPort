//! Parity pins read off the shipped TD scenario unit
//! (`TIBERIANDAWN/SCENARIO.CPP`) over the recorder stub closure.

use cnc_scenario_td::{
    clear_scenario, do_lose, do_restart, do_win, fill_in_data, fixup_scenario,
    get_aircraft_primary, get_building_max_strength, get_carry_over_money, get_game_active,
    get_infantry_avoiding, get_mplayer_cur_game, get_mplayer_games_played, get_player_nuke_pieces,
    get_required_cd, get_scenario, get_scenario_init, get_tutor_flag, get_unit_pre, read_scenario,
    record_ptr, record_reset, register_building, restate_mission, set_are_thingies_enabled,
    set_briefing_text, set_ccfile_avail_return, set_game_to_play, set_infantry_type,
    set_map_cell_size, set_map_tac, set_mouse_state_return, set_mplayer_cur_game,
    set_mplayer_game_name, set_mplayer_games_played, set_msgbox_return, set_player_actlike,
    set_player_credits, set_player_nuke_pieces, set_read_ini_return, set_required_cd,
    set_running_as_dll, set_scen_var, set_scenario, set_scenario_difficulty, set_special,
    set_tab_height_return, set_tutor_flags, set_unit_pre, set_whom, start_scenario,
    AircraftType_AIRCRAFT_ORCA, GameType_GAME_IPX, HousesType_HOUSE_GOOD,
    ScenarioVarType_SCEN_VAR_B, StructType_STRUCT_WEAP, UnitType_UNIT_APC,
    WeaponType_WEAPON_DRAGON, WeaponType_WEAPON_OBELISK_LASER,
};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn rec() -> cnc_scenario_td::Record {
    unsafe { *record_ptr() }
}

fn cstr(s: &std::ffi::CString) -> *mut std::ffi::c_char {
    s.as_ptr() as *mut std::ffi::c_char
}

#[test]
fn difficulty_assigns_handicap_only_in_normal() {
    let _s = serial();
    record_reset();
    set_scenario_difficulty(0);
    set_scenario_difficulty(1);
    set_scenario_difficulty(2);
    set_scenario_difficulty(7);
    let r = rec();
    assert_eq!(r.AssignHandicap_Calls, 3);
    assert_eq!(r.AssignHandicap_LastDiff, 2);
    set_game_to_play(GameType_GAME_IPX);
    set_scenario_difficulty(0);
    assert_eq!(rec().AssignHandicap_Calls, 3);
}

#[test]
fn clear_scenario_initializes_everything() {
    let _s = serial();
    record_reset();
    clear_scenario();
    let r = rec();
    assert_eq!(r.ClassInitCalls.iter().sum::<i32>(), 16);
    assert_eq!(r.MapInitClear_Calls, 1);
    assert_eq!(r.ScoreInit_Calls, 1);
    assert_eq!(r.LogicInit_Calls, 1);
    assert_eq!(r.BaseInit_Calls, 1);
    assert_eq!(r.CurrentObjectClear_Calls, 1);
    assert_eq!(r.InvalidateIcons_Calls, 1);
    assert_eq!(unsafe { *cnc_scenario_td::end_count_down_ptr() }, 450);
    assert_eq!(unsafe { *cnc_scenario_td::crate_count_ptr() }, 0);
    assert!(!unsafe { *cnc_scenario_td::crate_maker_ptr() });
}

#[test]
fn fill_in_data_updates_buildables_and_player_names() {
    let _s = serial();
    record_reset();
    register_building(false, true, StructType_STRUCT_WEAP);
    register_building(true, false, StructType_STRUCT_WEAP);
    fill_in_data();
    let r = rec();
    assert_eq!(r.BuildingUpdateBuildables_Calls, 2);
    assert_eq!(r.MapFlagRedraw_Calls, 1);
    assert_eq!(r.MapFlagRedraw_Last, 1);
    assert_eq!(r.MapPlayerNames_Calls, 0);
    set_game_to_play(GameType_GAME_IPX);
    fill_in_data();
    assert_eq!(rec().MapPlayerNames_Calls, 1);
    assert_eq!(get_scenario_init(), 0);
}

#[test]
fn read_scenario_success_and_failure() {
    let _s = serial();
    record_reset();
    set_tab_height_return(42);
    set_map_cell_size(128, 128);
    set_scenario(3);
    set_tutor_flags(9, 9);
    let root = std::ffi::CString::new("SCG03EA").unwrap();
    assert!(read_scenario(cstr(&root)));
    let r = rec();
    assert_eq!(r.MapSetView_Calls, 1);
    assert_eq!(r.MapSetView_Last0, 0);
    assert_eq!(r.MapSetView_Last1, 42);
    assert_eq!(r.MapSetView_Last2, 128);
    assert_eq!(r.MapSetView_Last3, 128);
    assert_eq!(get_tutor_flag(0), 0);
    assert_eq!(get_tutor_flag(1), 0);
    assert_eq!(get_scenario_init(), 0);
    set_read_ini_return(0);
    let bad = std::ffi::CString::new("SCG99EA").unwrap();
    assert!(!read_scenario(cstr(&bad)));
    let r = rec();
    assert_eq!(r.GlyphCalls, 1);
    let glyph = unsafe { std::ffi::CStr::from_ptr(r.Glyph_Last.as_ptr()) }
        .to_str()
        .unwrap()
        .to_owned();
    assert_eq!(glyph, "Failed to load scenario SCG99EA");
}

#[test]
fn start_scenario_first_mission_skips_intro() {
    let _s = serial();
    record_reset();
    set_scenario(1);
    set_whom(HousesType_HOUSE_GOOD);
    set_map_cell_size(128, 128);
    let root = std::ffi::CString::new("SCG01EA").unwrap();
    assert!(start_scenario(cstr(&root), true));
    let r = rec();
    // Intro plays too: skip condition is Scenario==1 AND Whom!=GOOD.
    assert_eq!(r.PlayMovie_Calls, 3);
    assert_eq!(r.PlayMovie_LastHasTheme, 1);
    assert_eq!(r.ThemeQueue_Calls, 1);
    assert_eq!(
        r.ThemeQueue_LastTheme,
        cnc_scenario_td::ThemeType_THEME_AOI as i32
    );
    assert_eq!(r.OptionsSet_Calls, 1);
    assert_eq!(unsafe { *cnc_scenario_td::preserve_vqa_screen_ptr() }, 1);
}

#[test]
fn do_win_single_player_carries_money_and_advances() {
    let _s = serial();
    record_reset();
    set_scenario(3);
    set_map_tac(100, 50, 2560, 2560);
    set_map_cell_size(128, 128);
    set_player_credits(12345);
    set_player_nuke_pieces(3);
    set_required_cd(99);
    do_win();
    assert_eq!(get_required_cd(), 0);
    assert_eq!(get_carry_over_money(), 12345);
    assert_eq!(get_scenario(), 4);
    assert_eq!(get_player_nuke_pieces(), 3);
    let r = rec();
    assert_eq!(r.FancyText_LastText, 22);
    assert_eq!(r.FancyText_LastX, 220);
    assert_eq!(r.FancyText_LastY, 168);
    assert_eq!(r.TimerSet_LastValue, 180);
    assert_eq!(r.ScorePresentation_Calls, 1);
    assert_eq!(r.MapSelection_Calls, 1);
    assert_eq!(r.SetScenarioName_Calls, 1);
    assert_eq!(r.SetScenarioName_LastScenario, 4);
    let name = unsafe {
        std::ffi::CStr::from_ptr(cnc_scenario_td::scenario_name_ptr() as *const std::ffi::c_char)
    }
    .to_str()
    .unwrap()
    .to_owned();
    assert_eq!(name, "S4--1--1--1");
}

#[test]
fn do_win_multiplayer_clamps_and_stops() {
    let _s = serial();
    record_reset();
    set_scenario(3);
    set_game_to_play(GameType_GAME_IPX);
    set_mplayer_game_name(b"GAMENAME");
    set_mplayer_games_played(0);
    set_mplayer_cur_game(3);
    set_map_tac(100, 50, 2560, 2560);
    do_win();
    assert_eq!(get_mplayer_games_played(), 1);
    assert_eq!(get_mplayer_cur_game(), 3);
    assert!(!get_game_active());
    let name =
        unsafe {
            std::ffi::CStr::from_ptr(
                cnc_scenario_td::mplayer_game_name_ptr() as *const std::ffi::c_char
            )
        }
        .to_str()
        .unwrap()
        .to_owned();
    assert_eq!(name, "");
    assert_eq!(rec().MultiScore_Calls, 1);
}

#[test]
fn do_lose_replay_and_quit() {
    let _s = serial();
    record_reset();
    set_scenario(3);
    set_map_tac(100, 50, 2560, 2560);
    set_map_cell_size(128, 128);
    set_msgbox_return(0);
    do_lose();
    let r = rec();
    // LoseMovie + Intro + Action from the replayed Start_Scenario.
    assert_eq!(r.PlayMovie_Calls, 3);
    assert_eq!(r.Speak_LastVox, 1);
    assert_eq!(r.MsgBox_LastMsg, 656);

    record_reset();
    set_scenario(3);
    set_map_tac(100, 50, 2560, 2560);
    set_msgbox_return(1);
    do_lose();
    assert!(!get_game_active());
}

#[test]
fn do_restart_shows_message_and_reloads() {
    let _s = serial();
    record_reset();
    set_map_cell_size(128, 128);
    set_mouse_state_return(1);
    do_restart();
    let r = rec();
    assert_eq!(r.MsgBox_LastMsg, 706);
    assert_eq!(r.ReadScenarioIni_Calls, 1);
    assert_eq!(r.MapRender_Calls, 1);
    assert_eq!(r.ShowMouse_Calls, 1);
    assert_eq!(r.HideMouse_Calls, 1);
}

#[test]
fn restate_mission_paths() {
    let _s = serial();
    record_reset();
    set_briefing_text(b"OBJECTIVE TEXT");
    set_ccfile_avail_return(1);
    set_msgbox_return(1);
    let name = std::ffi::CString::new("SCG03EA").unwrap();
    assert!(restate_mission(name.as_ptr(), 37, 0));
    let r = rec();
    assert_eq!(r.MsgBox_Calls, 1);
    assert_eq!(r.MsgBox_LastMsg, -99);
    let text = unsafe { std::ffi::CStr::from_ptr(r.MsgBox_LastText.as_ptr()) }
        .to_str()
        .unwrap()
        .to_owned();
    assert_eq!(text, "OBJECTIVE TEXT");
    set_ccfile_avail_return(0);
    set_msgbox_return(0);
    assert!(restate_mission(name.as_ptr(), 37, 0));
    set_briefing_text(b"");
    let before = rec().MsgBox_Calls;
    assert!(!restate_mission(name.as_ptr(), 37, 0));
    assert_eq!(rec().MsgBox_Calls, before);
}

#[test]
fn fixup_scenario_modern_and_legacy() {
    let _s = serial();
    record_reset();
    set_infantry_type(2, true, false);
    set_infantry_type(3, false, false);
    set_player_actlike(HousesType_HOUSE_GOOD);
    set_scenario(8);
    set_scen_var(ScenarioVarType_SCEN_VAR_B);
    set_special(false, true);
    fixup_scenario();
    assert!(get_infantry_avoiding(2));
    assert!(!get_infantry_avoiding(3));
    assert_eq!(rec().InfantryAsRef_Calls, 20);
    assert_eq!(
        get_aircraft_primary(AircraftType_AIRCRAFT_ORCA as usize),
        WeaponType_WEAPON_DRAGON
    );
    assert_eq!(
        get_building_max_strength(StructType_STRUCT_WEAP as usize),
        520
    );
    assert_eq!(
        get_unit_pre(UnitType_UNIT_APC as usize),
        4096u64 /* STRUCTF_REPAIR (1L<<12) */
    );

    record_reset();
    set_infantry_type(2, true, true);
    set_unit_pre(
        UnitType_UNIT_APC as usize,
        (4096u64/* STRUCTF_REPAIR (1L<<12) */) | 8,
    );
    set_scenario(72);
    fixup_scenario();
    assert!(!get_infantry_avoiding(2));
    assert_eq!(
        get_aircraft_primary(AircraftType_AIRCRAFT_ORCA as usize),
        WeaponType_WEAPON_OBELISK_LASER
    );
    assert_eq!(
        get_building_max_strength(StructType_STRUCT_WEAP as usize),
        400
    );
    assert_eq!(get_unit_pre(UnitType_UNIT_APC as usize), 8);
}

#[test]
fn do_win_gdi_ending_and_jurassic() {
    let _s = serial();
    record_reset();
    set_scenario(15);
    set_map_tac(100, 50, 2560, 2560);
    do_win();
    assert_eq!(rec().EndingGDI_Calls, 1);
    assert!(!get_game_active());

    record_reset();
    set_scenario(5);
    set_special(true, false);
    set_are_thingies_enabled(true);
    set_running_as_dll(true);
    set_map_tac(100, 50, 2560, 2560);
    do_win();
    let r = rec();
    assert_eq!(r.ProgEnd_Calls, 1);
    assert_eq!(r.ExitCalls, 0);
}

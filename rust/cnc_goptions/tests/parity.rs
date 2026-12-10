// Parity tests for `REDALERT/GOPTIONS.CPP`, with every expected number read
// off the shipped sources (the exact lines are named in `src/lib.rs`), not
// from a run of this translation:
//
//   Adjust at SeenBuff 320x200, RESFACTOR 2: OptionWidth 448,
//     OptionHeight 200, OptionX (320-448)/2 = -64, OptionY 0, ButtonWidth
//     260, OButtonHeight 18, CaptionYPos 10, ButtonY 42, Border1Len 144,
//     Border2Len 32, ButtonResumeY 200-38 = 162. At 640x400: OptionX 96,
//     OptionY 100.
//   NORMAL builds seven buttons (ids 1..7, texts 35/36/37/41/45/43/293);
//     INTERNET builds four (delete text becomes TXT_RESIGN 327); SKIRMISH
//     builds three. KN_DOWN from resume wraps through the missing buttons
//     to game in skirmish. BUTTON_RESUME|KN_BUTTON and KN_ESC both end
//     through Save_Settings.

use cnc_goptions::{
    cnc_goptions_adjust, cnc_goptions_breakout_get, cnc_goptions_create,
    cnc_goptions_destroy, cnc_goptions_fields, cnc_goptions_init_globals,
    cnc_goptions_process, cnc_goptions_push_input, cnc_goptions_record,
    cnc_goptions_record_reset, cnc_goptions_restarts_get, cnc_goptions_set_flags,
    cnc_goptions_set_load_result, cnc_goptions_set_main_loop, cnc_goptions_set_message_box,
    cnc_goptions_set_player, cnc_goptions_set_players, cnc_goptions_set_restate,
    cnc_goptions_set_scen, cnc_goptions_set_seen, cnc_goptions_set_session_type,
    cnc_goptions_set_surrender, CNC_GOptions_Record, BUTTON_COUNT, BUTTON_DELETE,
    BUTTON_GAME, BUTTON_LOAD, BUTTON_QUIT, BUTTON_RESUME, BUTTON_RESTATE, BUTTON_SAVE,
    GAME_INTERNET, GAME_NORMAL, GAME_SKIRMISH, KN_BUTTON, KN_DOWN, KN_ESC, KN_RETURN,
    KN_UP, LEFTPRESS, RESFACTOR, RIGHTPRESS, TPF_BUTTON, TPF_TEXT, TXT_CANCEL,
    TXT_CONFIRM_EXIT, TXT_DELETE_MISSION, TXT_GAME_CONTROLS, TXT_LOAD_MISSION,
    TXT_QUIT_MISSION, TXT_RESTATE_MISSION, TXT_RESIGN, TXT_RESUME_MISSION,
    TXT_SAVE_MISSION, WINDOW_EDITOR,
};
use std::ffi::c_char;

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

static mut SCENARIO_BUF: [u8; 16] = *b"SCENARIO.INI\0\0\0\0";
static mut BRIEF_BUF: [u8; 16] = *b"MOVIE.VQA\0\0\0\0\0\0\0";

fn reset() {
    unsafe {
        cnc_goptions_init_globals();
        cnc_goptions_record_reset();
        cnc_goptions_set_flags(0, 0);
        cnc_goptions_set_load_result(0);
        cnc_goptions_set_restate(0);
        cnc_goptions_set_surrender(0);
        cnc_goptions_set_message_box(0);
        cnc_goptions_set_main_loop(0);
    }
}

fn setup(session_type: i32, seen_w: i32, seen_h: i32) {
    unsafe {
        cnc_goptions_set_session_type(session_type);
        cnc_goptions_set_players(2);
        cnc_goptions_set_player(0, 10, 0);
        cnc_goptions_set_player(1, 11, 0);
        cnc_goptions_set_scen(
            SCENARIO_BUF.as_mut_ptr() as *mut c_char,
            BRIEF_BUF.as_mut_ptr() as *mut c_char,
        );
        cnc_goptions_set_seen(seen_w, seen_h);
    }
}

fn run(session_type: i32, inputs: &[i32]) -> CNC_GOptions_Record {
    setup(session_type, 320, 200);
    for key in inputs {
        unsafe { cnc_goptions_push_input(*key) };
    }
    unsafe {
        let obj = cnc_goptions_create();
        cnc_goptions_adjust(obj);
        cnc_goptions_process(obj);
        let rec = *cnc_goptions_record();
        cnc_goptions_destroy(obj);
        rec
    }
}

#[test]
fn shipped_constants_are_pinned() {
    let _serial = serial();
    assert_eq!(BUTTON_LOAD, 1);
    assert_eq!(BUTTON_SAVE, 2);
    assert_eq!(BUTTON_DELETE, 3);
    assert_eq!(BUTTON_GAME, 4);
    assert_eq!(BUTTON_QUIT, 5);
    assert_eq!(BUTTON_RESUME, 6);
    assert_eq!(BUTTON_RESTATE, 7);
    assert_eq!(BUTTON_COUNT, 8);
    assert_eq!(RESFACTOR, 2);
    assert_eq!(WINDOW_EDITOR, 5);
    assert_eq!(TPF_BUTTON, 0x0116);
    assert_eq!(TPF_TEXT, 0x0016);
    assert_eq!(KN_ESC, 0x1B);
    assert_eq!(KN_RETURN, 0x0D);
    assert_eq!(KN_UP, 0x26);
    assert_eq!(KN_DOWN, 0x28);
    assert_eq!(KN_BUTTON, 0x8000);
    assert_eq!(LEFTPRESS, 1);
    assert_eq!(RIGHTPRESS, 0x10);
    assert_eq!(GAME_NORMAL, 0);
    assert_eq!(GAME_INTERNET, 4);
    assert_eq!(GAME_SKIRMISH, 5);
    assert_eq!(TXT_LOAD_MISSION, 35);
    assert_eq!(TXT_SAVE_MISSION, 36);
    assert_eq!(TXT_DELETE_MISSION, 37);
    assert_eq!(TXT_GAME_CONTROLS, 41);
    assert_eq!(TXT_RESUME_MISSION, 43);
    assert_eq!(TXT_QUIT_MISSION, 45);
    assert_eq!(TXT_CONFIRM_EXIT, 159);
    assert_eq!(TXT_RESTATE_MISSION, 293);
    assert_eq!(TXT_RESIGN, 327);
    assert_eq!(TXT_CANCEL, 19);
}

#[test]
fn adjust_variables_uses_resfactor_and_seen_size() {
    let _serial = serial();
    reset();
    setup(GAME_NORMAL, 320, 200);
    unsafe {
        let obj = cnc_goptions_create();
        cnc_goptions_adjust(obj);
        let mut fields = [0i32; 11];
        cnc_goptions_fields(obj, fields.as_mut_ptr());
        assert_eq!(fields, [448, 200, -64, 0, 260, 18, 10, 42, 144, 32, 162]);
        cnc_goptions_destroy(obj);
    }
    setup(GAME_NORMAL, 640, 400);
    unsafe {
        let obj = cnc_goptions_create();
        cnc_goptions_adjust(obj);
        let mut fields = [0i32; 11];
        cnc_goptions_fields(obj, fields.as_mut_ptr());
        assert_eq!(fields[2], 96);
        assert_eq!(fields[3], 100);
        cnc_goptions_destroy(obj);
    }
}

#[test]
fn normal_resume_cycles_and_saves() {
    let _serial = serial();
    reset();
    let rec = run(
        GAME_NORMAL,
        &[KN_DOWN, KN_UP, BUTTON_RESUME | KN_BUTTON],
    );
    assert_eq!(rec.ButtonCreations, 7);
    let ids: Vec<i32> = rec.Buttons[..7].iter().map(|b| b.id).collect();
    let texts: Vec<i32> = rec.Buttons[..7].iter().map(|b| b.text).collect();
    assert_eq!(ids, [1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(texts, [35, 36, 37, 41, 45, 43, 293]);
    assert!(rec.Buttons[..7].iter().all(|b| b.style == 0x0116));
    assert_eq!(rec.AddTailCalls, 8);
    assert_eq!(rec.DrawAllCalls, 1);
    assert_eq!(rec.VisitCalls, 9);
    assert_eq!(rec.InputCalls, 3);
    assert_eq!(rec.CallBacks, 3);
    assert_eq!(rec.SaveSettingsCalls, 1);
    assert_eq!(rec.KeyboardClearCalls, 2);
    assert_eq!(rec.DeleteListCount, 9);
    assert_eq!(rec.FancyCalls, 1);
    assert_eq!(rec.FancyForeIsScheme, 1);
    assert_eq!(rec.FancyFlag, 0x0116);
    assert_eq!(rec.CaptionID, 47);
    assert_eq!(rec.TurnOnIDs[..4], [6, 7, 6, 6]);
    assert_eq!(rec.TurnOffIDs[..4], [6, 7, 6, 6]);
}

#[test]
fn internet_quit_goes_through_surrender() {
    let _serial = serial();
    reset();
    unsafe { cnc_goptions_set_surrender(1) };
    let rec = run(GAME_INTERNET, &[BUTTON_QUIT | KN_BUTTON]);
    assert_eq!(rec.ButtonCreations, 4);
    let ids: Vec<i32> = rec.Buttons[..4].iter().map(|b| b.id).collect();
    let texts: Vec<i32> = rec.Buttons[..4].iter().map(|b| b.text).collect();
    assert_eq!(ids, [3, 4, 5, 6]);
    assert_eq!(texts, [327, 41, 45, 43]);
    assert_eq!(rec.SurrenderCalls, 1);
    assert_eq!(rec.SurrenderArgs[0], 159);
    assert_eq!(rec.QueueExitCalls, 1);
    assert_eq!(rec.MainLoopCalls, 1);
    assert_eq!(rec.CallBacks, 0);
    assert_eq!(rec.DeleteListCount, 6);
}

#[test]
fn skirmish_down_wraps_to_game_and_return_activates_it() {
    let _serial = serial();
    reset();
    let rec = run(
        GAME_SKIRMISH,
        &[KN_DOWN, KN_RETURN, BUTTON_RESUME | KN_BUTTON],
    );
    assert_eq!(rec.ButtonCreations, 3);
    assert_eq!(rec.GameControlsCalls, 1);
    assert_eq!(rec.SaveSettingsCalls, 1);
}

#[test]
fn load_save_delete_modes_reach_the_load_dialog() {
    let _serial = serial();
    reset();
    let rec = run(
        GAME_NORMAL,
        &[BUTTON_LOAD | KN_BUTTON, BUTTON_RESUME | KN_BUTTON],
    );
    assert_eq!(rec.LoadProcessCalls, 1);
    assert_eq!(rec.LoadModes[0], 1);
    assert_eq!(rec.DrawAllCalls, 2);

    reset();
    let rec = run(
        GAME_NORMAL,
        &[BUTTON_SAVE | KN_BUTTON, BUTTON_RESUME | KN_BUTTON],
    );
    assert_eq!(rec.LoadModes[0], 2);

    reset();
    let rec = run(
        GAME_NORMAL,
        &[BUTTON_DELETE | KN_BUTTON, BUTTON_RESUME | KN_BUTTON],
    );
    assert_eq!(rec.LoadModes[0], 3);
}

#[test]
fn quit_message_box_abort_continues_restart_ends() {
    let _serial = serial();
    reset();
    unsafe { cnc_goptions_set_message_box(1) };
    let rec = run(
        GAME_NORMAL,
        &[BUTTON_QUIT | KN_BUTTON, BUTTON_RESUME | KN_BUTTON],
    );
    assert_eq!(rec.MessageBoxCalls, 1);
    assert_eq!(
        [rec.MBArgs0, rec.MBArgs1, rec.MBArgs2, rec.MBArgs3],
        [159, 354, 19, 355]
    );
    assert_eq!(rec.QueueExitCalls, 0);
    assert_eq!(rec.DrawAllCalls, 2);

    reset();
    unsafe { cnc_goptions_set_message_box(2) };
    let _rec = run(GAME_NORMAL, &[BUTTON_QUIT | KN_BUTTON]);
    assert_eq!(unsafe { cnc_goptions_restarts_get() }, 1);
}

#[test]
fn restate_false_plays_movie_and_fades() {
    let _serial = serial();
    reset();
    let rec = run(GAME_NORMAL, &[BUTTON_RESTATE | KN_BUTTON]);
    assert_eq!(rec.RestateCalls, 1);
    assert_eq!(rec.RestateScenIsSet, 1);
    assert_eq!(rec.RestateText1, 299);
    assert_eq!(rec.RestateText2, 43);
    assert_eq!(rec.PlayMovieCalls, 1);
    assert_eq!(rec.PlayMovieArgIsBrief, 1);
    assert_eq!(rec.PaletteAdjustCalls, 2);
    assert_eq!(rec.PaletteAdjustArgs[0], 8);
    assert_eq!(rec.PaletteAdjustWithPal[0], 1);
    assert_eq!(rec.PaletteAdjustArgs[1], 255);
    assert_eq!(rec.PaletteSetCalls, 3);
    assert_eq!(rec.PaletteSetWhich[0], 0);
    assert_eq!(rec.PaletteSetWhich[2], 2);
    assert_eq!(rec.ThemeSongCalls, 1);
    assert_eq!(rec.ThemeSongLast, -2);
    assert_eq!(rec.MapRedrawCalls, 3);
    assert_eq!(rec.MapRenderCalls, 2);
    assert_eq!(unsafe { cnc_goptions_breakout_get() }, 1);
}

#[test]
fn restate_true_skips_movie_and_theme() {
    let _serial = serial();
    reset();
    unsafe { cnc_goptions_set_restate(1) };
    let rec = run(GAME_NORMAL, &[BUTTON_RESTATE | KN_BUTTON]);
    assert_eq!(rec.PlayMovieCalls, 0);
    assert_eq!(rec.ThemeSongCalls, 0);
    assert_eq!(rec.PaletteSetCalls, 3);
}

#[test]
fn escape_and_empty_queue_both_resume() {
    let _serial = serial();
    reset();
    let rec = run(GAME_NORMAL, &[KN_ESC]);
    assert_eq!(rec.SaveSettingsCalls, 1);
    assert_eq!(rec.InputKeys[0], KN_ESC);

    reset();
    let rec = run(GAME_NORMAL, &[]);
    assert_eq!(rec.SaveSettingsCalls, 1);
    assert_eq!(rec.InputKeys[0], KN_ESC);
}

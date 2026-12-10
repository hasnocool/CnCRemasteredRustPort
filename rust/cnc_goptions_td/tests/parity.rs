// Parity tests for `TIBERIANDAWN/GOPTIONS.CPP`, with every expected number
// read off the shipped sources (the exact lines are named in `src/lib.rs`),
// not from a run of this translation:
//
//   Adjust at SeenBuff 320x200 (factor 1): OptionWidth 224, OptionHeight
//     100, OptionX 48, OptionY 50, ButtonWidth 130, OButtonHeight 9,
//     CaptionYPos 5, ButtonY 21, Border1Len 72, Border2Len 16,
//     ButtonResumeY 85. At 640x400 (factor 2): OptionX 96, OptionY 100,
//     ButtonResumeY 170.
//   NORMAL builds seven buttons (ids 1..7, texts 53/54/55/59/63/61/636);
//     INTERNET builds four (delete text becomes TXT_RESIGN 677). KN_DOWN in
//     internet wraps resume->delete; KN_UP wraps delete->resume. The resume
//     path makes no Save_Settings call in this build. Restate plays the
//     brief movie when `<brief>.VQA` is available, else the action movie,
//     between two 768-byte palette memsets (1, then 0).
//   Draw_Caption filigree frames: controls 2, delete 4, dialog 0, serial 6,
//     phone 8, visual 10, network 12, join-network 14, sound 16.

use cnc_goptions_td::{
    cnc_goptions_td_adjust, cnc_goptions_td_black_palette, cnc_goptions_td_breakout_get,
    cnc_goptions_td_create, cnc_goptions_td_destroy, cnc_goptions_td_draw_caption,
    cnc_goptions_td_fields, cnc_goptions_td_init_globals, cnc_goptions_td_process,
    cnc_goptions_td_push_input, cnc_goptions_td_record, cnc_goptions_td_record_reset,
    cnc_goptions_td_restarts_get, cnc_goptions_td_set_confirmation,
    cnc_goptions_td_set_file_available, cnc_goptions_td_set_flags,
    cnc_goptions_td_set_game, cnc_goptions_td_set_load_result,
    cnc_goptions_td_set_main_loop, cnc_goptions_td_set_message_box,
    cnc_goptions_td_set_restate, cnc_goptions_td_set_scen, cnc_goptions_td_set_seen,
    cnc_goptions_td_set_surrender, cnc_goptions_td_set_version_number,
    cnc_goptions_td_set_window, CNC_GOptions_Record, BOXSTYLE_GREEN_BORDER_VALUE,
    BUTTON_COUNT, BUTTON_DELETE, BUTTON_LOAD, BUTTON_QUIT, BUTTON_RESUME,
    BUTTON_RESTATE, BUTTON_SAVE, CC_GREEN, DKGREY, GAME_INTERNET, GAME_NORMAL,
    KN_BUTTON, KN_DOWN, KN_ESC, KN_RETURN, KN_UP, LEFTPRESS, RIGHTPRESS,
    SHAPE_CENTER, TPF_6POINT, TPF_6PT_GRAD, TPF_CENTER, TPF_NOSHADOW, TPF_RIGHT,
    TPF_USE_GRAD_PAL, TXT_ABORT, TXT_CANCEL, TXT_CONFIRM_EXIT, TXT_DELETE_MISSION,
    TXT_GAME_CONTROLS, TXT_LOAD_MISSION, TXT_OPTIONS, TXT_QUIT_MISSION,
    TXT_RESTART, TXT_RESTATE_MISSION, TXT_RESIGN, TXT_RESUME_MISSION,
    TXT_SAVE_MISSION, TXT_VIDEO, WINDOW_EDITOR, WINDOW_MAIN, WINDOWHEIGHT,
    WINDOWWIDTH, WINDOWX, WINDOWY,
};
use std::ffi::c_char;

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

static mut SCENARIO_BUF: [u8; 16] = *b"SCENARIO.INI\0\0\0\0";
static mut BRIEF_BUF: [u8; 16] = *b"MOVIE.VQA\0\0\0\0\0\0\0";
static mut ACTION_BUF: [u8; 16] = *b"ACTION.VQA\0\0\0\0\0\0";
static mut VERSION_BUF: [u8; 16] = *b"TD-1.0\0\0\0\0\0\0\0\0\0\0";

fn reset() {
    unsafe {
        cnc_goptions_td_init_globals();
        cnc_goptions_td_record_reset();
        cnc_goptions_td_set_flags(0, 0);
        cnc_goptions_td_set_load_result(0);
        cnc_goptions_td_set_restate(0);
        cnc_goptions_td_set_surrender(0);
        cnc_goptions_td_set_message_box(0);
        cnc_goptions_td_set_confirmation(0);
        cnc_goptions_td_set_file_available(0);
        cnc_goptions_td_set_version_number(7);
        cnc_goptions_td_set_main_loop(0);
    }
}

fn setup(game_type: i32, seen_w: i32, seen_h: i32) {
    unsafe {
        cnc_goptions_td_set_game(game_type);
        cnc_goptions_td_set_scen(
            SCENARIO_BUF.as_mut_ptr() as *mut c_char,
            BRIEF_BUF.as_ptr() as *mut c_char,
            ACTION_BUF.as_ptr() as *mut c_char,
            VERSION_BUF.as_ptr() as *mut c_char,
        );
        cnc_goptions_td_set_seen(seen_w, seen_h);
        cnc_goptions_td_set_window(WINDOW_EDITOR, 10, 20, 30, 40);
    }
}

fn run(game_type: i32, inputs: &[i32]) -> CNC_GOptions_Record {
    setup(game_type, 320, 200);
    for key in inputs {
        unsafe { cnc_goptions_td_push_input(*key) };
    }
    unsafe {
        let obj = cnc_goptions_td_create();
        cnc_goptions_td_adjust(obj);
        cnc_goptions_td_process(obj);
        let rec = *cnc_goptions_td_record();
        cnc_goptions_td_destroy(obj);
        rec
    }
}

#[test]
fn shipped_constants_are_pinned() {
    let _serial = serial();
    assert_eq!(BUTTON_LOAD, 1);
    assert_eq!(BUTTON_SAVE, 2);
    assert_eq!(BUTTON_DELETE, 3);
    assert_eq!(BUTTON_QUIT, 5);
    assert_eq!(BUTTON_RESUME, 6);
    assert_eq!(BUTTON_RESTATE, 7);
    assert_eq!(BUTTON_COUNT, 8);
    assert_eq!(GAME_NORMAL, 0);
    assert_eq!(GAME_INTERNET, 4);
    assert_eq!(WINDOW_MAIN, 0);
    assert_eq!(WINDOW_EDITOR, 5);
    assert_eq!(WINDOWX, 0);
    assert_eq!(WINDOWY, 1);
    assert_eq!(WINDOWWIDTH, 2);
    assert_eq!(WINDOWHEIGHT, 3);
    assert_eq!(BOXSTYLE_GREEN_BORDER_VALUE, 11);
    assert_eq!(CC_GREEN, 3);
    assert_eq!(DKGREY, 13);
    assert_eq!(SHAPE_CENTER, 0x20);
    assert_eq!(TPF_6POINT, 0x0002);
    assert_eq!(TPF_6PT_GRAD, 0x0006);
    assert_eq!(TPF_NOSHADOW, 0x0010);
    assert_eq!(TPF_CENTER, 0x0100);
    assert_eq!(TPF_RIGHT, 0x0200);
    assert_eq!(TPF_USE_GRAD_PAL, 0x4000);
    assert_eq!(KN_ESC, 0x101B);
    assert_eq!(KN_RETURN, 0x100D);
    assert_eq!(KN_UP, 0x1026);
    assert_eq!(KN_DOWN, 0x1028);
    assert_eq!(KN_BUTTON, 0x8000);
    assert_eq!(LEFTPRESS, 1);
    assert_eq!(RIGHTPRESS, 0x10);
    assert_eq!(TXT_LOAD_MISSION, 53);
    assert_eq!(TXT_SAVE_MISSION, 54);
    assert_eq!(TXT_DELETE_MISSION, 55);
    assert_eq!(TXT_GAME_CONTROLS, 59);
    assert_eq!(TXT_RESUME_MISSION, 61);
    assert_eq!(TXT_QUIT_MISSION, 63);
    assert_eq!(TXT_OPTIONS, 65);
    assert_eq!(TXT_CONFIRM_EXIT, 216);
    assert_eq!(TXT_CANCEL, 27);
    assert_eq!(TXT_RESTATE_MISSION, 636);
    assert_eq!(TXT_VIDEO, 642);
    assert_eq!(TXT_RESIGN, 677);
    assert_eq!(TXT_ABORT, 704);
    assert_eq!(TXT_RESTART, 705);
}

#[test]
fn adjust_variables_uses_its_own_factor() {
    let _serial = serial();
    reset();
    setup(GAME_NORMAL, 320, 200);
    unsafe {
        let obj = cnc_goptions_td_create();
        cnc_goptions_td_adjust(obj);
        let mut fields = [0i32; 11];
        cnc_goptions_td_fields(obj, fields.as_mut_ptr());
        assert_eq!(fields, [224, 100, 48, 50, 130, 9, 5, 21, 72, 16, 85]);
        cnc_goptions_td_destroy(obj);
    }
    setup(GAME_NORMAL, 640, 400);
    unsafe {
        let obj = cnc_goptions_td_create();
        cnc_goptions_td_adjust(obj);
        let mut fields = [0i32; 11];
        cnc_goptions_td_fields(obj, fields.as_mut_ptr());
        assert_eq!(fields[2], 96);
        assert_eq!(fields[3], 100);
        assert_eq!(fields[10], 170);
        cnc_goptions_td_destroy(obj);
    }
}

#[test]
fn draw_caption_selects_filigree_frames() {
    let _serial = serial();
    for (text, frame) in [
        (TXT_OPTIONS, 2),
        (TXT_GAME_CONTROLS, 2),
        (TXT_LOAD_MISSION, 4),
        (TXT_SAVE_MISSION, 4),
        (TXT_DELETE_MISSION, 4),
        (0, 0),
        (251, 0),
        (315, 6),
        (307, 8),
        (254, 14),
        (279, 12),
        (62, 10),
        (60, 16),
        (999, 0),
    ] {
        reset();
        setup(GAME_NORMAL, 320, 200);
        unsafe { cnc_goptions_td_draw_caption(text, 48, 50, 224) };
        let rec = unsafe { *cnc_goptions_td_record() };
        assert_eq!(rec.Shapes[0].frame, frame, "text {text}");
        assert_eq!(rec.Shapes[1].frame, frame + 1, "text {text}");
        assert_eq!(rec.Shapes[0].x, 60);
        assert_eq!(rec.Shapes[1].x, 48 + 224 - 14);
        assert_eq!(rec.ShapeCalls, 2);
        assert_eq!(rec.MixRetrieveCalls, 2);
        assert_eq!(rec.MixLastIsOptions, 1);
        if text != 0 {
            assert_eq!(rec.FancyCalls, 1);
            assert_eq!(rec.FancyFore, CC_GREEN);
            assert_eq!(rec.DrawLineCalls, 1);
            assert_eq!(rec.DrawLineColor, CC_GREEN);
            assert_eq!(rec.DrawLineY0, 50 + 8 + 2 + 5);
        } else {
            assert_eq!(rec.FancyCalls, 0);
            assert_eq!(rec.DrawLineCalls, 0);
        }
    }
}

#[test]
fn normal_resume_cycles_without_save_settings() {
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
    assert_eq!(texts, [53, 54, 55, 59, 63, 61, 636]);
    assert!(rec.Buttons[..7].iter().all(|b| b.style == 0x0016));
    assert_eq!(rec.AddTailCalls, 8);
    assert_eq!(rec.DrawAllCalls, 1);
    assert_eq!(rec.VisitCalls, 9);
    assert_eq!(rec.InputCalls, 3);
    // Three loop iterations plus the two cleanup callbacks.
    assert_eq!(rec.CallBacks, 5);
    assert_eq!(rec.KeyboardClearCalls, 2);
    assert_eq!(rec.DeleteListCount, 9);
    assert_eq!(rec.WindowBoxCalls, 1);
    assert_eq!(rec.WindowBoxWindow, WINDOW_EDITOR);
    assert_eq!(rec.WindowBoxStyle, 11);
    assert_eq!(rec.FancyVersionCalls, 1);
    assert_eq!(rec.FancyVersionX, ((10 + 30) << 3) - 3);
    assert_eq!(rec.FancyVersionY, 20 + 40 - 32);
    assert_eq!(rec.FancyVersionFore, DKGREY);
    assert_eq!(rec.FancyVersionFlag, 0x0212);
    assert_eq!(rec.FancyVersionScenIsSet, 1);
    assert_eq!(rec.FancyVersionNumber, 7);
    assert_eq!(rec.FancyVersionTextIsSet, 1);
    assert_eq!(rec.TurnOnIDs[..5], [6, 7, 6, 6, 6]);
    assert_eq!(rec.TurnOffIDs[..3], [6, 7, 6]);
    assert_eq!(rec.TurnOffCalls, 3);
}

#[test]
fn internet_quit_goes_through_confirmation() {
    let _serial = serial();
    reset();
    unsafe { cnc_goptions_td_set_confirmation(1) };
    let rec = run(GAME_INTERNET, &[BUTTON_QUIT | KN_BUTTON]);
    assert_eq!(rec.ButtonCreations, 4);
    let ids: Vec<i32> = rec.Buttons[..4].iter().map(|b| b.id).collect();
    let texts: Vec<i32> = rec.Buttons[..4].iter().map(|b| b.text).collect();
    assert_eq!(ids, [3, 4, 5, 6]);
    assert_eq!(texts, [677, 59, 63, 61]);
    assert_eq!(rec.ConfirmationCalls, 1);
    assert_eq!(rec.ConfirmationArg, 216);
    assert_eq!(rec.QueueExitCalls, 1);
    assert_eq!(rec.MainLoopCalls, 1);
    assert_eq!(rec.CallBacks, 2);
    assert_eq!(rec.FancyVersionY, 20 + 40 - 24);
    assert_eq!(rec.DeleteListCount, 6);
}

#[test]
fn internet_delete_surrenders_with_destruct_event() {
    let _serial = serial();
    reset();
    unsafe { cnc_goptions_td_set_surrender(1) };
    let rec = run(GAME_INTERNET, &[BUTTON_DELETE | KN_BUTTON]);
    assert_eq!(rec.SurrenderCalls, 1);
    assert_eq!(rec.OutListAddCalls, 1);
    assert_eq!(rec.OutListKinds[0], 5);
}

#[test]
fn internet_wrap_cycles_between_delete_and_resume() {
    let _serial = serial();
    reset();
    let rec = run(GAME_INTERNET, &[KN_DOWN, KN_UP, KN_RETURN]);
    assert_eq!(rec.TurnOnIDs[0], 6);
    assert_eq!(rec.TurnOnIDs[1], 3);
    assert_eq!(rec.TurnOnIDs[2], 6);
    assert_eq!(rec.DeleteListCount, 6);
}

#[test]
fn normal_down_twice_wraps_to_load() {
    let _serial = serial();
    reset();
    let rec = run(
        GAME_NORMAL,
        &[KN_DOWN, KN_DOWN, KN_RETURN, BUTTON_RESUME | KN_BUTTON],
    );
    assert_eq!(rec.LoadProcessCalls, 1);
    assert_eq!(rec.LoadModes[0], 1);
}

#[test]
fn load_save_delete_modes_reach_the_load_dialog() {
    let _serial = serial();
    reset();
    let rec = run(
        GAME_NORMAL,
        &[BUTTON_DELETE | KN_BUTTON, BUTTON_RESUME | KN_BUTTON],
    );
    assert_eq!(rec.LoadModes[0], 3);

    reset();
    let rec = run(
        GAME_NORMAL,
        &[BUTTON_SAVE | KN_BUTTON, BUTTON_RESUME | KN_BUTTON],
    );
    assert_eq!(rec.LoadModes[0], 2);
    assert_eq!(rec.DrawAllCalls, 2);
}

#[test]
fn quit_message_box_two_continues_one_restarts_zero_exits() {
    let _serial = serial();
    reset();
    unsafe { cnc_goptions_td_set_message_box(2) };
    let rec = run(
        GAME_NORMAL,
        &[BUTTON_QUIT | KN_BUTTON, BUTTON_RESUME | KN_BUTTON],
    );
    assert_eq!(rec.MessageBoxCalls, 1);
    assert_eq!(
        [rec.MBArgs0, rec.MBArgs1, rec.MBArgs2, rec.MBArgs3],
        [216, 704, 27, 705]
    );
    assert_eq!(rec.QueueExitCalls, 0);
    assert_eq!(rec.DrawAllCalls, 2);

    reset();
    unsafe { cnc_goptions_td_set_message_box(1) };
    let rec = run(GAME_NORMAL, &[BUTTON_QUIT | KN_BUTTON]);
    assert_eq!(rec.QueueExitCalls, 0);
    assert_eq!(unsafe { cnc_goptions_td_restarts_get() }, 1);

    reset();
    let rec = run(GAME_NORMAL, &[BUTTON_QUIT | KN_BUTTON]);
    assert_eq!(rec.QueueExitCalls, 1);
}

#[test]
fn restate_plays_brief_when_available_else_action() {
    let _serial = serial();
    reset();
    unsafe { cnc_goptions_td_set_file_available(1) };
    let rec = run(GAME_NORMAL, &[BUTTON_RESTATE | KN_BUTTON]);
    assert_eq!(rec.RestateCalls, 1);
    assert_eq!(rec.RestateScenIsSet, 1);
    assert_eq!(rec.RestateText1, 642);
    assert_eq!(rec.RestateText2, 65);
    assert_eq!(rec.SprintfCalls, 1);
    assert_eq!(rec.SprintfArgIsBrief, 1);
    assert_eq!(rec.FileAvailableCalls, 1);
    assert_eq!(rec.FileCheckIsBriefVQA, 1);
    assert_eq!(rec.PlayMovieCalls, 1);
    assert_eq!(rec.PlayMovieWhich[0], 0);
    assert_eq!(rec.MemsetCalls, 2);
    assert_eq!(rec.MemsetVals[0], 1);
    assert_eq!(rec.MemsetVals[1], 0);
    assert_eq!(rec.MemsetNs[0], 768);
    assert_eq!(rec.SetPaletteCalls, 2);
    assert_eq!(rec.ThemeSongLast, -2);
    assert_eq!(rec.MapRedrawCalls, 3);
    assert_eq!(rec.MapRenderCalls, 2);
    assert_eq!(unsafe { cnc_goptions_td_breakout_get() }, 1);
    // The fade ends with the whole palette zeroed.
    let pal = unsafe { cnc_goptions_td_black_palette() };
    assert!(unsafe { std::slice::from_raw_parts(pal, 768) }
        .iter()
        .all(|b| *b == 0));

    reset();
    let rec = run(GAME_NORMAL, &[BUTTON_RESTATE | KN_BUTTON]);
    assert_eq!(rec.PlayMovieWhich[0], 1);
    assert_eq!(rec.FileAvailableResult, 0);
}

#[test]
fn restate_true_skips_the_movie_work() {
    let _serial = serial();
    reset();
    unsafe {
        cnc_goptions_td_set_restate(1);
        cnc_goptions_td_set_file_available(1);
    }
    let rec = run(
        GAME_NORMAL,
        &[BUTTON_RESTATE | KN_BUTTON, BUTTON_RESUME | KN_BUTTON],
    );
    assert_eq!(rec.SprintfCalls, 0);
    assert_eq!(rec.PlayMovieCalls, 0);
    assert_eq!(rec.DrawAllCalls, 2);
}

#[test]
fn empty_queue_defaults_to_escape() {
    let _serial = serial();
    reset();
    let rec = run(GAME_NORMAL, &[]);
    assert_eq!(rec.InputKeys[0], KN_ESC);
    assert_eq!(rec.DeleteListCount, 9);
}

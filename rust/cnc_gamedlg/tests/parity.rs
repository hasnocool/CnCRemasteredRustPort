// read off the shipped function, not guessed
//
// `REDALERT/GAMEDLG.CPP` and `GAMEDLG.H`, with the gadget and slider bodies
// read off `GADGET.CPP`, `CONTROL.CPP`, `TOGGLE.CPP`, `TEXTBTN.CPP`,
// `GAUGE.CPP` and `SLIDER.CPP`. The dialog's own arithmetic is the fixed
// `RESFACTOR` 1 geometry, the five-gadget list, the slider value conversions,
// the `Session.Type` save rule, the `Map` redraw pass, the `GAMESPEED` event,
// the scheme-coloured labels and the `WWMessageBox` no-sound path.

use cnc_gamedlg::{
    cnc_gamedlg_process, cnc_gamedlg_push_input, cnc_gamedlg_record, cnc_gamedlg_record_reset,
    cnc_gamedlg_set_session, GamedlgRecord, BUTTON_OK, BUTTON_SCROLLRATE, BUTTON_SOUND,
    BUTTON_SPEED, BUTTON_VISUAL, DIALOG_H, DIALOG_W, DIALOG_X, DIALOG_Y, KN_BUTTON, KN_DOWN,
    KN_ESC, KN_LEFT, KN_RETURN, KN_RIGHT, MAX_SCROLL_SETTING, MAX_SPEED_SETTING, TPF_6PT_GRAD,
    TPF_BRIGHT_COLOR, TPF_BUTTON, TPF_CENTER, TPF_NOSHADOW, TPF_RIGHT, TPF_TEXT, TXT_FASTER,
    TXT_GAME_CONTROLS, TXT_NO_SOUND_CARD, TXT_OPTIONS_MENU, TXT_SCROLLRATE, TXT_SLOWER,
    TXT_SOUND_CONTROLS, TXT_SPEED, TXT_VISUAL_CONTROLS,
};

/// The recorders and the option globals are process-global (the differential
/// needs that), so every test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[allow(clippy::too_many_arguments)]
unsafe fn run(
    session: i32,
    sound_type: i32,
    gamespeed: i32,
    scrollrate: i32,
    main_loop_result: i32,
    width: i32,
    height: i32,
    keys: &[i32],
) -> GamedlgRecord {
    cnc_gamedlg_record_reset(
        session,
        sound_type,
        gamespeed,
        scrollrate,
        main_loop_result,
        width,
        height,
    );
    cnc_gamedlg_set_session(session);
    for key in keys {
        cnc_gamedlg_push_input(*key);
    }
    cnc_gamedlg_process();
    *cnc_gamedlg_record()
}

fn esc() -> GamedlgRecord {
    unsafe { run(0, 1, 4, 4, 0, 320, 200, &[KN_ESC]) }
}

#[test]
fn the_shipped_constants_are_the_red_alert_values() {
    let _serial = serial();
    assert_eq!(MAX_SPEED_SETTING, 7);
    assert_eq!(MAX_SCROLL_SETTING, 7);
    assert_eq!(BUTTON_SPEED, 100);
    assert_eq!(BUTTON_SCROLLRATE, 101);
    assert_eq!(BUTTON_VISUAL, 102);
    assert_eq!(BUTTON_SOUND, 103);
    assert_eq!(BUTTON_OK, 104);
    assert_eq!(TXT_GAME_CONTROLS, 59);
    assert_eq!(TXT_SOUND_CONTROLS, 60);
    assert_eq!(TXT_VISUAL_CONTROLS, 62);
    assert_eq!(TXT_SPEED, 77);
    assert_eq!(TXT_SCROLLRATE, 78);
    assert_eq!(TXT_OPTIONS_MENU, 182);
    assert_eq!(TXT_FASTER, 229);
    assert_eq!(TXT_SLOWER, 230);
    assert_eq!(TXT_NO_SOUND_CARD, 690);
    assert_eq!(TPF_6PT_GRAD, 0x0006);
    assert_eq!(TPF_NOSHADOW, 0x0010);
    assert_eq!(TPF_CENTER, 0x0100);
    assert_eq!(TPF_RIGHT, 0x0200);
    assert_eq!(TPF_BRIGHT_COLOR, 0x2000);
    assert_eq!(TPF_TEXT, 0x0016);
    assert_eq!(TPF_BUTTON, 0x0116);
    assert_eq!(KN_ESC, 0x101B);
    assert_eq!(KN_RETURN, 0x100D);
    assert_eq!(KN_DOWN, 0x1028);
    assert_eq!(KN_LEFT, 0x1025);
    assert_eq!(KN_RIGHT, 0x1027);
    assert_eq!(KN_BUTTON, 0x8000);
    assert_eq!((DIALOG_W, DIALOG_H, DIALOG_X, DIALOG_Y), (232, 141, 44, 29));
}

#[test]
fn the_fixed_geometry_is_the_shipped_arithmetic() {
    let _serial = serial();
    let record = esc();
    assert_eq!(record.LogicPageSets, 1);
    assert_eq!(record.CallBacks, 1);
    assert_eq!(record.MainLoopCalls, 0);
    assert_eq!(record.BoxCalls, 1);
    assert_eq!(
        (record.BoxX, record.BoxY, record.BoxW, record.BoxH),
        (44, 29, 232, 141)
    );
    assert_eq!(record.CaptionCalls, 1);
    assert_eq!(record.CaptionID, TXT_GAME_CONTROLS);
    assert_eq!(
        (record.CaptionX, record.CaptionY, record.CaptionW),
        (44, 29, 232)
    );
    assert_eq!((record.HideMouse, record.ShowMouse), (2, 2));
    // The Red Alert redraw pass drives the map before the dialog box.
    assert_eq!(record.MapFlagCalls, 1);
    assert_eq!(record.MapFlagComplete[0], 1);
    assert_eq!(record.MapRenderCalls, 1);
}

#[test]
fn the_five_gadget_list_is_built_in_shipped_order() {
    let _serial = serial();
    let record = esc();
    assert_eq!(record.AddTailCalls, 4);

    // The OK button is the list root: 80x12 at (120, 152) from the measured
    // `Options Menu` text and the re-centring line.
    let ok = record.AddTail[0];
    assert_eq!((ok.list_kind, ok.list_id), (3, BUTTON_OK as i32));
    assert_eq!(
        (ok.list_x, ok.list_y, ok.list_w, ok.list_h),
        (120, 152, 80, 12)
    );

    // Speed slider: 198x6 at (61, 66).
    assert_eq!(
        (record.AddTail[0].this_kind, record.AddTail[0].this_id),
        (5, 100)
    );
    assert_eq!(
        (
            record.AddTail[0].this_x,
            record.AddTail[0].this_y,
            record.AddTail[0].this_w,
            record.AddTail[0].this_h
        ),
        (61, 66, 198, 6)
    );
    // Scroll slider: 198x6 at (61, 96).
    assert_eq!(
        (
            record.AddTail[1].this_id,
            record.AddTail[1].this_x,
            record.AddTail[1].this_y,
            record.AddTail[1].this_w,
            record.AddTail[1].this_h
        ),
        (101, 61, 96, 198, 6)
    );
    // Visual 192x9 at (64, 119); sound 192x9 at (64, 133).
    assert_eq!(
        (
            record.AddTail[2].this_id,
            record.AddTail[2].this_x,
            record.AddTail[2].this_y,
            record.AddTail[2].this_w,
            record.AddTail[2].this_h
        ),
        (102, 64, 119, 192, 9)
    );
    assert_eq!(
        (
            record.AddTail[3].this_id,
            record.AddTail[3].this_x,
            record.AddTail[3].this_y,
            record.AddTail[3].this_w,
            record.AddTail[3].this_h
        ),
        (103, 64, 133, 192, 9)
    );

    assert_eq!(record.DrawAllCalls, 1);
    assert_eq!(record.DrawAllForced[0], 1);
    assert_eq!(record.DrawAllVisits[0], 5);
    assert_eq!(record.VisitCalls, 5);
    let ids: Vec<i32> = record.Visit[..5].iter().map(|v| v.id).collect();
    assert_eq!(ids, vec![104, 100, 101, 102, 103]);
    for visit in &record.Visit[..5] {
        assert_eq!(visit.redrew, 1);
        assert_eq!(visit.repaint, 0);
    }
}

#[test]
fn the_slider_state_is_bound_and_converted_by_the_shipped_arithmetic() {
    let _serial = serial();
    let record = esc();
    assert_eq!(record.SliderCalls, 8);

    // The constructors: maximum 255, thumb 1, a 198-pixel track; the
    // `MAX(size, 4)` floor makes the 1-pixel thumb 4 pixels.
    let entry = record.Slider[0];
    assert_eq!(entry.op, 2);
    assert_eq!(
        (entry.id, entry.value, entry.cur, entry.max),
        (100, 1, 0, 255)
    );
    assert_eq!(
        (entry.thumb, entry.thumb_size, entry.thumb_start),
        (1, 4, 0)
    );
    assert_eq!(record.Slider[1].op, 2);
    assert_eq!(record.Slider[1].id, 101);

    // `Set_Maximum(7)`: `Cardinal_To_Fixed(7,1) = 36`, so the 198-pixel
    // track gives `Fixed_To_Cardinal(198,36) = 28`.
    let entry = record.Slider[2];
    assert_eq!((entry.op, entry.id, entry.value, entry.max), (1, 100, 7, 7));
    assert_eq!(entry.thumb_size, 28);

    // `Set_Value((7-1)-4) = 2`: `Cardinal_To_Fixed(7,2) = 73`, so the start
    // is `Fixed_To_Cardinal(198,73) = 56`.
    let entry = record.Slider[4];
    assert_eq!((entry.op, entry.id, entry.value, entry.cur), (3, 100, 2, 2));
    assert_eq!(entry.thumb_start, 56);

    // The scroll slider repeats it with id 101.
    assert_eq!(record.Slider[5].id, 101);
    assert_eq!(record.Slider[7].id, 101);
    assert_eq!(record.Slider[7].cur, 2);
}

#[test]
fn the_labels_are_painted_with_the_shipped_ids_and_styles() {
    let _serial = serial();
    let record = esc();
    assert_eq!(record.FancyCalls, 7);

    // The OK button's `-1` measurement pre-call.
    assert_eq!(record.Fancy[0].text, 0);
    assert_eq!(record.Fancy[0].fore, 0); // the grey scheme's Color

    // Speed label: bright because the speed slider holds the focus.
    let entry = record.Fancy[1];
    assert_eq!((entry.text, entry.x, entry.y), (TXT_SPEED, 61, 66 - 7));
    assert_eq!((entry.fore, entry.back), (0, 0));
    assert_eq!(entry.flag as u16, TPF_TEXT | TPF_BRIGHT_COLOR);
    assert_eq!(
        (record.Fancy[2].text, record.Fancy[2].x, record.Fancy[2].y),
        (TXT_SLOWER, 61, 66 + 6 + 1)
    );
    assert_eq!(
        (record.Fancy[3].text, record.Fancy[3].x, record.Fancy[3].y),
        (TXT_FASTER, 61 + 198, 66 + 6 + 1)
    );
    assert_eq!(record.Fancy[3].flag as u16, TPF_TEXT | TPF_RIGHT);
    assert_eq!(
        (record.Fancy[4].text, record.Fancy[4].x, record.Fancy[4].y),
        (TXT_SCROLLRATE, 61, 96 - 7)
    );
    assert_eq!(record.Fancy[4].flag as u16, TPF_TEXT);
    assert_eq!(
        (record.Fancy[5].text, record.Fancy[5].y),
        (TXT_SLOWER, 96 + 6 + 1)
    );
    assert_eq!(
        (record.Fancy[6].text, record.Fancy[6].x, record.Fancy[6].y),
        (TXT_FASTER, 61 + 198, 96 + 6 + 1)
    );
}

#[test]
fn return_saves_the_temporary_game_speed() {
    let _serial = serial();
    let record = unsafe { run(0, 1, 4, 4, 0, 320, 200, &[KN_RETURN]) };
    // The derived speed equals the stored one, so no event is queued; the
    // `Session.Type == GAME_NORMAL` path writes and saves in place.
    assert_eq!(record.EventCalls, 0);
    assert_eq!(record.SaveCalls, 1);
    assert_eq!(record.SaveGameSpeed[0], 4);
}

#[test]
fn skirmish_restores_the_temporary_game_speed() {
    let _serial = serial();
    let record = unsafe { run(5, 1, 4, 4, 0, 320, 200, &[KN_RETURN]) };
    // `GAME_SKIRMISH` takes the Call_Back branch, but the save path's
    // `Session.Type == GAME_NORMAL` is false, so the temporary write is
    // restored after `Save_Settings`.
    assert_eq!(record.CallBacks, 1);
    assert_eq!(record.MainLoopCalls, 0);
    assert_eq!(record.SaveCalls, 1);
    assert_eq!(record.SaveGameSpeed[0], 4);
}

#[test]
fn left_and_right_bump_the_focused_slider_and_queue_the_event() {
    let _serial = serial();
    let left = unsafe { run(0, 1, 4, 4, 0, 320, 200, &[KN_LEFT, KN_RETURN]) };
    assert_eq!(left.SliderCalls, 9);
    assert_eq!(
        (
            left.Slider[8].op,
            left.Slider[8].value,
            left.Slider[8].cur,
            left.Slider[8].thumb_start
        ),
        (3, 1, 1, 28)
    );
    assert_eq!(left.EventCalls, 1);
    assert_eq!((left.EventType[0], left.EventValue[0]), (9, 5));
    assert_eq!(left.SaveGameSpeed[0], 5);

    let right = unsafe { run(0, 1, 4, 4, 0, 320, 200, &[KN_RIGHT, KN_RETURN]) };
    assert_eq!(right.Slider[8].cur, 3);
    assert_eq!((right.EventType[0], right.EventValue[0]), (9, 3));
    assert_eq!(right.SaveGameSpeed[0], 3);
}

#[test]
fn down_moves_focus_and_toggles_the_text_buttons() {
    let _serial = serial();
    let record = unsafe {
        run(
            0,
            0,
            4,
            4,
            0,
            320,
            200,
            &[KN_DOWN, KN_DOWN, KN_DOWN, KN_RETURN, KN_ESC],
        )
    };
    assert_eq!(record.TurnOnCalls, 2);
    assert_eq!(record.TurnOnID[0], 102);
    assert_eq!(record.TurnOnID[1], 103);
    assert_eq!(record.TurnOffCalls, 1);
    assert_eq!(record.TurnOffID[0], 102);
}

#[test]
fn the_visual_and_sound_buttons_launch_their_dialogs() {
    let _serial = serial();
    let visual = unsafe {
        run(
            0,
            1,
            4,
            4,
            0,
            320,
            200,
            &[KN_DOWN, KN_DOWN, KN_RETURN, KN_ESC],
        )
    };
    assert_eq!(visual.VisualCalls, 1);
    assert_eq!(visual.SoundCalls, 0);
    assert_eq!(visual.MessageBoxCalls, 0);
    assert_eq!(visual.DrawAllCalls, 4);
    assert_eq!(visual.BoxCalls, 2);
    assert_eq!(visual.CallBacks, 4);

    let sound = unsafe {
        run(
            0,
            1,
            4,
            4,
            0,
            320,
            200,
            &[KN_DOWN, KN_DOWN, KN_DOWN, KN_RETURN, KN_ESC],
        )
    };
    assert_eq!(sound.SoundCalls, 1);
    assert_eq!(sound.MessageBoxCalls, 0);
}

#[test]
fn a_missing_sound_card_shows_the_shipped_message() {
    let _serial = serial();
    let record = unsafe {
        run(
            0,
            0,
            4,
            4,
            0,
            320,
            200,
            &[KN_DOWN, KN_DOWN, KN_DOWN, KN_RETURN, KN_ESC],
        )
    };
    // FNV-1a of the shipped `TXT_NO_SOUND_CARD` fixture.
    fn fnv1a(text: &str) -> i32 {
        let mut hash: u32 = 2166136261;
        for byte in text.bytes() {
            hash ^= byte as u32;
            hash = hash.wrapping_mul(16777619);
        }
        hash as i32
    }
    assert_eq!(record.MessageBoxCalls, 1);
    assert_eq!(record.MessageBoxHash, fnv1a("No Sound Card Detected"));
    assert_eq!(record.SoundCalls, 0);
}

#[test]
fn the_win32_surface_restore_path_is_not_in_the_live_unit() {
    let _serial = serial();
    let record = unsafe {
        run(
            0,
            1,
            4,
            4,
            0,
            320,
            200,
            &[cnc_gamedlg::CNC_RESTORE_SURFACES_KEY, KN_ESC],
        )
    };
    // The `AllSurfaces.SurfacesRestored` block is inside `#ifdef WIN32`;
    // outside it the sentinel is just an unknown key (the input records it),
    // so there is no second redraw.
    assert_eq!(record.BoxCalls, 1);
    assert_eq!(record.DrawAllCalls, 1);
    assert_eq!(record.CallBacks, 2);
    assert_eq!(record.InputKeys[0], 0x1234);
    assert_eq!(record.InputKeys[1], KN_ESC);
}

#[test]
fn the_main_loop_takes_over_when_the_session_is_not_normal_or_skirmish() {
    let _serial = serial();
    let record = unsafe { run(1, 1, 4, 4, 1, 320, 200, &[KN_ESC]) };
    assert_eq!(record.CallBacks, 0);
    assert_eq!(record.MainLoopCalls, 1);
    assert_eq!(record.InputCalls, 1);
}

#[test]
fn the_dialog_stays_fixed_at_640x400() {
    let _serial = serial();
    let record = unsafe { run(0, 1, 4, 4, 0, 640, 400, &[KN_ESC]) };
    // RESFACTOR is 1 outside WIN32, so the dialog does not double; it only
    // re-centres in the larger screen.
    assert_eq!(
        (record.BoxX, record.BoxY, record.BoxW, record.BoxH),
        (204, 129, 232, 141)
    );
    assert_eq!(record.CaptionW, 232);
    let ok = record.AddTail[0];
    assert_eq!(
        (ok.list_x, ok.list_y, ok.list_w, ok.list_h),
        (280, 252, 80, 12)
    );
    let speed = record.AddTail[0];
    assert_eq!(
        (speed.this_x, speed.this_y, speed.this_w, speed.this_h),
        (221, 166, 198, 6)
    );
    assert_eq!(record.AddTail[1].this_y, 196);
    assert_eq!(record.AddTail[2].this_y, 219);
    assert_eq!(record.AddTail[3].this_y, 233);
}

// Parity tests for `WWMessageBox`, read off `REDALERT/MSGBOX.CPP`.
// Every expected number below is the shipped body's arithmetic, not a guess:
// the citations name the lines it came from.

use cnc_msgbox::{
    push_input, record, reset_record, set_surfaces_restored, MessageBox, MsgBoxRecord, KN_ESC,
    KN_LEFT, KN_RETURN, KN_RIGHT, RESFACTOR, TPF_BUTTON, TPF_CENTER, TPF_TEXT, TXT_NONE, TXT_OK,
};

fn serial() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh() -> MsgBoxRecord {
    reset_record();
    set_surfaces_restored(false);
    record()
}

/// `MSGBOX.CPP:120-210`: `RESFACTOR` is 2, a 5-char message wraps to 30x11,
/// the window is `max(30, 180) + 80` by `11 + 120`, centred on the 640x400
/// buffer at (190,134); the single "OK" button is 60x12 at (290,221).
#[test]
fn one_button_dialog_geometry_is_the_shipped_arithmetic() {
    let _guard = serial();
    fresh();
    push_input(KN_RETURN);
    let mut dialog = MessageBox::new(7);
    let result = dialog.process_string("Hello", Some("OK"), None, None, false);

    let r = record();
    assert_eq!(result, 0);
    assert_eq!(r.BoxCalls, 1);
    assert_eq!((r.BoxX, r.BoxY, r.BoxW, r.BoxH), (190, 134, 260, 131));
    assert_eq!(
        (r.CaptionID, r.CaptionX, r.CaptionY, r.CaptionW),
        (7, 190, 134, 260)
    );

    assert_eq!(r.FormatCalls, 1);
    assert_eq!(r.FormatMaxW, 510);
    assert_eq!((r.FormatLines, r.FormatW, r.FormatH), (1, 30, 11));

    assert_eq!(r.VisitCalls, 2);
    assert_eq!(r.VisitID[0], 1);
    assert_eq!(
        (r.VisitX[0], r.VisitY[0], r.VisitW[0], r.VisitH[0]),
        (290, 221, 60, 12)
    );

    // The one-line body is centred and printed with TPF_TEXT|TPF_CENTER;
    // a one-button dialog has no construction turn-on.
    assert_eq!(r.TextPrintCalls, 1);
    assert_eq!((r.TextPrintX[0], r.TextPrintY[0]), (320, 174));
    assert_eq!((TPF_TEXT, TPF_CENTER, TPF_BUTTON), (0x0016, 0x0100, 0x0116));

    // `KN_RETURN` selects `realval[curbutton]` = 1 -> 0, and the pressed path
    // extracts BUTTON_1/2/3 and then the selection.
    assert_eq!(r.ExtractCalls, 4);
    assert_eq!(&r.ExtractID[..4], &[1, 2, 3, 1]);
    assert_eq!(&r.ExtractFound[..4], &[1, 0, 0, 1]);
    assert_eq!(r.TurnOffCalls, 1);
    assert_eq!(r.TurnOnCalls, 1);
    assert_eq!(r.DrawAllCalls, 2);
    assert_eq!((TXT_NONE, TXT_OK, RESFACTOR), (0, 23, 2));
}

/// `MSGBOX.CPP:170-200`: the shared `bwidth` grows to the widest button and
/// `button3` is centred by its own text width.
#[test]
fn three_buttons_link_in_id_order() {
    let _guard = serial();
    fresh();
    push_input(KN_ESC);
    let mut dialog = MessageBox::new(1);
    // `KN_ESC` selects `realval[numbuttons-1]` = `realval[2]` = BUTTON_2.
    let result = dialog.process_string("Hello", Some("OK"), Some("Cancel"), Some("Three"), false);

    let r = record();
    assert_eq!(result, 1);
    assert_eq!(r.AddCalls, 2);
    assert_eq!((r.AddThisID[0], r.AddListID[0]), (3, 1));
    assert_eq!((r.AddThisID[1], r.AddListID[1]), (2, 1));
    assert_eq!(&r.VisitID[..3], &[1, 2, 3]);
    assert_eq!(&r.VisitX[..3], &[230, 350, 301]);
    assert_eq!(&r.VisitW[..3], &[60, 60, 38]);
    assert_eq!(&r.VisitH[..3], &[12, 12, 12]);
}

/// `MSGBOX.CPP:240-260`: `BUTTON_3|BUTTON_FLAG` selects `realval[1]` = 3,
/// which returns 2; `BUTTON_2|BUTTON_FLAG` selects `realval[2]` = 2, which
/// returns 1.
#[test]
fn the_third_and_second_buttons_return_the_shipped_values() {
    let _guard = serial();
    fresh();
    push_input(3 | 0x8000);
    let mut dialog = MessageBox::new(1);
    let result = dialog.process_string("Hi", Some("OK"), Some("Cancel"), Some("Three"), false);
    assert_eq!(result, 2);

    reset_record();
    set_surfaces_restored(false);
    push_input(2 | 0x8000);
    let result = dialog.process_string("Hi", Some("OK"), Some("Cancel"), Some("Three"), false);
    assert_eq!(result, 1);
}

/// `MSGBOX.CPP:287-330`: left and right toggle the current button off and the
/// new one on, with a repaint flag for each.
#[test]
fn the_arrow_keys_walk_the_button_list() {
    let _guard = serial();
    fresh();
    push_input(KN_LEFT);
    push_input(KN_RIGHT);
    push_input(KN_RETURN);
    let mut dialog = MessageBox::new(1);
    let result = dialog.process_string("Hi", Some("OK"), Some("Cancel"), None, false);

    let r = record();
    assert_eq!(result, 0);
    // One construction turn-on, two arrow turn-ons and the pressed selection;
    // two arrow turn-offs and the two pressed button turn-offs.
    assert_eq!(r.TurnOnCalls, 4);
    assert_eq!(r.TurnOffCalls, 4);
    assert_eq!(&r.InputKeys[..3], &[KN_LEFT, KN_RIGHT, KN_RETURN]);
    assert_eq!((KN_LEFT, KN_RIGHT, KN_RETURN), (0x1004, 0x1006, 0x100D));
}

/// `MSGBOX.CPP:350-370`: with no buttons the Red Alert dialog just flushes the
/// keyboard; there is no countdown. The unassigned `retval` is zero because
/// both sides zero-initialise it.
#[test]
fn the_no_button_dialog_only_flushes_the_keyboard() {
    let _guard = serial();
    fresh();
    let mut dialog = MessageBox::new(1);
    let result = dialog.process_string("Hello", None, None, None, false);

    let r = record();
    assert_eq!(result, 0);
    assert_eq!(r.KeyboardClearCalls, 1);
    assert_eq!(r.CallBacks, 0);
    assert_eq!(r.VisitCalls, 0);
    // 11 + 40*RESFACTOR for the no-button height; centred at (190, 154).
    assert_eq!((r.BoxX, r.BoxY, r.BoxW, r.BoxH), (190, 154, 260, 91));
}

/// `MSGBOX.CPP:214-230`: `preserve` saves the covered rectangle and restores
/// it afterwards, with the mouse bracketed around both passes.
#[test]
fn preserve_saves_and_restores_the_screen() {
    let _guard = serial();
    fresh();
    push_input(KN_RETURN);
    let mut dialog = MessageBox::new(1);
    let result = dialog.process_string("Hello", Some("OK"), None, None, true);

    let r = record();
    assert_eq!(result, 0);
    assert_eq!(r.BufferSaveCalls, 1);
    assert_eq!(
        (r.BufferSaveX, r.BufferSaveY, r.BufferSaveW, r.BufferSaveH),
        (190, 134, 260, 131)
    );
    assert_eq!(r.BufferRestoreCalls, 1);
    assert_eq!(
        (
            r.BufferRestoreX,
            r.BufferRestoreY,
            r.BufferRestoreW,
            r.BufferRestoreH
        ),
        (190, 134, 260, 131)
    );
    assert_eq!(r.HideMouse, 3);
    assert_eq!(r.ShowMouse, 3);
}

/// `MSGBOX.CPP:256-270`: a restored surface makes the next pass blit the saved
/// screen back and redraw once before reading input.
#[test]
fn a_restored_surface_forces_one_redraw() {
    let _guard = serial();
    fresh();
    set_surfaces_restored(true);
    push_input(KN_RETURN);
    let mut dialog = MessageBox::new(1);
    let result = dialog.process_string("Hello", Some("OK"), None, None, false);

    let r = record();
    assert_eq!(result, 0);
    // The initial `VisiblePage.Blit(seen_buff_save)` plus the restore blit.
    assert_eq!(r.BlitCalls, 2);
    assert_eq!((r.BlitFrom[0], r.BlitTo[0]), (2, 0));
    assert_eq!((r.BlitFrom[1], r.BlitTo[1]), (0, 2));
    assert_eq!(r.BoxCalls, 2);
    assert_eq!(r.CaptionCalls, 2);
    assert_eq!(r.TextPrintCalls, 2);
    assert_eq!(r.HideMouse, 3);
    assert_eq!(r.ShowMouse, 3);
}

/// `MSGBOX.CPP:449-471`: the two delegating overloads call the string form
/// with `Text_String` and run the same dialog.
#[test]
fn the_overloads_delegate_to_the_string_form() {
    let _guard = serial();
    fresh();
    push_input(KN_RETURN);
    let mut dialog = MessageBox::new(1);
    let result = dialog.process_int(TXT_OK, TXT_OK, TXT_NONE, TXT_NONE, false);
    assert_eq!(result, 0);
    assert_eq!(record().BoxCalls, 1);

    reset_record();
    set_surfaces_restored(false);
    push_input(KN_RETURN);
    let result = dialog.process_string_int("Hello", TXT_OK, TXT_NONE, TXT_NONE, false);
    assert_eq!(result, 0);
    assert_eq!(record().BoxCalls, 1);
    assert_eq!(dialog.caption(), 1);
}

// Parity tests for `CCMessageBox`, read off `TIBERIANDAWN/MSGBOX.CPP`.
// Every expected number below is the shipped body's arithmetic, not a guess:
// the citations name the lines it came from.

use cnc_msgbox_td::{
    push_input, record, reset_record, set_surfaces_restored, MessageBox, MsgBoxRecord, CC_GREEN,
    KN_ESC, KN_LEFT, KN_RETURN, KN_RIGHT, TPF_6PT_GRAD, TPF_NOSHADOW, TPF_USE_GRAD_PAL, TXT_NONE,
    TXT_OK,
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

/// `MSGBOX.CPP:87-181`: with the 320x200 `SeenBuff`, `factor` is 1, a 5-char
/// message wraps to 30x11, the window is 90x71 and centred at (115,64); the
/// single "OK" button is 30 wide, 12 tall at (145,118).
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
    assert_eq!((r.BoxX, r.BoxY, r.BoxW, r.BoxH), (115, 64, 90, 71));
    assert_eq!(r.CaptionCalls, 1);
    assert_eq!(
        (r.CaptionID, r.CaptionX, r.CaptionY, r.CaptionW),
        (7, 115, 64, 90)
    );
    assert_eq!(r.FormatCalls, 1);
    assert_eq!(r.FormatMaxW, 255);

    assert_eq!(r.AddCalls, 0);
    assert_eq!(r.VisitCalls, 1);
    assert_eq!(r.VisitID[0], 1);
    assert_eq!(
        (r.VisitX[0], r.VisitY[0], r.VisitW[0], r.VisitH[0]),
        (145, 118, 30, 12)
    );

    assert_eq!(r.HideMouse, 1);
    assert_eq!(r.ShowMouse, 1);
    assert_eq!(r.CallBacks, 1);
    assert_eq!(r.InputCalls, 1);
    assert_eq!(r.InputKeys[0], KN_RETURN);

    // The prologue print, the three button-constructor prints and the body
    // print: `TPF_6PT_GRAD|TPF_USE_GRAD_PAL|TPF_NOSHADOW` is the shipped flags.
    assert_eq!(r.TextPrintCalls, 5);
    assert_eq!(TPF_6PT_GRAD | TPF_USE_GRAD_PAL | TPF_NOSHADOW, 0x4016);
    assert_eq!((TXT_NONE, TXT_OK, CC_GREEN), (0, 37, 3));
}

/// `MSGBOX.CPP:157-170`: three buttons, inserted after the first, so the list
/// order and ids are 1, 2, 3 even though `button3` is linked first.
#[test]
fn three_buttons_link_in_id_order() {
    let _guard = serial();
    fresh();
    push_input(KN_ESC);
    let mut dialog = MessageBox::new(1);
    let result = dialog.process_string("Hello", Some("OK"), Some("Cancel"), Some("Three"), false);

    let r = record();
    // `numbuttons > 2` and `KN_ESC` select `realval[1]`, which is BUTTON_3.
    assert_eq!(result, 2);
    assert_eq!(r.AddCalls, 2);
    assert_eq!((r.AddThisID[0], r.AddListID[0]), (3, 1));
    assert_eq!((r.AddThisID[1], r.AddListID[1]), (2, 1));
    assert_eq!(r.VisitCalls, 3);
    assert_eq!(&r.VisitID[..3], &[1, 2, 3]);
    assert_eq!(&r.VisitX[..3], &[125, 151, 141]);
    assert_eq!(&r.VisitY[..3], &[118, 118, 118]);
    // `bwidth` is shared: the "Cancel" button widens all three.
    assert_eq!(&r.VisitW[..3], &[44, 44, 38]);
    assert_eq!(&r.VisitH[..3], &[12, 12, 12]);
    assert_eq!(r.TurnOnCalls, 1);
}

/// `MSGBOX.CPP:255-280`: `BUTTON_2|BUTTON_FLAG` selects `realval[1]`.
#[test]
fn the_second_button_is_return_value_one() {
    let _guard = serial();
    fresh();
    push_input(2 | 0x8000);
    let mut dialog = MessageBox::new(1);
    let result = dialog.process_string("Hi", Some("OK"), Some("Cancel"), None, false);

    let r = record();
    assert_eq!(result, 1);
    assert_eq!(r.VisitCalls, 2);
    assert_eq!(&r.VisitID[..2], &[1, 2]);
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
    // One turn-on at construction, then off/on for each arrow.
    assert_eq!(r.TurnOnCalls, 3);
    assert_eq!(r.TurnOffCalls, 2);
    assert_eq!(r.InputCalls, 3);
    assert_eq!(&r.InputKeys[..3], &[KN_LEFT, KN_RIGHT, KN_RETURN]);
    assert_eq!((KN_LEFT, KN_RIGHT, KN_RETURN), (0x1004, 0x1006, 0x100D));
}

/// `MSGBOX.CPP:348-368`: with no buttons the dialog waits `TICKS_PER_SECOND *
/// 4` ticks and flushes the keyboard; the unassigned `retval` is zero because
/// both sides zero-initialise it.
#[test]
fn the_no_button_dialog_counts_down_and_flushes_the_keyboard() {
    let _guard = serial();
    fresh();
    let mut dialog = MessageBox::new(1);
    let result = dialog.process_string("Hello", None, None, None, false);

    let r = record();
    assert_eq!(result, 0);
    assert_eq!(r.CallBacks, 60);
    assert_eq!(r.KeyboardClearCalls, 1);
    assert_eq!(r.InputCalls, 0);
    assert_eq!(r.VisitCalls, 0);
    // 11 + 30 for the no-button height; centred at (115, 79).
    assert_eq!((r.BoxX, r.BoxY, r.BoxW, r.BoxH), (115, 79, 90, 41));
}

/// `MSGBOX.CPP:184-193`: `preserve` saves the covered rectangle and restores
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
        (115, 64, 90, 71)
    );
    assert_eq!(r.BufferRestoreCalls, 1);
    assert_eq!(
        (
            r.BufferRestoreX,
            r.BufferRestoreY,
            r.BufferRestoreW,
            r.BufferRestoreH
        ),
        (115, 64, 90, 71)
    );
    assert_eq!(r.HideMouse, 2);
    assert_eq!(r.ShowMouse, 2);
}

/// `MSGBOX.CPP:214-230`: a restored surface makes the next pass blit the
/// saved screen back and redraw once before reading input.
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
    assert_eq!(r.HideMouse, 2);
    assert_eq!(r.ShowMouse, 2);
}

/// `MSGBOX.CPP:432-471`: the two delegating overloads call the string form
/// with `Text_String` and run the same dialog.
#[test]
fn the_overloads_delegate_to_the_string_form() {
    let _guard = serial();
    fresh();
    push_input(KN_RETURN);
    let mut dialog = MessageBox::new(1);
    let result = dialog.process_int(TXT_OK, TXT_OK, TXT_NONE, TXT_NONE, false);
    let r = record();
    assert_eq!(result, 0);
    assert_eq!(r.BoxCalls, 1);

    fresh();
    push_input(KN_RETURN);
    let result = dialog.process_string_int("Hello", TXT_OK, TXT_NONE, TXT_NONE, false);
    assert_eq!(result, 0);
    assert_eq!(record().BoxCalls, 1);
    assert_eq!(dialog.caption(), 1);
}

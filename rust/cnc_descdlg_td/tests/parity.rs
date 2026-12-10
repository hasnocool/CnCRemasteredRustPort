// read off the shipped function, not guessed
//
// `TIBERIANDAWN/DESCDLG.CPP:51-181` and `DESCDLG.H:39-51`, with the gadget
// constants read off the Tiberian Dawn `DEFINES.H`, `CONQUER.H`,
// `WIN32LIB/KEYBOARD.H` and `GADGET.H` (the exact lines are named in
// `src/lib.rs`). Every expected number below comes from those shipped sources,
// not from a run of this translation:
//
//   OPTION_X = ((320-216)/2) & ~7 = 48;  OPTION_Y = (200-122)/2 = 39;
//   BUTTON_Y = 39+102 = 141;  EDIT_Y = 39+50 = 89;  EDIT_W = 180.
//
// The button widths come from the closure's fixed metric shim (6 px per
// character, then +8): `TXT_OK`'s "OK" is 20 and the Cancel button's
// "Cancel" is 44. The dialog's own formulas then give
// optionsbtn.X = 48 + (216-20)/3 = 113 and
// cancelbtn.X = 48 + ((216-20)/3)*2 = 178; the edit box passes w=180
// explicitly, so edit.X = 48 + (216-180)/2 = 66 and its height is the shipped
// `FontHeight + 2` = 10 (`EDIT.CPP`).

use cnc_descdlg_td::{
    cnc_descdlg_td_process, cnc_descdlg_td_push_input, cnc_descdlg_td_record,
    cnc_descdlg_td_record_reset, BoxStyleEnum_BOXSTYLE_GREEN_BORDER, DescdlgRecord, BUTTON_CANCEL,
    BUTTON_EDIT, BUTTON_OPTIONS, BUTTON_Y, CNC_RESTORE_SURFACES_KEY, EDIT_W, EDIT_Y, KN_BUTTON,
    KN_ESC, KN_RETURN, LEFTPRESS, OPTION_HEIGHT, OPTION_WIDTH, OPTION_X, OPTION_Y, RIGHTPRESS,
    TPF_6PT_GRAD, TXT_CANCEL, TXT_MISSION_DESCRIPTION, TXT_OK, WINDOW_EDITOR,
};
use std::ffi::c_char;

/// The recorder is process-global (the differential needs that), so every test
/// that runs `Process` holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// Run the shipped `Process` over `input` with the given scripted key sequence.
fn run(input: &str, keys: &[i32]) -> DescdlgRecord {
    let _serial = serial();
    let mut buffer: Vec<u8> = input.as_bytes().to_vec();
    buffer.push(0);
    unsafe {
        cnc_descdlg_td_record_reset();
        for key in keys {
            cnc_descdlg_td_push_input(*key);
        }
        cnc_descdlg_td_process(buffer.as_mut_ptr() as *mut c_char);
        *cnc_descdlg_td_record()
    }
}

/// Like `run`, but returns the dialog's string after `Process` trimmed it.
fn run_string(input: &str, keys: &[i32]) -> String {
    let _serial = serial();
    let mut buffer: Vec<u8> = input.as_bytes().to_vec();
    buffer.push(0);
    unsafe {
        cnc_descdlg_td_record_reset();
        for key in keys {
            cnc_descdlg_td_push_input(*key);
        }
        cnc_descdlg_td_process(buffer.as_mut_ptr() as *mut c_char);
    }
    let end = buffer.iter().position(|b| *b == 0).unwrap_or(buffer.len());
    String::from_utf8_lossy(&buffer[..end]).into_owned()
}

#[test]
fn the_dialog_geometry_is_the_shipped_enum() {
    assert_eq!(OPTION_WIDTH, 216);
    assert_eq!(OPTION_HEIGHT, 122);
    assert_eq!(OPTION_X, ((320 - 216) / 2) & !7);
    assert_eq!(OPTION_Y, (200 - 122) / 2);
    assert_eq!(BUTTON_Y, OPTION_Y + 102);
    assert_eq!(EDIT_Y, OPTION_Y + 50);
    assert_eq!(EDIT_W, 180);
    assert_eq!(BUTTON_OPTIONS, 1);
    assert_eq!(BUTTON_CANCEL, 2);
    assert_eq!(BUTTON_EDIT, 3);
    assert_eq!(WINDOW_EDITOR, 5);
    assert_eq!(BoxStyleEnum_BOXSTYLE_GREEN_BORDER, 11);
    assert_eq!((TXT_OK, TXT_CANCEL, TXT_MISSION_DESCRIPTION), (37, 27, 217));
    assert_eq!(TPF_6PT_GRAD, 6);
    assert_eq!((KN_RETURN, KN_ESC, KN_BUTTON), (0x100D, 0x101B, 0x8000));
    assert_eq!((LEFTPRESS, RIGHTPRESS), (1, 0x10));
}

#[test]
fn the_window_and_logic_page_are_set_before_the_buttons() {
    let record = run("", &[KN_RETURN]);
    assert_eq!(record.SetWindowCalls, 1);
    assert_eq!(record.WindowID, WINDOW_EDITOR as i32);
    assert_eq!(
        (record.WinX, record.WinY, record.WinW, record.WinH),
        (OPTION_X, OPTION_Y, OPTION_WIDTH, OPTION_HEIGHT)
    );
    assert_eq!(record.LogicPageSets, 1);
    assert_eq!(record.EditFocusCalls, 1);
    assert_eq!(record.EditFocusID, BUTTON_EDIT as i32);
}

#[test]
fn the_button_positions_follow_the_shipped_formula() {
    let record = run("", &[KN_RETURN]);
    assert_eq!(record.AddTailCalls, 4);

    let first = record.AddTail[0];
    // optionsbtn.Width = String_Pixel_Width("OK") + 8 = 20 under the shim.
    assert_eq!(first.this_w, 20);
    assert_eq!(first.this_x, OPTION_X + (OPTION_WIDTH - 20) / 3);
    assert_eq!(first.this_x, 113);
    assert_eq!(first.this_y, BUTTON_Y);
    assert_eq!(first.this_h, 12);

    // cancelbtn.Width = String_Pixel_Width("Cancel") + 8 = 44.
    assert_eq!(first.list_w, 44);
    assert_eq!(first.list_x, OPTION_X + ((OPTION_WIDTH - 20) / 3) * 2);
    assert_eq!(first.list_x, 178);
    assert_eq!(first.list_y, BUTTON_Y);
}

#[test]
fn the_edit_box_uses_the_shipped_width_and_position() {
    let record = run("", &[KN_RETURN]);
    let edit = record.AddTail[1];
    assert_eq!(edit.list_kind, 4);
    assert_eq!(edit.list_id, BUTTON_EDIT as i32);
    assert_eq!(
        edit.list_w, EDIT_W,
        "the constructor passes EDIT_W explicitly"
    );
    assert_eq!(edit.list_h, 10, "FontHeight+2 with the shim's 8 px font");
    assert_eq!(edit.list_x, OPTION_X + (OPTION_WIDTH - EDIT_W) / 2);
    assert_eq!(edit.list_x, 66);
    assert_eq!(edit.list_y, EDIT_Y);
}

#[test]
fn the_tail_calls_are_the_shipped_sequence() {
    let record = run("", &[KN_RETURN]);
    let kinds: Vec<(i32, i32)> = record.AddTail[..4]
        .iter()
        .map(|entry| (entry.list_kind, entry.list_id))
        .collect();
    assert_eq!(
        kinds,
        vec![(3, 2), (4, 3), (0, 0), (1, 1)],
        "optionsbtn.Add_Tail(cancelbtn/edit/dialog/background), in that order"
    );

    // The dialog and background carry the shipped flags and regions.
    let dialog = record.AddTail[2];
    assert_eq!(
        (dialog.list_x, dialog.list_y, dialog.list_w, dialog.list_h),
        (OPTION_X, OPTION_Y, OPTION_WIDTH, OPTION_HEIGHT)
    );
    let background = record.AddTail[3];
    assert_eq!(
        (
            background.list_x,
            background.list_y,
            background.list_w,
            background.list_h
        ),
        (0, 0, 320, 200)
    );

    // Every Add_Tail call attaches the same optionsbtn.
    for entry in &record.AddTail[..4] {
        assert_eq!((entry.this_kind, entry.this_id), (3, 1));
        assert_eq!((entry.this_x, entry.this_y), (113, BUTTON_Y));
    }
}

#[test]
fn the_first_draw_forces_the_list_once() {
    let record = run("", &[KN_RETURN]);
    assert_eq!(record.DrawAllCalls, 1);
    assert_eq!(record.DrawAllForced[0], 1);
    assert_eq!(record.DrawAllVisits[0], 1);
    assert_eq!(record.VisitCalls, 1);
    let visit = record.Visit[0];
    assert_eq!((visit.kind, visit.id), (3, 1));
    assert_eq!(
        (visit.x, visit.y, visit.w, visit.h),
        (113, BUTTON_Y, 20, 12)
    );
    assert_eq!(visit.redrew, 1);
    assert_eq!(visit.repaint, 0, "the forced draw consumed the flag");
}

#[test]
fn the_window_paint_is_recorded() {
    let record = run("", &[KN_RETURN]);
    assert_eq!(record.HideMouse, 1);
    assert_eq!(record.BoxCalls, 1);
    assert_eq!((record.BoxID, record.BoxStyle), (5, 11));
    assert_eq!(record.CaptionCalls, 1);
    assert_eq!(record.CaptionID, 217);
    assert_eq!(
        (record.CaptionX, record.CaptionY, record.CaptionW),
        (OPTION_X, OPTION_Y, OPTION_WIDTH)
    );
    assert_eq!(record.ShowMouse, 1);
}

#[test]
fn return_trims_the_description_and_ends() {
    assert_eq!(run_string("  hi  ", &[KN_RETURN]), "hi");
    let record = run("  hi  ", &[KN_RETURN]);
    assert_eq!(record.CallBacks, 1);
    assert_eq!(record.InputCalls, 1);
    assert_eq!(record.InputKeys[0], KN_RETURN);
}

#[test]
fn the_ok_button_key_is_equivalent_to_return() {
    assert_eq!(
        run_string("  hi  ", &[BUTTON_OPTIONS as i32 | KN_BUTTON]),
        "hi"
    );
    let record = run("  hi  ", &[BUTTON_OPTIONS as i32 | KN_BUTTON]);
    assert_eq!(record.InputKeys[0], 0x8001);
    assert_eq!(record.CallBacks, 1);
}

#[test]
fn escape_clears_the_description_then_ends() {
    assert_eq!(run_string("  hi  ", &[KN_ESC]), "");
    let record = run("  hi  ", &[KN_ESC]);
    assert_eq!(record.InputCalls, 1);
    assert_eq!(record.CallBacks, 1);
}

#[test]
fn the_cancel_button_key_is_equivalent_to_escape() {
    assert_eq!(
        run_string("  hi  ", &[BUTTON_CANCEL as i32 | KN_BUTTON]),
        ""
    );
    let record = run("  hi  ", &[BUTTON_CANCEL as i32 | KN_BUTTON]);
    assert_eq!(record.InputKeys[0], 0x8002);
}

#[test]
fn the_edit_button_key_continues_the_loop() {
    let record = run("  a  ", &[BUTTON_EDIT as i32 | KN_BUTTON, KN_RETURN]);
    assert_eq!(record.CallBacks, 2);
    assert_eq!(record.InputCalls, 2);
    assert_eq!(record.InputKeys[0], 0x8003);
    assert_eq!(record.InputKeys[1], KN_RETURN);
    assert_eq!(record.DrawAllCalls, 1, "the display refreshes only once");
    assert_eq!(record.EditFocusCalls, 1, "the edit keeps the focus");
}

#[test]
fn an_unhandled_key_continues_the_loop() {
    let record = run(" b ", &[0x1234, KN_RETURN]);
    assert_eq!(record.CallBacks, 2);
    assert_eq!(record.InputKeys[0], 0x1234);
}

#[test]
fn a_surface_restore_redraws_the_dialog() {
    let record = run(" c ", &[CNC_RESTORE_SURFACES_KEY, KN_RETURN]);
    assert_eq!(record.CallBacks, 2);
    assert_eq!(record.InputCalls, 2);
    assert_eq!(record.InputKeys[0], 0x1234, "the sentinel is consumed");
    assert_eq!(record.InputKeys[1], KN_RETURN);
    assert_eq!(record.DrawAllCalls, 2);
    assert_eq!(record.DrawAllForced[1], 1);
    assert_eq!(record.DrawAllVisits[1], 1);
    assert_eq!(record.VisitCalls, 2);
    assert_eq!(record.BoxCalls, 2, "the restored pass repaints the box");
    assert_eq!(record.HideMouse, 2);
    assert_eq!(record.ShowMouse, 2);
}

#[test]
fn trim_keeps_inner_spaces_and_drops_the_edges() {
    assert_eq!(run_string(" a b ", &[KN_RETURN]), "a b");
}

#[test]
fn trim_drops_tabs_and_newlines() {
    assert_eq!(run_string("\t x \n", &[KN_RETURN]), "x");
    assert_eq!(run_string("   ", &[KN_RETURN]), "");
    assert_eq!(run_string("", &[KN_RETURN]), "");
}

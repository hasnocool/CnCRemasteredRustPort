// read off the shipped function, not guessed
//
// `TIBERIANDAWN/CONFDLG.CPP:41-243` and `CONFDLG.H:37-51`, with the gadget
// constants read off the Tiberian Dawn `DEFINES.H`, `CONQUER.H`,
// `WIN32LIB/KEYBOARD.H` and `GADGET.H` (the exact lines are named in
// `src/lib.rs`). Every expected number below comes from those shipped sources,
// not from a run of this translation:
//
//   `BUTTON_YES = 1`, `BUTTON_NO = 2` (`CONFDLG.H:41-45`);
//   `KN_ESCAPE` is 0x101B, `KN_RETURN` 0x100D, `KN_BUTTON` 0x8000;
//   `KN_LEFT` 0x1004, `KN_RIGHT` 0x1006 (`WIN32LIB/KEYBOARD.H`);
//   `TXT_CONFIRMATION = 217` (`CONQUER.H`).
//
// `Process(int)` is `return(Process(Text_String(text)))` (`CONFDLG.CPP:41-45`),
// so the integer overload returns exactly what the dialog returns for the
// string `Text_String(text)` maps to. The dialog's switch is
// `CONFDLG.CPP:207-238` and its result switch `CONFDLG.CPP:241-257`:
//
//   BUTTON_YES|KN_BUTTON -> result = true  (CONFDLG.CPP:210-213)
//   KN_ESC / KN_NO|KN_BUTTON -> result = false (CONFDLG.CPP:215-219)
//   KN_LEFT  -> curbutton-- (wrap to NUM_OF_BUTTONS-1)
//   KN_RIGHT -> curbutton++ (wrap to 0)
//   KN_RETURN -> selection = curbutton + BUTTON_YES
//
// The initial `curbutton` is `1` and `buttons[1]` is the No button
// (`CONFDLG.CPP:139-142`), so KN_RETURN at start selects 1+BUTTON_YES = 2 =
// BUTTON_NO and returns false; KN_LEFT first selects the Yes button and
// KN_RETURN returns true.

use cnc_confdlg_td::{
    cnc_confdlg_td_process, cnc_confdlg_td_process_string, cnc_confdlg_td_push_input,
    cnc_confdlg_td_record, cnc_confdlg_td_record_reset, ConfDlgRecord, CNC_RESTORE_SURFACES_KEY,
    KN_BUTTON, KN_ESC, KN_LEFT, KN_RETURN, KN_RIGHT, TXT_CONFIRMATION,
};
use std::ffi::c_char;

/// The recorder is process-global (the differential needs that), so every test
/// that runs `Process` holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

const BUTTON_YES_KEY: i32 = 1 | KN_BUTTON;
const BUTTON_NO_KEY: i32 = 2 | KN_BUTTON;

/// Run the shipped `Process(char const *)` over `input` with the scripted key
/// sequence, returning the dialog's result and the record.
fn run(input: &str, keys: &[i32]) -> (bool, ConfDlgRecord) {
    let _serial = serial();
    let mut buffer: Vec<u8> = input.as_bytes().to_vec();
    buffer.push(0);
    unsafe {
        cnc_confdlg_td_record_reset();
        for key in keys {
            cnc_confdlg_td_push_input(*key);
        }
        let result = cnc_confdlg_td_process_string(buffer.as_mut_ptr() as *const c_char);
        (result, *cnc_confdlg_td_record())
    }
}

/// `Process(int)` delegates to `Process(Text_String(text))`.
fn run_int(text: i32, keys: &[i32]) -> bool {
    let _serial = serial();
    unsafe {
        cnc_confdlg_td_record_reset();
        for key in keys {
            cnc_confdlg_td_push_input(*key);
        }
        cnc_confdlg_td_process(text)
    }
}

#[test]
fn the_private_enum_is_the_shipped_pair() {
    // `CONFDLG.H:42-44`.
    assert_eq!(
        cnc_confdlg_td::ConfirmationClass_ConfirmationClassEnum_BUTTON_YES,
        1
    );
    assert_eq!(
        cnc_confdlg_td::ConfirmationClass_ConfirmationClassEnum_BUTTON_NO,
        2
    );
}

#[test]
fn the_int_overload_delegates_to_the_string_dialog() {
    // `CONFDLG.CPP:41-45`: `return(Process(Text_String(text)))`.
    assert!(run_int(1, &[BUTTON_YES_KEY]));
    assert!(!run_int(2, &[BUTTON_NO_KEY]));
}

#[test]
fn the_yes_button_confirms() {
    // `CONFDLG.CPP:210-213`, then the result switch `CONFDLG.CPP:243-247`.
    let (result, _) = run("Delete?", &[BUTTON_YES_KEY]);
    assert!(result);
}

#[test]
fn the_no_button_declines() {
    // `CONFDLG.CPP:215-219`, then the result switch `CONFDLG.CPP:249-253`.
    let (result, _) = run("Delete?", &[BUTTON_NO_KEY]);
    assert!(!result);
}

#[test]
fn escape_declines() {
    // `CONFDLG.CPP:215-216`: `case (KN_ESC):`.
    let (result, _) = run("Delete?", &[KN_ESC]);
    assert!(!result);
}

#[test]
fn return_selects_the_current_button() {
    // `CONFDLG.CPP:139-142` seeds `curbutton = 1`, `buttons[1]` is No, and
    // `CONFDLG.CPP:233-235` sets `selection = curbutton + BUTTON_YES`, so the
    // initial return selects BUTTON_NO and declines.
    let (result, _) = run("Delete?", &[KN_RETURN]);
    assert!(!result);
}

#[test]
fn left_moves_to_the_yes_button_then_return_confirms() {
    // `CONFDLG.CPP:221-232`: KN_LEFT decrements (wrapping) and turns the
    // button on; from `curbutton = 1` it becomes 0 (Yes), and KN_RETURN
    // selects 0 + BUTTON_YES = 1.
    let (result, _) = run("Delete?", &[KN_LEFT, KN_RETURN]);
    assert!(result);
}

#[test]
fn right_wraps_from_the_no_button_to_the_yes_button() {
    // `CONFDLG.CPP:234-245` with `NUM_OF_BUTTONS = 2`: KN_RIGHT from 1 wraps
    // to 0 (Yes), and KN_RETURN selects 0 + BUTTON_YES = 1.
    let (result, _) = run("Delete?", &[KN_RIGHT, KN_RETURN]);
    assert!(result);
}

#[test]
fn the_dialog_builds_the_shipped_gadget_list() {
    // `CONFDLG.CPP:131-158`: `nobtn.Add_Tail(yesbtn)`, `dialog.Add_Tail(yesbtn)`,
    // `background.Add_Tail(yesbtn)` — three Add_Tail calls, one `Draw_All`.
    let (_, record) = run("Delete?", &[BUTTON_YES_KEY]);
    assert_eq!(record.AddTailCalls, 3, "CONFDLG.CPP:131-158");
    assert_eq!(record.DrawAllCalls, 1, "CONFDLG.CPP:190");
    assert_eq!(record.LogicPageSets, 1, "CONFDLG.CPP:89");
    assert!(record.InputCalls >= 1, "CONFDLG.CPP:196");
}

#[test]
fn the_caption_is_the_confirmation_string() {
    // `CONFDLG.CPP:186`: `Draw_Caption(TXT_CONFIRMATION, x, y, width)`.
    let (_, record) = run("Delete?", &[BUTTON_YES_KEY]);
    assert_eq!(record.CaptionCalls, 1, "CONFDLG.CPP:186");
    assert_eq!(record.CaptionID, TXT_CONFIRMATION);
    assert_eq!(record.CaptionID, 217);
}

#[test]
fn a_surface_restore_forces_a_second_redraw() {
    // `CONFDLG.CPP:157-163`: `if (AllSurfaces.SurfacesRestored) {... display=TRUE;}`.
    // The scripted source consumes the sentinel and yields an unknown key, so
    // the next iteration redraws once more before the Yes key ends the loop.
    let (result, record) = run("Delete?", &[CNC_RESTORE_SURFACES_KEY, BUTTON_YES_KEY]);
    assert!(result);
    assert_eq!(record.DrawAllCalls, 2, "CONFDLG.CPP:157-163,190");
}

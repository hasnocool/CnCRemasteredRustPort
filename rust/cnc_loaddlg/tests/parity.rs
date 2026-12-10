// read off the shipped function, not guessed
//
// `REDALERT/LOADDLG.CPP:107-563`, `LOADDLG.H:36-90`, with the gadget constants
// read off the Red Alert `GADGET.H`, `DEFINES.H`, `CONQUER.H`, `SESSION.H` and
// `WIN32LIB/KEYBOARD.H` (the exact lines are named in `src/lib.rs`).
//
// `RESFACTOR` is 2 in the shipped WIN32 build, so the dialog is 500x312 at
// ((640-500)/2, (400-312)/2) = (70, 44); the margin is 14, the x margin 32 and
// the 8-pt text height 22, so the list sits at (102, 94) with size (436, 178)
// in save mode (208 - 30) and the edit box at (102, 278) with height
// `FontHeight+1` = 9. The OK and Cancel buttons are 80x12 at x 226 and 334,
// y 316. The list line height is `FontHeight+FontYSpacing-1` = 9, so the save
// list has `(178-1)/9` = 19 lines.
//
// `Fill_List` is compiled out in this build (`#if (0)`, `PG`), so the list is
// always empty: LOAD and WWDELETE return false after `TXT_NO_SAVES` 304, and
// SAVE runs the loop with an empty description. `KN_RETURN` and the edit key
// remap to the save button, turn the cancel button off, turn the OK button on
// and draw the list before the empty-description guard reports
// `TXT_MUSTENTER_DESCRIPTION` 182.

use cnc_loaddlg::{
    anon_28_BUTTON_CANCEL, anon_28_BUTTON_DELETE, anon_28_BUTTON_EDIT, anon_28_BUTTON_LIST,
    anon_28_BUTTON_LOAD, anon_28_BUTTON_SAVE, cnc_loaddlg_process, cnc_loaddlg_push_input,
    cnc_loaddlg_push_message, cnc_loaddlg_record, cnc_loaddlg_record_reset,
    cnc_loaddlg_savegame_name, savegame_name, CNC_LoadDlg_Record,
    LoadOptionsClass_OperationModeEnum_LOAD, LoadOptionsClass_OperationModeEnum_SAVE,
    LoadOptionsClass_OperationModeEnum_WWDELETE, CC_GREEN, DESCRIP_MAX, GAME_NORMAL, GAME_SKIRMISH,
    KEYBOARD, KN_BUTTON, KN_ESC, KN_NONE, KN_RETURN, LEFTPRESS, LEFTRELEASE, RESFACTOR,
    SAVE_GAME_DISK_SPACE, TICKS_PER_SECOND, TPF_6PT_GRAD, TPF_BUTTON, TPF_CENTER, TPF_NOSHADOW,
    TPF_TEXT, TPF_USE_GRAD_PAL, TXT_CANCEL, TXT_DELETE_BUTTON, TXT_DELETE_FILE_QUERY,
    TXT_DELETE_MISSION, TXT_ERROR_LOADING_GAME, TXT_ERROR_SAVING_GAME, TXT_GAME_WAS_SAVED,
    TXT_LOADING, TXT_LOAD_BUTTON, TXT_LOAD_MISSION, TXT_MISSION_DESCRIPTION,
    TXT_MUSTENTER_DESCRIPTION, TXT_NO, TXT_NONE, TXT_NO_SAVES, TXT_OBSOLETE_SAVEGAME,
    TXT_SAVE_BUTTON, TXT_SAVE_MISSION, TXT_SPACE_CANT_SAVE, TXT_YES,
};
use std::ffi::c_char;

/// The recorder is process-global (the differential needs that), so every test
/// that runs `Process` holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// Run the shipped `Process` in `style` with the scripted keys and message
/// results, returning the shipped boolean and the record.
fn run(style: u32, keys: &[i32], messages: &[i32]) -> (i32, CNC_LoadDlg_Record) {
    let _serial = serial();
    unsafe {
        cnc_loaddlg_record_reset();
        for key in keys {
            cnc_loaddlg_push_input(*key);
        }
        for result in messages {
            cnc_loaddlg_push_message(*result);
        }
        let result = cnc_loaddlg_process(style as i32);
        (result, *cnc_loaddlg_record())
    }
}

#[test]
fn the_shipped_constants_are_the_headers() {
    assert_eq!(LoadOptionsClass_OperationModeEnum_LOAD, 1);
    assert_eq!(LoadOptionsClass_OperationModeEnum_SAVE, 2);
    assert_eq!(LoadOptionsClass_OperationModeEnum_WWDELETE, 3);
    assert_eq!(
        (
            anon_28_BUTTON_LOAD,
            anon_28_BUTTON_SAVE,
            anon_28_BUTTON_DELETE,
            anon_28_BUTTON_CANCEL,
            anon_28_BUTTON_LIST,
            anon_28_BUTTON_EDIT,
        ),
        (100, 101, 102, 103, 104, 105)
    );
    assert_eq!(
        (
            TXT_LOAD_MISSION,
            TXT_SAVE_MISSION,
            TXT_DELETE_MISSION,
            TXT_LOAD_BUTTON,
            TXT_SAVE_BUTTON,
            TXT_DELETE_BUTTON,
        ),
        (35, 36, 37, 38, 39, 40)
    );
    assert_eq!(
        (
            TXT_CANCEL,
            TXT_NONE,
            TXT_YES,
            TXT_NO,
            TXT_MISSION_DESCRIPTION,
            TXT_ERROR_LOADING_GAME,
            TXT_OBSOLETE_SAVEGAME,
            TXT_MUSTENTER_DESCRIPTION,
            TXT_ERROR_SAVING_GAME,
            TXT_DELETE_FILE_QUERY,
            TXT_NO_SAVES,
        ),
        (19, 0, 13, 14, 160, 180, 181, 182, 183, 184, 304)
    );
    assert_eq!(
        (TXT_GAME_WAS_SAVED, TXT_SPACE_CANT_SAVE, TXT_LOADING),
        (349, 350, 357)
    );
    assert_eq!(
        (TPF_6PT_GRAD, TPF_NOSHADOW, TPF_CENTER, TPF_USE_GRAD_PAL),
        (0x0006, 0x0010, 0x0100, 0x4000)
    );
    assert_eq!(TPF_BUTTON, TPF_CENTER | TPF_6PT_GRAD | TPF_NOSHADOW);
    assert_eq!(TPF_TEXT, TPF_6PT_GRAD | TPF_NOSHADOW);
    assert_eq!(
        (KN_NONE, KN_RETURN, KN_ESC, KN_BUTTON),
        (0, 0x100D, 0x101B, 0x8000)
    );
    assert_eq!((LEFTPRESS, LEFTRELEASE, KEYBOARD), (1, 4, 256));
    assert_eq!((GAME_NORMAL, GAME_SKIRMISH), (0, 5));
    assert_eq!(CC_GREEN, 3);
    assert_eq!(RESFACTOR, 2);
    assert_eq!(DESCRIP_MAX, 44);
    assert_eq!(TICKS_PER_SECOND, 15);
    assert_eq!(SAVE_GAME_DISK_SPACE, 1024 * 4096);
}

#[test]
fn the_save_dialog_uses_the_shipped_geometry() {
    let (result, record) = run(LoadOptionsClass_OperationModeEnum_SAVE, &[KN_ESC], &[]);
    assert_eq!(result, 0, "escape returns false");

    assert_eq!(record.SetLogicCalls, 1);
    assert_eq!(record.SetLogicPages[0], 0, "the seen buffer is page 0");
    assert_eq!(record.ListCtorCalls, 1);
    assert_eq!(record.ListWidth, 436, "500 - 2*32");
    assert_eq!(record.ListHeight, 178, "208 - 30 in save mode");
    assert_eq!(record.ListLineHeight, 9, "FontHeight+FontYSpacing-1");
    assert_eq!(record.ListLineCount, 19, "(178-1)/9");
    assert_eq!(record.EditCtorCalls, 1);
    assert_eq!(record.EditWidth, 436);
    assert_eq!(record.EditHeight, 9, "FontHeight+1");
    assert_eq!(record.EditTextCalls, 1);
    assert_eq!(record.EditTextLen[0], 0, "the description starts empty");
    assert_eq!(record.RetrieveCalls, 2, "the up and down button shapes");
    assert_eq!(record.KeyboardCalls, 1);

    assert_eq!(record.DialogBoxCalls, 1);
    assert_eq!(
        (
            record.DialogX,
            record.DialogY,
            record.DialogW,
            record.DialogH
        ),
        (70, 44, 500, 312)
    );
    assert_eq!(record.CaptionCalls, 1);
    assert_eq!(
        (
            record.CaptionID,
            record.CaptionX,
            record.CaptionY,
            record.CaptionW
        ),
        (TXT_SAVE_MISSION, 70, 44, 500)
    );
    assert_eq!(record.FancyCalls, 1);
    assert_eq!(record.FancyText, TXT_MISSION_DESCRIPTION);
    assert_eq!(
        (record.FancyX, record.FancyY),
        (320, 256),
        "d_dialog_cx and d_edit_y - d_txt8_h"
    );
    assert_eq!((record.FancyFore, record.FancyBack), (CC_GREEN, 0));
    assert_eq!(record.FancyFlags, TPF_TEXT as i32 | TPF_CENTER as i32);
}

#[test]
fn the_save_gadget_list_is_the_shipped_sequence() {
    let (_, record) = run(LoadOptionsClass_OperationModeEnum_SAVE, &[KN_ESC], &[]);
    assert_eq!(record.AddTailCalls, 3);
    assert_eq!(
        (
            record.AddTailThisID[0],
            record.AddTailThisX[0],
            record.AddTailThisY[0],
            record.AddTailThisW[0],
            record.AddTailThisH[0],
        ),
        (anon_28_BUTTON_CANCEL as i32, 334, 316, 80, 12),
        "cancelbtn is 80 wide at centre x + margin"
    );
    assert_eq!(
        (
            record.AddTailThisID[1],
            record.AddTailThisX[1],
            record.AddTailThisY[1],
            record.AddTailThisW[1],
            record.AddTailThisH[1],
        ),
        (anon_28_BUTTON_LIST as i32, 102, 94, 436, 178)
    );
    assert_eq!(
        (
            record.AddTailThisID[2],
            record.AddTailThisX[2],
            record.AddTailThisY[2],
            record.AddTailThisW[2],
            record.AddTailThisH[2],
        ),
        (anon_28_BUTTON_EDIT as i32, 102, 278, 436, 9)
    );
    // Every link attaches to the OK button, whose own size is 80x12.
    for index in 0..3 {
        assert_eq!(record.AddTailListID[index], anon_28_BUTTON_SAVE as i32);
        assert_eq!(record.AddTailListX[index], 226);
        assert_eq!(record.AddTailListY[index], 316);
        assert_eq!(record.AddTailListW[index], 80);
        assert_eq!(record.AddTailListH[index], 12);
    }
    assert_eq!(record.FocusCalls, 2, "the constructor block and firsttime");
    assert_eq!((record.FocusID[0], record.FocusID[1]), (105, 105));
}

#[test]
fn the_first_pass_paints_and_reads_one_key() {
    let (_, record) = run(LoadOptionsClass_OperationModeEnum_SAVE, &[KN_ESC], &[]);
    assert_eq!(record.HideMouseCalls, 1);
    assert_eq!(record.ShowMouseCalls, 1);
    assert_eq!(record.HiddenClearCalls, 0);
    assert_eq!(record.VisibleClearCalls, 0);
    assert_eq!(record.FlagListCalls, 1);
    assert_eq!(record.InputCalls, 1);
    assert_eq!(record.InputKeys[0], KN_ESC);
    assert_eq!(record.MessageCalls, 0);
    assert_eq!(record.ClearListRemoves, 0);
    assert_eq!(record.GetItemCalls, 0);
    assert_eq!(record.DrawAllCalls, 0);
    assert_eq!(record.ExtractCalls, 0);
    assert_eq!(record.ToggleOnCalls, 0);
    assert_eq!(record.ToggleOffCalls, 0);
}

#[test]
fn load_and_delete_stop_before_the_gadget_list() {
    for style in [
        LoadOptionsClass_OperationModeEnum_LOAD,
        LoadOptionsClass_OperationModeEnum_WWDELETE,
    ] {
        let (result, record) = run(style, &[], &[]);
        assert_eq!(result, 0);
        assert_eq!(record.MessageCalls, 1);
        assert_eq!(record.MessageText[0], TXT_NO_SAVES);
        assert_eq!(record.AddTailCalls, 0);
        assert_eq!(record.InputCalls, 0);
        assert_eq!(record.DialogBoxCalls, 0);
        assert_eq!(record.FocusCalls, 0);
        assert_eq!(record.KeyboardCalls, 0, "the clear is after the guard");
        assert_eq!(record.SetLogicCalls, 1, "Set_Logic_Page runs first");
        assert_eq!(record.ListCtorCalls, 1);
        assert_eq!(record.EditCtorCalls, 1);
        assert_eq!(record.RetrieveCalls, 2);
    }
}

#[test]
fn escape_and_cancel_end_the_dialog() {
    for key in [KN_ESC, anon_28_BUTTON_CANCEL as i32 | KN_BUTTON] {
        let (result, record) = run(LoadOptionsClass_OperationModeEnum_SAVE, &[key], &[]);
        assert_eq!(result, 0);
        assert_eq!(record.InputCalls, 1);
        assert_eq!(record.InputKeys[0], key);
        assert_eq!(record.FocusCalls, 2);
    }
}

#[test]
fn return_remaps_to_save_and_requires_a_description() {
    let (result, record) = run(
        LoadOptionsClass_OperationModeEnum_SAVE,
        &[KN_RETURN, KN_ESC],
        &[],
    );
    assert_eq!(result, 0);
    assert_eq!(record.InputCalls, 2);
    assert_eq!(record.InputKeys[0], KN_RETURN);
    assert_eq!(record.InputKeys[1], KN_ESC);
    assert_eq!(record.MessageCalls, 1);
    assert_eq!(record.MessageText[0], TXT_MUSTENTER_DESCRIPTION);
    assert_eq!(record.ToggleOffCalls, 1, "cancelbtn.Turn_Off()");
    assert_eq!(record.ToggleOnCalls, 1, "the OK button's Turn_On()");
    assert_eq!(record.ExtractCalls, 1);
    assert_eq!(record.DrawAllCalls, 1);
    assert_eq!(record.DialogBoxCalls, 2, "the guard sets display back on");
    assert_eq!(record.FocusCalls, 3, "the guard sets firsttime back on");
    assert_eq!(record.HideMouseCalls, 3);
    assert_eq!(record.ShowMouseCalls, 3);
    assert_eq!(record.SaveGameCalls, 0);
}

#[test]
fn the_edit_key_takes_the_same_remap() {
    let (_, record) = run(
        LoadOptionsClass_OperationModeEnum_SAVE,
        &[anon_28_BUTTON_EDIT as i32 | KN_BUTTON, KN_ESC],
        &[],
    );
    assert_eq!(record.InputKeys[0], anon_28_BUTTON_EDIT as i32 | KN_BUTTON);
    assert_eq!(record.MessageCalls, 1);
    assert_eq!(record.MessageText[0], TXT_MUSTENTER_DESCRIPTION);
    assert_eq!(record.DrawAllCalls, 1);
    assert_eq!(record.ToggleOnCalls, 1);
}

#[test]
fn the_save_button_needs_a_description_too() {
    let (_, record) = run(
        LoadOptionsClass_OperationModeEnum_SAVE,
        &[anon_28_BUTTON_SAVE as i32 | KN_BUTTON, KN_ESC],
        &[],
    );
    assert_eq!(record.MessageCalls, 1);
    assert_eq!(record.MessageText[0], TXT_MUSTENTER_DESCRIPTION);
    assert_eq!(record.SaveGameCalls, 0);
    assert_eq!(record.DrawAllCalls, 0, "the remap block is not entered");
    assert_eq!(record.ToggleOnCalls, 0);
}

#[test]
fn list_and_unknown_keys_continue() {
    for key in [anon_28_BUTTON_LIST as i32 | KN_BUTTON, 0x1234] {
        let (result, record) = run(LoadOptionsClass_OperationModeEnum_SAVE, &[key, KN_ESC], &[]);
        assert_eq!(result, 0);
        assert_eq!(record.InputCalls, 2);
        assert_eq!(record.InputKeys[0], key);
        assert_eq!(record.InputKeys[1], KN_ESC);
        assert_eq!(record.MessageCalls, 0);
        assert_eq!(record.DialogBoxCalls, 1, "no branch turns display back on");
        assert_eq!(record.FocusCalls, 2, "only the first pass sets the focus");
    }
}

#[test]
fn a_scripted_message_result_does_not_change_the_save_guard() {
    let (_, record) = run(
        LoadOptionsClass_OperationModeEnum_SAVE,
        &[KN_RETURN, KN_ESC],
        &[1],
    );
    assert_eq!(record.MessageCalls, 1);
    assert_eq!(record.MessageText[0], TXT_MUSTENTER_DESCRIPTION);
    assert_eq!(record.SaveGameCalls, 0);
}

#[test]
fn the_save_game_file_name_is_the_shipped_format() {
    for (number, expected) in [
        (0, "SAVEGAME.000"),
        (1, "SAVEGAME.001"),
        (7, "SAVEGAME.007"),
        (42, "SAVEGAME.042"),
        (99, "SAVEGAME.099"),
        (100, "SAVEGAME.100"),
        (999, "SAVEGAME.999"),
        (-5, "SAVEGAME.-05"),
    ] {
        let mut buffer = [0i8; 16];
        unsafe {
            savegame_name(buffer.as_mut_ptr() as *mut c_char, number);
        }
        let end = buffer.iter().position(|byte| *byte == 0).unwrap();
        let text: Vec<u8> = buffer[..end].iter().map(|byte| *byte as u8).collect();
        assert_eq!(String::from_utf8(text).unwrap(), expected);
    }
}

#[test]
fn the_c_abi_shim_writes_the_same_name() {
    let mut buffer = [0i8; 16];
    unsafe {
        cnc_loaddlg_savegame_name(buffer.as_mut_ptr() as *mut c_char, 42);
    }
    let end = buffer.iter().position(|byte| *byte == 0).unwrap();
    let text: Vec<u8> = buffer[..end].iter().map(|byte| *byte as u8).collect();
    assert_eq!(String::from_utf8(text).unwrap(), "SAVEGAME.042");
}

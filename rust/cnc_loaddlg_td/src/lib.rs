//! `LoadOptionsClass` — `TIBERIANDAWN/LOADDLG.CPP`, translated.
//!
//! The load/save/delete dialog. `Process` lays out a 250x156 (or doubled)
//! window, builds the OK/Cancel buttons, the list box and (in save mode) the
//! description edit box, then runs the shipped loop: game callback, surface
//! restore check, dialog paint, `Flag_List_To_Redraw`, `Input`, the
//! `KN_RETURN` remap and the input switch.
//!
//! **Everything the live lines touch is the gadget list.** `GadgetClass`,
//! `ControlClass`, `ToggleClass`, `TextButtonClass`, `EditClass` and
//! `ListClass` are supplied by `cpp/extracted/loaddlg_td/loaddlgstub.h` as a
//! de-virtualised closure: the shipped constructors and the shipped
//! `Add_Tail`/`Draw_All`/`Draw_Me`/`Set_Focus` bodies, with `LinkClass`
//! flattened into `GadgetClass`. cpp2rust emits no base/derived markers for
//! that shape, so `tools/patch_loaddlg_td_output.py` performs the same flatten
//! at the Rust level — each derived struct carries its base prefix in shipped
//! order — and restores the base initialisers the translation cannot see. The
//! input source and the message box are scripted.
//!
//! The shipped values are pinned, not guessed, from the Tiberian Dawn headers:
//! the operation modes `NONE` 0 / `LOAD` 1 / `SAVE` 2 / `WWDELETE` 3
//! (`LOADDLG.H:50-58`), the button ids 100-105, `TXT_LOAD_MISSION` 53,
//! `TXT_SAVE_MISSION` 54, `TXT_DELETE_MISSION` 55, `TXT_LOAD_BUTTON` 56,
//! `TXT_SAVE_BUTTON` 57, `TXT_DELETE_BUTTON` 58, `TXT_CANCEL` 27, `TXT_NONE`
//! 0, `TXT_YES` 18, `TXT_NO` 19, `TXT_MISSION_DESCRIPTION` 217,
//! `TXT_ERROR_LOADING_GAME` 244, `TXT_OBSOLETE_SAVEGAME` 245,
//! `TXT_MUSTENTER_DESCRIPTION` 246, `TXT_ERROR_SAVING_GAME` 247,
//! `TXT_DELETE_FILE_QUERY` 248, `TXT_NO_SAVES` 648, `TXT_GAME_WAS_SAVED` 699,
//! `TXT_SPACE_CANT_SAVE` 700, `TXT_LOADING` 707 (`CONQUER.H`); `TPF_6PT_GRAD`
//! 6, `TPF_NOSHADOW` 0x0010, `TPF_CENTER` 0x0100, `TPF_USE_GRAD_PAL` 0x4000
//! (`DEFINES.H:1901-1914`); `KN_RETURN` 0x100D, `KN_ESC` 0x101B,
//! `KN_BUTTON` 0x8000 (`WIN32LIB/KEYBOARD.H`); `LEFTPRESS` 1 (`GADGET.H:100`);
//! `GAME_NORMAL` 0 (`DEFINES.H:2504`); `CC_GREEN` 3 (`DEFINES.H:2810`);
//! `SAVE_GAME_DISK_SPACE` `1024*4096` (`DEFINES.H:165-166`).
//!
//! The window layer, the display pages, the title screen, the map, the text
//! printer/lookup and the fixed font metrics (6 px per character, an 8 px font
//! with 2 px spacing) are recorded. `LoadOptionsClass::Process` is exposed as
//! `cnc_loaddlg_td_process(style)`, and the record as `cnc_loaddlg_td_record`;
//! the differential harness compares it field by field with the C++ side.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::c_char;

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// The shipped constants (read off the sources named in the module comment).
// ---------------------------------------------------------------------------

pub const TXT_NONE: i32 = 0;
pub const TXT_CANCEL: i32 = 27;
pub const TXT_YES: i32 = 18;
pub const TXT_NO: i32 = 19;
pub const TXT_LOAD_MISSION: i32 = 53;
pub const TXT_SAVE_MISSION: i32 = 54;
pub const TXT_DELETE_MISSION: i32 = 55;
pub const TXT_LOAD_BUTTON: i32 = 56;
pub const TXT_SAVE_BUTTON: i32 = 57;
pub const TXT_DELETE_BUTTON: i32 = 58;
pub const TXT_MISSION_DESCRIPTION: i32 = 217;
pub const TXT_ERROR_LOADING_GAME: i32 = 244;
pub const TXT_OBSOLETE_SAVEGAME: i32 = 245;
pub const TXT_MUSTENTER_DESCRIPTION: i32 = 246;
pub const TXT_ERROR_SAVING_GAME: i32 = 247;
pub const TXT_DELETE_FILE_QUERY: i32 = 248;
pub const TXT_NO_SAVES: i32 = 648;
pub const TXT_GAME_WAS_SAVED: i32 = 699;
pub const TXT_SPACE_CANT_SAVE: i32 = 700;
pub const TXT_LOADING: i32 = 707;

pub const TPF_6PT_GRAD: u16 = 0x0006;
pub const TPF_NOSHADOW: u16 = 0x0010;
pub const TPF_CENTER: u16 = 0x0100;
pub const TPF_USE_GRAD_PAL: u16 = 0x4000;

pub const KN_NONE: i32 = 0x0000;
pub const KN_RETURN: i32 = 0x100D;
pub const KN_ESC: i32 = 0x101B;
pub const KN_BUTTON: i32 = 0x8000;

pub const LEFTPRESS: u32 = 1;
pub const LEFTRELEASE: u32 = 4;
pub const KEYBOARD: u32 = 256;

pub const GAME_NORMAL: i32 = 0;
pub const CC_GREEN: i32 = 3;
pub const SAVE_GAME_DISK_SPACE: i32 = 1024 * 4096;

/// The shipped `sprintf(fname, "SAVEGAME.%03d", game_num)`
/// (`LOADDLG.CPP`, delete branch). `fname` is the dialog's 13-byte buffer:
/// nine bytes of prefix, three of zero-padded number, one NUL.
pub unsafe fn savegame_name(buffer: *mut c_char, number: i32) {
    const PREFIX: &[u8] = b"SAVEGAME.";

    let mut out = buffer as *mut u8;
    for &byte in PREFIX {
        *out = byte;
        out = out.add(1);
    }

    let negative = number < 0;
    let mut magnitude = if negative {
        (number as i64).unsigned_abs()
    } else {
        number as u64
    };

    let mut digits = [0u8; 20];
    let mut length = 0usize;
    if magnitude == 0 {
        digits[0] = b'0';
        length = 1;
    }
    while magnitude > 0 {
        digits[length] = b'0' + (magnitude % 10) as u8;
        length += 1;
        magnitude /= 10;
    }

    // `%03d` counts the sign in the field width.
    let minimum = if negative { 2 } else { 3 };
    while length < minimum {
        digits[length] = b'0';
        length += 1;
    }

    if negative {
        *out = b'-';
        out = out.add(1);
    }
    while length > 0 {
        length -= 1;
        *out = digits[length];
        out = out.add(1);
    }
    *out = 0;
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

/// Construct the dialog with `style` and run the shipped
/// `LoadOptionsClass::Process`.
#[no_mangle]
pub unsafe extern "C" fn cnc_loaddlg_td_process(style: i32) -> i32 {
    let mut dialog: LoadOptionsClass = std::mem::zeroed();
    LoadOptionsClass::construct(&raw mut dialog, style as LoadOptionsClass_OperationModeEnum);
    LoadOptionsClass::Process(&raw mut dialog)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_loaddlg_td_record_reset() {
    CNC_LoadDlg_Record_Reset_58();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_loaddlg_td_push_input(key: i32) {
    CNC_LoadDlg_Push_Input_59(key);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_loaddlg_td_push_message(result: i32) {
    CNC_LoadDlg_Push_Message_60(result);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_loaddlg_td_record() -> *const CNC_LoadDlg_Record {
    CNC_LoadDlg_Record_Get_57()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_loaddlg_td_savegame_name(buffer: *mut c_char, number: i32) {
    savegame_name(buffer, number);
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(anon_28_BUTTON_LOAD, 100);
    assert_eq!(LoadOptionsClass_OperationModeEnum_SAVE, 2);
}

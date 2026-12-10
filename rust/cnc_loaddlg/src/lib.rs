//! `LoadOptionsClass` — `REDALERT/LOADDLG.CPP`, translated.
//!
//! The load/save/delete dialog. `Process` lays out a 500x312 (640x400 at
//! `RESFACTOR` 2) window, builds the OK/Cancel buttons, the list box and (in
//! save mode) the description edit box, then runs the shipped loop: game
//! callback, dialog paint, `Flag_List_To_Redraw`, `Input`, the
//! `KN_RETURN`/edit-key remap with its toggle bookkeeping, and the input
//! switch.
//!
//! **Everything the live lines touch is the gadget list.** `GadgetClass`,
//! `ControlClass`, `ToggleClass`, `TextButtonClass`, `EditClass` and
//! `ListClass` are supplied by `cpp/extracted/loaddlg/loaddlgstub.h` as a
//! de-virtualised closure: the shipped constructors and the shipped
//! `Add_Tail`/`Draw_All`/`Draw_Me`/`Set_Focus`/`Extract_Gadget` bodies, with
//! `LinkClass` flattened into `GadgetClass`. cpp2rust emits no base/derived
//! markers for that shape, so `tools/patch_loaddlg_output.py` performs the
//! same flatten at the Rust level — each derived struct carries its base
//! prefix in shipped order — and restores the base initialisers the
//! translation cannot see. The input source and the message box are scripted;
//! `CDTimerClass<SystemTimerClass>` is the shipped countdown, `Session.Type`
//! and `Theme` are the shipped globals.
//!
//! The shipped values are pinned, not guessed, from the Red Alert headers: the
//! operation modes `NONE` 0 / `LOAD` 1 / `SAVE` 2 / `WWDELETE` 3
//! (`LOADDLG.H:50-58`), the button ids 100-105, `TXT_LOAD_MISSION` 35,
//! `TXT_SAVE_MISSION` 36, `TXT_DELETE_MISSION` 37, `TXT_LOAD_BUTTON` 38,
//! `TXT_SAVE_BUTTON` 39, `TXT_DELETE_BUTTON` 40, `TXT_CANCEL` 19, `TXT_NONE`
//! 0, `TXT_YES` 13, `TXT_NO` 14, `TXT_MISSION_DESCRIPTION` 160,
//! `TXT_ERROR_LOADING_GAME` 180, `TXT_OBSOLETE_SAVEGAME` 181,
//! `TXT_MUSTENTER_DESCRIPTION` 182, `TXT_ERROR_SAVING_GAME` 183,
//! `TXT_DELETE_FILE_QUERY` 184, `TXT_NO_SAVES` 304, `TXT_GAME_WAS_SAVED` 349,
//! `TXT_SPACE_CANT_SAVE` 350, `TXT_LOADING` 357 (`CONQUER.H`); `TPF_6PT_GRAD`
//! 6, `TPF_NOSHADOW` 0x0010, `TPF_CENTER` 0x0100, `TPF_USE_GRAD_PAL` 0x4000
//! (`DEFINES.H:2860-2895`); `KN_RETURN` 0x100D, `KN_ESC` 0x101B,
//! `KN_BUTTON` 0x8000 (`WIN32LIB/KEYBOARD.H`); `LEFTPRESS` 1,
//! `LEFTRELEASE` 4, `KEYBOARD` 256 (`GADGET.H`); `GAME_NORMAL` 0,
//! `GAME_SKIRMISH` 5 (`SESSION.H:115-127`); `CC_GREEN` 3;
//! `SAVE_GAME_DISK_SPACE` `1024*4096`; `RESFACTOR` 2 (`DEFINES.H:221-226`, the
//! WIN32 build); `DESCRIP_MAX` 44 (`DEFINES.H:2911`); `TICKS_PER_SECOND` 15
//! (`DEFINES.H:3123`).
//!
//! The window layer, the display pages, the palette, the text printer/lookup
//! and the fixed font metrics (6 px per character, an 8 px font with 2 px
//! spacing) are recorded. `LoadOptionsClass::Process` is exposed as
//! `cnc_loaddlg_process(style)`, and the record as `cnc_loaddlg_record`; the
//! differential harness compares it field by field with the C++ side.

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
pub const TXT_YES: i32 = 13;
pub const TXT_NO: i32 = 14;
pub const TXT_CANCEL: i32 = 19;
pub const TXT_LOAD_MISSION: i32 = 35;
pub const TXT_SAVE_MISSION: i32 = 36;
pub const TXT_DELETE_MISSION: i32 = 37;
pub const TXT_LOAD_BUTTON: i32 = 38;
pub const TXT_SAVE_BUTTON: i32 = 39;
pub const TXT_DELETE_BUTTON: i32 = 40;
pub const TXT_MISSION_DESCRIPTION: i32 = 160;
pub const TXT_ERROR_LOADING_GAME: i32 = 180;
pub const TXT_OBSOLETE_SAVEGAME: i32 = 181;
pub const TXT_MUSTENTER_DESCRIPTION: i32 = 182;
pub const TXT_ERROR_SAVING_GAME: i32 = 183;
pub const TXT_DELETE_FILE_QUERY: i32 = 184;
pub const TXT_NO_SAVES: i32 = 304;
pub const TXT_GAME_WAS_SAVED: i32 = 349;
pub const TXT_SPACE_CANT_SAVE: i32 = 350;
pub const TXT_LOADING: i32 = 357;

pub const TPF_6PT_GRAD: u16 = 0x0006;
pub const TPF_NOSHADOW: u16 = 0x0010;
pub const TPF_CENTER: u16 = 0x0100;
pub const TPF_USE_GRAD_PAL: u16 = 0x4000;
pub const TPF_BUTTON: u16 = TPF_CENTER | TPF_6PT_GRAD | TPF_NOSHADOW;
pub const TPF_TEXT: u16 = TPF_6PT_GRAD | TPF_NOSHADOW;

pub const KN_NONE: i32 = 0x0000;
pub const KN_RETURN: i32 = 0x100D;
pub const KN_ESC: i32 = 0x101B;
pub const KN_BUTTON: i32 = 0x8000;

pub const LEFTPRESS: u32 = 1;
pub const LEFTRELEASE: u32 = 4;
pub const KEYBOARD: u32 = 256;

pub const GAME_NORMAL: i32 = 0;
pub const GAME_SKIRMISH: i32 = 5;
pub const CC_GREEN: i32 = 3;
pub const RESFACTOR: i32 = 2;
pub const DESCRIP_MAX: usize = 44;
pub const TICKS_PER_SECOND: i32 = 15;
pub const SAVE_GAME_DISK_SPACE: i32 = 1024 * 4096;

/// The shipped `sprintf(fname, "SAVEGAME.%03d", game_num)`
/// (`LOADDLG.CPP`, delete branch). `fname` is `_MAX_NAME+_MAX_EXT` bytes;
/// the string is nine bytes of prefix, three of zero-padded number, one NUL.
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
pub unsafe extern "C" fn cnc_loaddlg_process(style: i32) -> i32 {
    let mut dialog: LoadOptionsClass = std::mem::zeroed();
    LoadOptionsClass::construct(&raw mut dialog, style as LoadOptionsClass_OperationModeEnum);
    LoadOptionsClass::Process(&raw mut dialog)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_loaddlg_record_reset() {
    CNC_LoadDlg_Record_Reset_59();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_loaddlg_push_input(key: i32) {
    CNC_LoadDlg_Push_Input_60(key);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_loaddlg_push_message(result: i32) {
    CNC_LoadDlg_Push_Message_61(result);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_loaddlg_record() -> *const CNC_LoadDlg_Record {
    CNC_LoadDlg_Record_Get_58()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_loaddlg_savegame_name(buffer: *mut c_char, number: i32) {
    savegame_name(buffer, number);
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(anon_28_BUTTON_LOAD, 100);
    assert_eq!(LoadOptionsClass_OperationModeEnum_SAVE, 2);
}

//! `ConfirmationClass` — `TIBERIANDAWN/CONFDLG.CPP`, translated.
//!
//! The unit is one member, `ConfirmationClass::Process`, with two overloads.
//! The live body is `Process(int)` -> `return Process(Text_String(text))`
//! (`CONFDLG.CPP:41-45`) plus the full `Process(char const *)` confirmation
//! dialog (`CONFDLG.CPP:47-243`): `Format_Window_String`, `Dialog_Box` /
//! `Draw_Caption`, `TextButtonClass` buttons via `Add_Tail`, the
//! `KN_LEFT`/`KN_RIGHT`/`KN_ESC`/`KN_RETURN` switch and the scripted `Input`
//! loop. `ConfirmationClass` itself is plain (`CONFDLG.H:37-51`).
//!
//! **Everything the live lines touch is the gadget list.** `GadgetClass`,
//! `ControlClass` and `TextButtonClass` are supplied by
//! `cpp/extracted/confdlg_td/confdlgstub.h` as a de-virtualised closure: the
//! shipped constructors and the shipped `Add_Tail`/`Draw_All`/`Draw_Me`/
//! `Turn_On`/`Turn_Off` bodies, with `LinkClass` flattened into
//! `GadgetClass`. cpp2rust emits no base/derived markers for that shape, so
//! `tools/patch_confdlg_td_output.py` performs the same flatten at the Rust
//! level — each derived struct carries its base prefix in shipped order — and
//! restores the base initialisers the translation cannot see. The dialog's
//! input loop is replaced by a scripted key source.
//!
//! **The shipped values are pinned, not guessed, from the Tiberian Dawn
//! headers:**
//!
//! * `BUTTON_YES` 1, `BUTTON_NO` 2 (`CONFDLG.H:41-45`);
//! * `TXT_YES` 1, `TXT_NO` 2, `TXT_CONFIRMATION` 217, `TXT_NONE` 0
//!   (`CONQUER.H`);
//! * `TPF_6PT_GRAD` 6 (`DEFINES.H:1901`); `TPF_USE_GRAD_PAL` 0x0200,
//!   `TPF_NOSHADOW` 0x0010;
//! * `KN_LEFT` 0x1004, `KN_RIGHT` 0x1006, `KN_RETURN` 0x100D, `KN_ESC`
//!   0x101B, `KN_BUTTON` 0x8000 (`WIN32LIB/KEYBOARD.H:35-46,575,615,655`);
//! * `LEFTPRESS` 1, `RIGHTPRESS` 0x10 (`GADGET.H:100,104`).
//!
//! The window centering uses `(320*factor - width) / 2` /
//! `(200*factor - height) / 2`, and the two button positions are read off the
//! shipped body: `yesbtn.X = x + 10*factor`, `nobtn.X = x + width -
//! (bwidth + 10*factor)`.
//!
//! `ConfirmationClass::Process` is exposed as `cnc_confdlg_td_process`; the
//! differential harness compares it field by field with the C++ side.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, CStr};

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

pub const FONT_HEIGHT: i32 = 8;
pub const FONT_Y_SPACING: i32 = 2;
pub const FONT_X_SPACING: i32 = 1;

pub const TXT_NONE: i32 = 0;
pub const TXT_YES: i32 = 1;
pub const TXT_NO: i32 = 2;
pub const TXT_CONFIRMATION: i32 = 217;

pub const TPF_6PT_GRAD: u16 = 0x0006;
pub const TPF_USE_GRAD_PAL: u16 = 0x0200;
pub const TPF_NOSHADOW: u16 = 0x0010;

pub const KN_LEFT: i32 = 0x1004;
pub const KN_RIGHT: i32 = 0x1006;
pub const KN_RETURN: i32 = 0x100D;
pub const KN_ESC: i32 = 0x101B;
pub const KN_BUTTON: i32 = 0x8000;

pub const LEFTPRESS: u32 = 1;
pub const RIGHTPRESS: u32 = 0x10;

pub const GAME_NORMAL: i32 = 0;

// ---------------------------------------------------------------------------
// The differential record. The layout is repeated verbatim in
// `cpp/extracted/confdlg_td/confdlgstub.cpp` and
// `cpp/harness/confdlg_td_diff.cpp`.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ConfDlgAddTail {
    pub this_kind: i32,
    pub this_id: i32,
    pub this_x: i32,
    pub this_y: i32,
    pub this_w: i32,
    pub this_h: i32,
    pub list_kind: i32,
    pub list_id: i32,
    pub list_x: i32,
    pub list_y: i32,
    pub list_w: i32,
    pub list_h: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
#[allow(non_snake_case)]
pub struct ConfDlgRecord {
    pub SetWindowCalls: i32,
    pub WindowID: i32,

    pub LogicPageSets: i32,
    pub CallBacks: i32,
    pub HideMouse: i32,
    pub ShowMouse: i32,
    pub MainLoopCalls: i32,
    pub MainLoopDone: i32,

    pub BoxCalls: i32,
    pub BoxX: i32,
    pub BoxY: i32,
    pub BoxW: i32,
    pub BoxH: i32,

    pub CaptionCalls: i32,
    pub CaptionID: i32,
    pub CaptionX: i32,
    pub CaptionY: i32,
    pub CaptionW: i32,

    pub TextPrintCalls: i32,
    pub TextPrintWhich: [i32; 4],
    pub TextPrintX: [i32; 4],
    pub TextPrintY: [i32; 4],

    pub FormatCalls: i32,
    pub FormatMaxW: i32,

    pub InputCalls: i32,
    pub InputKeys: [i32; 8],

    pub AddTailCalls: i32,
    pub AddTailThisID: [i32; 8],
    pub AddTailListID: [i32; 8],

    pub DrawAllCalls: i32,
    pub TurnOnCalls: i32,
    pub TurnOffCalls: i32,
    pub FlagToRedrawCalls: i32,
    pub VisitCalls: i32,

    pub SurfacesRestored: i32,
    pub Result: i32,
}

static mut RECORD: ConfDlgRecord = ConfDlgRecord {
    SetWindowCalls: 0,
    WindowID: 0,
    LogicPageSets: 0,
    CallBacks: 0,
    HideMouse: 0,
    ShowMouse: 0,
    MainLoopCalls: 0,
    MainLoopDone: 0,
    BoxCalls: 0,
    BoxX: 0,
    BoxY: 0,
    BoxW: 0,
    BoxH: 0,
    CaptionCalls: 0,
    CaptionID: 0,
    CaptionX: 0,
    CaptionY: 0,
    CaptionW: 0,
    TextPrintCalls: 0,
    TextPrintWhich: [0; 4],
    TextPrintX: [0; 4],
    TextPrintY: [0; 4],
    FormatCalls: 0,
    FormatMaxW: 0,
    InputCalls: 0,
    InputKeys: [0; 8],
    AddTailCalls: 0,
    AddTailThisID: [0; 8],
    AddTailListID: [0; 8],
    DrawAllCalls: 0,
    TurnOnCalls: 0,
    TurnOffCalls: 0,
    FlagToRedrawCalls: 0,
    VisitCalls: 0,
    SurfacesRestored: 0,
    Result: 0,
};

static mut INPUT_QUEUE: [i32; 16] = [0; 16];
static mut INPUT_HEAD: usize = 0;
static mut INPUT_TAIL: usize = 0;

// The display, the surface monitor, the game mode and the logic page.
static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {
    Width: 320,
    Height: 200,
};
static mut LOGIC_PAGE: *mut GraphicViewPortClass = std::ptr::null_mut();
pub static mut ALL_SURFACES: SurfaceMonitorClass = SurfaceMonitorClass {
    SurfacesRestored: 0,
};
pub static mut GAME_TO_PLAY: i32 = GAME_NORMAL;

// The scripted key source's surface-restore sentinel. It is never returned to
// `Process`; it sets the flag and yields an unknown key so the next iteration
// takes the shipped redraw branch.
pub const CNC_RESTORE_SURFACES_KEY: i32 = 0x5EED;

pub fn seen_buff() -> *mut GraphicViewPortClass {
    &raw mut SEEN_BUFF
}

// ---------------------------------------------------------------------------
// The closure the generated code calls.
// ---------------------------------------------------------------------------

pub unsafe fn rec_set_window(window: i32, _x: i32, _y: i32, _w: i32, _h: i32) {
    if RECORD.SetWindowCalls == 0 {
        RECORD.WindowID = window;
    }
    RECORD.SetWindowCalls += 1;
}

pub unsafe fn rec_set_logic_page(page: *mut GraphicViewPortClass) {
    LOGIC_PAGE = page;
    RECORD.LogicPageSets += 1;
}

pub unsafe fn rec_call_back() {
    RECORD.CallBacks += 1;
}

pub unsafe fn rec_main_loop() -> i32 {
    if RECORD.MainLoopCalls == 0 {
        RECORD.MainLoopDone = 0;
    }
    RECORD.MainLoopCalls += 1;
    0
}

pub unsafe fn rec_hide_mouse() {
    RECORD.HideMouse += 1;
}

pub unsafe fn rec_show_mouse() {
    RECORD.ShowMouse += 1;
}

pub unsafe fn rec_dialog_box(x: i32, y: i32, w: i32, h: i32) {
    if RECORD.BoxCalls == 0 {
        RECORD.BoxX = x;
        RECORD.BoxY = y;
        RECORD.BoxW = w;
        RECORD.BoxH = h;
    }
    RECORD.BoxCalls += 1;
}

pub unsafe fn rec_caption(id: i32, x: i32, y: i32, w: i32) {
    if RECORD.CaptionCalls == 0 {
        RECORD.CaptionID = id;
        RECORD.CaptionX = x;
        RECORD.CaptionY = y;
        RECORD.CaptionW = w;
    }
    RECORD.CaptionCalls += 1;
}

pub unsafe fn rec_text_print_int(which: i32, x: i32, y: i32, _fore: i32, _back: i32, _flags: u16) {
    if RECORD.TextPrintCalls < 4 {
        RECORD.TextPrintWhich[RECORD.TextPrintCalls as usize] = which;
        RECORD.TextPrintX[RECORD.TextPrintCalls as usize] = x;
        RECORD.TextPrintY[RECORD.TextPrintCalls as usize] = y;
    }
    RECORD.TextPrintCalls += 1;
}

pub unsafe fn rec_text_print_str(
    _text: *const c_char,
    x: i32,
    y: i32,
    _fore: i32,
    _back: i32,
    _flags: u16,
) {
    if RECORD.TextPrintCalls < 4 {
        RECORD.TextPrintWhich[RECORD.TextPrintCalls as usize] = 0;
        RECORD.TextPrintX[RECORD.TextPrintCalls as usize] = x;
        RECORD.TextPrintY[RECORD.TextPrintCalls as usize] = y;
    }
    RECORD.TextPrintCalls += 1;
}

pub unsafe fn rec_format_window_string(text: *mut c_char, maxw: i32, w: &mut i32, h: &mut i32) {
    if RECORD.FormatCalls == 0 {
        RECORD.FormatMaxW = maxw;
    }
    RECORD.FormatCalls += 1;
    // Fixed fixture mirroring `confdlgstub.cpp`: 6 px per character, 11 px per
    // line, one line.
    let mut len = 0i32;
    let mut p = text;
    while !p.is_null() && *p != 0 {
        len += 1;
        p = p.add(1);
    }
    *w = len * 6;
    *h = 11;
}

pub unsafe fn rec_input(key: i32) {
    if RECORD.InputCalls < 8 {
        RECORD.InputKeys[RECORD.InputCalls as usize] = key;
    }
    RECORD.InputCalls += 1;
}

pub unsafe fn rec_add_tail(
    this_kind: i32,
    this_id: i32,
    this_x: i32,
    this_y: i32,
    this_w: i32,
    this_h: i32,
    list_kind: i32,
    list_id: i32,
    list_x: i32,
    list_y: i32,
    list_w: i32,
    list_h: i32,
) {
    let _ = (
        this_kind, this_x, this_y, this_w, this_h, list_kind, list_x, list_y,
    );
    let _ = (list_w, list_h);
    if RECORD.AddTailCalls < 8 {
        RECORD.AddTailThisID[RECORD.AddTailCalls as usize] = this_id;
        RECORD.AddTailListID[RECORD.AddTailCalls as usize] = list_id;
    }
    RECORD.AddTailCalls += 1;
}

pub unsafe fn rec_draw_all(_forced: i32) {
    RECORD.DrawAllCalls += 1;
}

pub unsafe fn rec_draw_visit(
    _kind: i32,
    _id: i32,
    _x: i32,
    _y: i32,
    _w: i32,
    _h: i32,
    _redrew: i32,
    _repaint: i32,
) {
    RECORD.VisitCalls += 1;
}

pub unsafe fn rec_turn_on(_id: i32) {
    RECORD.TurnOnCalls += 1;
}

pub unsafe fn rec_turn_off(_id: i32) {
    RECORD.TurnOffCalls += 1;
}

pub unsafe fn next_input() -> i32 {
    if INPUT_HEAD == INPUT_TAIL {
        return 0;
    }
    let key = INPUT_QUEUE[INPUT_HEAD % 16];
    INPUT_HEAD += 1;
    if key == CNC_RESTORE_SURFACES_KEY {
        ALL_SURFACES.SurfacesRestored = 1;
        return 0x1234;
    }
    key
}

// The fixed metric shim: 6 pixels per character.
pub unsafe fn string_pixel_width(text: *const c_char) -> i32 {
    if text.is_null() {
        return 0;
    }
    6 * (CStr::from_ptr(text).to_bytes().len() as i32)
}

pub fn char_pixel_width(_c: c_char) -> i32 {
    6
}

// The text resource lookup `TextButtonClass::Set_Text(int)` performs.
pub unsafe fn text_string(text: i32) -> *const c_char {
    match text {
        TXT_YES => c"Yes".as_ptr(),
        TXT_NO => c"No".as_ptr(),
        TXT_CONFIRMATION => c"Confirmation".as_ptr(),
        _ => c"#".as_ptr(),
    }
}

fn c_isspace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r')
}

/// `READLINE.CPP:29-55` (`strtrimcpp`), the body `strtrim` declares.
pub unsafe fn strtrim(buffer: *mut c_char) {
    if buffer.is_null() {
        return;
    }
    let bytes = CStr::from_ptr(buffer).to_bytes();
    let mut start = 0usize;
    while start < bytes.len() && c_isspace(bytes[start]) {
        start += 1;
    }
    let mut end = bytes.len();
    while end > start && c_isspace(bytes[end - 1]) {
        end -= 1;
    }
    let trimmed: Vec<u8> = bytes[start..end].to_vec();
    for (i, b) in trimmed.iter().enumerate() {
        *buffer.add(i) = *b as c_char;
    }
    *buffer.add(trimmed.len()) = 0;
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

/// Run the shipped `ConfirmationClass::Process(int)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_confdlg_td_process(text: i32) -> bool {
    let mut dialog: ConfirmationClass = std::mem::zeroed();
    ConfirmationClass::Process_3(&mut dialog, text)
}

/// Run the shipped `ConfirmationClass::Process(char const *)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_confdlg_td_process_string(string: *const c_char) -> bool {
    let mut dialog: ConfirmationClass = std::mem::zeroed();
    ConfirmationClass::Process_2(&mut dialog, string)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_confdlg_td_record_reset() {
    RECORD = ConfDlgRecord {
        ..Default::default()
    };
    INPUT_HEAD = 0;
    INPUT_TAIL = 0;
    ALL_SURFACES.SurfacesRestored = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_confdlg_td_push_input(key: i32) {
    INPUT_QUEUE[INPUT_TAIL % 16] = key;
    INPUT_TAIL += 1;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_confdlg_td_record() -> *const ConfDlgRecord {
    &raw const RECORD
}

// ---------------------------------------------------------------------------
// Unit test: the crate is wired.
// ---------------------------------------------------------------------------

#[test]
fn the_crate_is_wired() {
    let dialog: ConfirmationClass = unsafe { std::mem::zeroed() };
    let _ = dialog;
    // `Process(int)` delegates to the string overload; with an empty input
    // queue the scripted source yields 0 and the loop would spin, so only the
    // symbol wiring is checked here.
    let _ = cnc_confdlg_td_process as *const () as usize;
    let _ = cnc_confdlg_td_process_string as *const () as usize;
}

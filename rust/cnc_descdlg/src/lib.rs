//! `DescriptionClass` — `REDALERT/DESCDLG.CPP`, translated.
//!
//! The dialog is the scenario editor's mission-description box: a 216x122
//! window at (48, 39), an OK button, a Cancel button, an edit box and two
//! catch-all gadgets, then a loop that redraws once and dispatches the input
//! key. The unit is 56 own live lines and its only definition is
//! `DescriptionClass::Process` (`DESCDLG.CPP:51-159`); the class itself is
//! plain (`DESCDLG.H:36-50`).
//!
//! **Everything the live lines touch is the gadget list.** The four other
//! measured classes — `GadgetClass`, `ControlClass`, `TextButtonClass`,
//! `EditClass` — are supplied by `cpp/extracted/descdlg/descdlgstub.h` as a
//! de-virtualised closure: the shipped constructors and the shipped
//! `Add_Tail`/`Draw_All`/`Draw_Me` bodies, with `LinkClass` flattened into
//! `GadgetClass`. cpp2rust emits no base/derived markers for that shape, so
//! `tools/patch_descdlg_output.py` performs the same flatten at the Rust level
//! — each derived struct carries its base prefix in shipped order — and
//! restores the base initialisers the translation cannot see. The dialog's
//! input loop is replaced by a scripted key source, the same closure the
//! sibling text label applies to its printers.
//!
//! **The shipped values are pinned, not guessed:**
//!
//! * `OPTION_WIDTH` 216, `OPTION_HEIGHT` 122, `OPTION_X` 48 (`(320-216)/2`
//!   rounded down to a multiple of 8), `OPTION_Y` 39, `BUTTON_Y` 141,
//!   `EDIT_Y` 89, `EDIT_W` 180 (`DESCDLG.H:39-51`);
//! * `WINDOW_EDITOR` 5 (`DEFINES.H:3013-3023`), `BOXSTYLE_BORDER` 5
//!   (`DEFINES.H:2650-2657`);
//! * `TXT_OK` 23, `TXT_CANCEL` 19, `TXT_MISSION_DESCRIPTION` 160
//!   (`CONQUER.H:35,39,176`);
//! * `TPF_6PT_GRAD` 6, `TPF_BUTTON` `0x0116` (`DEFINES.H:2860,2887,2893`);
//! * `KN_RETURN` 0x0D, `KN_ESC` 0x1B, `KN_BUTTON` 0x8000
//!   (`KEY.H:63,563,623,649`);
//! * `LEFTPRESS` 1, `RIGHTPRESS` 0x10 (`GADGET.H:102,106`).
//!
//! The two computed button positions are read off `DESCDLG.CPP:65-66`: with
//! the OK button's width `W`, `optionsbtn.X = OPTION_X + (OPTION_WIDTH - W)/3`
//! and `cancelbtn.X = OPTION_X + ((OPTION_WIDTH - W)/3)*2`. The edit position
//! is `DESCDLG.CPP:79`: its width is the shipped `EDIT_W = 180`, so
//! `edit.X = OPTION_X + (OPTION_WIDTH - 180)/2`. `cancelbtn`'s own width (from
//! its text) is never read by the unit.
//!
//! The window layer, the font measurements (fixed shims: 6 px per character, an
//! 8 px font with 2 px spacing), the text resource lookup and `strtrim` are
//! recorded. `DescriptionClass::Process` is exposed as
//! `cnc_descdlg_process`, and the record as `cnc_descdlg_record`; the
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

pub const FONT_HEIGHT: i32 = 8;
pub const FONT_Y_SPACING: i32 = 2;
pub const FONT_X_SPACING: i32 = 1;

pub const WINDOW_EDITOR: i32 = 5;
pub const BOXSTYLE_BORDER: u32 = BoxStyleEnum_BOXSTYLE_BORDER;

pub const TXT_OK: i32 = 23;
pub const TXT_CANCEL: i32 = 19;
pub const TXT_MISSION_DESCRIPTION: i32 = 160;

pub const TPF_CENTER: u16 = 0x0100;
pub const TPF_NOSHADOW: u16 = 0x0010;
pub const TPF_6PT_GRAD: u16 = 0x0006;
pub const TPF_BUTTON: u16 = TPF_CENTER | TPF_6PT_GRAD | TPF_NOSHADOW;

pub const KN_RETURN: i32 = 0x0D;
pub const KN_ESC: i32 = 0x1B;
pub const KN_BUTTON: i32 = 0x8000;

pub const LEFTPRESS: u32 = 1;
pub const RIGHTPRESS: u32 = 0x10;

// The dialog's shipped geometry (`DESCDLG.H:39-51`, computed).
pub const OPTION_WIDTH: i32 = 216;
pub const OPTION_HEIGHT: i32 = 122;
pub const OPTION_X: i32 = 48;
pub const OPTION_Y: i32 = 39;
pub const BUTTON_OPTIONS: u32 = 1;
pub const BUTTON_CANCEL: u32 = 2;
pub const BUTTON_EDIT: u32 = 3;
pub const BUTTON_Y: i32 = 141;
pub const EDIT_Y: i32 = 89;
pub const EDIT_W: i32 = 180;

// ---------------------------------------------------------------------------
// The differential record. The layout is repeated verbatim in
// `cpp/extracted/descdlg/descdlgstub.cpp` and `cpp/harness/descdlg_diff.cpp`.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone, Default)]
#[allow(non_snake_case)]
pub struct DescdlgAddTail {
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
pub struct DescdlgVisit {
    pub kind: i32,
    pub id: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub redrew: i32,
    pub repaint: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
#[allow(non_snake_case)]
pub struct DescdlgRecord {
    pub SetWindowCalls: i32,
    pub WindowID: i32,
    pub WinX: i32,
    pub WinY: i32,
    pub WinW: i32,
    pub WinH: i32,

    pub LogicPageSets: i32,
    pub CallBacks: i32,
    pub HideMouse: i32,
    pub ShowMouse: i32,

    pub BoxCalls: i32,
    pub BoxID: i32,
    pub BoxStyle: i32,

    pub CaptionCalls: i32,
    pub CaptionID: i32,
    pub CaptionX: i32,
    pub CaptionY: i32,
    pub CaptionW: i32,

    pub EditFocusCalls: i32,
    pub EditFocusID: i32,

    pub InputCalls: i32,
    pub InputKeys: [i32; 8],

    pub AddTailCalls: i32,
    pub AddTail: [DescdlgAddTail; 8],

    pub DrawAllCalls: i32,
    pub DrawAllForced: [i32; 8],
    pub DrawAllVisits: [i32; 8],

    pub VisitCalls: i32,
    pub Visit: [DescdlgVisit; 16],
}

static mut RECORD: DescdlgRecord = DescdlgRecord {
    SetWindowCalls: 0,
    WindowID: 0,
    WinX: 0,
    WinY: 0,
    WinW: 0,
    WinH: 0,
    LogicPageSets: 0,
    CallBacks: 0,
    HideMouse: 0,
    ShowMouse: 0,
    BoxCalls: 0,
    BoxID: 0,
    BoxStyle: 0,
    CaptionCalls: 0,
    CaptionID: 0,
    CaptionX: 0,
    CaptionY: 0,
    CaptionW: 0,
    EditFocusCalls: 0,
    EditFocusID: 0,
    InputCalls: 0,
    InputKeys: [0; 8],
    AddTailCalls: 0,
    AddTail: [DescdlgAddTail {
        this_kind: 0,
        this_id: 0,
        this_x: 0,
        this_y: 0,
        this_w: 0,
        this_h: 0,
        list_kind: 0,
        list_id: 0,
        list_x: 0,
        list_y: 0,
        list_w: 0,
        list_h: 0,
    }; 8],
    DrawAllCalls: 0,
    DrawAllForced: [0; 8],
    DrawAllVisits: [0; 8],
    VisitCalls: 0,
    Visit: [DescdlgVisit {
        kind: 0,
        id: 0,
        x: 0,
        y: 0,
        w: 0,
        h: 0,
        redrew: 0,
        repaint: 0,
    }; 16],
};

static mut INPUT_QUEUE: [i32; 16] = [0; 16];
static mut INPUT_HEAD: usize = 0;
static mut INPUT_TAIL: usize = 0;

static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {};

// ---------------------------------------------------------------------------
// The closure the generated code calls.
// ---------------------------------------------------------------------------

pub unsafe fn rec_set_window(window: i32, x: i32, y: i32, w: i32, h: i32) {
    if RECORD.SetWindowCalls == 0 {
        RECORD.WindowID = window;
        RECORD.WinX = x;
        RECORD.WinY = y;
        RECORD.WinW = w;
        RECORD.WinH = h;
    }
    RECORD.SetWindowCalls += 1;
}

pub unsafe fn rec_set_logic_page(_page: *mut GraphicViewPortClass) {
    RECORD.LogicPageSets += 1;
}

pub unsafe fn rec_call_back() {
    RECORD.CallBacks += 1;
}

pub unsafe fn rec_hide_mouse(_window: i32) {
    RECORD.HideMouse += 1;
}

pub unsafe fn rec_show_mouse() {
    RECORD.ShowMouse += 1;
}

pub unsafe fn rec_box(window: i32, style: u32) {
    if RECORD.BoxCalls == 0 {
        RECORD.BoxID = window;
        RECORD.BoxStyle = style as i32;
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

pub unsafe fn rec_edit_focus(id: i32) {
    if RECORD.EditFocusCalls == 0 {
        RECORD.EditFocusID = id;
    }
    RECORD.EditFocusCalls += 1;
}

pub unsafe fn rec_input(key: i32) {
    let index = RECORD.InputCalls as usize;
    if index < 8 {
        RECORD.InputKeys[index] = key;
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
    let index = RECORD.AddTailCalls as usize;
    if index < 8 {
        RECORD.AddTail[index] = DescdlgAddTail {
            this_kind,
            this_id,
            this_x,
            this_y,
            this_w,
            this_h,
            list_kind,
            list_id,
            list_x,
            list_y,
            list_w,
            list_h,
        };
    }
    RECORD.AddTailCalls += 1;
}

pub unsafe fn rec_draw_all(forced: i32) {
    let index = RECORD.DrawAllCalls as usize;
    if index < 8 {
        RECORD.DrawAllForced[index] = forced;
        RECORD.DrawAllVisits[index] = 0;
    }
    RECORD.DrawAllCalls += 1;
}

pub unsafe fn rec_draw_visit(
    kind: i32,
    id: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    redrew: i32,
    repaint: i32,
) {
    let index = RECORD.VisitCalls as usize;
    if index < 16 {
        RECORD.Visit[index] = DescdlgVisit {
            kind,
            id,
            x,
            y,
            w,
            h,
            redrew,
            repaint,
        };
    }
    if RECORD.DrawAllCalls > 0 && RECORD.DrawAllCalls <= 8 {
        RECORD.DrawAllVisits[(RECORD.DrawAllCalls - 1) as usize] += 1;
    }
    RECORD.VisitCalls += 1;
}

pub unsafe fn next_input() -> i32 {
    if INPUT_HEAD == INPUT_TAIL {
        return 0;
    }
    let key = INPUT_QUEUE[INPUT_HEAD % 16];
    INPUT_HEAD += 1;
    key
}

pub fn seen_buff() -> *mut GraphicViewPortClass {
    &raw mut SEEN_BUFF
}

/// The fixed metric shim: 6 pixels per character, as `descdlgstub.cpp` does.
pub unsafe fn string_pixel_width(text: *const c_char) -> i32 {
    if text.is_null() {
        return 0;
    }
    6 * libcshim::cnc_strlen(text) as i32
}

pub fn char_pixel_width(_c: c_char) -> i32 {
    6
}

/// The text resource lookup `TextButtonClass::Set_Text(int)` performs. The
/// strings are fixed fixtures; a resource table is not this unit's arithmetic.
pub unsafe fn text_string(text: i32) -> *const c_char {
    match text {
        TXT_OK => b"OK\0".as_ptr().cast(),
        TXT_CANCEL => b"Cancel\0".as_ptr().cast(),
        _ => b"#\0".as_ptr().cast(),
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
    let bytes = buffer as *mut u8;

    let mut source = bytes;
    while c_isspace(*source) {
        source = source.add(1);
    }
    if source != bytes {
        let mut destination = bytes;
        loop {
            *destination = *source;
            if *source == 0 {
                break;
            }
            destination = destination.add(1);
            source = source.add(1);
        }
    }

    let mut length = libcshim::cnc_strlen(buffer as *const c_char) as isize;
    while length > 0 {
        let index = (length - 1) as usize;
        if c_isspace(*bytes.add(index)) {
            *bytes.add(index) = 0;
        } else {
            break;
        }
        length -= 1;
    }
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

/// Run the shipped `DescriptionClass::Process` over `string`.
#[no_mangle]
pub unsafe extern "C" fn cnc_descdlg_process(string: *mut c_char) {
    let mut dialog: DescriptionClass = std::mem::zeroed();
    DescriptionClass::Process(&raw mut dialog, string);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_descdlg_record_reset() {
    RECORD = std::mem::zeroed();
    INPUT_HEAD = 0;
    INPUT_TAIL = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_descdlg_push_input(key: i32) {
    INPUT_QUEUE[INPUT_TAIL % 16] = key;
    INPUT_TAIL += 1;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_descdlg_record() -> *const DescdlgRecord {
    &raw const RECORD
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(OPTION_X, 48);
    assert_eq!(OPTION_Y, 39);
}

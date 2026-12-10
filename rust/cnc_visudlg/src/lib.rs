//! `VisualControlsClass` — `REDALERT/VISUDLG.CPP`, translated.
//!
//! The dialog is the game's visual-controls box: a 216x122 window at (52, 39),
//! two text buttons and four sliders, then a loop that seeds the sliders from
//! the options store, redraws once, and dispatches the input key. The unit is
//! 248 own live lines and its only definition is
//! `VisualControlsClass::Process` (`VISUDLG.CPP:56-413`); the class itself is
//! plain (`VISUDLG.H:39-70`).
//!
//! **Everything the live lines touch is the gadget list and the options
//! store.** The five other measured classes — `GadgetClass`, `ControlClass`,
//! `ToggleClass`, `TextButtonClass`, `GaugeClass`, `SliderClass` — are
//! supplied by `cpp/extracted/visudlg/visudlgstub.h` as a de-virtualised
//! closure: the shipped constructors and the shipped
//! `Add_Tail`/`Draw_All`/`Draw_Me`/`Set_Value`/`Bump` bodies, with
//! `LinkClass` flattened into `GadgetClass`. cpp2rust emits no base/derived
//! markers for that shape, so `tools/patch_visudlg_output.py` performs the
//! same flatten at the Rust level — each derived struct carries its base
//! prefix in shipped order — and restores the base initialisers the
//! translation cannot see. The input loop and the main-loop callback are
//! scripted, the same closure the sibling description dialog applies.
//!
//! **The shipped values are pinned, not guessed:**
//!
//! * `OPTION_WIDTH` 216, `OPTION_HEIGHT` 122, `OPTION_X` 52
//!   (`(320-216)/2`), `OPTION_Y` 39, `TEXT_X` 80, `TEXT_Y` 69, `SLIDER_X` 157,
//!   `SLIDER_Y` 69, `SLIDER_WIDTH` 70, `SLIDER_HEIGHT` 5,
//!   `SLIDER_Y_SPACING` 11, `BUTTON_X` 115, `BUTTON_Y` 141 (`VISUDLG.H:41-61`);
//! * the six button ids `BUTTON_BRIGHTNESS` 1 … `BUTTON_OPTIONS` 6
//!   (`VISUDLG.H:42-47`);
//! * `RESFACTOR` 1 (`DEFINES.H:225`, the non-WIN32 branch the extraction
//!   compiles under);
//! * `TXT_OK` 23, `TXT_VISUAL_CONTROLS` 44, `TXT_BRIGHTNESS` 51, `TXT_TINT`
//!   54, `TXT_CONTRAST` 55, `TXT_COLOR` 58, `TXT_RESET_MENU` 158
//!   (`CONQUER.H:39,60,67,70,71,74,174`);
//! * `TPF_6PT_GRAD` 6, `TPF_NOSHADOW` 0x10, `TPF_TEXT` 22, `TPF_RIGHT` 0x200,
//!   `TPF_BRIGHT_COLOR` 0x2000, `TPF_BUTTON` 0x0116 (`DEFINES.H:2860-2895`);
//! * `TBLACK` 0 (`WIN32LIB/wwstd.h:321-322`);
//! * `KN_RETURN` 0x0D, `KN_ESC` 0x1B, `KN_LEFT` 0x25, `KN_UP` 0x26,
//!   `KN_RIGHT` 0x27, `KN_DOWN` 0x28, `KN_BUTTON` 0x8000
//!   (`KEY.H:137,151,161-164,649`).
//!
//! `SeenBuff` is `GraphicBufferClass(320, 200)` (`GLOBALS.CPP:741`); the two
//! button x positions are read off `VISUDLG.CPP:101-105`:
//! `optionsbtn.X = OPTION_X + (OPTION_WIDTH - optionsbtn.Width - 17)` = 191 and
//! `resetbtn.X = OPTION_X + 17` = 69. The options store starts at
//! `fixed::_1_2` for all four settings (`OPTIONS.CPP:100-103`), which the
//! shipped `Get_Brightness() * 256` arithmetic turns into the sliders' initial
//! value 128.
//!
//! The window layer, the options accessors, the session type and the input
//! source are recorded. `VisualControlsClass::Process` is exposed as
//! `cnc_visudlg_process`, and the record as `cnc_visudlg_record`; the
//! differential harness compares it word by word with the C++ side.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(static_mut_refs)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::c_char;
use std::mem::MaybeUninit;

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
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// The shipped constants (read off the sources named in the module comment).
// ---------------------------------------------------------------------------

pub const RESFACTOR: i32 = 1;

pub const OPTION_WIDTH: i32 = 216;
pub const OPTION_HEIGHT: i32 = 122;
pub const OPTION_X: i32 = 52;
pub const OPTION_Y: i32 = 39;
pub const TEXT_X: i32 = 80;
pub const TEXT_Y: i32 = 69;
pub const SLIDER_X: i32 = 157;
pub const SLIDER_Y: i32 = 69;
pub const SLIDER_WIDTH: i32 = 70;
pub const SLIDER_HEIGHT: i32 = 5;
pub const SLIDER_Y_SPACING: i32 = 11;
pub const BUTTON_X: i32 = 115;
pub const BUTTON_Y: i32 = 141;

pub const BUTTON_BRIGHTNESS: i32 = 1;
pub const BUTTON_COLOR: i32 = 2;
pub const BUTTON_CONTRAST: i32 = 3;
pub const BUTTON_TINT: i32 = 4;
pub const BUTTON_RESET: i32 = 5;
pub const BUTTON_OPTIONS: i32 = 6;

pub const TXT_OK: i32 = 23;
pub const TXT_VISUAL_CONTROLS: i32 = 44;
pub const TXT_BRIGHTNESS: i32 = 51;
pub const TXT_TINT: i32 = 54;
pub const TXT_CONTRAST: i32 = 55;
pub const TXT_COLOR: i32 = 58;
pub const TXT_RESET_MENU: i32 = 158;

pub const TBLACK: u32 = 0;
pub const TPF_6PT_GRAD: u16 = 0x0006;
pub const TPF_NOSHADOW: u16 = 0x0010;
pub const TPF_CENTER: u16 = 0x0100;
pub const TPF_RIGHT: u16 = 0x0200;
pub const TPF_BRIGHT_COLOR: u16 = 0x2000;
pub const TPF_TEXT: u16 = TPF_6PT_GRAD | TPF_NOSHADOW;
pub const TPF_BUTTON: u16 = TPF_CENTER | TPF_6PT_GRAD | TPF_NOSHADOW;

pub const KN_RETURN: i32 = 0x0D;
pub const KN_ESC: i32 = 0x1B;
pub const KN_LEFT: i32 = 0x25;
pub const KN_UP: i32 = 0x26;
pub const KN_RIGHT: i32 = 0x27;
pub const KN_DOWN: i32 = 0x28;
pub const KN_BUTTON: i32 = 0x8000;

pub const FONT_HEIGHT: i32 = 8;
pub const FONT_Y_SPACING: i32 = 2;

// ---------------------------------------------------------------------------
// The differential record. The layout is repeated verbatim in
// `cpp/extracted/visudlg/visudlgstub.cpp` and `cpp/harness/visudlg_diff.cpp`.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone)]
pub struct VisuDlgEvent {
    pub kind: i32,
    pub v: [i32; 14],
}

const EVENT_ZERO: VisuDlgEvent = VisuDlgEvent {
    kind: 0,
    v: [0; 14],
};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct VisuDlgRecord {
    pub EventCount: i32,
    pub Event: [VisuDlgEvent; 1024],
}

static mut RECORD: VisuDlgRecord = VisuDlgRecord {
    EventCount: 0,
    Event: [EVENT_ZERO; 1024],
};

static mut INPUT_QUEUE: [i32; 32] = [0; 32];
static mut INPUT_HEAD: i32 = 0;
static mut INPUT_TAIL: i32 = 0;

static mut OPTIONS: MaybeUninit<OptionsClass> = MaybeUninit::uninit();
static mut OPTIONS_READY: bool = false;

static mut SESSION: SessionClass = SessionClass {
    Type: GameType_GAME_NORMAL,
};

static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {
    Width: 320,
    Height: 200,
};

static mut ORIGINAL_PALETTE: PaletteClass = PaletteClass {};
static mut IN_GAME_PALETTE: PaletteClass = PaletteClass {};

// ---------------------------------------------------------------------------
// The globals the generated code reaches through the routed accessors.
// ---------------------------------------------------------------------------

unsafe fn reset_options(options: *mut OptionsClass) {
    fixed::construct_2(&raw mut (*options).Brightness, 1, 2);
    fixed::construct_2(&raw mut (*options).Tint, 1, 2);
    fixed::construct_2(&raw mut (*options).Saturation, 1, 2);
    fixed::construct_2(&raw mut (*options).Contrast, 1, 2);
}

pub unsafe fn options() -> *mut OptionsClass {
    if !OPTIONS_READY {
        let pointer = OPTIONS.as_mut_ptr();
        reset_options(pointer);
        OPTIONS_READY = true;
    }
    OPTIONS.as_mut_ptr()
}

pub fn session() -> *mut SessionClass {
    &raw mut SESSION
}

pub fn seen_buff() -> *mut GraphicViewPortClass {
    &raw mut SEEN_BUFF
}

static mut ONE_HALF: MaybeUninit<fixed> = MaybeUninit::uninit();
static mut ONE_FOURTH: MaybeUninit<fixed> = MaybeUninit::uninit();
static mut FIXED_READY: bool = false;

unsafe fn ensure_fixed() {
    if !FIXED_READY {
        fixed::construct_2(ONE_HALF.as_mut_ptr(), 1, 2);
        fixed::construct_2(ONE_FOURTH.as_mut_ptr(), 1, 4);
        FIXED_READY = true;
    }
}

pub unsafe fn one_half() -> *mut fixed {
    ensure_fixed();
    ONE_HALF.as_mut_ptr()
}

pub unsafe fn one_fourth() -> *mut fixed {
    ensure_fixed();
    ONE_FOURTH.as_mut_ptr()
}

pub fn original_palette() -> *mut PaletteClass {
    &raw mut ORIGINAL_PALETTE
}

pub fn in_game_palette() -> *mut PaletteClass {
    &raw mut IN_GAME_PALETTE
}

// ---------------------------------------------------------------------------
// The recorders the generated code calls.
// ---------------------------------------------------------------------------

unsafe fn begin(kind: i32) -> i32 {
    let index = RECORD.EventCount;
    if index >= 0 && index < 1024 {
        let event = &mut RECORD.Event[index as usize];
        event.kind = kind;
        event.v = [0; 14];
    }
    RECORD.EventCount += 1;
    index
}

unsafe fn put(index: i32, slot: usize, value: i32) {
    if index >= 0 && index < 1024 {
        RECORD.Event[index as usize].v[slot] = value;
    }
}

pub unsafe fn rec_logic_page() {
    begin(1);
}

pub unsafe fn rec_call_back() {
    begin(2);
}

pub unsafe fn rec_main_loop() {
    begin(3);
}

pub unsafe fn rec_hide_mouse() {
    begin(4);
}

pub unsafe fn rec_show_mouse() {
    begin(5);
}

pub unsafe fn rec_dialog_box(x: i32, y: i32, w: i32, h: i32) {
    let index = begin(6);
    put(index, 0, x);
    put(index, 1, y);
    put(index, 2, w);
    put(index, 3, h);
}

pub unsafe fn rec_caption(id: i32, x: i32, y: i32, w: i32) {
    let index = begin(7);
    put(index, 0, id);
    put(index, 1, x);
    put(index, 2, y);
    put(index, 3, w);
}

pub unsafe fn rec_fancy_text(
    id: i32,
    x: u32,
    y: u32,
    _scheme: *mut RemapControlType,
    back: u32,
    flags: u16,
) {
    let index = begin(8);
    put(index, 0, id);
    put(index, 1, x as i32);
    put(index, 2, y as i32);
    put(index, 3, back as i32);
    put(index, 4, flags as i32);
}

pub unsafe fn rec_input(key: i32) {
    let index = begin(9);
    put(index, 0, key);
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
    let index = begin(10);
    put(index, 0, this_kind);
    put(index, 1, this_id);
    put(index, 2, this_x);
    put(index, 3, this_y);
    put(index, 4, this_w);
    put(index, 5, this_h);
    put(index, 6, list_kind);
    put(index, 7, list_id);
    put(index, 8, list_x);
    put(index, 9, list_y);
    put(index, 10, list_w);
    put(index, 11, list_h);
}

pub unsafe fn rec_draw_all(forced: i32) {
    let index = begin(11);
    put(index, 0, forced);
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
    let index = begin(12);
    put(index, 0, kind);
    put(index, 1, id);
    put(index, 2, x);
    put(index, 3, y);
    put(index, 4, w);
    put(index, 5, h);
    put(index, 6, redrew);
    put(index, 7, repaint);
}

pub unsafe fn rec_option(op: i32, raw: u32) {
    let index = begin(13);
    put(index, 0, op);
    put(index, 1, raw as i32);
}

pub unsafe fn rec_slider_create(id: i32, x: i32, y: i32, w: i32, h: i32, belong: i32) {
    let index = begin(14);
    put(index, 0, id);
    put(index, 1, x);
    put(index, 2, y);
    put(index, 3, w);
    put(index, 4, h);
    put(index, 5, belong);
}

pub unsafe fn rec_slider_thumb(id: i32, thumb: i32, thumb_size: i32) {
    let index = begin(15);
    put(index, 0, id);
    put(index, 1, thumb);
    put(index, 2, thumb_size);
}

pub unsafe fn rec_slider_value(id: i32, value: i32, changed: i32) {
    let index = begin(16);
    put(index, 0, id);
    put(index, 1, value);
    put(index, 2, changed);
}

pub unsafe fn rec_slider_bump(id: i32, up: i32, changed: i32, value: i32) {
    let index = begin(17);
    put(index, 0, id);
    put(index, 1, up);
    put(index, 2, changed);
    put(index, 3, value);
}

pub unsafe fn rec_text_button(id: i32, text: i32, style: i32, x: i32, y: i32, w: i32, h: i32) {
    let index = begin(18);
    put(index, 0, id);
    put(index, 1, text);
    put(index, 2, style);
    put(index, 3, x);
    put(index, 4, y);
    put(index, 5, w);
    put(index, 6, h);
}

pub unsafe fn rec_toggle(id: i32, is_on: i32) {
    let index = begin(19);
    put(index, 0, id);
    put(index, 1, is_on);
}

pub unsafe fn rec_flag_to_redraw(kind: i32, id: i32) {
    let index = begin(20);
    put(index, 0, kind);
    put(index, 1, id);
}

pub unsafe fn next_input() -> i32 {
    if INPUT_HEAD == INPUT_TAIL {
        return 0;
    }
    let key = INPUT_QUEUE[INPUT_HEAD as usize % 32];
    INPUT_HEAD += 1;
    key
}

pub unsafe fn main_loop() -> bool {
    rec_main_loop();
    false
}

pub unsafe fn rec_set_logic_page(_page: *mut GraphicViewPortClass) {
    rec_logic_page();
}

/// The text resource lookup `TextButtonClass::Set_Text(int)` performs. The
/// strings are fixed fixtures; a resource table is not this unit's arithmetic.
pub unsafe fn text_string(text: i32) -> *const c_char {
    match text {
        TXT_OK => b"OK\0".as_ptr().cast(),
        TXT_RESET_MENU => b"Reset\0".as_ptr().cast(),
        TXT_VISUAL_CONTROLS => b"Display\0".as_ptr().cast(),
        TXT_BRIGHTNESS => b"Brightness\0".as_ptr().cast(),
        TXT_COLOR => b"Color\0".as_ptr().cast(),
        TXT_CONTRAST => b"Contrast\0".as_ptr().cast(),
        TXT_TINT => b"Tint\0".as_ptr().cast(),
        _ => b"#\0".as_ptr().cast(),
    }
}

/// The `TextButtonClass` `-1` width shim: 6 pixels per character, as
/// `visudlgstub.cpp` does. Both dialog buttons pass an explicit width.
pub unsafe fn string_pixel_width(text: *const c_char) -> i32 {
    if text.is_null() {
        return 0;
    }
    6 * libcshim::cnc_strlen(text) as i32
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

/// Run the shipped `VisualControlsClass::Process`.
#[no_mangle]
pub unsafe extern "C" fn cnc_visudlg_process() {
    let mut dialog: VisualControlsClass = std::mem::zeroed();
    VisualControlsClass::Process(&raw mut dialog);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_visudlg_record_reset() {
    std::ptr::write_bytes(&raw mut RECORD, 0, 1);
    INPUT_HEAD = 0;
    INPUT_TAIL = 0;
    reset_options(options());
    (*session()).Type = GameType_GAME_NORMAL;
    (*seen_buff()).Width = 320;
    (*seen_buff()).Height = 200;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_visudlg_push_input(key: i32) {
    INPUT_QUEUE[INPUT_TAIL as usize % 32] = key;
    INPUT_TAIL += 1;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_visudlg_set_session_type(game_type: i32) {
    (*session()).Type = game_type as GameType;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_visudlg_record() -> *const VisuDlgRecord {
    &raw const RECORD
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(OPTION_X, 52);
    assert_eq!(OPTION_Y, 39);
    assert_eq!(BUTTON_Y, 141);
    assert_eq!(SLIDER_X, 157);
}

//! `VisualControlsClass` — `TIBERIANDAWN/VISUDLG.CPP`, translated.
//!
//! The dialog is the game's visual-controls box: `Init` scales the shipped
//! 216x122 window and its slider grid to the display, then `Process` builds
//! two text buttons and four sliders, seeds the sliders from the options
//! store, redraws once, and dispatches the input switch. The unit is 264 own
//! live lines and its two definitions are `VisualControlsClass::Init`
//! (`VISUDLG.CPP:39-56`) and `VisualControlsClass::Process`
//! (`:68-421`); the class itself is plain (`VISUDLG.H:39-88`).
//!
//! **Everything the live lines touch is the gadget list and the options
//! store.** The measured classes — `GadgetClass`, `ControlClass`,
//! `ToggleClass`, `TextButtonClass`, `SliderClass`, and `OptionsClass` — are
//! supplied by `cpp/extracted/visudlg_td/visudlgstub.h` as a de-virtualised
//! closure: the shipped constructors and the shipped
//! `Add_Tail`/`Draw_All`/`Draw_Me`/`Set_Value`/`Bump` bodies, with
//! `LinkClass` flattened into `GadgetClass`. cpp2rust emits no base/derived
//! markers for that shape, so `tools/patch_visudlg_td_output.py` performs the
//! same flatten at the Rust level — each derived struct carries its base
//! prefix in shipped order — and restores the base initialisers the
//! translation cannot see. The input loop is scripted.
//!
//! **The shipped values are pinned, not guessed, from the Tiberian Dawn
//! headers:**
//!
//! * `BUTTON_BRIGHTNESS` 1 … `BUTTON_OPTIONS` 6; `OPTION_WIDTH` 216,
//!   `OPTION_HEIGHT` 122, `OPTION_X` 52, `OPTION_Y` 39, `TEXT_X` 80,
//!   `TEXT_Y` 69, `SLIDER_X` 157, `SLIDER_Y` 69, `SLIDER_WIDTH` 70,
//!   `SLIDER_HEIGHT` 5, `SLIDER_Y_SPACING` 11, `BUTTON_X` 115,
//!   `BUTTON_Y` 141 (`VISUDLG.H:41-62`); at 640x400 `Init` doubles every one
//!   of them (`VISUDLG.CPP:41-54`);
//! * `TXT_GAME_CONTROLS` 59, `TXT_VISUAL_CONTROLS` 62, `TXT_BRIGHTNESS` 72,
//!   `TXT_TINT` 75, `TXT_CONTRAST` 76, `TXT_COLOR` 79, `TXT_RESET_MENU` 214
//!   (`CONQUER.H:75,78,88,91,92,95,230`);
//! * `TPF_6PT_GRAD` 6, `TPF_NOSHADOW` 0x10, `TPF_RIGHT` 0x200,
//!   `TPF_BRIGHT_COLOR` 0x2000, `TPF_USE_GRAD_PAL` 0x4000
//!   (`DEFINES.H:1901-1914`);
//! * `TBLACK` 0 and `CC_GREEN` 3 (`WIN32LIB/WWSTD.H:203-216`,
//!   `DEFINES.H:2810`);
//! * `KN_RETURN` 0x100D, `KN_ESC` 0x101B, `KN_LEFT` 0x1025, `KN_UP` 0x1026,
//!   `KN_RIGHT` 0x1027, `KN_DOWN` 0x1028, `KN_BUTTON` 0x8000
//!   (`WIN32LIB/KEYBOARD.H:42,131-158,575,592,597,599,604,637`).
//!
//! `SeenBuff` is 320x200 (`GLOBALS.CPP`'s buffer), the options store starts at
//! 0x80 for every visual setting (`OPTIONS.CPP`'s constructor), and the loop
//! routes through `Call_Back` during a normal game and `Main_Loop` otherwise
//! (`VISUDLG.CPP:169-175`).
//!
//! The window layer, the options accessors, the surface-restore flag and the
//! input source are recorded. `VisualControlsClass::Process` is exposed as
//! `cnc_visudlg_td_process`, `Init` as `cnc_visudlg_td_init`, and the record
//! as `cnc_visudlg_td_record`; the differential harness compares every word
//! with the C++ side.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(static_mut_refs)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, c_void};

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

pub const TXT_GAME_CONTROLS: i32 = 59;
pub const TXT_VISUAL_CONTROLS: i32 = 62;
pub const TXT_BRIGHTNESS: i32 = 72;
pub const TXT_TINT: i32 = 75;
pub const TXT_CONTRAST: i32 = 76;
pub const TXT_COLOR: i32 = 79;
pub const TXT_RESET_MENU: i32 = 214;

pub const TBLACK: u32 = 0;
pub const CC_GREEN: u32 = 3;
pub const TPF_6PT_GRAD: u16 = 0x0006;
pub const TPF_NOSHADOW: u16 = 0x0010;
pub const TPF_RIGHT: u16 = 0x0200;
pub const TPF_BRIGHT_COLOR: u16 = 0x2000;
pub const TPF_USE_GRAD_PAL: u16 = 0x4000;

pub const KN_NONE: i32 = 0;
pub const KN_RETURN: i32 = 0x100D;
pub const KN_ESC: i32 = 0x101B;
pub const KN_LEFT: i32 = 0x1025;
pub const KN_UP: i32 = 0x1026;
pub const KN_RIGHT: i32 = 0x1027;
pub const KN_DOWN: i32 = 0x1028;
pub const KN_BUTTON: i32 = 0x8000;

pub const FONT_HEIGHT: i32 = 8;
pub const FONT_Y_SPACING: i32 = 2;

// The scripted key source's surface-restore sentinel. It is never returned to
// `Process`; it sets the flag and yields an unknown key so the next iteration
// takes the shipped redraw branch.
pub const CNC_RESTORE_SURFACES_KEY: i32 = 0x5EED;

// ---------------------------------------------------------------------------
// The differential record. The layout is repeated verbatim in
// `cpp/extracted/visudlg_td/visudlgstub.cpp` and
// `cpp/harness/visudlg_td_diff.cpp`.
// ---------------------------------------------------------------------------

pub const EVENT_LOGIC_PAGE: i32 = 1;
pub const EVENT_CALL_BACK: i32 = 2;
pub const EVENT_MAIN_LOOP: i32 = 3;
pub const EVENT_HIDE_MOUSE: i32 = 4;
pub const EVENT_SHOW_MOUSE: i32 = 5;
pub const EVENT_DIALOG_BOX: i32 = 6;
pub const EVENT_CAPTION: i32 = 7;
pub const EVENT_FANCY_TEXT: i32 = 8;
pub const EVENT_INPUT: i32 = 9;
pub const EVENT_ADD_TAIL: i32 = 10;
pub const EVENT_DRAW_ALL: i32 = 11;
pub const EVENT_DRAW_VISIT: i32 = 12;
pub const EVENT_OPTION: i32 = 13;
pub const EVENT_SLIDER_CREATE: i32 = 14;
pub const EVENT_SLIDER_SHAPE: i32 = 15;
pub const EVENT_SLIDER_THUMB: i32 = 16;
pub const EVENT_SLIDER_VALUE: i32 = 17;
pub const EVENT_SLIDER_BUMP: i32 = 18;
pub const EVENT_TEXT_BUTTON: i32 = 19;
pub const EVENT_TOGGLE: i32 = 20;
pub const EVENT_FLAG_TO_REDRAW: i32 = 21;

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

// The shipped globals, starting from the state `OPTIONS.CPP`'s constructor and
// the 320x200 menu buffer give them.
static mut OPTIONS: OptionsClass = OptionsClass {
    Brightness: 0x80,
    Volume: 0,
    ScoreVolume: 0,
    Contrast: 0x80,
    Color: 0x80,
    Tint: 0x80,
};

static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {
    Width: 320,
    Height: 200,
};

static mut ALL_SURFACES: SurfaceMonitorClass = SurfaceMonitorClass {
    SurfacesRestored: 0,
};

static mut GAME_TO_PLAY: GameType = 0;

static mut ORIGINAL_PALETTE: *mut u8 = std::ptr::null_mut();
static mut IN_GAME_PALETTE: *mut u8 = std::ptr::null_mut();
static mut IN_MAIN_LOOP: bool = false;

pub unsafe fn options() -> *mut OptionsClass {
    &raw mut OPTIONS
}

pub fn seen_buff() -> *mut GraphicViewPortClass {
    &raw mut SEEN_BUFF
}

pub fn all_surfaces() -> *mut SurfaceMonitorClass {
    &raw mut ALL_SURFACES
}

pub fn game_to_play() -> *mut GameType {
    &raw mut GAME_TO_PLAY
}

pub fn original_palette() -> *mut *mut u8 {
    &raw mut ORIGINAL_PALETTE
}

pub fn in_game_palette() -> *mut *mut u8 {
    &raw mut IN_GAME_PALETTE
}

pub fn in_main_loop() -> *mut bool {
    &raw mut IN_MAIN_LOOP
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

pub unsafe fn rec_logic_page(width: i32, height: i32) {
    let index = begin(EVENT_LOGIC_PAGE);
    put(index, 0, width);
    put(index, 1, height);
}

pub unsafe fn rec_call_back() {
    begin(EVENT_CALL_BACK);
}

pub unsafe fn rec_main_loop() {
    begin(EVENT_MAIN_LOOP);
}

pub unsafe fn rec_hide_mouse() {
    begin(EVENT_HIDE_MOUSE);
}

pub unsafe fn rec_show_mouse() {
    begin(EVENT_SHOW_MOUSE);
}

pub unsafe fn rec_dialog_box(x: i32, y: i32, w: i32, h: i32) {
    let index = begin(EVENT_DIALOG_BOX);
    put(index, 0, x);
    put(index, 1, y);
    put(index, 2, w);
    put(index, 3, h);
}

pub unsafe fn rec_caption(id: i32, x: i32, y: i32, w: i32) {
    let index = begin(EVENT_CAPTION);
    put(index, 0, id);
    put(index, 1, x);
    put(index, 2, y);
    put(index, 3, w);
}

pub unsafe fn rec_fancy_text(id: i32, x: i32, y: i32, fore: i32, back: i32, flags: i32) {
    let index = begin(EVENT_FANCY_TEXT);
    put(index, 0, id);
    put(index, 1, x);
    put(index, 2, y);
    put(index, 3, fore);
    put(index, 4, back);
    put(index, 5, flags);
}

pub unsafe fn rec_input(key: i32) {
    let index = begin(EVENT_INPUT);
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
    let index = begin(EVENT_ADD_TAIL);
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
    let index = begin(EVENT_DRAW_ALL);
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
    let index = begin(EVENT_DRAW_VISIT);
    put(index, 0, kind);
    put(index, 1, id);
    put(index, 2, x);
    put(index, 3, y);
    put(index, 4, w);
    put(index, 5, h);
    put(index, 6, redrew);
    put(index, 7, repaint);
}

pub unsafe fn rec_option(op: i32, value: i32) {
    let index = begin(EVENT_OPTION);
    put(index, 0, op);
    put(index, 1, value);
}

pub unsafe fn rec_slider_create(id: i32, x: i32, y: i32, w: i32, h: i32, belong: i32) {
    let index = begin(EVENT_SLIDER_CREATE);
    put(index, 0, id);
    put(index, 1, x);
    put(index, 2, y);
    put(index, 3, w);
    put(index, 4, h);
    put(index, 5, belong);
}

pub unsafe fn rec_slider_shape(id: i32, plus_x: i32, plus_y: i32, minus_x: i32, minus_y: i32) {
    let index = begin(EVENT_SLIDER_SHAPE);
    put(index, 0, id);
    put(index, 1, plus_x);
    put(index, 2, plus_y);
    put(index, 3, minus_x);
    put(index, 4, minus_y);
}

pub unsafe fn rec_slider_thumb(id: i32, thumb: i32, thumb_size: i32) {
    let index = begin(EVENT_SLIDER_THUMB);
    put(index, 0, id);
    put(index, 1, thumb);
    put(index, 2, thumb_size);
}

pub unsafe fn rec_slider_value(id: i32, value: i32, changed: i32) {
    let index = begin(EVENT_SLIDER_VALUE);
    put(index, 0, id);
    put(index, 1, value);
    put(index, 2, changed);
}

pub unsafe fn rec_slider_bump(id: i32, up: i32, changed: i32, value: i32) {
    let index = begin(EVENT_SLIDER_BUMP);
    put(index, 0, id);
    put(index, 1, up);
    put(index, 2, changed);
    put(index, 3, value);
}

pub unsafe fn rec_text_button(id: i32, text: i32, style: i32, x: i32, y: i32, w: i32, h: i32) {
    let index = begin(EVENT_TEXT_BUTTON);
    put(index, 0, id);
    put(index, 1, text);
    put(index, 2, style);
    put(index, 3, x);
    put(index, 4, y);
    put(index, 5, w);
    put(index, 6, h);
}

pub unsafe fn rec_toggle(id: i32, is_on: i32) {
    let index = begin(EVENT_TOGGLE);
    put(index, 0, id);
    put(index, 1, is_on);
}

pub unsafe fn rec_flag_to_redraw(kind: i32, id: i32) {
    let index = begin(EVENT_FLAG_TO_REDRAW);
    put(index, 0, kind);
    put(index, 1, id);
}

pub unsafe fn rec_set_logic_page(page: *mut GraphicViewPortClass) {
    let width = if page.is_null() { 0 } else { (*page).Width };
    let height = if page.is_null() { 0 } else { (*page).Height };
    rec_logic_page(width, height);
}

pub unsafe fn rec_set_palette(_palette: *mut c_void) {}

pub unsafe fn next_input() -> i32 {
    if INPUT_HEAD == INPUT_TAIL {
        return 0;
    }
    let key = INPUT_QUEUE[INPUT_HEAD as usize % 32];
    INPUT_HEAD += 1;

    // The sentinel can only come from the scripted source. It stands in for a
    // DirectDraw restore arriving between two passes; `Process` never sees it.
    if key == CNC_RESTORE_SURFACES_KEY {
        ALL_SURFACES.SurfacesRestored = 1;
        return 0x1234;
    }
    key
}

pub unsafe fn main_loop() -> bool {
    rec_main_loop();
    false
}

/// The text resource lookup `TextButtonClass::Set_Text(int)` performs. The
/// strings are fixed fixtures; a resource table is not this unit's arithmetic.
pub unsafe fn text_string(text: i32) -> *const c_char {
    match text {
        TXT_GAME_CONTROLS => b"Game Controls\0".as_ptr().cast(),
        TXT_RESET_MENU => b"Reset Values\0".as_ptr().cast(),
        TXT_VISUAL_CONTROLS => b"Visual Controls\0".as_ptr().cast(),
        TXT_BRIGHTNESS => b"Brightness\0".as_ptr().cast(),
        TXT_COLOR => b"Color\0".as_ptr().cast(),
        TXT_CONTRAST => b"Contrast\0".as_ptr().cast(),
        TXT_TINT => b"Tint\0".as_ptr().cast(),
        _ => b"#\0".as_ptr().cast(),
    }
}

/// The `TextButtonClass` `-1` width shim: 6 pixels per character, as
/// `visudlgstub.cpp` does. Both dialog buttons are measured through it.
pub unsafe fn string_pixel_width(text: *const c_char) -> i32 {
    if text.is_null() {
        return 0;
    }
    6 * libcshim::cnc_strlen(text) as i32
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

/// The geometry `VisualControlsClass::Init` resolves, for the harness.
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct VisuDlgInit {
    pub Factor: i32,
    pub OptionWidth: i32,
    pub OptionHeight: i32,
    pub OptionX: i32,
    pub OptionY: i32,
    pub TextX: i32,
    pub TextY: i32,
    pub SliderX: i32,
    pub SliderY: i32,
    pub SliderWidth: i32,
    pub SliderHeight: i32,
    pub SliderYSpacing: i32,
    pub ButtonX: i32,
    pub ButtonY: i32,
}

/// Run the shipped `VisualControlsClass::Process`.
#[no_mangle]
pub unsafe extern "C" fn cnc_visudlg_td_process() {
    let mut dialog: VisualControlsClass = std::mem::zeroed();
    VisualControlsClass::Process(&raw mut dialog);
}

/// Run the shipped `VisualControlsClass::Init` over a fresh dialog.
#[no_mangle]
pub unsafe extern "C" fn cnc_visudlg_td_init(width: i32, height: i32) -> VisuDlgInit {
    SEEN_BUFF.Width = width;
    SEEN_BUFF.Height = height;

    let mut dialog: VisualControlsClass = std::mem::zeroed();
    let factor = VisualControlsClass::Init(&raw mut dialog);

    VisuDlgInit {
        Factor: factor,
        OptionWidth: dialog.Option_Width,
        OptionHeight: dialog.Option_Height,
        OptionX: dialog.Option_X,
        OptionY: dialog.Option_Y,
        TextX: dialog.Text_X,
        TextY: dialog.Text_Y,
        SliderX: dialog.Slider_X,
        SliderY: dialog.Slider_Y,
        SliderWidth: dialog.Slider_Width,
        SliderHeight: dialog.Slider_Height,
        SliderYSpacing: dialog.Slider_Y_Spacing,
        ButtonX: dialog.Button_X,
        ButtonY: dialog.Button_Y,
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_visudlg_td_record_reset() {
    RECORD = std::mem::zeroed();
    INPUT_HEAD = 0;
    INPUT_TAIL = 0;

    OPTIONS.Brightness = 0x80;
    OPTIONS.Contrast = 0x80;
    OPTIONS.Color = 0x80;
    OPTIONS.Tint = 0x80;
    GAME_TO_PLAY = 0;
    SEEN_BUFF.Width = 320;
    SEEN_BUFF.Height = 200;
    ALL_SURFACES.SurfacesRestored = 0;
    IN_MAIN_LOOP = false;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_visudlg_td_push_input(key: i32) {
    INPUT_QUEUE[INPUT_TAIL as usize % 32] = key;
    INPUT_TAIL += 1;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_visudlg_td_set_game_type(game_type: i32) {
    GAME_TO_PLAY = game_type as u32;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_visudlg_td_set_screen(width: i32, height: i32) {
    SEEN_BUFF.Width = width;
    SEEN_BUFF.Height = height;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_visudlg_td_record() -> *const VisuDlgRecord {
    &raw const RECORD
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(OPTION_X, 52);
    assert_eq!(OPTION_Y, 39);
    assert_eq!(BUTTON_Y, 141);
    assert_eq!(SLIDER_X, 157);
    assert_eq!(KN_LEFT, 0x1025);
}

//! `GameControlsClass` — `REDALERT/GAMEDLG.CPP`, translated.
//!
//! The game-controls dialog: the fixed 232x141 window at `RESFACTOR` 1, two
//! sliders, three text buttons, a redraw pass that hides and shows the mouse
//! (`Map.Flag_To_Redraw(true)`/`Map.Render()` included), scheme-coloured
//! labels, an input loop that bumps the sliders, toggles the buttons, queues
//! the `GAMESPEED` event and launches the visual/sound dialogs, the
//! `Session.Type` save rule and the `WWMessageBox` no-sound path. The unit is
//! 238 own live lines and its only definition is
//! `GameControlsClass::Process`; the class itself is plain (`GAMEDLG.H`).
//!
//! **Everything the live lines touch is the gadget list.** The measured
//! classes — `GadgetClass`, `ControlClass`, `ToggleClass`,
//! `TextButtonClass`, `GaugeClass`, `SliderClass`, `EventClass` — are
//! supplied by `cpp/extracted/gamedlg/gamedlgstub.h` as a de-virtualised
//! closure: the shipped constructors and the shipped
//! `Add_Tail`/`Draw_All`/`Draw_Me` and slider state bodies, with `LinkClass`
//! flattened into `GadgetClass`. The shipped `Input` dispatcher is replaced
//! by a scripted key source.
//!
//! **The shipped values are pinned, not guessed, from the Red Alert headers:**
//!
//! * `MAX_SPEED_SETTING` 7 and `MAX_SCROLL_SETTING` 7 (`OPTIONS.H`);
//! * the dialog is 232x141 at factor 1, `d_top_margin` 25,
//!   `d_txt6_h = 6*RESFACTOR + 1` (`GAMEDLG.CPP:64-96`), button ids
//!   100..=105;
//! * `TXT_GAME_CONTROLS` 59, `TXT_SOUND_CONTROLS` 60, `TXT_VISUAL_CONTROLS` 62,
//!   `TXT_SPEED` 77, `TXT_SCROLLRATE` 78, `TXT_OPTIONS_MENU` 182,
//!   `TXT_FASTER` 229, `TXT_SLOWER` 230, `TXT_NO_SOUND_CARD` 690;
//! * `TPF_BUTTON` = `TPF_CENTER|TPF_6PT_GRAD|TPF_NOSHADOW` (0x0116) and
//!   `TPF_TEXT` = `TPF_6PT_GRAD|TPF_NOSHADOW` (0x0016) (`DEFINES.H:2893,2895`);
//! * `GAME_NORMAL` 0 and `GAME_SKIRMISH` 5 (`SESSION.H:117-127`);
//! * `KN_ESC` 0x101B, `KN_RETURN` 0x100D, `KN_UP` 0x1026, `KN_DOWN` 0x1028,
//!   `KN_LEFT` 0x1025, `KN_RIGHT` 0x1027, `KN_BUTTON` 0x8000;
//! * the grey colour scheme's `Color` is 0 (`GADGET.CPP:83-84`,
//!   `_GreyScheme = {15}`);
//! * `EventClass::GAMESPEED` is the tenth enumerator, 9.
//!
//! The window layer, the display surface, the text printer/lookup, the fixed
//! font metric, the option/event globals, the `Map` members and the three
//! dialog launches are recorded. `GameControlsClass::Process` is exposed as
//! `cnc_gamedlg_process`, and the record as `cnc_gamedlg_record`; the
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

pub const TXT_NONE: i32 = 0;
pub const TXT_GAME_CONTROLS: i32 = 59;
pub const TXT_SOUND_CONTROLS: i32 = 60;
pub const TXT_VISUAL_CONTROLS: i32 = 62;
pub const TXT_SPEED: i32 = 77;
pub const TXT_SCROLLRATE: i32 = 78;
pub const TXT_OPTIONS_MENU: i32 = 182;
pub const TXT_FASTER: i32 = 229;
pub const TXT_SLOWER: i32 = 230;
pub const TXT_NO_SOUND_CARD: i32 = 690;

pub const TBLACK: u32 = 0;
pub const CC_GREEN: u32 = 3;

pub const TPF_6PT_GRAD: u16 = 0x0006;
pub const TPF_NOSHADOW: u16 = 0x0010;
pub const TPF_CENTER: u16 = 0x0100;
pub const TPF_RIGHT: u16 = 0x0200;
pub const TPF_BRIGHT_COLOR: u16 = 0x2000;
pub const TPF_USE_GRAD_PAL: u16 = 0x4000;
pub const TPF_BUTTON: u16 = TPF_CENTER | TPF_6PT_GRAD | TPF_NOSHADOW;
pub const TPF_TEXT: u16 = TPF_6PT_GRAD | TPF_NOSHADOW;

pub const KN_ESC: i32 = 0x101B;
pub const KN_RETURN: i32 = 0x100D;
pub const KN_UP: i32 = 0x1026;
pub const KN_DOWN: i32 = 0x1028;
pub const KN_LEFT: i32 = 0x1025;
pub const KN_RIGHT: i32 = 0x1027;
pub const KN_BUTTON: i32 = 0x8000;

pub const LEFTPRESS: u32 = 1;
pub const LEFTHELD: u32 = 2;
pub const LEFTRELEASE: u32 = 4;
pub const RIGHTPRESS: u32 = 0x10;

// The scripted source's surface-restore sentinel. It is never returned to
// `Process`; it sets the flag and yields an unknown key so the next iteration
// takes the shipped redraw branch.
pub const CNC_RESTORE_SURFACES_KEY: i32 = 0x5EED;

// The dialog's shipped geometry at factor 1 (`GAMEDLG.CPP:61-96`).
pub const DIALOG_W: i32 = 232;
pub const DIALOG_H: i32 = 141;
pub const DIALOG_X: i32 = 44;
pub const DIALOG_Y: i32 = 29;
pub const BUTTON_SPEED: u32 = 100;
pub const BUTTON_SCROLLRATE: u32 = 101;
pub const BUTTON_VISUAL: u32 = 102;
pub const BUTTON_SOUND: u32 = 103;
pub const BUTTON_OK: u32 = 104;
pub const BUTTON_COUNT: u32 = 105;
pub const MAX_SPEED_SETTING: i32 = 7;
pub const MAX_SCROLL_SETTING: i32 = 7;

// ---------------------------------------------------------------------------
// The differential record. The layout is repeated verbatim in
// `cpp/extracted/gamedlg_td/gamedlgstub.cpp` and
// `cpp/harness/gamedlg_td_diff.cpp`.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone, Default)]
#[allow(non_snake_case)]
pub struct GamedlgAddTail {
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
pub struct GamedlgVisit {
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
pub struct GamedlgFancy {
    pub text: i32,
    pub x: i32,
    pub y: i32,
    pub fore: i32,
    pub back: i32,
    pub flag: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
#[allow(non_snake_case)]
pub struct GamedlgSlider {
    pub op: i32,
    pub id: i32,
    pub value: i32,
    pub cur: i32,
    pub max: i32,
    pub thumb: i32,
    pub thumb_size: i32,
    pub thumb_start: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
#[allow(non_snake_case)]
pub struct GamedlgRecord {
    pub LogicPageSets: i32,
    pub CallBacks: i32,
    pub MainLoopCalls: i32,

    pub HideMouse: i32,
    pub ShowMouse: i32,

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

    pub FancyCalls: i32,
    pub Fancy: [GamedlgFancy; 16],

    pub InputCalls: i32,
    pub InputKeys: [i32; 16],

    pub AddTailCalls: i32,
    pub AddTail: [GamedlgAddTail; 8],

    pub DrawAllCalls: i32,
    pub DrawAllForced: [i32; 8],
    pub DrawAllVisits: [i32; 8],

    pub VisitCalls: i32,
    pub Visit: [GamedlgVisit; 16],

    pub TurnOnCalls: i32,
    pub TurnOnID: [i32; 8],

    pub TurnOffCalls: i32,
    pub TurnOffID: [i32; 8],

    pub SliderCalls: i32,
    pub Slider: [GamedlgSlider; 16],

    pub EventCalls: i32,
    pub EventType: [i32; 4],
    pub EventValue: [i32; 4],

    pub SaveCalls: i32,
    pub SaveGameSpeed: [i32; 4],

    pub VisualCalls: i32,
    pub SoundCalls: i32,

    pub MessageBoxCalls: i32,
    pub MessageBoxHash: i32,

    pub MapFlagCalls: i32,
    pub MapFlagComplete: [i32; 8],
    pub MapRenderCalls: i32,
}

const ZERO_ADDTAIL: GamedlgAddTail = GamedlgAddTail {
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
};

const ZERO_VISIT: GamedlgVisit = GamedlgVisit {
    kind: 0,
    id: 0,
    x: 0,
    y: 0,
    w: 0,
    h: 0,
    redrew: 0,
    repaint: 0,
};

const ZERO_FANCY: GamedlgFancy = GamedlgFancy {
    text: 0,
    x: 0,
    y: 0,
    fore: 0,
    back: 0,
    flag: 0,
};

const ZERO_SLIDER: GamedlgSlider = GamedlgSlider {
    op: 0,
    id: 0,
    value: 0,
    cur: 0,
    max: 0,
    thumb: 0,
    thumb_size: 0,
    thumb_start: 0,
};

const EMPTY_RECORD: GamedlgRecord = GamedlgRecord {
    LogicPageSets: 0,
    CallBacks: 0,
    MainLoopCalls: 0,
    HideMouse: 0,
    ShowMouse: 0,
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
    FancyCalls: 0,
    Fancy: [ZERO_FANCY; 16],
    InputCalls: 0,
    InputKeys: [0; 16],
    AddTailCalls: 0,
    AddTail: [ZERO_ADDTAIL; 8],
    DrawAllCalls: 0,
    DrawAllForced: [0; 8],
    DrawAllVisits: [0; 8],
    VisitCalls: 0,
    Visit: [ZERO_VISIT; 16],
    TurnOnCalls: 0,
    TurnOnID: [0; 8],
    TurnOffCalls: 0,
    TurnOffID: [0; 8],
    SliderCalls: 0,
    Slider: [ZERO_SLIDER; 16],
    EventCalls: 0,
    EventType: [0; 4],
    EventValue: [0; 4],
    SaveCalls: 0,
    SaveGameSpeed: [0; 4],
    VisualCalls: 0,
    SoundCalls: 0,
    MessageBoxCalls: 0,
    MessageBoxHash: 0,
    MapFlagCalls: 0,
    MapFlagComplete: [0; 8],
    MapRenderCalls: 0,
};

static mut RECORD: GamedlgRecord = EMPTY_RECORD;
static mut INPUT_QUEUE: [i32; 16] = [0; 16];
static mut INPUT_HEAD: usize = 0;
static mut INPUT_TAIL: usize = 0;
static mut MAIN_LOOP_RESULT: i32 = 0;

pub static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {
    Width: 320,
    Height: 200,
};
pub static mut ALL_SURFACES: SurfaceMonitorClass = SurfaceMonitorClass {
    SurfacesRestored: 0,
};
pub static mut OPTIONS: OptionsClass = OptionsClass {
    GameSpeed: 0,
    ScrollRate: 0,
};
pub static mut OUT_LIST: EventQueueClass = EventQueueClass {};
pub static mut GAME_TO_PLAY: i32 = 0;
pub static mut SOUND_TYPE: i32 = 0;

pub static mut SESSION: SessionClass = SessionClass { Type: 0 };
pub static mut MAP: MouseClass = MouseClass {};
pub static mut GREY_SCHEME: RemapControlType = RemapControlType {
    BrightColor: 15,
    Color: 0,
};

/// `GADGET.CPP:83-84`: `_GreyScheme = {15}`, so `Color` is 0.
pub fn get_color_scheme() -> *mut RemapControlType {
    &raw mut GREY_SCHEME
}

pub fn seen_buff() -> *mut GraphicViewPortClass {
    &raw mut SEEN_BUFF
}

// ---------------------------------------------------------------------------
// The closure the generated code calls.
// ---------------------------------------------------------------------------

pub unsafe fn rec_save_settings(gamespeed: i32) {
    if RECORD.SaveCalls < 4 {
        RECORD.SaveGameSpeed[RECORD.SaveCalls as usize] = gamespeed;
    }
    RECORD.SaveCalls += 1;
}

pub unsafe fn rec_event(kind: i32, value: i32) {
    if RECORD.EventCalls < 4 {
        RECORD.EventType[RECORD.EventCalls as usize] = kind;
        RECORD.EventValue[RECORD.EventCalls as usize] = value;
    }
    RECORD.EventCalls += 1;
}

pub unsafe fn rec_visual() {
    RECORD.VisualCalls += 1;
}

pub unsafe fn rec_sound() {
    RECORD.SoundCalls += 1;
}

unsafe fn text_hash(text: *const c_char) -> i32 {
    let mut hash: u32 = 2166136261;
    if !text.is_null() {
        let mut cursor = text as *const u8;
        while *cursor != 0 {
            hash ^= *cursor as u32;
            hash = hash.wrapping_mul(16777619);
            cursor = cursor.add(1);
        }
    }
    hash as i32
}

pub unsafe fn rec_message_box(msg: *const c_char) {
    if RECORD.MessageBoxCalls == 0 {
        RECORD.MessageBoxHash = text_hash(msg);
    }
    RECORD.MessageBoxCalls += 1;
}

pub unsafe fn rec_logic_page() {
    RECORD.LogicPageSets += 1;
}

pub unsafe fn rec_set_logic_page(_page: *mut GraphicViewPortClass) {
    RECORD.LogicPageSets += 1;
}

pub unsafe fn rec_call_back() {
    RECORD.CallBacks += 1;
}

pub unsafe fn rec_main_loop() {
    RECORD.MainLoopCalls += 1;
}

pub unsafe fn main_loop() -> i32 {
    rec_main_loop();
    MAIN_LOOP_RESULT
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

pub unsafe fn rec_fancy(text: i32, x: u32, y: u32, fore: u32, back: u32, flag: u16) {
    if RECORD.FancyCalls < 16 {
        let entry = &mut RECORD.Fancy[RECORD.FancyCalls as usize];
        entry.text = text;
        entry.x = x as i32;
        entry.y = y as i32;
        entry.fore = fore as i32;
        entry.back = back as i32;
        entry.flag = flag as i32;
    }
    RECORD.FancyCalls += 1;
}

pub unsafe fn rec_fancy_scheme(
    text: i32,
    x: u32,
    y: u32,
    fore: *mut RemapControlType,
    back: u32,
    flag: u16,
) {
    let color = if fore.is_null() {
        0
    } else {
        (*fore).Color as u32
    };
    if RECORD.FancyCalls < 16 {
        let entry = &mut RECORD.Fancy[RECORD.FancyCalls as usize];
        entry.text = text;
        entry.x = x as i32;
        entry.y = y as i32;
        entry.fore = color as i32;
        entry.back = back as i32;
        entry.flag = flag as i32;
    }
    RECORD.FancyCalls += 1;
}

pub unsafe fn rec_map_flag(complete: i32) {
    if RECORD.MapFlagCalls < 8 {
        RECORD.MapFlagComplete[RECORD.MapFlagCalls as usize] = complete;
    }
    RECORD.MapFlagCalls += 1;
}

pub unsafe fn rec_map_render() {
    RECORD.MapRenderCalls += 1;
}

pub unsafe fn rec_message_box_ignored(_this: *mut WWMessageBox, msg: *const c_char) {
    rec_message_box(msg);
}

pub unsafe fn rec_input(key: i32) {
    if RECORD.InputCalls < 16 {
        RECORD.InputKeys[RECORD.InputCalls as usize] = key;
    }
    RECORD.InputCalls += 1;
}

pub unsafe fn rec_toggle(on: i32, id: u32) {
    if on != 0 {
        if RECORD.TurnOnCalls < 8 {
            RECORD.TurnOnID[RECORD.TurnOnCalls as usize] = id as i32;
        }
        RECORD.TurnOnCalls += 1;
    } else {
        if RECORD.TurnOffCalls < 8 {
            RECORD.TurnOffID[RECORD.TurnOffCalls as usize] = id as i32;
        }
        RECORD.TurnOffCalls += 1;
    }
}

pub unsafe fn rec_slider(
    op: i32,
    id: u32,
    value: i32,
    cur: i32,
    max: i32,
    thumb: i32,
    thumb_size: i32,
    thumb_start: i32,
) {
    if RECORD.SliderCalls < 16 {
        let entry = &mut RECORD.Slider[RECORD.SliderCalls as usize];
        entry.op = op;
        entry.id = id as i32;
        entry.value = value;
        entry.cur = cur;
        entry.max = max;
        entry.thumb = thumb;
        entry.thumb_size = thumb_size;
        entry.thumb_start = thumb_start;
    }
    RECORD.SliderCalls += 1;
}

#[allow(clippy::too_many_arguments)]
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
    if RECORD.AddTailCalls < 8 {
        let entry = &mut RECORD.AddTail[RECORD.AddTailCalls as usize];
        entry.this_kind = this_kind;
        entry.this_id = this_id;
        entry.this_x = this_x;
        entry.this_y = this_y;
        entry.this_w = this_w;
        entry.this_h = this_h;
        entry.list_kind = list_kind;
        entry.list_id = list_id;
        entry.list_x = list_x;
        entry.list_y = list_y;
        entry.list_w = list_w;
        entry.list_h = list_h;
    }
    RECORD.AddTailCalls += 1;
}

pub unsafe fn rec_draw_all(forced: i32) {
    if RECORD.DrawAllCalls < 8 {
        RECORD.DrawAllForced[RECORD.DrawAllCalls as usize] = if forced != 0 { 1 } else { 0 };
        RECORD.DrawAllVisits[RECORD.DrawAllCalls as usize] = 0;
    }
    RECORD.DrawAllCalls += 1;
}

#[allow(clippy::too_many_arguments)]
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
    if RECORD.VisitCalls < 16 {
        let entry = &mut RECORD.Visit[RECORD.VisitCalls as usize];
        entry.kind = kind;
        entry.id = id;
        entry.x = x;
        entry.y = y;
        entry.w = w;
        entry.h = h;
        entry.redrew = redrew;
        entry.repaint = repaint;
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

    if key == CNC_RESTORE_SURFACES_KEY {
        ALL_SURFACES.SurfacesRestored = 1;
        return 0x1234;
    }
    key
}

/// The fixed metric shim: 6 pixels per character, as `gamedlgstub.cpp` does.
pub unsafe fn string_pixel_width(text: *const c_char) -> i32 {
    if text.is_null() {
        return 0;
    }
    6 * libcshim::cnc_strlen(text) as i32
}

/// The text resource lookup `TextButtonClass::Set_Text(int)` performs. The
/// strings are fixed fixtures; a resource table is not this unit's arithmetic.
pub unsafe fn text_string(text: i32) -> *const c_char {
    match text {
        TXT_GAME_CONTROLS => b"Game Controls\0".as_ptr().cast(),
        TXT_SOUND_CONTROLS => b"Sound Controls\0".as_ptr().cast(),
        TXT_VISUAL_CONTROLS => b"Visual Controls\0".as_ptr().cast(),
        TXT_SPEED => b"Game Speed:\0".as_ptr().cast(),
        TXT_SCROLLRATE => b"Scroll Rate:\0".as_ptr().cast(),
        TXT_OPTIONS_MENU => b"Options Menu\0".as_ptr().cast(),
        TXT_FASTER => b"Faster\0".as_ptr().cast(),
        TXT_SLOWER => b"Slower\0".as_ptr().cast(),
        TXT_NO_SOUND_CARD => b"No Sound Card Detected\0".as_ptr().cast(),
        _ => b"#\0".as_ptr().cast(),
    }
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

/// Run the shipped `GameControlsClass::Process` over the crate's globals.
#[no_mangle]
pub unsafe extern "C" fn cnc_gamedlg_process() {
    let mut dialog: GameControlsClass = std::mem::zeroed();
    GameControlsClass::Process(&raw mut dialog);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gamedlg_record_reset(
    game_to_play: i32,
    sound_type: i32,
    gamespeed: i32,
    scrollrate: i32,
    main_loop_result: i32,
    seen_width: i32,
    seen_height: i32,
) {
    RECORD = EMPTY_RECORD;
    INPUT_HEAD = 0;
    INPUT_TAIL = 0;
    ALL_SURFACES.SurfacesRestored = 0;
    SEEN_BUFF.Width = seen_width;
    SEEN_BUFF.Height = seen_height;
    GAME_TO_PLAY = game_to_play;
    SOUND_TYPE = sound_type;
    OPTIONS.GameSpeed = gamespeed as u32;
    OPTIONS.ScrollRate = scrollrate;
    MAIN_LOOP_RESULT = main_loop_result;
    SESSION.Type = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gamedlg_set_session(kind: i32) {
    SESSION.Type = kind;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gamedlg_push_input(key: i32) {
    INPUT_QUEUE[INPUT_TAIL % 16] = key;
    INPUT_TAIL += 1;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_gamedlg_record() -> *const GamedlgRecord {
    &raw const RECORD
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(DIALOG_W, 232);
    assert_eq!(DIALOG_H, 141);
    assert_eq!(BUTTON_SPEED, 100);
}

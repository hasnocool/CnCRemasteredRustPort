//! `GameOptionsClass` from `TIBERIANDAWN/GOPTIONS.CPP` / `GOPTIONS.H` -- the
//! Tiberian Dawn game options dialog, plus the module's own `Draw_Caption`.
//!
//! `GOPTIONS.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured with `tools/measure_units.py --defines shipped`:
//! the unit is **341 own live lines**, and the `*Class` set reaching it is
//! `GameOptionsClass` (the module), `OptionsClass` (its base, reached only
//! for the constructor -- the Tiberian Dawn `Process` comments out the
//! `Save_Settings` call), `TextButtonClass`, `GadgetClass`, `ControlClass`,
//! `LoadOptionsClass`, `GameControlsClass`, `TabClass`, `EventClass`,
//! `CCFileClass`, `MixFileClass`, `ConfirmationClass` and `CCMessageBox`.
//! The closure is supplied by `goptionsstub.h` with the shipped bodies where
//! reached, de-virtualised the way `descdlgstub.h` does for the sibling
//! description dialog; `tools/patch_goptions_td_output.py` performs the
//! flatten at the Rust level and restores the base initialisers.
//!
//! **The dialog arithmetic.** `Process` builds the button table filtered by
//! `GameToPlay` (load/save/delete/game/quit/resume/restate; delete becomes
//! resign outside the normal game), sizes every button to the widest text
//! (minimum 90 * resfactor, where resfactor is 1 at 320 px and 2 above),
//! adds the two catch-all gadgets, then loops: surfaces-restored check,
//! callback or main loop, optional redraw (hidden page, map, window box,
//! caption filigree, version line, `Draw_All`, tab hilite), scripted input
//! dispatch (button keys, `KN_ESC` as resume, `KN_UP`/`KN_DOWN` cycling with
//! the Tiberian Dawn wrap rules, `KN_RETURN` activating the current button),
//! and the per-button action (sub-dialogs, surrender/confirmation/message
//! box, restate movie through `CCFileClass` availability + palette memsets,
//! resume without saving settings). Cleanup deletes the gadget list, clears
//! the keyboard, calls back twice around the hidden-page clear and redraws
//! the map. `Adjust_Variables_For_Resolution` recomputes the geometry from
//! `SeenBuff` with its own factor. `Draw_Caption` picks the filigree shape
//! from the caption text and underlines the caption text.
//!
//! **The shipped values are pinned, not guessed:** `BUTTON_LOAD` 1 ..
//! `BUTTON_RESTATE` 7, `BUTTON_COUNT` 8 (`GOPTIONS.H:38-49`); `GAME_NORMAL`
//! 0, `GAME_INTERNET` 4 (`SESSION.H:116-121`); `WINDOW_MAIN` 0,
//! `WINDOW_EDITOR` 5 (`DEFINES.H:2056-2064`); `WINDOWX` 0, `WINDOWY` 1,
//! `WINDOWWIDTH` 2, `WINDOWHEIGHT` 3 (`WW_WIN.H:60-64`);
//! `BOXSTYLE_GREEN_BORDER` 11 (`DEFINES.H:1759-1771`); `OPTION_NONE` -1,
//! `OPTION_DIALOG` 0, `OPTION_CONTROLS` 2, `OPTION_DELETE` 4, `OPTION_SERIAL`
//! 6, `OPTION_PHONE` 8, `OPTION_VISUAL` 10, `OPTION_NETWORK` 12,
//! `OPTION_JOIN_NETWORK` 14, `OPTION_SOUND` 16 (`DEFINES.H:2831-2840`);
//! `SHAPE_CENTER` 0x20 (`SHAPE.H:72`); `CC_GREEN` = `GREEN` 3, `DKGREY` =
//! `GREY` 13 (`DEFINES.H:2810`, `COMPAT.H:141`, `WWSTD.H:206-218`);
//! `TPF_6POINT` 0x0002, `TPF_6PT_GRAD` 0x0006, `TPF_NOSHADOW` 0x0010,
//! `TPF_CENTER` 0x0100, `TPF_RIGHT` 0x0200, `TPF_USE_GRAD_PAL` 0x4000
//! (`DEFINES.H:1896-1914`); `KN_ESC` 0x101B, `KN_RETURN` 0x100D, `KN_UP`
//! 0x1026, `KN_DOWN` 0x1028, `KN_BUTTON` 0x8000 (`KEYBOARD.H` KA values with
//! `WWKEY_VK_BIT` 0x1000); `LEFTPRESS` 1, `RIGHTPRESS` 0x10; the `TXT_*`
//! Tiberian Dawn numbers (`CONQUER.H`); `THEME_PICK_ANOTHER` -2;
//! `EventClass::DESTRUCT` 5 (`EVENT.H:58`); `LoadOptionsClass::LOAD` 1,
//! `SAVE` 2, `WWDELETE` 3; `TBLACK` 0.
//!
//! The window layer, the game/scenario inputs, the sub-dialogs and the
//! palette/theme/map calls are recorders and scripted inputs below (the
//! font measurements are fixed shims: 6 px per character, font 8+2), so the
//! differential harness observes the shipped arguments without a screen.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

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

pub const BUTTON_LOAD: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_LOAD as i32;
pub const BUTTON_SAVE: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_SAVE as i32;
pub const BUTTON_DELETE: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_DELETE as i32;
pub const BUTTON_GAME: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_GAME as i32;
pub const BUTTON_QUIT: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_QUIT as i32;
pub const BUTTON_RESUME: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32;
pub const BUTTON_RESTATE: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE as i32;
pub const BUTTON_COUNT: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_COUNT as i32;

pub const WINDOW_MAIN: i32 = 0;
pub const WINDOW_EDITOR: i32 = 5;
pub const WINDOWX: i32 = 0;
pub const WINDOWY: i32 = 1;
pub const WINDOWWIDTH: i32 = 2;
pub const WINDOWHEIGHT: i32 = 3;

pub const TXT_NONE: i32 = 0;
pub const TXT_CANCEL: i32 = 27;
pub const TXT_LOAD_MISSION: i32 = 53;
pub const TXT_SAVE_MISSION: i32 = 54;
pub const TXT_DELETE_MISSION: i32 = 55;
pub const TXT_GAME_CONTROLS: i32 = 59;
pub const TXT_SOUND_CONTROLS: i32 = 60;
pub const TXT_RESUME_MISSION: i32 = 61;
pub const TXT_VISUAL_CONTROLS: i32 = 62;
pub const TXT_QUIT_MISSION: i32 = 63;
pub const TXT_OPTIONS: i32 = 65;
pub const TXT_CONFIRM_EXIT: i32 = 216;
pub const TXT_SELECT_MPLAYER_GAME: i32 = 250;
pub const TXT_MODEM_SERIAL: i32 = 251;
pub const TXT_JOIN_NETWORK_GAME: i32 = 254;
pub const TXT_NETGAME_SETUP: i32 = 279;
pub const TXT_SELECT_SERIAL_GAME: i32 = 303;
pub const TXT_SETTINGS: i32 = 307;
pub const TXT_HOST_SERIAL_GAME: i32 = 315;
pub const TXT_JOIN_SERIAL_GAME: i32 = 318;
pub const TXT_PHONE_LIST: i32 = 319;
pub const TXT_PHONE_LISTING: i32 = 326;
pub const TXT_RESTATE_MISSION: i32 = 636;
pub const TXT_VIDEO: i32 = 642;
pub const TXT_RESIGN: i32 = 677;
pub const TXT_ABORT: i32 = 704;
pub const TXT_RESTART: i32 = 705;

pub const TPF_6POINT: i32 = 0x0002;
pub const TPF_6PT_GRAD: i32 = 0x0006;
pub const TPF_NOSHADOW: i32 = 0x0010;
pub const TPF_CENTER: i32 = 0x0100;
pub const TPF_RIGHT: i32 = 0x0200;
pub const TPF_USE_GRAD_PAL: i32 = 0x4000;

pub const KN_ESC: i32 = 0x101B;
pub const KN_RETURN: i32 = 0x100D;
pub const KN_UP: i32 = 0x1026;
pub const KN_DOWN: i32 = 0x1028;
pub const KN_BUTTON: i32 = 0x8000;

pub const LEFTPRESS: u32 = 1;
pub const LEFTRELEASE: u32 = 4;
pub const RIGHTPRESS: u32 = 0x10;

pub const GAME_NORMAL: i32 = 0;
pub const GAME_INTERNET: i32 = 4;

pub const CC_GREEN: i32 = 3;
pub const DKGREY: i32 = 13;
pub const SHAPE_CENTER: i32 = 0x0020;
pub const THEME_PICK_ANOTHER: i32 = -2;
pub const TBLACK: i32 = 0;
pub const BOXSTYLE_GREEN_BORDER_VALUE: u32 = BoxStyleEnum_BOXSTYLE_GREEN_BORDER;

// ---------------------------------------------------------------------------
// The differential record. The layout is the generated
// `CNC_GOptions_Record` (from `goptionsstub.h`), repeated verbatim in
// `cpp/extracted/goptions_td/goptionsstub.cpp` and
// `cpp/harness/goptions_td_diff.cpp`.
// ---------------------------------------------------------------------------

static mut RECORD: CNC_GOptions_Record = unsafe { std::mem::zeroed() };

static mut INPUT_QUEUE: [i32; 32] = [0; 32];
static mut INPUT_HEAD: usize = 0;
static mut INPUT_TAIL: usize = 0;
static mut MAIN_LOOP_RESULT: i32 = 0;
static mut LOAD_RESULT: i32 = 0;
static mut RESTATE_RESULT: i32 = 0;
static mut SURRENDER_RESULT: i32 = 0;
static mut MESSAGE_BOX_RESULT: i32 = 0;
static mut CONFIRMATION_RESULT: i32 = 0;
static mut FILE_AVAILABLE_RESULT: i32 = 0;
static mut VERSION_NUMBER_RESULT: i32 = 0;
static mut SEEN_W: i32 = 320;
static mut SEEN_H: i32 = 200;
static mut TEXT_BUFFERS: [[u8; 64]; 16] = [[0; 64]; 16];
static mut TEXT_BUFFER_NEXT: usize = 0;

// ---------------------------------------------------------------------------
// The scripted globals the generated code reads.
// ---------------------------------------------------------------------------

static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {};
static mut HIDDEN_PAGE: GraphicViewPortClass = GraphicViewPortClass {};
static mut LOGIC_PAGE_OBJ: GraphicViewPortClass = GraphicViewPortClass {};
static mut LOGIC_PAGE_PTR: *mut GraphicViewPortClass = &raw mut LOGIC_PAGE_OBJ;
static mut MAP_OBJ: MapClass = MapClass {};
static mut THEME_OBJ: ThemeClass = ThemeClass {};
static mut OUT_LIST: EventListClass = EventListClass {};
static mut WINDOW_LIST: [[i32; 8]; 16] = [[0; 8]; 16];
static mut SCENARIO_NAME: *mut c_char = std::ptr::null_mut();
static mut BRIEF_MOVIE: [u8; 64] = [0; 64];
static mut ACTION_MOVIE: [u8; 64] = [0; 64];
static mut VERSION_TEXT: [u8; 16] = [0; 16];
static mut BLACK_PALETTE_BUF: [u8; 768] = [0; 768];
static mut BLACK_PALETTE_PTR: *mut u8 = &raw mut BLACK_PALETTE_BUF as *mut u8;
static mut ALL_SURFACES: AllSurfacesClass = AllSurfacesClass {
    SurfacesRestored: false,
};
static mut BREAKOUT_ALLOWED: bool = false;
static mut PLAYER_RESTARTS: bool = false;
static mut GAME_TO_PLAY: i32 = 0;
static mut FONT_HEIGHT: i32 = 8;
static mut FONT_Y_SPACING: i32 = 2;
static mut OPTIONS_SHAPE: [u8; 16] = [0; 16];

pub fn seen_buff() -> *mut GraphicViewPortClass {
    &raw mut SEEN_BUFF
}
pub fn hidden_page() -> *mut GraphicViewPortClass {
    &raw mut HIDDEN_PAGE
}
pub fn logic_page() -> *mut *mut GraphicViewPortClass {
    &raw mut LOGIC_PAGE_PTR
}
pub fn map() -> *mut MapClass {
    &raw mut MAP_OBJ
}
pub fn theme() -> *mut ThemeClass {
    &raw mut THEME_OBJ
}
pub fn out_list() -> *mut EventListClass {
    &raw mut OUT_LIST
}
pub fn window_list() -> *mut [[i32; 8]; 16] {
    &raw mut WINDOW_LIST
}
pub fn scenario_name() -> *mut *mut c_char {
    &raw mut SCENARIO_NAME
}
pub fn brief_movie() -> *mut c_char {
    &raw mut BRIEF_MOVIE as *mut c_char
}
pub fn action_movie() -> *mut c_char {
    &raw mut ACTION_MOVIE as *mut c_char
}
pub fn version_text() -> *mut c_char {
    &raw mut VERSION_TEXT as *mut c_char
}
pub fn black_palette() -> *mut *mut u8 {
    &raw mut BLACK_PALETTE_PTR
}
pub fn all_surfaces() -> *mut AllSurfacesClass {
    &raw mut ALL_SURFACES
}
pub fn breakout_allowed() -> *mut bool {
    &raw mut BREAKOUT_ALLOWED
}
pub fn player_restarts() -> *mut bool {
    &raw mut PLAYER_RESTARTS
}
pub fn game_to_play() -> *mut i32 {
    &raw mut GAME_TO_PLAY
}
pub fn font_height() -> *mut i32 {
    &raw mut FONT_HEIGHT
}
pub fn font_spacing() -> *mut i32 {
    &raw mut FONT_Y_SPACING
}

// ---------------------------------------------------------------------------
// The closure the generated code calls (mirrors `goptionsstub.cpp`).
// ---------------------------------------------------------------------------

pub unsafe fn rec_set_logic_page(_page: *mut GraphicViewPortClass) {
    RECORD.SetLogicPageCalls += 1;
}

pub unsafe fn rec_set_window(window: i32, x: i32, y: i32, w: i32, h: i32) {
    if RECORD.SetWindowCalls == 0 {
        RECORD.WinID = window;
        RECORD.WinX = x;
        RECORD.WinY = y;
        RECORD.WinW = w;
        RECORD.WinH = h;
    }
    RECORD.SetWindowCalls += 1;
}

pub unsafe fn rec_call_back() {
    RECORD.CallBacks += 1;
}

pub unsafe fn main_loop() -> i32 {
    RECORD.MainLoopCalls += 1;
    RECORD.MainLoopLast = MAIN_LOOP_RESULT;
    MAIN_LOOP_RESULT
}

pub unsafe fn keyboard_clear() {
    RECORD.KeyboardClearCalls += 1;
}

pub unsafe fn rec_fancy(text: i32, x: i32, y: i32, fore: i32, back: u32, flag: i32) {
    if RECORD.FancyCalls == 0 {
        RECORD.FancyText = text;
        RECORD.FancyX = x;
        RECORD.FancyY = y;
        RECORD.FancyFore = fore;
        RECORD.FancyBack = back as i32;
        RECORD.FancyFlag = flag;
    }
    RECORD.FancyCalls += 1;
}

pub unsafe fn rec_fancy_version(
    x: i32,
    y: i32,
    fore: i32,
    back: u32,
    flag: i32,
    scen: *mut c_char,
    version_number: i32,
    vtext: *mut c_char,
) {
    if RECORD.FancyVersionCalls == 0 {
        RECORD.FancyVersionX = x;
        RECORD.FancyVersionY = y;
        RECORD.FancyVersionFore = fore;
        RECORD.FancyVersionBack = back as i32;
        RECORD.FancyVersionFlag = flag;
        RECORD.FancyVersionScenIsSet = (scen == SCENARIO_NAME) as i32;
        RECORD.FancyVersionNumber = version_number;
        RECORD.FancyVersionTextIsSet = (vtext == version_text()) as i32;
    }
    RECORD.FancyVersionCalls += 1;
}

pub unsafe fn version_number() -> i32 {
    VERSION_NUMBER_RESULT
}

pub unsafe fn seen_width(_this: *mut GraphicViewPortClass) -> i32 {
    SEEN_W
}
pub unsafe fn seen_height(_this: *mut GraphicViewPortClass) -> i32 {
    SEEN_H
}

pub unsafe fn hidden_clear(_this: *mut GraphicViewPortClass) {
    RECORD.HiddenClearCalls += 1;
}

pub unsafe fn draw_line(
    _this: *mut GraphicViewPortClass,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    color: i32,
) {
    RECORD.DrawLineCalls += 1;
    RECORD.DrawLineX0 = x0;
    RECORD.DrawLineY0 = y0;
    RECORD.DrawLineX1 = x1;
    RECORD.DrawLineY1 = y1;
    RECORD.DrawLineColor = color;
}

pub unsafe fn map_redraw(_this: *mut MapClass, forced: bool) {
    RECORD.MapRedrawCalls += 1;
    RECORD.MapRedrawLast = forced as i32;
}

pub unsafe fn map_render(_this: *mut MapClass) {
    RECORD.MapRenderCalls += 1;
}

pub unsafe fn rec_window_box(window: i32, style: u32) {
    if RECORD.WindowBoxCalls == 0 {
        RECORD.WindowBoxWindow = window;
        RECORD.WindowBoxStyle = style as i32;
    }
    RECORD.WindowBoxCalls += 1;
}

pub unsafe fn rec_shape(shape: *const c_void, frame: i32, x: i32, y: i32, window: i32, flags: i32) {
    if RECORD.ShapeCalls < 4 {
        RECORD.Shapes[RECORD.ShapeCalls as usize] = CNC_GOptions_ShapeCall {
            frame,
            x,
            y,
            window,
            flags,
            shape_is_options: (shape
                == (*std::ptr::addr_of_mut!(OPTIONS_SHAPE)).as_ptr() as *const c_void)
                as i32,
        };
    }
    RECORD.ShapeCalls += 1;
}

pub unsafe fn mix_retrieve(filename: *const c_char) -> *const c_void {
    let mut is_options = 0;
    if !filename.is_null() {
        let mut i = 0usize;
        let target = b"OPTIONS.SHP";
        let mut ok = true;
        loop {
            let a = *filename.add(i);
            let b = if i < target.len() {
                target[i] as c_char
            } else {
                0
            };
            if a != b {
                ok = false;
                break;
            }
            if a == 0 {
                break;
            }
            i += 1;
        }
        is_options = ok as i32;
    }
    RECORD.MixRetrieveCalls += 1;
    RECORD.MixLastIsOptions = is_options;
    (*std::ptr::addr_of_mut!(OPTIONS_SHAPE)).as_ptr() as *const c_void
}

pub unsafe fn rec_hide_mouse() {
    RECORD.HideMouseCalls += 1;
}
pub unsafe fn rec_show_mouse() {
    RECORD.ShowMouseCalls += 1;
}

pub unsafe fn hilite_tab(id: i32) {
    RECORD.HiliteTabCalls += 1;
    RECORD.HiliteTabID = id;
}

pub unsafe fn rec_button(id: i32, text: i32, style: i32, x: i32, y: i32, w: i32, h: i32) {
    if RECORD.ButtonCreations < 8 {
        RECORD.Buttons[RECORD.ButtonCreations as usize] = CNC_GOptions_Button {
            id,
            text,
            style,
            x,
            y,
            w,
            h,
        };
    }
    RECORD.ButtonCreations += 1;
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
    if RECORD.AddTailCalls < 16 {
        RECORD.AddTail[RECORD.AddTailCalls as usize] = CNC_GOptions_AddTail {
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
    if RECORD.DrawAllCalls < 8 {
        RECORD.DrawAllForced[RECORD.DrawAllCalls as usize] = forced;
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
    if RECORD.VisitCalls < 32 {
        RECORD.Visits[RECORD.VisitCalls as usize] = CNC_GOptions_Visit {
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
    RECORD.VisitCalls += 1;
}

pub unsafe fn rec_input(key: i32) {
    if RECORD.InputCalls < 16 {
        RECORD.InputKeys[RECORD.InputCalls as usize] = key;
    }
    RECORD.InputCalls += 1;
}

pub unsafe fn rec_turn_on(id: i32) {
    if RECORD.TurnOnCalls < 16 {
        RECORD.TurnOnIDs[RECORD.TurnOnCalls as usize] = id;
    }
    RECORD.TurnOnCalls += 1;
}

pub unsafe fn rec_turn_off(id: i32) {
    if RECORD.TurnOffCalls < 16 {
        RECORD.TurnOffIDs[RECORD.TurnOffCalls as usize] = id;
    }
    RECORD.TurnOffCalls += 1;
}

pub unsafe fn rec_delete_list(kinds: *mut i32, ids: *mut i32, count: i32) {
    RECORD.DeleteListCalls += 1;
    RECORD.DeleteListCount = count;
    let mut i = 0;
    while i < count && i < 16 {
        RECORD.DeleteListKinds[i as usize] = *kinds.offset(i as isize);
        RECORD.DeleteListIDs[i as usize] = *ids.offset(i as isize);
        i += 1;
    }
}

pub unsafe fn rec_load_process(mode: i32, result: i32) {
    if RECORD.LoadProcessCalls < 8 {
        RECORD.LoadModes[RECORD.LoadProcessCalls as usize] = mode;
        RECORD.LoadResults[RECORD.LoadProcessCalls as usize] = result;
    }
    RECORD.LoadProcessCalls += 1;
}

pub unsafe fn load_process(this: *mut LoadOptionsClass) -> i32 {
    let result = LOAD_RESULT;
    rec_load_process((*this).Mode as i32, result);
    result
}

pub unsafe fn game_controls_process(_this: *mut GameControlsClass) {
    RECORD.GameControlsCalls += 1;
}

pub unsafe fn message_box_process(
    _this: *mut CCMessageBox,
    a0: i32,
    a1: i32,
    a2: i32,
    a3: i32,
) -> i32 {
    RECORD.MessageBoxCalls += 1;
    RECORD.MBArgs0 = a0;
    RECORD.MBArgs1 = a1;
    RECORD.MBArgs2 = a2;
    RECORD.MBArgs3 = a3;
    MESSAGE_BOX_RESULT
}

pub unsafe fn confirmation_process(_this: *mut ConfirmationClass, text: i32) -> i32 {
    RECORD.ConfirmationCalls += 1;
    RECORD.ConfirmationArg = text;
    CONFIRMATION_RESULT
}

pub unsafe fn outlist_add(_this: *mut EventListClass, ev: *const EventClass) {
    RECORD.OutListAddCalls += 1;
    if RECORD.OutListAddCalls <= 8 {
        RECORD.OutListKinds[(RECORD.OutListAddCalls - 1) as usize] = (*ev).Type as i32;
    }
}

pub unsafe fn theme_song(_this: *mut ThemeClass, song: i32) {
    RECORD.ThemeSongCalls += 1;
    RECORD.ThemeSongLast = song;
}

pub unsafe fn restate_mission(scen_name: *mut c_char, text1: i32, text2: i32) -> i32 {
    RECORD.RestateCalls += 1;
    RECORD.RestateScenIsSet = (scen_name == SCENARIO_NAME) as i32;
    RECORD.RestateText1 = text1;
    RECORD.RestateText2 = text2;
    RESTATE_RESULT
}

pub unsafe fn play_movie(movie: *mut c_char) {
    let which = if movie == brief_movie() {
        0
    } else if movie == action_movie() {
        1
    } else {
        2
    };
    if RECORD.PlayMovieCalls < 4 {
        RECORD.PlayMovieWhich[RECORD.PlayMovieCalls as usize] = which;
    }
    RECORD.PlayMovieCalls += 1;
}

pub unsafe fn surrender_dialog() -> i32 {
    RECORD.SurrenderCalls += 1;
    SURRENDER_RESULT
}

pub unsafe fn queue_exit() {
    RECORD.QueueExitCalls += 1;
}

pub unsafe fn set_palette(_pal: *mut u8) {
    RECORD.SetPaletteCalls += 1;
}

pub unsafe fn rec_memset(value: i32, n: i32) {
    if RECORD.MemsetCalls < 4 {
        RECORD.MemsetVals[RECORD.MemsetCalls as usize] = value;
        RECORD.MemsetNs[RECORD.MemsetCalls as usize] = n;
    }
    RECORD.MemsetCalls += 1;
}

pub unsafe fn memset(dest: *mut c_void, value: i32, n: usize) -> *mut c_void {
    rec_memset(value, n as i32);
    let bytes = dest as *mut u8;
    let mut i = 0usize;
    while i < n {
        *bytes.add(i) = value as u8;
        i += 1;
    }
    dest
}

pub unsafe fn sprintf(buffer: *mut c_char, arg: *const c_char) -> i32 {
    RECORD.SprintfCalls += 1;
    RECORD.SprintfArgIsBrief = (arg == brief_movie() as *const c_char) as i32;
    let mut i = 0usize;
    if !arg.is_null() {
        loop {
            let c = *arg.add(i);
            *buffer.add(i) = c;
            if c == 0 {
                break;
            }
            i += 1;
        }
        let mut j = 0usize;
        for b in b".VQA" {
            *buffer.add(i + j) = *b as c_char;
            j += 1;
        }
        *buffer.add(i + j) = 0;
        (i + j) as i32
    } else {
        *buffer = 0;
        0
    }
}

pub unsafe fn ccfile_construct(this: *mut CCFileClass, name: *mut c_char) {
    (*this).CNC_Name = name;
}

pub unsafe fn ccfile_is_available(this: *mut CCFileClass) -> i32 {
    let name = (*this).CNC_Name;
    let mut is_brief_vqa = 0;
    if !name.is_null() {
        let brief = brief_movie();
        let mut i = 0usize;
        let mut ok = true;
        loop {
            let a = *name.add(i);
            let b = *brief.add(i);
            if b == 0 {
                // name[i] is the '.' of ".VQA" here; check the suffix.
                let suffix = b".VQA";
                let mut j = 0usize;
                let mut suffix_ok = true;
                while j < 4 {
                    if *name.add(i + j) != suffix[j] as c_char {
                        suffix_ok = false;
                        break;
                    }
                    j += 1;
                }
                if suffix_ok && *name.add(i + 4) == 0 {
                    is_brief_vqa = 1;
                }
                break;
            }
            if a != b {
                ok = false;
                break;
            }
            i += 1;
        }
        let _ = ok;
    }
    RECORD.FileAvailableCalls += 1;
    RECORD.FileCheckIsBriefVQA = is_brief_vqa;
    RECORD.FileAvailableResult = FILE_AVAILABLE_RESULT;
    FILE_AVAILABLE_RESULT
}

pub unsafe fn next_input() -> i32 {
    if INPUT_HEAD < INPUT_TAIL {
        let key = INPUT_QUEUE[INPUT_HEAD];
        INPUT_HEAD += 1;
        key
    } else {
        KN_ESC
    }
}

pub unsafe fn string_pixel_width(text: *const c_char) -> i32 {
    if text.is_null() {
        return 0;
    }
    let mut n: i32 = 0;
    while *text.offset(n as isize) != 0 {
        n += 1;
    }
    6 * n
}

/// The text-resource lookup, supplied as rotating stable buffers with the
/// same `txt<N>` contents as the C++ recorder.
pub unsafe fn text_string(text: i32) -> *const c_char {
    let slot = TEXT_BUFFER_NEXT;
    TEXT_BUFFER_NEXT = (TEXT_BUFFER_NEXT + 1) & 15;
    let buf = &mut TEXT_BUFFERS[slot];
    let mut i = 0usize;
    for b in b"txt" {
        buf[i] = *b;
        i += 1;
    }
    let mut value = text;
    if value < 0 {
        buf[i] = b'-';
        i += 1;
        value = -value;
    }
    let mut digits = [0u8; 12];
    let mut nd = 0usize;
    if value == 0 {
        digits[0] = b'0';
        nd = 1;
    } else {
        let mut tmp = [0u8; 12];
        let mut nt = 0usize;
        while value > 0 {
            tmp[nt] = b'0' + (value % 10) as u8;
            nt += 1;
            value /= 10;
        }
        while nt > 0 {
            nt -= 1;
            digits[nd] = tmp[nt];
            nd += 1;
        }
    }
    let mut d = 0usize;
    while d < nd {
        buf[i] = digits[d];
        i += 1;
        d += 1;
    }
    buf[i] = 0;
    buf.as_ptr() as *const c_char
}

// ---------------------------------------------------------------------------
// Scripted inputs and the record, for the harness and the tests.
// ---------------------------------------------------------------------------

pub fn record() -> *const CNC_GOptions_Record {
    &raw const RECORD
}

pub fn record_reset() {
    unsafe {
        RECORD = std::mem::zeroed();
        INPUT_HEAD = 0;
        INPUT_TAIL = 0;
    }
}

pub fn push_input(key: i32) {
    unsafe {
        if INPUT_TAIL < 32 {
            INPUT_QUEUE[INPUT_TAIL] = key;
            INPUT_TAIL += 1;
        }
    }
}

pub fn set_main_loop(result: i32) {
    unsafe {
        MAIN_LOOP_RESULT = result;
    }
}
pub fn set_load_result(result: i32) {
    unsafe {
        LOAD_RESULT = result;
    }
}
pub fn set_restate_result(result: i32) {
    unsafe {
        RESTATE_RESULT = result;
    }
}
pub fn set_surrender_result(result: i32) {
    unsafe {
        SURRENDER_RESULT = result;
    }
}
pub fn set_message_box_result(result: i32) {
    unsafe {
        MESSAGE_BOX_RESULT = result;
    }
}
pub fn set_confirmation_result(result: i32) {
    unsafe {
        CONFIRMATION_RESULT = result;
    }
}
pub fn set_file_available_result(result: i32) {
    unsafe {
        FILE_AVAILABLE_RESULT = result;
    }
}
pub fn set_version_number_result(result: i32) {
    unsafe {
        VERSION_NUMBER_RESULT = result;
    }
}
pub fn set_game(ty: i32) {
    unsafe {
        GAME_TO_PLAY = ty;
    }
}

unsafe fn copy_into(dest: *mut u8, src: *const c_char, cap: usize) {
    if src.is_null() {
        return;
    }
    let mut i = 0usize;
    while i + 1 < cap {
        let c = *src.add(i);
        *dest.add(i) = c as u8;
        if c == 0 {
            return;
        }
        i += 1;
    }
    *dest.add(cap - 1) = 0;
}

pub fn set_scen(
    scenario: *mut c_char,
    brief: *const c_char,
    action: *const c_char,
    version_text: *const c_char,
) {
    unsafe {
        SCENARIO_NAME = scenario;
        copy_into(
            (*std::ptr::addr_of_mut!(BRIEF_MOVIE)).as_mut_ptr(),
            brief,
            64,
        );
        copy_into(
            (*std::ptr::addr_of_mut!(ACTION_MOVIE)).as_mut_ptr(),
            action,
            64,
        );
        copy_into(
            (*std::ptr::addr_of_mut!(VERSION_TEXT)).as_mut_ptr(),
            version_text,
            16,
        );
    }
}

pub fn set_seen(width: i32, height: i32) {
    unsafe {
        SEEN_W = width;
        SEEN_H = height;
    }
}

pub fn set_window(window: i32, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        if window >= 0 && window < 16 {
            WINDOW_LIST[window as usize][WINDOWX as usize] = x;
            WINDOW_LIST[window as usize][WINDOWY as usize] = y;
            WINDOW_LIST[window as usize][WINDOWWIDTH as usize] = w;
            WINDOW_LIST[window as usize][WINDOWHEIGHT as usize] = h;
        }
    }
}

pub fn set_surfaces(restored: bool) {
    unsafe {
        ALL_SURFACES.SurfacesRestored = restored;
    }
}

pub fn set_flags(breakout: bool, restarts: bool) {
    unsafe {
        BREAKOUT_ALLOWED = breakout;
        PLAYER_RESTARTS = restarts;
    }
}

pub fn breakout_get() -> bool {
    unsafe { BREAKOUT_ALLOWED }
}
pub fn restarts_get() -> bool {
    unsafe { PLAYER_RESTARTS }
}

// ---------------------------------------------------------------------------
// Safe wrapper over the generated dialog object.
// ---------------------------------------------------------------------------

/// A game-options dialog object: the shipped constructor state (the
/// `OptionsClass` base is empty in this closure) and the shipped methods.
pub fn create_options() -> *mut GameOptionsClass {
    Box::into_raw(Box::new(GameOptionsClass::default()))
}

/// # Safety
/// `options` must come from `create_options` and not be used after.
pub unsafe fn destroy_options(options: *mut GameOptionsClass) {
    if !options.is_null() {
        drop(Box::from_raw(options));
    }
}

/// # Safety
/// `options` must be a live pointer from `create_options`.
pub unsafe fn process(options: *mut GameOptionsClass) {
    GameOptionsClass::Process(options);
}

/// # Safety
/// `options` must be a live pointer from `create_options`.
pub unsafe fn adjust_variables(options: *mut GameOptionsClass) {
    GameOptionsClass::Adjust_Variables_For_Resolution(options);
}

/// The eleven geometry fields in shipped declaration order.
pub fn options_fields(options: *const GameOptionsClass) -> [i32; 11] {
    unsafe {
        [
            (*options).OptionWidth,
            (*options).OptionHeight,
            (*options).OptionX,
            (*options).OptionY,
            (*options).ButtonWidth,
            (*options).OButtonHeight,
            (*options).CaptionYPos,
            (*options).ButtonY,
            (*options).Border1Len,
            (*options).Border2Len,
            (*options).ButtonResumeY,
        ]
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_goptions_td_create() -> *mut GameOptionsClass {
    create_options()
}

/// # Safety
/// `options` must come from `cnc_goptions_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_goptions_td_destroy(options: *mut GameOptionsClass) {
    if options.is_null() {
        return;
    }
    destroy_options(options);
}

/// # Safety
/// `options` must be a live pointer from `cnc_goptions_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_goptions_td_process(options: *mut GameOptionsClass) {
    if options.is_null() {
        return;
    }
    process(options);
}

/// # Safety
/// `options` must be a live pointer from `cnc_goptions_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_goptions_td_adjust(options: *mut GameOptionsClass) {
    adjust_variables(options);
}

/// # Safety
/// `options` must be a live pointer from `cnc_goptions_td_create`; `out` must
/// hold eleven `i32`s.
#[no_mangle]
pub unsafe extern "C" fn cnc_goptions_td_fields(options: *const GameOptionsClass, out: *mut i32) {
    let fields = options_fields(options);
    let mut i = 0usize;
    while i < 11 {
        *out.add(i) = fields[i];
        i += 1;
    }
}

#[no_mangle]
pub extern "C" fn cnc_goptions_td_draw_caption(text: i32, x: i32, y: i32, w: i32) {
    unsafe {
        Draw_Caption_40(text, x, y, w);
    }
}

#[no_mangle]
pub extern "C" fn cnc_goptions_td_black_palette() -> *mut u8 {
    &raw mut BLACK_PALETTE_BUF as *mut u8
}

#[no_mangle]
pub extern "C" fn cnc_goptions_td_record() -> *const CNC_GOptions_Record {
    record()
}

#[no_mangle]
pub extern "C" fn cnc_goptions_td_record_reset() {
    record_reset();
}

#[no_mangle]
pub extern "C" fn cnc_goptions_td_push_input(key: i32) {
    push_input(key);
}

#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_main_loop(result: i32) {
    set_main_loop(result);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_load_result(result: i32) {
    set_load_result(result);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_restate(result: i32) {
    set_restate_result(result);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_surrender(result: i32) {
    set_surrender_result(result);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_message_box(result: i32) {
    set_message_box_result(result);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_confirmation(result: i32) {
    set_confirmation_result(result);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_file_available(result: i32) {
    set_file_available_result(result);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_version_number(result: i32) {
    set_version_number_result(result);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_game(ty: i32) {
    set_game(ty);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_scen(
    scenario: *mut c_char,
    brief: *const c_char,
    action: *const c_char,
    version_text: *const c_char,
) {
    set_scen(scenario, brief, action, version_text);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_seen(width: i32, height: i32) {
    set_seen(width, height);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_window(window: i32, x: i32, y: i32, w: i32, h: i32) {
    set_window(window, x, y, w, h);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_surfaces(restored: i32) {
    set_surfaces(restored != 0);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_set_flags(breakout: i32, restarts: i32) {
    set_flags(breakout != 0, restarts != 0);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_breakout_get() -> i32 {
    breakout_get() as i32
}
#[no_mangle]
pub extern "C" fn cnc_goptions_td_restarts_get() -> i32 {
    restarts_get() as i32
}

#[no_mangle]
pub extern "C" fn cnc_goptions_td_init_globals() {
    unsafe {
        __cpp2rust_init_globals();
    }
}

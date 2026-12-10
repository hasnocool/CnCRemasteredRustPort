//! `GameOptionsClass` from `REDALERT/GOPTIONS.CPP` / `GOPTIONS.H` -- the Red
//! Alert game options dialog.
//!
//! `GOPTIONS.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured with `tools/measure_units.py --defines shipped`:
//! the unit is **288 own live lines**, and the `*Class` set reaching it is
//! `GameOptionsClass` (the module), `OptionsClass` (its base, reached only
//! for `Save_Settings`), `TextButtonClass`, `GadgetClass`, `ControlClass`,
//! `HouseClass`, `LoadOptionsClass`, `GameControlsClass`, `TabClass` and
//! `EventClass`. The shipped release defines leave `FIXIT_VERSION_3` and
//! `FIXIT_MULTI_SAVE` undefined, so the stalemate-draw branches are not in
//! this closure. The closure is supplied by `goptionsstub.h` with the shipped
//! bodies where reached, de-virtualised the way `descdlgstub.h` does for the
//! sibling description dialog; `tools/patch_goptions_output.py` performs the
//! flatten at the Rust level and restores the base initialisers.
//!
//! **The dialog arithmetic.** `Process` builds the button table filtered by
//! session type (load/save/delete/game/quit/resume/restate), sizes every
//! button to the widest text (minimum 90 * `RESFACTOR`), adds the two
//! catch-all gadgets, then loops: callback or main loop, optional redraw
//! (map, window, caption, `Draw_All`, tab hilite), scripted input dispatch
//! (button keys, `KN_ESC` as resume, `KN_UP`/`KN_DOWN` cycling through the
//! surviving buttons, `KN_RETURN` activating the current one), and the
//! per-button action (sub-dialogs, surrender/message-box confirmation,
//! restate movie + palette fades, save settings on resume). Cleanup deletes
//! the gadget list and redraws the map. `Adjust_Variables_For_Resolution`
//! recomputes the dialog geometry from `SeenBuff` and `RESFACTOR` (2 under
//! the shipped `WIN32` define).
//!
//! **The shipped values are pinned, not guessed:** `BUTTON_LOAD` 1 ..
//! `BUTTON_RESTATE` 7, `BUTTON_COUNT` 8 (`GOPTIONS.H:38-50`); `OPTION_WIDTH`
//! 224, `OPTION_HEIGHT` 100 (`GOPTIONS.H:53-54`); `GAME_NORMAL` 0,
//! `GAME_INTERNET` 4, `GAME_SKIRMISH` 5 (`SESSION.H:118-124`); `RESFACTOR` 2
//! (`DEFINES.H:222`); `WINDOW_EDITOR` 5 (`DEFINES.H:3021`); `TPF_BUTTON`
//! 0x0116, `TPF_TEXT` 0x0016 (`DEFINES.H:2893-2895`); `KN_ESC` 0x1B,
//! `KN_RETURN` 0x0D, `KN_UP` 0x26, `KN_DOWN` 0x28, `KN_BUTTON` 0x8000
//! (`KEY.H:557,563,623,636,649`); `LEFTPRESS` 1, `RIGHTPRESS` 0x10
//! (`GADGET.H:102-110`); the `TXT_*` mission-dialog numbers (`CONQUER.H`);
//! `THEME_PICK_ANOTHER` -2 (`DEFINES.H:863`); `EventClass::DESTRUCT` 6,
//! `SAVEGAME` 26 (`EVENT.H:61,88`); `LoadOptionsClass::LOAD` 1, `SAVE` 2,
//! `WWDELETE` 3 (`LOADDLG.H:52-58`); `TBLACK` 0.
//!
//! The window layer, the session/scenario inputs, the sub-dialogs and the
//! palette/theme/map calls are recorders and scripted inputs below (the
//! font measurements are fixed shims: 6 px per character, font 8+2), so the
//! differential harness observes the shipped arguments without a screen.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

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
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// The shipped constants (read off the sources named in the module comment).
// ---------------------------------------------------------------------------

pub const WINDOW_EDITOR: i32 = 5;

pub const BUTTON_LOAD: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_LOAD as i32;
pub const BUTTON_SAVE: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_SAVE as i32;
pub const BUTTON_DELETE: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_DELETE as i32;
pub const BUTTON_GAME: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_GAME as i32;
pub const BUTTON_QUIT: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_QUIT as i32;
pub const BUTTON_RESUME: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESUME as i32;
pub const BUTTON_RESTATE: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_RESTATE as i32;
pub const BUTTON_COUNT: i32 = GameOptionsClass_GameOptionsButtonEnum_BUTTON_COUNT as i32;
pub const RESFACTOR: i32 = 2;

pub const TXT_NONE: i32 = 0;
pub const TXT_CANCEL: i32 = 19;
pub const TXT_LOAD_MISSION: i32 = 35;
pub const TXT_SAVE_MISSION: i32 = 36;
pub const TXT_DELETE_MISSION: i32 = 37;
pub const TXT_GAME_CONTROLS: i32 = 41;
pub const TXT_RESUME_MISSION: i32 = 43;
pub const TXT_QUIT_MISSION: i32 = 45;
pub const TXT_OPTIONS: i32 = 47;
pub const TXT_CONFIRM_EXIT: i32 = 159;
pub const TXT_RESTATE_MISSION: i32 = 293;
pub const TXT_VIDEO: i32 = 299;
pub const TXT_SURRENDER: i32 = 312;
pub const TXT_RESIGN: i32 = 327;
pub const TXT_ABORT: i32 = 354;
pub const TXT_RESTART: i32 = 355;

pub const TPF_CENTER: u16 = 0x0100;
pub const TPF_RIGHT: u16 = 0x0200;
pub const TPF_NOSHADOW: u16 = 0x0010;
pub const TPF_6PT_GRAD: u16 = 0x0006;
pub const TPF_BUTTON: u16 = TPF_CENTER | TPF_6PT_GRAD | TPF_NOSHADOW;
pub const TPF_TEXT: u16 = TPF_6PT_GRAD | TPF_NOSHADOW;

pub const KN_ESC: i32 = 0x1B;
pub const KN_RETURN: i32 = 0x0D;
pub const KN_UP: i32 = 0x26;
pub const KN_DOWN: i32 = 0x28;
pub const KN_BUTTON: i32 = 0x8000;

pub const LEFTPRESS: u32 = 1;
pub const LEFTRELEASE: u32 = 4;
pub const RIGHTPRESS: u32 = 0x10;

pub const GAME_NORMAL: i32 = 0;
pub const GAME_INTERNET: i32 = 4;
pub const GAME_SKIRMISH: i32 = 5;

pub const THEME_PICK_ANOTHER: i32 = -2;
pub const TBLACK: i32 = 0;

// ---------------------------------------------------------------------------
// The differential record. The layout is the generated
// `CNC_GOptions_Record` (from `goptionsstub.h`), repeated verbatim in
// `cpp/extracted/goptions/goptionsstub.cpp` and `cpp/harness/goptions_diff.cpp`.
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
static mut SEEN_W: i32 = 320;
static mut SEEN_H: i32 = 200;
static mut DEFEATED_BY_ID: [i32; 64] = [0; 64];
static mut TEXT_BUFFERS: [[u8; 64]; 16] = [[0; 64]; 16];
static mut TEXT_BUFFER_NEXT: usize = 0;

// ---------------------------------------------------------------------------
// The scripted globals the generated code reads.
// ---------------------------------------------------------------------------

static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {};
static mut HID_PAGE: GraphicViewPortClass = GraphicViewPortClass {};
static mut KEYBOARD_OBJ: KeyboardClass = KeyboardClass {};
static mut KEYBOARD_PTR: *mut KeyboardClass = &raw mut KEYBOARD_OBJ;
static mut MAP_OBJ: MapClass = MapClass {};
static mut THEME_OBJ: ThemeClass = ThemeClass {};
static mut BLACK_PALETTE: PaletteClass = PaletteClass { CNC_PaletteID: 0 };
static mut WHITE_PALETTE: PaletteClass = PaletteClass { CNC_PaletteID: 1 };
static mut GAME_PALETTE: PaletteClass = PaletteClass { CNC_PaletteID: 2 };
static mut OUT_LIST: EventListClass = EventListClass {};
static mut SESSION: SessionClass = SessionClass {
    Type: 0,
    Players: PlayerListClass {
        Items: [PlayerStub {
            Player: PlayerStub_PlayerInfo { ID: 0 },
        }; 8],
        N: 0,
    },
};
static mut SCEN: ScenarioClass = ScenarioClass {
    ScenarioName: std::ptr::null_mut(),
    BriefMovie: std::ptr::null_mut(),
};
static mut ALL_SURFACES: AllSurfacesClass = AllSurfacesClass {
    SurfacesRestored: false,
};
static mut BREAKOUT_ALLOWED: bool = false;
static mut PLAYER_RESTARTS: bool = false;
static mut FONT_HEIGHT: i32 = 8;
static mut FONT_Y_SPACING: i32 = 2;
static mut HOUSES: [HouseClass; 64] = [HouseClass { IsDefeated: 0 }; 64];
static mut FAR_HOUSE: HouseClass = HouseClass { IsDefeated: 0 };
static mut SCHEME: RemapControlType = RemapControlType {
    BrightColor: 0,
    Color: 0,
    RemapTable: [0; 256],
    FontRemap: [0; 16],
    Shadow: 0,
    Background: 0,
    Corners: 0,
    Highlight: 0,
    Box: 0,
    Bright: 0,
    Underline: 0,
    Bar: 0,
};

pub fn seen_buff() -> *mut GraphicViewPortClass {
    &raw mut SEEN_BUFF
}
pub fn hid_page() -> *mut GraphicViewPortClass {
    &raw mut HID_PAGE
}
pub fn keyboard() -> *mut *mut KeyboardClass {
    &raw mut KEYBOARD_PTR
}
pub fn map() -> *mut MapClass {
    &raw mut MAP_OBJ
}
pub fn theme() -> *mut ThemeClass {
    &raw mut THEME_OBJ
}
pub fn black_palette() -> *mut PaletteClass {
    &raw mut BLACK_PALETTE
}
pub fn white_palette() -> *mut PaletteClass {
    &raw mut WHITE_PALETTE
}
pub fn game_palette() -> *mut PaletteClass {
    &raw mut GAME_PALETTE
}
pub fn out_list() -> *mut EventListClass {
    &raw mut OUT_LIST
}
pub fn session() -> *mut SessionClass {
    &raw mut SESSION
}
pub fn scen() -> *mut ScenarioClass {
    &raw mut SCEN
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
pub fn font_height() -> *mut i32 {
    &raw mut FONT_HEIGHT
}
pub fn font_spacing() -> *mut i32 {
    &raw mut FONT_Y_SPACING
}
pub fn color_scheme() -> *mut RemapControlType {
    &raw mut SCHEME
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

pub unsafe fn keyboard_clear(_this: *mut KeyboardClass) {
    RECORD.KeyboardClearCalls += 1;
}

pub unsafe fn rec_fancy(
    text: i32,
    x: i32,
    y: i32,
    fore: *mut RemapControlType,
    back: u32,
    flag: u16,
) {
    if RECORD.FancyCalls == 0 {
        RECORD.FancyText = text;
        RECORD.FancyX = x;
        RECORD.FancyY = y;
        RECORD.FancyForeIsScheme = (fore == color_scheme()) as i32;
        RECORD.FancyBack = back as i32;
        RECORD.FancyFlag = flag as i32;
    }
    RECORD.FancyCalls += 1;
}

pub unsafe fn seen_width(_this: *mut GraphicViewPortClass) -> i32 {
    SEEN_W
}
pub unsafe fn seen_height(_this: *mut GraphicViewPortClass) -> i32 {
    SEEN_H
}

pub unsafe fn hid_clear(_this: *mut GraphicViewPortClass) {
    RECORD.HidClearCalls += 1;
}

pub unsafe fn map_redraw(_this: *mut MapClass, forced: bool) {
    RECORD.MapRedrawCalls += 1;
    RECORD.MapRedrawLast = forced as i32;
}

pub unsafe fn map_render(_this: *mut MapClass) {
    RECORD.MapRenderCalls += 1;
}

pub unsafe fn rec_dialog_box(x: i32, y: i32, w: i32, h: i32) {
    if RECORD.DialogBoxCalls == 0 {
        RECORD.DialogX = x;
        RECORD.DialogY = y;
        RECORD.DialogW = w;
        RECORD.DialogH = h;
    }
    RECORD.DialogBoxCalls += 1;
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
    _this: *mut WWMessageBox,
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

pub unsafe fn save_settings(_this: *mut OptionsClass) {
    RECORD.SaveSettingsCalls += 1;
}

pub unsafe fn house_as_pointer(id: i32) -> *mut HouseClass {
    if id < 0 || id >= 64 {
        return &raw mut FAR_HOUSE;
    }
    HOUSES[id as usize].IsDefeated = DEFEATED_BY_ID[id as usize];
    &raw mut HOUSES[id as usize]
}

pub unsafe fn outlist_add(_this: *mut EventListClass, ev: *const EventClass) {
    RECORD.OutListAddCalls += 1;
    if RECORD.OutListAddCalls <= 8 {
        RECORD.OutListKinds[(RECORD.OutListAddCalls - 1) as usize] = (*ev).Type as i32;
    }
}

pub unsafe fn palette_adjust2(_this: *mut PaletteClass, arg: i32, _pal: *const PaletteClass) {
    RECORD.PaletteAdjustCalls += 1;
    if RECORD.PaletteAdjustCalls <= 8 {
        RECORD.PaletteAdjustArgs[(RECORD.PaletteAdjustCalls - 1) as usize] = arg;
        RECORD.PaletteAdjustWithPal[(RECORD.PaletteAdjustCalls - 1) as usize] = 1;
    }
}

pub unsafe fn palette_adjust1(_this: *mut PaletteClass, arg: i32) {
    RECORD.PaletteAdjustCalls += 1;
    if RECORD.PaletteAdjustCalls <= 8 {
        RECORD.PaletteAdjustArgs[(RECORD.PaletteAdjustCalls - 1) as usize] = arg;
        RECORD.PaletteAdjustWithPal[(RECORD.PaletteAdjustCalls - 1) as usize] = 0;
    }
}

pub unsafe fn palette_set(this: *mut PaletteClass) {
    RECORD.PaletteSetCalls += 1;
    if RECORD.PaletteSetCalls <= 8 {
        RECORD.PaletteSetWhich[(RECORD.PaletteSetCalls - 1) as usize] = (*this).CNC_PaletteID;
    }
}

pub unsafe fn theme_song(_this: *mut ThemeClass, song: i32) {
    RECORD.ThemeSongCalls += 1;
    RECORD.ThemeSongLast = song;
}

pub unsafe fn restate_mission(scen_name: *mut c_char, text1: i32, text2: i32) -> i32 {
    RECORD.RestateCalls += 1;
    RECORD.RestateScenIsSet = (scen_name == SCEN.ScenarioName) as i32;
    RECORD.RestateText1 = text1;
    RECORD.RestateText2 = text2;
    RESTATE_RESULT
}

pub unsafe fn play_movie(movie: *mut c_char) {
    RECORD.PlayMovieCalls += 1;
    RECORD.PlayMovieArgIsBrief = (movie == SCEN.BriefMovie) as i32;
}

pub unsafe fn surrender_dialog(text: i32) -> i32 {
    RECORD.SurrenderCalls += 1;
    if RECORD.SurrenderCalls <= 8 {
        RECORD.SurrenderArgs[(RECORD.SurrenderCalls - 1) as usize] = text;
    }
    SURRENDER_RESULT
}

pub unsafe fn queue_exit() {
    RECORD.QueueExitCalls += 1;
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
pub fn set_session_type(ty: i32) {
    unsafe {
        SESSION.Type = ty;
    }
}

pub fn set_players(count: i32) {
    unsafe {
        SESSION.Players.N = count;
    }
}

pub fn set_player(index: i32, id: i32, defeated: i32) {
    unsafe {
        if index >= 0 && index < 8 {
            SESSION.Players.Items[index as usize].Player.ID = id;
        }
        if id >= 0 && id < 64 {
            DEFEATED_BY_ID[id as usize] = defeated;
        }
    }
}

pub fn set_scen(scenario: *mut c_char, brief: *mut c_char) {
    unsafe {
        SCEN.ScenarioName = scenario;
        SCEN.BriefMovie = brief;
    }
}

pub fn set_seen(width: i32, height: i32) {
    unsafe {
        SEEN_W = width;
        SEEN_H = height;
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
pub extern "C" fn cnc_goptions_create() -> *mut GameOptionsClass {
    create_options()
}

/// # Safety
/// `options` must come from `cnc_goptions_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_goptions_destroy(options: *mut GameOptionsClass) {
    destroy_options(options);
}

/// # Safety
/// `options` must be a live pointer from `cnc_goptions_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_goptions_process(options: *mut GameOptionsClass) {
    if options.is_null() {
        return;
    }
    process(options);
}

/// # Safety
/// `options` must be a live pointer from `cnc_goptions_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_goptions_adjust(options: *mut GameOptionsClass) {
    adjust_variables(options);
}

/// # Safety
/// `options` must be a live pointer from `cnc_goptions_create`; `out` must
/// hold eleven `i32`s.
#[no_mangle]
pub unsafe extern "C" fn cnc_goptions_fields(options: *const GameOptionsClass, out: *mut i32) {
    let fields = options_fields(options);
    let mut i = 0usize;
    while i < 11 {
        *out.add(i) = fields[i];
        i += 1;
    }
}

#[no_mangle]
pub extern "C" fn cnc_goptions_record() -> *const CNC_GOptions_Record {
    record()
}

#[no_mangle]
pub extern "C" fn cnc_goptions_record_reset() {
    record_reset();
}

#[no_mangle]
pub extern "C" fn cnc_goptions_push_input(key: i32) {
    push_input(key);
}

#[no_mangle]
pub extern "C" fn cnc_goptions_set_main_loop(result: i32) {
    set_main_loop(result);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_set_load_result(result: i32) {
    set_load_result(result);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_set_restate(result: i32) {
    set_restate_result(result);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_set_surrender(result: i32) {
    set_surrender_result(result);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_set_message_box(result: i32) {
    set_message_box_result(result);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_set_session_type(ty: i32) {
    set_session_type(ty);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_set_players(count: i32) {
    set_players(count);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_set_player(index: i32, id: i32, defeated: i32) {
    set_player(index, id, defeated);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_set_scen(scenario: *mut c_char, brief: *mut c_char) {
    set_scen(scenario, brief);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_set_seen(width: i32, height: i32) {
    set_seen(width, height);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_set_surfaces(restored: i32) {
    set_surfaces(restored != 0);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_set_flags(breakout: i32, restarts: i32) {
    set_flags(breakout != 0, restarts != 0);
}
#[no_mangle]
pub extern "C" fn cnc_goptions_breakout_get() -> i32 {
    breakout_get() as i32
}
#[no_mangle]
pub extern "C" fn cnc_goptions_restarts_get() -> i32 {
    restarts_get() as i32
}

#[no_mangle]
pub extern "C" fn cnc_goptions_redraw_get() -> i32 {
    unsafe { (*RedrawOptionsMenu_30_get()) as i32 }
}

#[no_mangle]
pub extern "C" fn cnc_goptions_redraw_set(value: i32) {
    unsafe {
        *RedrawOptionsMenu_30_get_mut() = value != 0;
    }
}

#[no_mangle]
pub extern "C" fn cnc_goptions_init_globals() {
    unsafe {
        __cpp2rust_init_globals();
    }
}

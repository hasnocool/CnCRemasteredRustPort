//! `Main_Menu` — `TIBERIANDAWN/MENUS.CPP`, translated.
//!
//! Measured: **165 own live lines**, class set `['ControlClass',
//! 'TextButtonClass']`. With `SCENARIO_EDITOR` undefined the whole editor-menu
//! block is compiled out; the only live definition is `Main_Menu`, the main
//! menu dialog (`MENUS.CPP:451-938`).
//!
//! The shipped behaviour, read off the source:
//!
//! * eight `TextButtonClass` buttons are built at the shipped geometry
//!   (`:554-634`; the dialog is 304x272 at (170, 0), the first button at
//!   (196, 70) or (196, 50+26) when the expansions are present);
//! * `startbtn` becomes the list head, and expand (only with expansions),
//!   bonus, internet, load, multi, intro and exit are appended with
//!   `Add_Tail` (`:667-684`);
//! * `buttons[]` holds all eight in construction order, and the current button
//!   starts at 0 with expansions and 1 without (`:689-714`);
//! * the first pass paints the title screen, the dialog box and the caption,
//!   blits twice, draws the list once, and clears `display`; a
//!   `AllSurfaces.SurfacesRestored` flag repeats the pass (`:727-806`);
//! * `Up`/`Down` move the current button, wrapping at 6 (the shipped bounds
//!   quirk), turning the old one off and the new one on (`:882-924`);
//! * `Return` presses the current button and returns its index (`:926-931`);
//! * each `BUTTON_* | KN_BUTTON` returns `(input & 0x7FFF) - BUTTON_EXPAND`
//!   (`:822-880`); `DDEServer`'s pending internet game returns
//!   `BUTTON_INTERNET - BUTTON_EXPAND` and ends the loop (`:812-815`); running
//!   as a DLL ends the loop with `-1` (`:802-805`).
//!
//! The closure is `cpp/extracted/menus_td/menusstub.h` + `menusstub.cpp`: the
//! four gadget classes with the shipped constructor/`Add_Tail`/`Draw_All`/
//! `Draw_Me`/`Turn_On`/`Turn_Off` bodies (de-virtualised), and recorders for
//! the display/title layer, the keyboard clear, `Expansion_Present`,
//! `DDEServer`, `Version_Number` and the scripted key source.
//! `tools/patch_menus_td_output.py` flattens the derived gadget structs,
//! restores their base constructors, casts the flattened base calls, and routes
//! the closure onto the recorders below.
//!
//! The C ABI is what `cpp/harness/menus_td_diff.cpp` drives on both sides;
//! `tests/parity.rs` pins the shipped button list, geometry, wrapping and
//! return values.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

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

use std::ffi::c_char;

// ---------------------------------------------------------------------------
// The shipped constants, read off the Tiberian Dawn headers (see the stub's
// comment for the exact lines).
// ---------------------------------------------------------------------------

pub const FONT_HEIGHT: i32 = 8;
pub const FONT_Y_SPACING: i32 = 2;

pub const TXT_NONE: i32 = 0;
pub const TXT_START_NEW_GAME: i32 = 25;
pub const TXT_INTRO: i32 = 26;
pub const TXT_LOAD_MISSION: i32 = 53;
pub const TXT_EXIT_GAME: i32 = 64;
pub const TXT_MULTIPLAYER_GAME: i32 = 210;
pub const TXT_NEW_MISSIONS: i32 = 711;
pub const TXT_INTERNET: i32 = 732;
pub const TXT_BONUS_MISSIONS: i32 = 749;

pub const TPF_6POINT: i32 = 0x0001;
pub const TPF_8POINT: i32 = 0x0002;
pub const TPF_6PT_GRAD: i32 = 0x0006;
pub const TPF_NOSHADOW: i32 = 0x0010;
pub const TPF_DROPSHADOW: i32 = 0x0020;
pub const TPF_FULLSHADOW: i32 = 0x0040;
pub const TPF_CENTER: i32 = 0x0100;
pub const TPF_RIGHT: i32 = 0x0200;
pub const TPF_USE_GRAD_PAL: i32 = 0x4000;

pub const TBLACK: u32 = 0;
pub const CC_GREEN: u32 = 3;
pub const DKGREY: u32 = 13;

pub const KN_UP: i32 = 0x1026;
pub const KN_DOWN: i32 = 0x1028;
pub const KN_RETURN: i32 = 0x100D;
pub const KN_BUTTON: i32 = 0x8000;

pub const BUTTON_EXPAND: i32 = 200;
pub const BUTTON_START: i32 = 201;
pub const BUTTON_BONUS: i32 = 202;
pub const BUTTON_INTERNET: i32 = 203;
pub const BUTTON_LOAD: i32 = 204;
pub const BUTTON_MULTI: i32 = 205;
pub const BUTTON_INTRO: i32 = 206;
pub const BUTTON_EXIT: i32 = 207;

pub const D_DIALOG_W: i32 = 304;
pub const D_DIALOG_H: i32 = 272;
pub const D_DIALOG_X: i32 = 170;
pub const D_DIALOG_Y: i32 = 0;
pub const D_START_W: i32 = 250;
pub const D_START_H: i32 = 18;
pub const D_START_X: i32 = 196;
pub const D_START_Y: i32 = 70;
pub const D_BONUS_Y: i32 = 0;
pub const D_INTERNET_Y: i32 = 72;
pub const D_LOAD_Y: i32 = 106;
pub const D_MULTI_Y: i32 = 142;
pub const D_INTRO_Y: i32 = 178;
pub const D_EXIT_W: i32 = 126;
pub const D_EXIT_X: i32 = 256;
pub const D_EXIT_Y: i32 = 222;

/// The scripted key source's surface-restore sentinel. It is never returned to
/// `Main_Menu`; it sets the flag and yields an unknown key so the next
/// iteration takes the shipped redraw branch.
pub const CNC_RESTORE_SURFACES_KEY: i32 = 0x5EED;

// ---------------------------------------------------------------------------
// The differential record. The layout is repeated verbatim in
// `cpp/extracted/menus_td/menusstub.cpp` and `cpp/harness/menus_td_diff.cpp`.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MenusFancy {
    pub kind: i32,
    pub id: i32,
    pub text: [c_char; 32],
    pub version: i32,
    pub x: i32,
    pub y: i32,
    pub fore: i32,
    pub back: i32,
    pub flags: i32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MenusAddTail {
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
pub struct MenusVisit {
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
pub struct MenusRecord {
    pub LogicPageSets: i32,
    pub LastLogicPage: i32,
    pub KeyboardClears: i32,

    pub TitleCalls: i32,
    pub TitleName: [c_char; 32],
    pub BlitCalls: i32,

    pub BoxCalls: i32,
    pub Box: [i32; 4],

    pub CaptionCalls: i32,
    pub Caption: [i32; 4],

    pub FancyCalls: i32,
    pub Fancy: [MenusFancy; 8],

    pub HideMouse: i32,
    pub ShowMouse: i32,
    pub CallBacks: i32,

    pub DdeQueries: i32,
    pub DdeResult: i32,

    pub MapRedraws: i32,
    pub MapForced: i32,

    pub MouseStateQueries: i32,

    pub TurnCalls: i32,
    pub TurnID: [i32; 16],
    pub TurnOn: [i32; 16],

    pub FlagRedrawCalls: i32,
    pub FlagRedrawID: [i32; 32],

    pub AddTailCalls: i32,
    pub AddTail: [MenusAddTail; 8],

    pub DrawAllCalls: i32,
    pub DrawAllForced: [i32; 8],
    pub DrawAllVisits: [i32; 8],

    pub VisitCalls: i32,
    pub Visit: [MenusVisit; 16],

    pub InputCalls: i32,
    pub InputKeys: [i32; 8],
}

static mut RECORD: MenusRecord = MenusRecord {
    LogicPageSets: 0,
    LastLogicPage: 0,
    KeyboardClears: 0,
    TitleCalls: 0,
    TitleName: [0; 32],
    BlitCalls: 0,
    BoxCalls: 0,
    Box: [0; 4],
    CaptionCalls: 0,
    Caption: [0; 4],
    FancyCalls: 0,
    Fancy: [MenusFancy {
        kind: 0,
        id: 0,
        text: [0; 32],
        version: 0,
        x: 0,
        y: 0,
        fore: 0,
        back: 0,
        flags: 0,
    }; 8],
    HideMouse: 0,
    ShowMouse: 0,
    CallBacks: 0,
    DdeQueries: 0,
    DdeResult: 0,
    MapRedraws: 0,
    MapForced: 0,
    MouseStateQueries: 0,
    TurnCalls: 0,
    TurnID: [0; 16],
    TurnOn: [0; 16],
    FlagRedrawCalls: 0,
    FlagRedrawID: [0; 32],
    AddTailCalls: 0,
    AddTail: [MenusAddTail {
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
    Visit: [MenusVisit {
        kind: 0,
        id: 0,
        x: 0,
        y: 0,
        w: 0,
        h: 0,
        redrew: 0,
        repaint: 0,
    }; 16],
    InputCalls: 0,
    InputKeys: [0; 8],
};

static mut INPUT_QUEUE: [i32; 16] = [0; 16];
static mut INPUT_HEAD: usize = 0;
static mut INPUT_TAIL: usize = 0;

static mut CONFIG_EXPANSIONS: i32 = 0;
static mut CONFIG_DDE_START: i32 = 0;
static mut CONFIG_MOUSE_STATE: i32 = 0;
static mut CONFIG_RUNNING_AS_DLL: i32 = 0;
static mut CONFIG_SCREEN_WIDTH: i32 = 320;
static mut CONFIG_VERSION: i32 = 0;
static mut CONFIG_VERSION_TEXT: *const c_char = b"V\0".as_ptr().cast();

static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {
    Width: 320,
    Height: 200,
};
static mut HID_PAGE: GraphicViewPortClass = GraphicViewPortClass {
    Width: 320,
    Height: 200,
};
static mut ALL_SURFACES: SurfaceMonitorClass = SurfaceMonitorClass {
    SurfacesRestored: 0,
};
static mut PALETTE: i32 = 0;
static mut RUNNING_AS_DLL: i32 = 0;
static mut SCREEN_WIDTH: i32 = 320;
static mut VERSION_TEXT: *const c_char = b"V\0".as_ptr().cast();

// ---------------------------------------------------------------------------
// The closure the generated code calls.
// ---------------------------------------------------------------------------

pub fn seen_buff() -> *mut GraphicViewPortClass {
    &raw mut SEEN_BUFF
}

pub fn hid_page() -> *mut GraphicViewPortClass {
    &raw mut HID_PAGE
}

pub fn palette() -> *mut i32 {
    &raw mut PALETTE
}

pub fn all_surfaces() -> *mut SurfaceMonitorClass {
    &raw mut ALL_SURFACES
}

pub fn running_as_dll() -> *mut i32 {
    &raw mut RUNNING_AS_DLL
}

pub fn screen_width() -> *mut i32 {
    &raw mut SCREEN_WIDTH
}

pub fn version_text() -> *mut *const c_char {
    &raw mut VERSION_TEXT
}

pub unsafe fn expansion_present() -> i32 {
    CONFIG_EXPANSIONS
}

pub unsafe fn rec_dde_query() -> i32 {
    RECORD.DdeQueries += 1;
    RECORD.DdeResult = CONFIG_DDE_START;
    CONFIG_DDE_START
}

pub unsafe fn rec_keyboard_clear() {
    RECORD.KeyboardClears += 1;
}

pub unsafe fn rec_get_mouse_state() -> i32 {
    RECORD.MouseStateQueries += 1;
    CONFIG_MOUSE_STATE
}

pub unsafe fn rec_show_mouse() {
    RECORD.ShowMouse += 1;
    if CONFIG_MOUSE_STATE > 0 {
        CONFIG_MOUSE_STATE -= 1;
    }
}

pub unsafe fn rec_hide_mouse() {
    RECORD.HideMouse += 1;
}

pub unsafe fn rec_call_back() {
    RECORD.CallBacks += 1;
}

pub unsafe fn rec_set_logic_page(page: &mut GraphicViewPortClass) {
    RECORD.LogicPageSets += 1;
    RECORD.LastLogicPage = if (page as *mut GraphicViewPortClass) == (&raw mut HID_PAGE) {
        0
    } else {
        1
    };
}

unsafe fn copy_c_string(dest: &mut [c_char], source: *const c_char) {
    let mut i = 0;
    if !source.is_null() {
        while i + 1 < dest.len() {
            let byte = *source.add(i);
            dest[i] = byte;
            if byte == 0 {
                return;
            }
            i += 1;
        }
    }
    if !dest.is_empty() {
        dest[dest.len() - 1] = 0;
    }
}

pub unsafe fn rec_load_title_screen(
    name: *const c_char,
    page: *mut GraphicViewPortClass,
    palette: *mut i32,
) {
    RECORD.TitleCalls += 1;
    copy_c_string(&mut *std::ptr::addr_of_mut!(RECORD.TitleName), name);
    let _ = (page, palette);
}

pub unsafe fn rec_blit_hid_page() {
    RECORD.BlitCalls += 1;
}

pub unsafe fn rec_dialog_box(x: i32, y: i32, w: i32, h: i32) {
    if RECORD.BoxCalls == 0 {
        RECORD.Box = [x, y, w, h];
    }
    RECORD.BoxCalls += 1;
}

pub unsafe fn rec_draw_caption(id: i32, x: i32, y: i32, w: i32) {
    if RECORD.CaptionCalls == 0 {
        RECORD.Caption = [id, x, y, w];
    }
    RECORD.CaptionCalls += 1;
}

pub unsafe fn rec_fancy_text_id(text: i32, x: i32, y: i32, fore: u32, back: u32, flags: i32) {
    let index = RECORD.FancyCalls as usize;
    if index < 8 {
        RECORD.Fancy[index] = MenusFancy {
            kind: 0,
            id: text,
            text: [0; 32],
            version: 0,
            x,
            y,
            fore: fore as i32,
            back: back as i32,
            flags,
        };
    }
    RECORD.FancyCalls += 1;
}

pub unsafe fn rec_fancy_text_format(
    format: *const c_char,
    x: i32,
    y: i32,
    fore: u32,
    back: u32,
    flags: i32,
    version: i32,
    text: *const c_char,
) {
    let index = RECORD.FancyCalls as usize;
    if index < 8 {
        let mut entry = MenusFancy {
            kind: 1,
            id: 0,
            text: [0; 32],
            version,
            x,
            y,
            fore: fore as i32,
            back: back as i32,
            flags,
        };
        copy_c_string(&mut entry.text, format);
        let _ = text;
        RECORD.Fancy[index] = entry;
    }
    RECORD.FancyCalls += 1;
}

pub unsafe fn rec_version_number() -> i32 {
    CONFIG_VERSION
}

pub unsafe fn text_string(text: i32) -> *const c_char {
    match text {
        TXT_START_NEW_GAME => b"Start New Game\0".as_ptr().cast(),
        TXT_INTRO => b"Intro\0".as_ptr().cast(),
        TXT_LOAD_MISSION => b"Load Mission\0".as_ptr().cast(),
        TXT_EXIT_GAME => b"Exit Game\0".as_ptr().cast(),
        TXT_MULTIPLAYER_GAME => b"Multiplayer Game\0".as_ptr().cast(),
        TXT_NEW_MISSIONS => b"New Missions\0".as_ptr().cast(),
        TXT_INTERNET => b"Internet Game\0".as_ptr().cast(),
        TXT_BONUS_MISSIONS => b"Bonus Missions\0".as_ptr().cast(),
        _ => b"#\0".as_ptr().cast(),
    }
}

pub unsafe fn string_pixel_width(text: *const c_char) -> i32 {
    if text.is_null() {
        return 0;
    }
    6 * libcshim::cnc_strlen(text) as i32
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
        RECORD.AddTail[index] = MenusAddTail {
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
        RECORD.Visit[index] = MenusVisit {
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

pub unsafe fn rec_turn(id: i32, on: i32) {
    let index = RECORD.TurnCalls as usize;
    if index < 16 {
        RECORD.TurnID[index] = id;
        RECORD.TurnOn[index] = on;
    }
    RECORD.TurnCalls += 1;
}

pub unsafe fn rec_flag_redraw(id: i32) {
    let index = RECORD.FlagRedrawCalls as usize;
    if index < 32 {
        RECORD.FlagRedrawID[index] = id;
    }
    RECORD.FlagRedrawCalls += 1;
}

pub unsafe fn rec_input(key: i32) {
    let index = RECORD.InputCalls as usize;
    if index < 8 {
        RECORD.InputKeys[index] = key;
    }
    RECORD.InputCalls += 1;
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

// ---------------------------------------------------------------------------
// The typed surface and the C ABI.
// ---------------------------------------------------------------------------

/// Run the shipped `Main_Menu`. `timeout` is shipped-but-unused: the timeout
/// check is inside `#if (0)` (`MENUS.CPP:742-747`).
pub fn main_menu(timeout: u64) -> i32 {
    unsafe { Main_Menu_21(timeout as u32) }
}

#[no_mangle]
pub extern "C" fn cnc_menus_td_run(timeout: u64) -> i32 {
    main_menu(timeout)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_menus_td_record() -> *const MenusRecord {
    &raw const RECORD
}

#[no_mangle]
pub unsafe extern "C" fn cnc_menus_td_record_reset() {
    RECORD = std::mem::zeroed();
    INPUT_HEAD = 0;
    INPUT_TAIL = 0;
    ALL_SURFACES.SurfacesRestored = 0;
    CONFIG_EXPANSIONS = 0;
    CONFIG_DDE_START = 0;
    CONFIG_MOUSE_STATE = 0;
    CONFIG_RUNNING_AS_DLL = 0;
    CONFIG_SCREEN_WIDTH = 320;
    CONFIG_VERSION = 0;
    CONFIG_VERSION_TEXT = b"V\0".as_ptr().cast();
    RUNNING_AS_DLL = 0;
    SCREEN_WIDTH = 320;
    VERSION_TEXT = b"V\0".as_ptr().cast();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_menus_td_push_input(key: i32) {
    INPUT_QUEUE[INPUT_TAIL % 16] = key;
    INPUT_TAIL += 1;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_menus_td_configure(
    expansions: i32,
    dde: i32,
    mouse_state: i32,
    running_as_dll: i32,
    screen_width: i32,
    version: i32,
    version_text: *const c_char,
) {
    CONFIG_EXPANSIONS = expansions;
    CONFIG_DDE_START = dde;
    CONFIG_MOUSE_STATE = mouse_state;
    CONFIG_RUNNING_AS_DLL = running_as_dll;
    RUNNING_AS_DLL = running_as_dll;
    CONFIG_SCREEN_WIDTH = screen_width;
    SCREEN_WIDTH = screen_width;
    CONFIG_VERSION = version;
    CONFIG_VERSION_TEXT = version_text;
    VERSION_TEXT = version_text;
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(BUTTON_START - BUTTON_EXPAND, 1);
    assert_eq!(D_DIALOG_X + D_DIALOG_W / 2, 322);
}

//! `SoundControlsClass` / `MusicListClass` — `TIBERIANDAWN/SOUNDDLG.CPP`,
//! translated.
//!
//! The dialog is the sound-controls box (music and effects volume, shuffle,
//! repeat, play/stop and a theme list) plus the list entry renderer. The unit
//! is 205 own live lines: `SoundControlsClass::Init` (the factor-scaled
//! geometry), `SoundControlsClass::Process` (the gadget list, the theme list,
//! the redraw pass and the input switch) and `MusicListClass::Draw_Entry`.
//!
//! **The closure is de-virtualised in `cpp/extracted/sounddlg_td/`.** The
//! gadget hierarchy (`GadgetClass`/`ControlClass`/`ToggleClass`/
//! `TextButtonClass`/`ShapeButtonClass`/`GaugeClass`/`SliderClass`/
//! `ListClass`) is supplied with its shipped constructors and state
//! arithmetic; `MusicListClass` is the unit's own subclass. cpp2rust emits no
//! base fields or base-constructor calls for that shape, so
//! `tools/patch_sounddlg_td_output.py` flattens each base prefix in shipped
//! order and restores the initialisers. The dialog's input loop is replaced by
//! a scripted key source.
//!
//! **Shipped values, read off the Tiberian Dawn headers:**
//!
//! * `SoundControlsClass`'s private widths: `OPTION_WIDTH` 292,
//!   `OPTION_HEIGHT` 146 and the factor-scaled offsets (`SOUNDDLG.H:37-93`);
//! * button ids `BUTTON_STOP` 605 through `BUTTON_LISTBOX` 612
//!   (`SOUNDDLG.H:86-93`);
//! * `TXT_SOUND_CONTROLS` 60, `TXT_OPTIONS_MENU` 182, `TXT_SHUFFLE` 185,
//!   `TXT_REPEAT` 186, `TXT_MUSIC_VOLUME` 187, `TXT_SOUND_VOLUME` 188,
//!   `TXT_ON` 189, `TXT_OFF` 190 (`CONQUER.H`);
//! * `TPF_6PT_GRAD` 6 | `TPF_NOSHADOW` 16; `CC_GREEN` 3, `TBLACK` 0,
//!   `CC_GREEN_SHADOW` 140, `BLUE` 11, `WHITE` 15 (`DEFINES.H`/`WWSTD.H`);
//! * `KN_ESC` 0x101B, `KN_SPACE` 32, `KN_BUTTON` 0x8000
//!   (`WIN32LIB/KEYBOARD.H`);
//! * `ThemeType` is one byte: `THEME_NONE` -1, `THEME_FIRST` 0,
//!   `THEME_COUNT` 37 (`DEFINES.H:349-393`).
//!
//! The theme catalogue, the shape frames and the font metrics are closure
//! inputs, deterministic and recorded, exactly as the differential harness's
//! fixed shims are. The dialog's own arithmetic — the geometry, the gadget
//! list, the theme formatting, the tab stops and the switch — stays verbatim.
//!
//! The shipped item buffer is pinned to 100 bytes: `sizeof(100)` is the 4-byte
//! `int` size and under-allocates the `sprintf` result; the extraction fixes
//! the intended size and both sides use it. The record layout is repeated
//! verbatim in `cpp/extracted/sounddlg_td/sounddlgstub.cpp` and
//! `cpp/harness/sounddlg_td_diff.cpp`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, c_void, CStr};
use std::ptr::null_mut;

mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// Closure state. The types come from the translation; the values are the
// shipped defaults or the deterministic closure shims.
// ---------------------------------------------------------------------------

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
    Brightness: 0,
    Volume: 96,
    ScoreVolume: 96,
    Contrast: 0,
    Color: 0,
    Tint: 0,
    AutoScroll: 0,
    IsScoreRepeat: 0,
    IsScoreShuffle: 0,
    IsDeathAnnounce: 0,
    IsFreeScroll: 0,
};

pub static mut THEME: ThemeClass = ThemeClass {
    Score: 3,
    Pending: -1,
};

pub static mut GAME_TO_PLAY: i32 = 0;
pub static mut LOGIC_PAGE: *mut GraphicViewPortClass = null_mut();
pub static mut FONT_HEIGHT: i32 = 8;
pub static mut FONT_Y_SPACING: i32 = 2;
pub static mut TABS: [i32; 3] = [0; 3];

pub unsafe fn seen_buff() -> *mut GraphicViewPortClass {
    std::ptr::addr_of_mut!(SEEN_BUFF)
}

pub unsafe fn logic_page() -> *mut GraphicViewPortClass {
    LOGIC_PAGE
}

/// The shipped `static int _tabs[]` initialised from the run-time `factor`.
pub unsafe fn set_tabs(factor: i32) -> *const i32 {
    let tabs = &raw mut TABS;
    (*tabs)[0] = 55 * factor;
    (*tabs)[1] = 72 * factor;
    (*tabs)[2] = 90 * factor;
    std::ptr::addr_of!(TABS) as *const i32
}

pub unsafe fn tabs_ptr() -> *const i32 {
    std::ptr::addr_of!(TABS) as *const i32
}

// ---------------------------------------------------------------------------
// The differential record. Layout repeated verbatim in `sounddlgstub.cpp`
// and `cpp/harness/sounddlg_td_diff.cpp`.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_SoundDlg_AddTail {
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
#[derive(Copy, Clone)]
pub struct CNC_SoundDlg_Visit {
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
#[derive(Copy, Clone)]
pub struct CNC_SoundDlg_Print {
    pub text: i32,
    pub x: i32,
    pub y: i32,
    pub fore: i32,
    pub back: i32,
    pub flag: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_SoundDlg_Option {
    pub op: i32,
    pub value: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_SoundDlg_ThemeCall {
    pub op: i32,
    pub value: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_SoundDlg_Item {
    pub index: i32,
    pub text: [u8; 96],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_SoundDlg_Clip {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub fore: u32,
    pub back: u32,
    pub flag: u32,
    pub text: [u8; 96],
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_SoundDlg_Fill {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub color: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_SoundDlg_Record {
    pub ScreenWidth: i32,
    pub ScreenHeight: i32,
    pub InitCalls: i32,
    pub InitFactor: i32,

    pub LogicPageSets: i32,
    pub CallBacks: i32,
    pub MainLoops: i32,
    pub HideMouse: i32,
    pub ShowMouse: i32,

    pub DialogBoxCalls: i32,
    pub DialogBox: [i32; 4],

    pub CaptionCalls: i32,
    pub Caption: [i32; 4],

    pub FancyCalls: i32,
    pub Fancy: [CNC_SoundDlg_Print; 8],

    pub AddTailCalls: i32,
    pub AddTail: [CNC_SoundDlg_AddTail; 16],

    pub DrawAllCalls: i32,
    pub DrawAllForced: [i32; 4],
    pub DrawAllVisits: [i32; 4],

    pub VisitCalls: i32,
    pub Visit: [CNC_SoundDlg_Visit; 32],

    pub InputCalls: i32,
    pub InputKeys: [i32; 16],

    pub OptionsCalls: i32,
    pub Options: [CNC_SoundDlg_Option; 8],

    pub ThemeCalls: i32,
    pub Theme: [CNC_SoundDlg_ThemeCall; 8],

    pub ItemCalls: i32,
    pub Items: [CNC_SoundDlg_Item; 40],

    pub TabsCalls: i32,
    pub TabCount: i32,
    pub Tabs: [i32; 3],

    pub SelectedCalls: i32,
    pub Selected: [i32; 4],

    pub FreedItems: i32,

    pub ClipCalls: i32,
    pub Clip: [CNC_SoundDlg_Clip; 8],

    pub FillCalls: i32,
    pub Fill: [CNC_SoundDlg_Fill; 8],
}

impl CNC_SoundDlg_Item {
    const fn empty() -> Self {
        CNC_SoundDlg_Item {
            index: 0,
            text: [0; 96],
        }
    }
}

impl CNC_SoundDlg_Clip {
    const fn empty() -> Self {
        CNC_SoundDlg_Clip {
            x: 0,
            y: 0,
            width: 0,
            fore: 0,
            back: 0,
            flag: 0,
            text: [0; 96],
        }
    }
}

impl CNC_SoundDlg_AddTail {
    const fn empty() -> Self {
        CNC_SoundDlg_AddTail {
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
        }
    }
}

impl CNC_SoundDlg_Visit {
    const fn empty() -> Self {
        CNC_SoundDlg_Visit {
            kind: 0,
            id: 0,
            x: 0,
            y: 0,
            w: 0,
            h: 0,
            redrew: 0,
            repaint: 0,
        }
    }
}

impl CNC_SoundDlg_Print {
    const fn empty() -> Self {
        CNC_SoundDlg_Print {
            text: 0,
            x: 0,
            y: 0,
            fore: 0,
            back: 0,
            flag: 0,
        }
    }
}

impl CNC_SoundDlg_Option {
    const fn empty() -> Self {
        CNC_SoundDlg_Option { op: 0, value: 0 }
    }
}

impl CNC_SoundDlg_ThemeCall {
    const fn empty() -> Self {
        CNC_SoundDlg_ThemeCall { op: 0, value: 0 }
    }
}

impl CNC_SoundDlg_Fill {
    const fn empty() -> Self {
        CNC_SoundDlg_Fill {
            x1: 0,
            y1: 0,
            x2: 0,
            y2: 0,
            color: 0,
        }
    }
}

static mut RECORD: CNC_SoundDlg_Record = CNC_SoundDlg_Record {
    ScreenWidth: 0,
    ScreenHeight: 0,
    InitCalls: 0,
    InitFactor: 0,
    LogicPageSets: 0,
    CallBacks: 0,
    MainLoops: 0,
    HideMouse: 0,
    ShowMouse: 0,
    DialogBoxCalls: 0,
    DialogBox: [0; 4],
    CaptionCalls: 0,
    Caption: [0; 4],
    FancyCalls: 0,
    Fancy: [CNC_SoundDlg_Print::empty(); 8],
    AddTailCalls: 0,
    AddTail: [CNC_SoundDlg_AddTail::empty(); 16],
    DrawAllCalls: 0,
    DrawAllForced: [0; 4],
    DrawAllVisits: [0; 4],
    VisitCalls: 0,
    Visit: [CNC_SoundDlg_Visit::empty(); 32],
    InputCalls: 0,
    InputKeys: [0; 16],
    OptionsCalls: 0,
    Options: [CNC_SoundDlg_Option::empty(); 8],
    ThemeCalls: 0,
    Theme: [CNC_SoundDlg_ThemeCall::empty(); 8],
    ItemCalls: 0,
    Items: [CNC_SoundDlg_Item::empty(); 40],
    TabsCalls: 0,
    TabCount: 0,
    Tabs: [0; 3],
    SelectedCalls: 0,
    Selected: [0; 4],
    FreedItems: 0,
    ClipCalls: 0,
    Clip: [CNC_SoundDlg_Clip::empty(); 8],
    FillCalls: 0,
    Fill: [CNC_SoundDlg_Fill::empty(); 8],
};

static mut INPUT_QUEUE: [i32; 16] = [0; 16];
static mut INPUT_HEAD: usize = 0;
static mut INPUT_TAIL: usize = 0;

unsafe fn record() -> &'static mut CNC_SoundDlg_Record {
    &mut *std::ptr::addr_of_mut!(RECORD)
}

// ---------------------------------------------------------------------------
// The closure the generated code calls.
// ---------------------------------------------------------------------------

pub unsafe fn rec_fill_rect(x1: i32, y1: i32, x2: i32, y2: i32, color: i32) {
    let rec = record();
    if rec.FillCalls < 8 {
        rec.Fill[rec.FillCalls as usize] = CNC_SoundDlg_Fill {
            x1,
            y1,
            x2,
            y2,
            color,
        };
    }
    rec.FillCalls += 1;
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
    let rec = record();
    if rec.AddTailCalls < 16 {
        rec.AddTail[rec.AddTailCalls as usize] = CNC_SoundDlg_AddTail {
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
    rec.AddTailCalls += 1;
}

pub unsafe fn rec_draw_all(forced: i32) {
    let rec = record();
    if rec.DrawAllCalls < 4 {
        rec.DrawAllForced[rec.DrawAllCalls as usize] = if forced != 0 { 1 } else { 0 };
        rec.DrawAllVisits[rec.DrawAllCalls as usize] = 0;
    }
    rec.DrawAllCalls += 1;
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
    let rec = record();
    if rec.VisitCalls < 32 {
        rec.Visit[rec.VisitCalls as usize] = CNC_SoundDlg_Visit {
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
    if rec.DrawAllCalls > 0 && rec.DrawAllCalls <= 4 {
        rec.DrawAllVisits[(rec.DrawAllCalls - 1) as usize] += 1;
    }
    rec.VisitCalls += 1;
}

pub unsafe fn next_input() -> i32 {
    if INPUT_HEAD == INPUT_TAIL {
        return 0;
    }
    let key = INPUT_QUEUE[INPUT_HEAD % 16];
    INPUT_HEAD += 1;
    if key == 0x5EED {
        ALL_SURFACES.SurfacesRestored = 1;
        return 0x1234;
    }
    key
}

pub unsafe fn rec_input(key: i32) {
    let rec = record();
    if rec.InputCalls < 16 {
        rec.InputKeys[rec.InputCalls as usize] = key;
    }
    rec.InputCalls += 1;
}

pub unsafe fn rec_options(op: i32, value: i32) {
    let rec = record();
    if rec.OptionsCalls < 8 {
        rec.Options[rec.OptionsCalls as usize] = CNC_SoundDlg_Option { op, value };
    }
    rec.OptionsCalls += 1;
}

pub unsafe fn rec_theme(op: i32, value: i32) {
    let rec = record();
    if rec.ThemeCalls < 8 {
        rec.Theme[rec.ThemeCalls as usize] = CNC_SoundDlg_ThemeCall { op, value };
    }
    rec.ThemeCalls += 1;
}

pub unsafe fn rec_set_tabs(count: i32, tabs: *const i32) {
    let rec = record();
    rec.TabsCalls += 1;
    rec.TabCount = count;
    for index in 0..3 {
        rec.Tabs[index] =
            if index < count as usize && !tabs.is_null() { *tabs.add(index) } else { 0 };
    }
}

pub unsafe fn rec_set_selected(index: i32) {
    let rec = record();
    if rec.SelectedCalls < 4 {
        rec.Selected[rec.SelectedCalls as usize] = index;
    }
    rec.SelectedCalls += 1;
}

pub unsafe fn rec_item(index: i32, text: *const c_char) {
    let rec = record();
    if rec.ItemCalls < 40 {
        let mut entry = CNC_SoundDlg_Item {
            index,
            text: [0; 96],
        };
        if !text.is_null() {
            let bytes = CStr::from_ptr(text).to_bytes();
            let n = bytes.len().min(95);
            entry.text[..n].copy_from_slice(&bytes[..n]);
        }
        rec.Items[rec.ItemCalls as usize] = entry;
    }
    rec.ItemCalls += 1;
}

pub unsafe fn rec_freed(_count: i32) {
    record().FreedItems += 1;
}

pub unsafe fn rec_fancy(
    text: i32,
    x: u32,
    y: u32,
    fore: u32,
    back: u32,
    flag: u16,
    _args: Box<[u8]>,
) {
    let rec = record();
    if rec.FancyCalls < 8 {
        rec.Fancy[rec.FancyCalls as usize] = CNC_SoundDlg_Print {
            text,
            x: x as i32,
            y: y as i32,
            fore: fore as i32,
            back: back as i32,
            flag: flag as i32,
        };
    }
    rec.FancyCalls += 1;
}

pub unsafe fn rec_clip(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: u32,
    back: u32,
    flag: u16,
    width: u32,
    _tabs: *const i32,
) {
    let rec = record();
    if rec.ClipCalls < 8 {
        let mut entry = CNC_SoundDlg_Clip {
            x: x as i32,
            y: y as i32,
            width: width as i32,
            fore,
            back,
            flag: flag as u32,
            text: [0; 96],
        };
        if !text.is_null() {
            let bytes = CStr::from_ptr(text).to_bytes();
            let n = bytes.len().min(95);
            entry.text[..n].copy_from_slice(&bytes[..n]);
        }
        rec.Clip[rec.ClipCalls as usize] = entry;
    }
    rec.ClipCalls += 1;
}

pub unsafe fn rec_dialog_box(x: i32, y: i32, w: i32, h: i32) {
    let rec = record();
    if rec.DialogBoxCalls == 0 {
        rec.DialogBox = [x, y, w, h];
    }
    rec.DialogBoxCalls += 1;
}

pub unsafe fn rec_caption(text: i32, x: i32, y: i32, w: i32) {
    let rec = record();
    if rec.CaptionCalls == 0 {
        rec.Caption = [text, x, y, w];
    }
    rec.CaptionCalls += 1;
}

pub unsafe fn rec_hide_mouse() {
    record().HideMouse += 1;
}

pub unsafe fn rec_show_mouse() {
    record().ShowMouse += 1;
}

pub unsafe fn rec_call_back() {
    record().CallBacks += 1;
}

pub unsafe fn main_loop() -> bool {
    record().MainLoops += 1;
    false
}

pub unsafe fn set_logic_page(page: *mut GraphicViewPortClass) -> *mut GraphicViewPortClass {
    LOGIC_PAGE = page;
    record().LogicPageSets += 1;
    page
}

pub unsafe fn string_pixel_width(text: *const c_char) -> i32 {
    if text.is_null() {
        return 0;
    }
    (6 * CStr::from_ptr(text).to_bytes().len()) as i32
}

pub unsafe fn text_string(text: i32) -> *const c_char {
    match text {
        182 => c"Options Menu".as_ptr(),
        189 => c"On".as_ptr(),
        190 => c"Off".as_ptr(),
        _ => c"#".as_ptr(),
    }
}

pub unsafe fn build_frame_width(_shape: *const c_void) -> i32 {
    20
}

pub unsafe fn build_frame_height(_shape: *const c_void) -> i32 {
    20
}

pub unsafe fn mixfile_retrieve(_filename: *const c_char) -> *const c_void {
    1 as *const c_void
}

// ---------------------------------------------------------------------------
// The shipped item operations on a `MusicListClass`.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_music_create(
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> *mut MusicListClass {
    let mut music: Box<MusicListClass> = Box::new(std::mem::zeroed());
    MusicListClass::construct(&raw mut *music, 0, x, y, w, h);
    Box::into_raw(music)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_music_destroy(music: *mut MusicListClass) {
    if !music.is_null() {
        drop(Box::from_raw(music));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_music_add(
    music: *mut MusicListClass,
    text: *const c_char,
) {
    if !music.is_null() {
        ListClass::Add_Item(music.cast::<ListClass>(), text);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_music_set_text_flags(
    music: *mut MusicListClass,
    flags: u16,
) {
    if !music.is_null() {
        (*music).TextFlags = flags;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_music_set_line_height(
    music: *mut MusicListClass,
    line_height: i32,
) {
    if !music.is_null() {
        (*music).LineHeight = line_height;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_music_set_tabs(
    music: *mut MusicListClass,
    a: i32,
    b: i32,
    c: i32,
) {
    if !music.is_null() {
        TABS[0] = a;
        TABS[1] = b;
        TABS[2] = c;
        ListClass::Set_Tabs(music.cast::<ListClass>(), tabs_ptr());
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_music_draw_entry(
    music: *mut MusicListClass,
    index: i32,
    x: i32,
    y: i32,
    width: i32,
    selected: i32,
) {
    if !music.is_null() {
        (*music).Draw_Entry(index, x, y, width, selected);
    }
}

// ---------------------------------------------------------------------------
// The dialog ABI.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_create() -> *mut SoundControlsClass {
    Box::into_raw(Box::new(std::mem::zeroed()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_destroy(dialog: *mut SoundControlsClass) {
    if !dialog.is_null() {
        drop(Box::from_raw(dialog));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_init(dialog: *mut SoundControlsClass) -> i32 {
    if dialog.is_null() {
        return 0;
    }
    SoundControlsClass::Init(dialog)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_process(dialog: *mut SoundControlsClass) {
    if !dialog.is_null() {
        SoundControlsClass::Process(dialog);
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_layout(
    dialog: *const SoundControlsClass,
    index: i32,
) -> i32 {
    if dialog.is_null() {
        return 0;
    }
    let d = &*dialog;
    match index {
        0 => d.Option_Width,
        1 => d.Option_Height,
        2 => d.Option_X,
        3 => d.Option_Y,
        4 => d.Listbox_X,
        5 => d.Listbox_Y,
        6 => d.Listbox_W,
        7 => d.Listbox_H,
        8 => d.Button_Width,
        9 => d.Button_X,
        10 => d.Button_Y,
        11 => d.Stop_X,
        12 => d.Stop_Y,
        13 => d.Play_X,
        14 => d.Play_Y,
        15 => d.OnOff_Width,
        16 => d.Shuffle_X,
        17 => d.Shuffle_Y,
        18 => d.Repeat_X,
        19 => d.Repeat_Y,
        20 => d.MSlider_X,
        21 => d.MSlider_Y,
        22 => d.MSlider_W,
        23 => d.MSlider_Height,
        24 => d.FXSlider_X,
        25 => d.FXSlider_Y,
        26 => d.FXSlider_W,
        27 => d.FXSlider_Height,
        _ => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_record_reset() {
    std::ptr::write_bytes(std::ptr::addr_of_mut!(RECORD), 0, 1);
    INPUT_HEAD = 0;
    INPUT_TAIL = 0;

    SEEN_BUFF.Width = 320;
    SEEN_BUFF.Height = 200;
    LOGIC_PAGE = null_mut();
    ALL_SURFACES.SurfacesRestored = 0;
    GAME_TO_PLAY = 0;
    FONT_HEIGHT = 8;
    FONT_Y_SPACING = 2;

    OPTIONS = OptionsClass {
        GameSpeed: 0,
        ScrollRate: 0,
        Brightness: 0,
        Volume: 96,
        ScoreVolume: 96,
        Contrast: 0,
        Color: 0,
        Tint: 0,
        AutoScroll: 0,
        IsScoreRepeat: 0,
        IsScoreShuffle: 0,
        IsDeathAnnounce: 0,
        IsFreeScroll: 0,
    };
    THEME = ThemeClass {
        Score: 3,
        Pending: -1,
    };

    let rec = record();
    rec.ScreenWidth = SEEN_BUFF.Width;
    rec.ScreenHeight = SEEN_BUFF.Height;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_set_screen(width: i32, height: i32) {
    SEEN_BUFF.Width = width;
    SEEN_BUFF.Height = height;
    let rec = record();
    rec.ScreenWidth = width;
    rec.ScreenHeight = height;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_set_options(
    score_volume: i32,
    volume: i32,
    shuffle: i32,
    repeat: i32,
) {
    OPTIONS.ScoreVolume = score_volume as u8;
    OPTIONS.Volume = volume as u8;
    OPTIONS.IsScoreShuffle = shuffle as u32;
    OPTIONS.IsScoreRepeat = repeat as u32;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_push_input(key: i32) {
    INPUT_QUEUE[INPUT_TAIL % 16] = key;
    INPUT_TAIL += 1;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_set_logic_page() {
    set_logic_page(seen_buff());
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_record() -> *const CNC_SoundDlg_Record {
    std::ptr::addr_of!(RECORD)
}

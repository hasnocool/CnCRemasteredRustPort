//! `SoundControlsClass` / `MusicListClass` — `TIBERIANDAWN/SOUNDDLG.CPP`,
//! translated.
//!
//! The dialog is the Tiberian Dawn sound-controls box (music and effects
//! volume, shuffle, repeat, play/stop and a theme list) plus the list entry
//! renderer. The unit is 205 own live lines: `SoundControlsClass::Init` (the
//! factor-scaled geometry), `SoundControlsClass::Process` (the eleven-gadget
//! list, the theme loop, the redraw pass, the input switch, the save/cleanup
//! epilogue) and the local `MusicListClass`'s `Draw_Entry` override.
//!
//! **The closure is de-virtualised in `cpp/extracted/sounddlg_td/`.** The
//! gadget hierarchy (`GadgetClass`/`ControlClass`/`ToggleClass`/
//! `TextButtonClass`/`ShapeButtonClass`/`GaugeClass`/`SliderClass`/
//! `ListClass`) is supplied with its shipped constructors and state
//! arithmetic; `MusicListClass` is the unit's own subclass, declared in
//! `sounddlgstub.h` so the differential harness can dispatch `Draw_Entry`.
//! cpp2rust emits no base fields or base-constructor calls for that shape, so
//! `tools/patch_sounddlg_td_output.py` flattens each base prefix in shipped
//! order and restores the initialisers. The dialog's input loop is replaced
//! by a scripted key source (`CNC_Sounddlg_Push_Input`).
//!
//! **Shipped values, read off the Tiberian Dawn headers:**
//!
//! * `SoundControlsClass`'s private widths: `OPTION_WIDTH` 292,
//!   `OPTION_HEIGHT` 146 and the factor-scaled offsets (`SOUNDDLG.H:37-93`);
//! * button ids `BUTTON_STOP` 605 through `BUTTON_LISTBOX` 612
//!   (`SOUNDDLG.H:86-93`);
//! * `TXT_SOUND_CONTROLS` 60, `TXT_OPTIONS_MENU` 182, `TXT_SHUFFLE` 185,
//!   `TXT_REPEAT` 186, `TXT_MUSIC_VOLUME` 187, `TXT_SOUND_VOLUME` 188,
//!   `TXT_ON` 189, `TXT_OFF` 190 (`CONQUER.H:198-206`);
//! * `TPF_6PT_GRAD` 6 | `TPF_NOSHADOW` 16 | `TPF_RIGHT` 0x200;
//!   `TPF_MEDIUM_COLOR` 0x1000, `TPF_BRIGHT_COLOR` 0x2000,
//!   `TPF_USE_GRAD_PAL` 0x4000 (`DEFINES.H:1894-1915`); `CC_GREEN` 3,
//!   `TBLACK` 0, `CC_GREEN_SHADOW` 140, `BLUE` 11, `WHITE` 15
//!   (`DEFINES.H:2810,2813` / `WIN32LIB/WWSTD.H:203-220`);
//! * `KN_ESC` 0x101B, `KN_SPACE` 32, `KN_BUTTON` 0x8000
//!   (`WIN32LIB/KEYBOARD.H:42,394,486-504,586`);
//! * `ThemeType` is one byte: `THEME_NONE` -1, `THEME_FIRST` 0,
//!   `THEME_COUNT` 37 (`DEFINES.H:349-393`);
//! * `VOC_BLEEPY3` 118, the feedback bleep (`DEFINES.H:2181-2310`);
//! * the shipped item buffer is `sizeof(100)` — a 4-byte `int` allocation,
//!   under-sized for the `sprintf` result; both sides reproduce it.
//!
//! The theme catalogue, the shape fixtures and the font metrics are closure
//! inputs, deterministic and recorded, exactly as the differential harness's
//! fixed shims are. The dialog's own arithmetic — the geometry, the gadget
//! list, the theme formatting, the tab stops and the switch — stays verbatim.
//!
//! The record layout is repeated verbatim in
//! `cpp/extracted/sounddlg_td/sounddlgstub.cpp` and
//! `cpp/harness/sounddlg_td_diff.cpp`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, c_void};
use std::ptr::null_mut;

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

    impl MusicListClass {
        /// The unit's own renderer is private to the translated module; the
        /// parity tests drive it through this pass-through.
        pub unsafe fn draw_entry_public(
            &mut self,
            index: i32,
            x: i32,
            y: i32,
            width: i32,
            selected: i32,
        ) {
            self.Draw_Entry(index, x, y, width, selected)
        }

        /// `ListClass::Add_Item(char const *)` is the shipped public list
        /// member (`LIST.CPP:139`); the translation makes the overload
        /// private, so the tests add entries through this pass-through.
        pub unsafe fn add_item_public(&mut self, text: *const c_char) -> i32 {
            ListClass::Add_Item_3(&mut *(self as *mut MusicListClass as *mut ListClass), text)
        }
    }

    impl SoundControlsClass {
        /// `Init` resolves the shipped private geometry; the parity tests
        /// read it back in shipped field order (Option_*, Listbox_*,
        /// Button_*, Stop_*, Play_*, OnOff_*, Shuffle_*, Repeat_*,
        /// MSlider_*, FXSlider_*).
        pub fn geometry(&self) -> [i32; 28] {
            [
                self.Option_Width,
                self.Option_Height,
                self.Option_X,
                self.Option_Y,
                self.Listbox_X,
                self.Listbox_Y,
                self.Listbox_W,
                self.Listbox_H,
                self.Button_Width,
                self.Button_X,
                self.Button_Y,
                self.Stop_X,
                self.Stop_Y,
                self.Play_X,
                self.Play_Y,
                self.OnOff_Width,
                self.Shuffle_X,
                self.Shuffle_Y,
                self.Repeat_X,
                self.Repeat_Y,
                self.MSlider_X,
                self.MSlider_Y,
                self.MSlider_W,
                self.MSlider_Height,
                self.FXSlider_X,
                self.FXSlider_Y,
                self.FXSlider_W,
                self.FXSlider_Height,
            ]
        }
    }
}

pub use generated::*;

// ---------------------------------------------------------------------------
// Closure state. The types come from the translation; the values are the
// shipped defaults or the deterministic closure shims (mirrored one for one
// in `sounddlgstub.cpp`).
// ---------------------------------------------------------------------------

pub static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {
    Width: 320,
    Height: 200,
};

pub static mut ALL_SURFACES: SurfaceMonitorClass = SurfaceMonitorClass {
    SurfacesRestored: 0,
};

pub static mut OPTIONS: OptionsClass = OptionsClass {
    Volume: 96,
    ScoreVolume: 96,
    IsScoreRepeat: 0,
    IsScoreShuffle: 0,
};

pub static mut THEME: ThemeClass = ThemeClass { Score: 3 };

pub static mut GAME_TO_PLAY: i32 = 0;
pub static mut LOGIC_PAGE: *mut GraphicViewPortClass = null_mut();
pub static mut FONT_HEIGHT: i32 = 8;
pub static mut FONT_Y_SPACING: i32 = 2;

/// The shipped function-local `static int _tabs[]`
/// (`SOUNDDLG.CPP:265-269`): C++ initializes it once, on the first
/// `Process` execution, with that run's `factor`, and later runs reuse it.
pub static mut TABS: [i32; 3] = [0; 3];
pub static mut TABS_INITIALIZED: i32 = 0;

/// The dialog instance the entry point drives.
pub static mut SOUND_CONTROLS: SoundControlsClass = unsafe { std::mem::zeroed() };

// ---------------------------------------------------------------------------
// The differential record. Layout repeated verbatim in `sounddlgstub.cpp`
// (`CNC_Sounddlg_Record`) and `cpp/harness/sounddlg_td_diff.cpp`.
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_Sounddlg_AddTail {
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
pub struct CNC_Sounddlg_Visit {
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
pub struct CNC_Sounddlg_Fancy {
    pub text: i32,
    pub x: i32,
    pub y: i32,
    pub fore: i32,
    pub back: i32,
    pub flag: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_Sounddlg_Clip {
    pub hash: i32,
    pub x: i32,
    pub y: i32,
    pub fore: i32,
    pub back: i32,
    pub flag: i32,
    pub width: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_Sounddlg_Fill {
    pub sx: i32,
    pub sy: i32,
    pub dx: i32,
    pub dy: i32,
    pub color: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_Sounddlg_Slider {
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
#[derive(Copy, Clone)]
pub struct CNC_Sounddlg_AddItem {
    pub id: i32,
    pub count: i32,
    pub index: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_Sounddlg_Record {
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
    pub Fancy: [CNC_Sounddlg_Fancy; 16],

    pub ClipPrintCalls: i32,
    pub Clip: [CNC_Sounddlg_Clip; 16],

    pub FillRectCalls: i32,
    pub Fill: [CNC_Sounddlg_Fill; 16],

    pub InputCalls: i32,
    pub InputKeys: [i32; 16],

    pub AddTailCalls: i32,
    pub AddTail: [CNC_Sounddlg_AddTail; 12],

    pub DrawAllCalls: i32,
    pub DrawAllForced: [i32; 8],
    pub DrawAllVisits: [i32; 8],

    pub VisitCalls: i32,
    pub Visit: [CNC_Sounddlg_Visit; 16],

    pub TurnOnCalls: i32,
    pub TurnOnID: [i32; 8],

    pub TurnOffCalls: i32,
    pub TurnOffID: [i32; 8],

    pub SliderCalls: i32,
    pub Slider: [CNC_Sounddlg_Slider; 16],

    pub AddItemCalls: i32,
    pub AddItem: [CNC_Sounddlg_AddItem; 8],

    pub SetSelectedCalls: i32,
    pub SetSelectedIndex: [i32; 4],
    pub SetSelectedCount: [i32; 4],

    pub SetTabsCalls: i32,
    pub SetTabs: [[i32; 3]; 4],

    pub RemoveCalls: i32,
    pub RemoveCount: [i32; 4],

    pub ThemeQueueCalls: i32,
    pub ThemeQueueSong: [i32; 8],
    pub ThemeStopCalls: i32,

    pub ScoreVolCalls: i32,
    pub ScoreVolValue: [i32; 4],

    pub SoundVolCalls: i32,
    pub SoundVolValue: [i32; 4],
    pub SoundVolFeedback: [i32; 4],

    pub ShuffleSets: i32,
    pub RepeatSets: i32,

    pub SaveCalls: i32,

    pub RetrieveCalls: i32,
    pub RetrieveHired: [i32; 8],
    pub RetrieveHash: [i32; 8],

    pub HiresCalls: i32,
    pub HiresHash: [i32; 4],

    pub ShapeExtentsCalls: i32,
    pub ShapeW: [i32; 8],
    pub ShapeH: [i32; 8],

    pub SoundEffectCalls: i32,
    pub SoundEffectVoc: [i32; 4],
}

impl CNC_Sounddlg_Record {
    pub const fn zeroed() -> Self {
        // `Copy` arrays of primitives; the C++ side memsets the whole struct.
        unsafe { std::mem::zeroed() }
    }
}

pub static mut RECORD: CNC_Sounddlg_Record = CNC_Sounddlg_Record::zeroed();

static mut INPUT_QUEUE: [i32; 16] = [0; 16];
static mut INPUT_HEAD: usize = 0;
static mut INPUT_TAIL: usize = 0;
static mut MAIN_LOOP_RESULT: i32 = 0;

/// FNV-1a 32-bit, the same stable text identity the C++ recorders use.
pub fn text_hash(text: *const c_char) -> i32 {
    let mut hash: u32 = 2166136261;
    if !text.is_null() {
        let mut p = text;
        unsafe {
            while *p != 0 {
                hash ^= *p as u8 as u32;
                hash = hash.wrapping_mul(16777619);
                p = p.add(1);
            }
        }
    }
    hash as i32
}

// ---------------------------------------------------------------------------
// Text resource, font and shape fixtures (mirrored in `sounddlgstub.cpp`).
// ---------------------------------------------------------------------------

pub unsafe fn text_string(text: i32) -> *const c_char {
    let s: &'static [u8] = match text {
        60 => b"Sound Controls\0",
        182 => b"Options Menu\0",
        185 => b"Shuffle\0",
        186 => b"Repeat\0",
        187 => b"Music volume:\0",
        188 => b"Sound volume:\0",
        189 => b"On\0",
        190 => b"Off\0",
        _ => b"#\0",
    };
    s.as_ptr() as *const c_char
}

pub unsafe fn string_pixel_width(text: *const c_char) -> i32 {
    if text.is_null() {
        0
    } else {
        6 * libcshim::cnc_strlen(text) as i32
    }
}

/// The shape fixtures: the first two shorts are the extents
/// `Get_Build_Frame_Width`/`Height` read.
static SHAPE_BTN_UP: [u8; 16] = [9, 0, 7, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1];
static SHAPE_BTN_DN: [u8; 16] = [9, 0, 7, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2];
static SHAPE_BTN_STOP: [u8; 16] = [20, 0, 10, 0, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3];
static SHAPE_BTN_STOP_H: [u8; 16] = [40, 0, 20, 0, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4];
static SHAPE_BTN_PLAY: [u8; 16] = [22, 0, 11, 0, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5];
static SHAPE_BTN_PLAY_H: [u8; 16] = [44, 0, 22, 0, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6, 6];

pub unsafe fn shape_width(data: *const c_void) -> u16 {
    *(data as *const u16)
}

pub unsafe fn shape_height(data: *const c_void) -> u16 {
    *((data as *const u16).add(1))
}

pub unsafe fn mix_retrieve(filename: *const c_char) -> *const c_void {
    let mut shape: *const c_void = std::ptr::null();
    let name = std::ffi::CStr::from_ptr(filename).to_bytes();
    if name == b"BTN-ST.SHP" {
        shape = SHAPE_BTN_STOP.as_ptr() as *const c_void;
    } else if name == b"BTN-STH.SHP" {
        shape = SHAPE_BTN_STOP_H.as_ptr() as *const c_void;
    } else if name == b"BTN-PL.SHP" {
        shape = SHAPE_BTN_PLAY.as_ptr() as *const c_void;
    } else if name == b"BTN-PLH.SHP" {
        shape = SHAPE_BTN_PLAY_H.as_ptr() as *const c_void;
    }
    rec_retrieve(0, text_hash(filename), shape);
    shape
}

pub unsafe fn hires_retrieve(name: *const c_char) -> *const c_void {
    let mut shape: *const c_void = std::ptr::null();
    let bytes = std::ffi::CStr::from_ptr(name).to_bytes();
    if bytes == b"BTN-UP.SHP" {
        shape = SHAPE_BTN_UP.as_ptr() as *const c_void;
    } else if bytes == b"BTN-DN.SHP" {
        shape = SHAPE_BTN_DN.as_ptr() as *const c_void;
    }
    if RECORD.HiresCalls < 4 {
        RECORD.HiresHash[RECORD.HiresCalls as usize] = text_hash(name);
    }
    RECORD.HiresCalls += 1;
    shape
}

// ---------------------------------------------------------------------------
// The theme fixture: `Max_Themes()` is `THEME_COUNT` 37, themes 0, 2 and 3
// are allowed, each theme's length is `100 + 37 * index` seconds, and the
// names beyond the first three entries are the unpinnable "#".
// ---------------------------------------------------------------------------

static THEME_ALLOWED: [u8; 37] = [
    1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0,
];

fn theme_length(index: i32) -> i32 {
    100 + 37 * index
}

static THEME_NAMES: [&[u8]; 5] = [b"Alpha\0", b"#\0", b"Charlie\0", b"Delta\0", b"#\0"];

unsafe fn theme_name(index: i32) -> *const c_char {
    if (0..5).contains(&index) {
        THEME_NAMES[index as usize].as_ptr() as *const c_char
    } else {
        b"#\0".as_ptr() as *const c_char
    }
}

pub unsafe fn theme_track_length(_this: *mut ThemeClass, index: ThemeType) -> i32 {
    theme_length(index as i32)
}

pub unsafe fn theme_is_allowed(_this: *const ThemeClass, index: ThemeType) -> bool {
    let index = index as i32;
    if index < 0 || index >= ThemeType_THEME_COUNT as i32 {
        return false;
    }
    THEME_ALLOWED[index as usize] != 0
}

pub unsafe fn theme_full_name(_this: *const ThemeClass, index: ThemeType) -> *const c_char {
    theme_name(index as i32)
}

pub unsafe fn theme_queue_song(_this: *mut ThemeClass, index: ThemeType) {
    if RECORD.ThemeQueueCalls < 8 {
        RECORD.ThemeQueueSong[RECORD.ThemeQueueCalls as usize] = index as i32;
    }
    RECORD.ThemeQueueCalls += 1;
}

pub unsafe fn theme_stop(this: *mut ThemeClass) {
    (*this).Score = ThemeType_THEME_NONE;
    RECORD.ThemeStopCalls += 1;
}

pub unsafe fn set_score_vol(volume: i32) -> i32 {
    if RECORD.ScoreVolCalls < 4 {
        RECORD.ScoreVolValue[RECORD.ScoreVolCalls as usize] = volume;
    }
    RECORD.ScoreVolCalls += 1;
    volume
}

pub unsafe fn sound_effect(voc: i8, _coord: *mut c_void) -> i32 {
    if RECORD.SoundEffectCalls < 4 {
        RECORD.SoundEffectVoc[RECORD.SoundEffectCalls as usize] = voc as i32;
    }
    RECORD.SoundEffectCalls += 1;
    1
}

// ---------------------------------------------------------------------------
// The recorders, one for one with the C++ TU.
// ---------------------------------------------------------------------------

pub unsafe fn rec_save_settings() {
    RECORD.SaveCalls += 1;
}

pub unsafe fn rec_retrieve(hired: i32, name_hash: i32, _shape: *const c_void) {
    if RECORD.RetrieveCalls < 8 {
        RECORD.RetrieveHired[RECORD.RetrieveCalls as usize] = hired;
        RECORD.RetrieveHash[RECORD.RetrieveCalls as usize] = name_hash;
    }
    RECORD.RetrieveCalls += 1;
}

pub unsafe fn rec_shape_extents(width: i32, height: i32) {
    if RECORD.ShapeExtentsCalls < 8 {
        RECORD.ShapeW[RECORD.ShapeExtentsCalls as usize] = width;
        RECORD.ShapeH[RECORD.ShapeExtentsCalls as usize] = height;
    }
    RECORD.ShapeExtentsCalls += 1;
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

pub unsafe fn rec_hide_mouse() {
    RECORD.HideMouse += 1;
}

pub unsafe fn rec_show_mouse() {
    RECORD.ShowMouse += 1;
}

pub unsafe fn rec_set_logic_page(_page: &mut GraphicViewPortClass) {
    RECORD.LogicPageSets += 1;
}

pub unsafe fn rec_call_back() {
    RECORD.CallBacks += 1;
}

pub unsafe fn main_loop() -> i32 {
    RECORD.MainLoopCalls += 1;
    MAIN_LOOP_RESULT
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

pub unsafe fn rec_clip_print(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: u32,
    back: u32,
    flag: u16,
    width: u32,
    _tabs: *const i32,
) {
    if RECORD.ClipPrintCalls < 16 {
        let entry = &mut RECORD.Clip[RECORD.ClipPrintCalls as usize];
        entry.hash = text_hash(text);
        entry.x = x as i32;
        entry.y = y as i32;
        entry.fore = fore as i32;
        entry.back = back as i32;
        entry.flag = flag as i32;
        entry.width = width as i32;
    }
    RECORD.ClipPrintCalls += 1;
}

pub unsafe fn rec_fill_rect(
    _page: *mut GraphicViewPortClass,
    sx: i32,
    sy: i32,
    dx: i32,
    dy: i32,
    color: u8,
) {
    if RECORD.FillRectCalls < 16 {
        let entry = &mut RECORD.Fill[RECORD.FillRectCalls as usize];
        entry.sx = sx;
        entry.sy = sy;
        entry.dx = dx;
        entry.dy = dy;
        entry.color = color as i32;
    }
    RECORD.FillRectCalls += 1;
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
    if RECORD.AddTailCalls < 12 {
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

pub unsafe fn rec_add_item(id: i32, count: i32, index: i32) {
    if RECORD.AddItemCalls < 8 {
        let entry = &mut RECORD.AddItem[RECORD.AddItemCalls as usize];
        entry.id = id;
        entry.count = count;
        entry.index = index;
    }
    RECORD.AddItemCalls += 1;
}

pub unsafe fn rec_set_selected_index(index: i32, count: i32) {
    if RECORD.SetSelectedCalls < 4 {
        RECORD.SetSelectedIndex[RECORD.SetSelectedCalls as usize] = index;
        RECORD.SetSelectedCount[RECORD.SetSelectedCalls as usize] = count;
    }
    RECORD.SetSelectedCalls += 1;
}

pub unsafe fn rec_set_tabs(a: i32, b: i32, c: i32) {
    if RECORD.SetTabsCalls < 4 {
        RECORD.SetTabs[RECORD.SetTabsCalls as usize] = [a, b, c];
    }
    RECORD.SetTabsCalls += 1;
}

pub unsafe fn rec_remove_item(count: i32) {
    if RECORD.RemoveCalls < 4 {
        RECORD.RemoveCount[RECORD.RemoveCalls as usize] = count;
    }
    RECORD.RemoveCalls += 1;
}

/// The scripted source the shipped `GadgetClass::Input` is replaced by; the
/// sentinel stands in for a DirectDraw restore arriving between two passes
/// and is never returned to `Process`.
pub unsafe fn next_input() -> i32 {
    if INPUT_HEAD == INPUT_TAIL {
        return 0; // `KN_NONE`
    }
    let key = INPUT_QUEUE[INPUT_HEAD % 16];
    INPUT_HEAD += 1;
    const CNC_RESTORE_SURFACES_KEY: i32 = 0x5EED;
    if key == CNC_RESTORE_SURFACES_KEY {
        (*std::ptr::addr_of_mut!(ALL_SURFACES)).SurfacesRestored = 1;
        return 0x1234;
    }
    key
}

// ---------------------------------------------------------------------------
// The typed C ABI the differential harness (and any embedder) drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_sounddlg_td_record() -> *const CNC_Sounddlg_Record {
    std::ptr::addr_of!(RECORD)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_record_reset(
    game_to_play: i32,
    main_loop_result: i32,
    seen_width: i32,
    seen_height: i32,
    score_volume: i32,
    volume: i32,
    shuffle: i32,
    repeat: i32,
    theme_score: i32,
) {
    RECORD = CNC_Sounddlg_Record::zeroed();
    INPUT_HEAD = 0;
    INPUT_TAIL = 0;
    unsafe {
        (*std::ptr::addr_of_mut!(ALL_SURFACES)).SurfacesRestored = 0;
        (*std::ptr::addr_of_mut!(SEEN_BUFF)).Width = seen_width;
        (*std::ptr::addr_of_mut!(SEEN_BUFF)).Height = seen_height;
        GAME_TO_PLAY = game_to_play;
        (*std::ptr::addr_of_mut!(OPTIONS)).ScoreVolume = score_volume as u8;
        (*std::ptr::addr_of_mut!(OPTIONS)).Volume = volume as u8;
        (*std::ptr::addr_of_mut!(OPTIONS)).IsScoreShuffle = if shuffle != 0 { 1 } else { 0 };
        (*std::ptr::addr_of_mut!(OPTIONS)).IsScoreRepeat = if repeat != 0 { 1 } else { 0 };
        (*std::ptr::addr_of_mut!(THEME)).Score = theme_score as ThemeType;
        MAIN_LOOP_RESULT = main_loop_result;
        (*std::ptr::addr_of_mut!(SOUND_CONTROLS)) = std::mem::zeroed();
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_push_input(key: i32) {
    unsafe {
        INPUT_QUEUE[INPUT_TAIL % 16] = key;
        INPUT_TAIL += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_process() {
    SoundControlsClass::Process(std::ptr::addr_of_mut!(SOUND_CONTROLS))
}

/// The list entry renderer, exposed for the parity tests: `Draw_Entry` is the
/// unit's third member and the harness drives it directly. The harness's
/// fixture line is the `%cTrack %d\t%d:%02d\t%s` payload
/// (`\x03Track 1\t1:40\tAlpha`), built and added here so both sides render
/// the identical item.
#[no_mangle]
pub unsafe extern "C" fn cnc_sounddlg_td_draw_entry(
    index: i32,
    x: i32,
    y: i32,
    width: i32,
    selected: i32,
) {
    let mut list: MusicListClass = std::mem::zeroed();
    MusicListClass::construct(&mut list, 0, 10, 20, 290, 73);
    let mut text: [c_char; 24] = [0; 24];
    let payload = b"\x03Track 1\t1:40\tAlpha\0";
    for (i, b) in payload.iter().enumerate() {
        text[i] = *b as c_char;
    }
    list.add_item_public(text.as_ptr());
    list.draw_entry_public(index, x, y, width, selected)
}

//! `EXPAND.CPP` -- `TIBERIANDAWN/EXPAND.CPP`, translated.
//!
//! The unit is the two expansion scenario pickers: `Expansion_Present`
//! (`CCFileClass("EXPAND.DAT").Is_Available()`), the local `EListClass` whose
//! `Draw_Entry` override prints the item text past the leading scenario number,
//! and `Expansion_Dialog` / `Bonus_Dialog` -- the gadget construction and
//! layout arithmetic, the `SCxxEA.INI` scenario scan into the list, the redraw
//! pass, the input switch, and the item teardown.
//!
//! **The measurement trap.** `tools/measure_units.py --defines shipped` reports
//! 0 own live lines for this unit, but the umbrella-on note says 265. The whole
//! unit sits inside `#ifdef NEWMENU`, and `NEWMENU` is defined by `DEFINES.H:73`
//! (unless `DEMO`), a header that only reaches the unit through `function.h`.
//! The umbrella-stripped protocol therefore removes the guard's own define.
//! The extraction's `expand.h` carries `#define NEWMENU` so the shipped body is
//! live; the committed 0 is the strip artefact, not a dead unit.
//!
//! **The closure.** `expandstub.h` de-virtualises the reached `GadgetClass` /
//! `ControlClass` / `ToggleClass` / `TextButtonClass` / `ListClass` surface with
//! the shipped bodies, and carries the shipped `Set_Scenario_Name` and the
//! `[Basic]`/`Name` INI read. The display, file and key layers are the recorders
//! below; the differential harness drives the same scripts into the C++ and
//! Rust halves and compares the recorded event stream event by event.
//!
//! Shipped values pinned by the patch and the harness: `TXT_OK` 37,
//! `TXT_CANCEL` 27, `TXT_MISSION_DESCRIPTION` 217, `TXT_BONUS_MISSIONS` 749,
//! `TXT_BONUS_MISSION_1..5` 750..754; `TPF_6PT_GRAD` 6, `TPF_NOSHADOW` 0x10,
//! `TPF_MEDIUM_COLOR` 0x1000, `TPF_BRIGHT_COLOR` 0x2000, `TPF_USE_GRAD_PAL`
//! 0x4000; `KN_RETURN` 0x100D, `KN_ESC` 0x101B, `KN_BUTTON` 0x8000;
//! `TBLACK` 0, `GREEN` 3, `BLUE` 11, `WHITE` 15; `CC_GREEN_SHADOW` 140;
//! `BOXSTYLE_GREEN_BOX` 10; gadget ids 200/201/202 and the scenario ids
//! 20..59 (expansion) and 60..62 (bonus).

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, c_void};

mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

/// The event kinds, identical to `CNC_Expand_EventKind` in `expandstub.h`.
pub const CNC_EV_FILE_QUERY: i32 = 1;
pub const CNC_EV_FILE_READ: i32 = 2;
pub const CNC_EV_GADGET: i32 = 3;
pub const CNC_EV_LINK: i32 = 4;
pub const CNC_EV_ITEM: i32 = 5;
pub const CNC_EV_DRAW_ALL: i32 = 6;
pub const CNC_EV_VISIT: i32 = 7;
pub const CNC_EV_PRINT: i32 = 8;
pub const CNC_EV_FILL: i32 = 9;
pub const CNC_EV_WINDOW: i32 = 10;
pub const CNC_EV_INPUT: i32 = 11;
pub const CNC_EV_TEXT_STRING: i32 = 12;

/// One recorded closure call; the layout is identical to
/// `CNC_Expand_Event` in `expandstub.cpp`.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Event {
    pub Kind: i32,
    pub A: i32,
    pub B: i32,
    pub C: i32,
    pub D: i32,
    pub E: i32,
    pub F: i32,
    pub G: i32,
    pub H: i32,
    pub TextLength: i32,
    pub Text: [c_char; 192],
}

/// The event stream; `Count` may exceed the stored 1024 entries.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Record {
    pub Count: i32,
    pub Event: [Event; 1024],
}

const EMPTY_EVENT: Event = Event {
    Kind: 0,
    A: 0,
    B: 0,
    C: 0,
    D: 0,
    E: 0,
    F: 0,
    G: 0,
    H: 0,
    TextLength: 0,
    Text: [0; 192],
};

static mut RECORD: Record = Record {
    Count: 0,
    Event: [EMPTY_EVENT; 1024],
};

// ---------------------------------------------------------------------------
// The scripted inputs, identical to `expandstub.cpp`
// ---------------------------------------------------------------------------

const FILE_LIMIT: usize = 64;
const INPUT_LIMIT: usize = 32;

static mut FILE_NAMES: [[c_char; 64]; FILE_LIMIT] = [[0; 64]; FILE_LIMIT];
static mut FILE_COUNT: usize = 0;
static mut FILE_TEXT: [c_char; 1024] = [0; 1024];
static mut INPUT_KEYS: [i32; INPUT_LIMIT] = [0; INPUT_LIMIT];
static mut INPUT_COUNT: usize = 0;
static mut INPUT_HEAD: usize = 0;
static mut LINE_HEIGHT: i32 = 11;
static mut FONT_HEIGHT: i32 = 8;
static mut FONT_SPACING: i32 = 2;
static mut HOUSE_PREFIXES: [c_char; 16] = [0; 16];

fn c_string_len(text: *const c_char) -> usize {
    if text.is_null() {
        return 0;
    }
    let mut length = 0usize;
    unsafe {
        while *text.add(length) != 0 {
            length += 1;
        }
    }
    length
}

/// The one recorder seam the translated closure calls.
pub unsafe fn push_event(
    kind: i32,
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
    f: i32,
    g: i32,
    h: i32,
    data: *const c_void,
    length: i32,
) {
    let index = RECORD.Count;
    if index >= 0 && (index as usize) < 1024 {
        let event = &mut RECORD.Event[index as usize];
        event.Kind = kind;
        event.A = a;
        event.B = b;
        event.C = c;
        event.D = d;
        event.E = e;
        event.F = f;
        event.G = g;
        event.H = h;
        let mut length = length;
        if length < 0 {
            length = 0;
        }
        if length > 192 {
            length = 192;
        }
        if !data.is_null() && length > 0 {
            std::ptr::copy_nonoverlapping(
                data as *const c_char,
                event.Text.as_mut_ptr(),
                length as usize,
            );
        }
        event.TextLength = length;
    }
    RECORD.Count += 1;
}

pub unsafe fn file_is_available(name: *const c_char) -> i32 {
    let mut found = 0;
    if !name.is_null() {
        for index in 0..FILE_COUNT {
            let expected = FILE_NAMES[index].as_ptr();
            let mut i = 0usize;
            loop {
                let a = *expected.add(i);
                let b = *name.add(i);
                if a != b || a == 0 {
                    break;
                }
                i += 1;
            }
            if *expected.add(i) == 0 && *name.add(i) == 0 {
                found = 1;
                break;
            }
        }
    }
    push_event(
        CNC_EV_FILE_QUERY,
        found,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        name as *const c_void,
        c_string_len(name) as i32,
    );
    found
}

pub unsafe fn file_read(name: *const c_char, buffer: *mut c_void, size: i64) -> i64 {
    if !buffer.is_null() && size > 0 {
        let dest = buffer as *mut c_char;
        let mut length = c_string_len(FILE_TEXT.as_ptr()) as i64;
        if length > size {
            length = size;
        }
        std::ptr::copy_nonoverlapping(FILE_TEXT.as_ptr(), dest, length as usize);
        let mut i = length;
        while i < size {
            *dest.add(i as usize) = 0;
            i += 1;
        }
    }
    push_event(
        CNC_EV_FILE_READ,
        size as i32,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        name as *const c_void,
        c_string_len(name) as i32,
    );
    size
}

pub unsafe fn next_input() -> i32 {
    if INPUT_HEAD < INPUT_COUNT {
        let key = INPUT_KEYS[INPUT_HEAD];
        INPUT_HEAD += 1;
        if key == 0x5EED {
            let surfaces =
                std::cell::LazyCell::force_mut(&mut *&raw mut generated::AllSurfaces_13);
            surfaces.SurfacesRestored = 1;
            return 0;
        }
        return key;
    }
    0
}

pub unsafe fn line_height() -> i32 {
    LINE_HEIGHT
}

pub unsafe fn font_height() -> i32 {
    FONT_HEIGHT
}

pub unsafe fn font_spacing() -> i32 {
    FONT_SPACING
}

/// `HDATA.CPP:237` loads the prefix from the rules; the shipped defaults for
/// the five named houses are `G`, `B`, `J`, `M` and `X`.
pub unsafe fn house_prefix(house: i32) -> c_char {
    if house >= 0 && house < 16 && HOUSE_PREFIXES[house as usize] != 0 {
        return HOUSE_PREFIXES[house as usize];
    }
    match house {
        HousesType_HOUSE_GOOD_I32 => b'G' as c_char,
        HousesType_HOUSE_BAD_I32 => b'B' as c_char,
        HousesType_HOUSE_JP_I32 => b'J' as c_char,
        HousesType_HOUSE_MULTI1_I32 => b'M' as c_char,
        _ => b'X' as c_char,
    }
}

const HousesType_HOUSE_GOOD_I32: i32 = 0;
const HousesType_HOUSE_BAD_I32: i32 = 1;
const HousesType_HOUSE_JP_I32: i32 = 3;
const HousesType_HOUSE_MULTI1_I32: i32 = 4;

pub fn random_pick(min: i32, _max: i32) -> i32 {
    min
}

pub fn string_pixel_width(text: *const c_char) -> i32 {
    (6 * c_string_len(text) as i32)
}

/// `FUNCTION.H:774`'s text lookup, the same stable ring as the C++ recorder.
pub unsafe fn text_string(text: i32) -> *const c_char {
    static mut BUFFERS: [[c_char; 32]; 16] = [[0; 32]; 16];
    static mut NEXT: usize = 0;
    let index = NEXT % 16;
    NEXT += 1;
    let buffer = BUFFERS[index].as_mut_ptr();
    let rendered = match text {
        37 => "OK".to_string(),
        27 => "Cancel".to_string(),
        217 => "Mission Description".to_string(),
        749 => "Bonus Missions".to_string(),
        750..=754 => format!("Bonus Mission {}", text - 750 + 1),
        _ => format!("text{}", text),
    };
    for (offset, byte) in rendered.as_bytes().iter().enumerate() {
        *buffer.add(offset) = *byte as c_char;
    }
    *buffer.add(rendered.len()) = 0;
    push_event(
        CNC_EV_TEXT_STRING,
        text,
        rendered.len() as i32,
        0,
        0,
        0,
        0,
        0,
        0,
        buffer as *const c_void,
        rendered.len() as i32 + 1,
    );
    buffer
}

pub unsafe fn strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    let mut offset = c_string_len(dest);
    let mut i = 0usize;
    loop {
        let byte = *src.add(i);
        *dest.add(offset) = byte;
        if byte == 0 {
            break;
        }
        offset += 1;
        i += 1;
    }
    dest
}

// ---------------------------------------------------------------------------
// The display and window recorders
// ---------------------------------------------------------------------------

pub fn fill_rect(sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
    unsafe {
        push_event(
            CNC_EV_FILL,
            sx,
            sy,
            dx,
            dy,
            color as i32,
            0,
            0,
            0,
            std::ptr::null(),
            0,
        )
    }
}

pub fn set_logic_page(page: &mut GraphicViewPortClass) {
    unsafe {
        *std::cell::LazyCell::force_mut(&mut *&raw mut generated::LogicPage_6) =
            page as *mut GraphicViewPortClass;
        push_event(
            CNC_EV_WINDOW,
            5,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            std::ptr::null(),
            0,
        );
    }
}

pub unsafe fn load_title_screen(
    name: *const c_char,
    page: *mut GraphicViewPortClass,
    palette: *mut u8,
) {
    let _ = (page, palette);
    push_event(
        CNC_EV_WINDOW,
        6,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        name as *const c_void,
        c_string_len(name) as i32,
    );
}

pub fn blit_hid_page() {
    unsafe {
        push_event(
            CNC_EV_WINDOW,
            7,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            std::ptr::null(),
            0,
        )
    }
}

pub fn dialog_box(x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        push_event(
            CNC_EV_WINDOW,
            3,
            x,
            y,
            w,
            h,
            0,
            0,
            0,
            std::ptr::null(),
            0,
        )
    }
}

pub fn draw_caption(text: i32, x: i32, y: i32, w: i32) {
    unsafe {
        push_event(
            CNC_EV_WINDOW,
            4,
            text,
            x,
            y,
            w,
            0,
            0,
            0,
            std::ptr::null(),
            0,
        )
    }
}

pub fn call_back() {
    unsafe {
        push_event(
            CNC_EV_WINDOW,
            8,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            std::ptr::null(),
            0,
        )
    }
}

pub fn hide_mouse() {
    unsafe {
        push_event(
            CNC_EV_WINDOW,
            1,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            std::ptr::null(),
            0,
        )
    }
}

pub fn show_mouse() {
    unsafe {
        push_event(
            CNC_EV_WINDOW,
            2,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            std::ptr::null(),
            0,
        )
    }
}

pub fn conditional_hide_mouse(x1: i32, y1: i32, x2: i32, y2: i32) {
    unsafe {
        push_event(
            CNC_EV_WINDOW,
            9,
            x1,
            y1,
            x2,
            y2,
            0,
            0,
            0,
            std::ptr::null(),
            0,
        )
    }
}

pub fn conditional_show_mouse() {
    unsafe {
        push_event(
            CNC_EV_WINDOW,
            10,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            std::ptr::null(),
            0,
        )
    }
}

pub fn draw_box(x: i32, y: i32, w: i32, h: i32, style: u32, decorative: bool) {
    unsafe {
        push_event(
            CNC_EV_WINDOW,
            11,
            x,
            y,
            w,
            h,
            style as i32,
            decorative as i32,
            0,
            std::ptr::null(),
            0,
        )
    }
}

pub unsafe fn hires_retrieve(name: *const c_char) -> *const c_void {
    static SHAPE: i32 = 0;
    push_event(
        CNC_EV_WINDOW,
        12,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        name as *const c_void,
        c_string_len(name) as i32,
    );
    &SHAPE as *const i32 as *const c_void
}

pub unsafe fn print_text(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: u32,
    back: u32,
    flag: u16,
    width: u32,
    _tabs: *const i32,
) {
    push_event(
        CNC_EV_PRINT,
        x as i32,
        y as i32,
        fore as i32,
        back as i32,
        flag as i32,
        width as i32,
        0,
        0,
        text as *const c_void,
        c_string_len(text) as i32,
    );
}

// ---------------------------------------------------------------------------
// The shipped entry points
// ---------------------------------------------------------------------------

pub fn expansion_present() -> bool {
    unsafe { generated::cnc_expand_td_entry_present() }
}

pub fn expansion_dialog() -> bool {
    unsafe { generated::cnc_expand_td_entry_expansion() }
}

pub fn bonus_dialog() -> bool {
    unsafe { generated::cnc_expand_td_entry_bonus() }
}

pub fn record() -> *const Record {
    &raw const RECORD
}

pub fn record_reset() {
    unsafe {
        std::ptr::write_bytes(&raw mut RECORD as *mut u8, 0, std::mem::size_of::<Record>());
    }
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness links against
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_reset() {
    record_reset();
    FILE_COUNT = 0;
    INPUT_COUNT = 0;
    INPUT_HEAD = 0;
    FILE_TEXT = [0; 1024];
    LINE_HEIGHT = 11;
    FONT_HEIGHT = 8;
    FONT_SPACING = 2;
    HOUSE_PREFIXES = [0; 16];
    let seen = std::cell::LazyCell::force_mut(&mut *&raw mut generated::SeenBuff_3);
    seen.Width = 320;
    seen.Height = 200;
    *std::cell::LazyCell::force_mut(&mut *&raw mut generated::LogicPage_6) =
        seen as *mut GraphicViewPortClass;
    *std::cell::LazyCell::force_mut(&mut *&raw mut generated::InMainLoop_8) = false;
    *std::cell::LazyCell::force_mut(&mut *&raw mut generated::Scenario_9) = 0;
    *std::cell::LazyCell::force_mut(&mut *&raw mut generated::ScenPlayer_10) =
        ScenarioPlayerType_SCEN_PLAYER_GDI;
    *std::cell::LazyCell::force_mut(&mut *&raw mut generated::ScenDir_11) =
        ScenarioDirType_SCEN_DIR_EAST;
    *std::cell::LazyCell::force_mut(&mut *&raw mut generated::Whom_12) =
        HousesType_HOUSE_GOOD;
    *std::cell::LazyCell::force_mut(&mut *&raw mut generated::AllSurfaces_13) =
        SurfaceMonitorClass { SurfacesRestored: 0 };
    let shape = std::cell::LazyCell::force_mut(&mut *&raw mut generated::_ShapeBuffer_7);
    std::ptr::write_bytes(*shape, 0, 4096);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_file_clear() {
    FILE_COUNT = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_file_add(name: *const c_char) {
    if name.is_null() || FILE_COUNT >= FILE_LIMIT {
        return;
    }
    let mut i = 0usize;
    while i < 63 {
        let byte = *name.add(i);
        FILE_NAMES[FILE_COUNT][i] = byte;
        if byte == 0 {
            break;
        }
        i += 1;
    }
    FILE_NAMES[FILE_COUNT][63] = 0;
    FILE_COUNT += 1;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_file_set_text(text: *const c_char) {
    let mut i = 0usize;
    while i < 1023 {
        let byte = if text.is_null() { 0 } else { *text.add(i) };
        FILE_TEXT[i] = byte;
        if byte == 0 {
            break;
        }
        i += 1;
    }
    FILE_TEXT[1023] = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_input_clear() {
    INPUT_COUNT = 0;
    INPUT_HEAD = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_input_add(key: i32) {
    if INPUT_COUNT < INPUT_LIMIT {
        INPUT_KEYS[INPUT_COUNT] = key;
        INPUT_COUNT += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_set_line_height(height: i32) {
    LINE_HEIGHT = height;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_set_font_metrics(height: i32, spacing: i32) {
    FONT_HEIGHT = height;
    FONT_SPACING = spacing;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_set_house_prefix(house: i32, value: i32) {
    if house >= 0 && house < 16 {
        HOUSE_PREFIXES[house as usize] = value as c_char;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_set_in_main_loop(value: i32) {
    *std::cell::LazyCell::force_mut(&mut *&raw mut generated::InMainLoop_8) = value != 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_set_seen_width(width: i32) {
    let seen = std::cell::LazyCell::force_mut(&mut *&raw mut generated::SeenBuff_3);
    seen.Width = width;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_set_surfaces_restored(value: i32) {
    let surfaces =
        std::cell::LazyCell::force_mut(&mut *&raw mut generated::AllSurfaces_13);
    surfaces.SurfacesRestored = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_expansion_present() -> i32 {
    expansion_present() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_expansion_dialog() -> i32 {
    expansion_dialog() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_bonus_dialog() -> i32 {
    bonus_dialog() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_scenario() -> u32 {
    *std::cell::LazyCell::force_mut(&mut *&raw mut generated::Scenario_9)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_scen_player() -> i32 {
    *std::cell::LazyCell::force_mut(&mut *&raw mut generated::ScenPlayer_10) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_scen_dir() -> i32 {
    *std::cell::LazyCell::force_mut(&mut *&raw mut generated::ScenDir_11) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_expand_td_whom() -> i32 {
    *std::cell::LazyCell::force_mut(&mut *&raw mut generated::Whom_12) as i32
}

#[no_mangle]
pub extern "C" fn cnc_expand_td_record() -> *const Record {
    record()
}

#[no_mangle]
pub extern "C" fn cnc_expand_td_record_reset() {
    record_reset()
}

#[test]
fn the_crate_is_wired() {
    unsafe {
        cnc_expand_td_reset();
        cnc_expand_td_file_add(b"EXPAND.DAT\0".as_ptr() as *const c_char);
        assert_eq!(cnc_expand_td_expansion_present(), 1);
        cnc_expand_td_file_clear();
        assert_eq!(cnc_expand_td_expansion_present(), 0);
    }
}

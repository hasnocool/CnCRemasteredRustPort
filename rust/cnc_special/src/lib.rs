//! `special` -- `REDALERT/SPECIAL.CPP`, translated.
//!
//! The Red Alert special-options unit owns four live definitions: the
//! `SpecialClass::Init` defaults, `PWEditClass::Draw_Text`'s obscured paint,
//! `Fetch_Password` and `Fetch_Difficulty`. `Special_Dialog` is compiled out
//! by `#if (0)//PG` in the shipped source, so the translation keeps it as an
//! empty function.
//!
//! **The closure is the gadget chain.** `GadgetClass` (with the flattened
//! `LinkClass` fields and `Add` from `LINK.CPP:280-306`), `ControlClass`,
//! `ToggleClass`, `TextButtonClass`, `EditClass`, `PWEditClass`,
//! `GaugeClass` and `SliderClass` are supplied by
//! `cpp/extracted/special/specialstub.h` with the shipped constructor and
//! method bodies. cpp2rust emits no base markers for that shape, so
//! `tools/patch_special_output.py` performs the same flatten at the Rust
//! level and restores the base initialisers.
//!
//! The window layer, the display surface, the text/font lookups, the
//! fine-difficulty rule and the scripted input source are recorders below;
//! the differential harness compares the recorded event stream event by
//! event with the C++ side (`cpp/extracted/special/specialstub.cpp`).

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// The differential record. The layout is the generated
// `CNC_Special_Record`/`CNC_Special_Event`, repeated verbatim from
// `cpp/extracted/special/specialstub.h`.
// ---------------------------------------------------------------------------

static mut RECORD: CNC_Special_Record = unsafe { std::mem::zeroed() };
static mut SPECIAL: SpecialClass = unsafe { std::mem::zeroed() };

// ---------------------------------------------------------------------------
// The closure's process-global state (the C++ side keeps the same objects in
// `specialstub.cpp`).
// ---------------------------------------------------------------------------

static mut SEEN_BUFF: GraphicViewPortClass = GraphicViewPortClass {
    Width: 640,
    Height: 400,
};
static mut LOGIC_PAGE: *mut GraphicViewPortClass = std::ptr::null_mut();
static mut ALL_SURFACES: SurfaceMonitorClass = SurfaceMonitorClass {
    SurfacesRestored: 0,
};
static mut RULE: RuleClass = RuleClass {
    IsFineDifficulty: false,
};
static mut COLOR_REMAPS: [RemapControlType; 11] = [unsafe { std::mem::zeroed() }; 11];
static mut COLOR_SCHEME: RemapControlType = unsafe { std::mem::zeroed() };
static mut FONT_PTR: *const c_void = std::ptr::null();
static mut GRAD_FONT6_PTR: *const c_void = std::ptr::null();
static mut FONT_HEIGHT: i32 = 8;
static mut FONT_Y_SPACING: i32 = 2;
static mut FONT_X_SPACING: i32 = 1;

static mut FONT_HEIGHT_VALUE: i32 = 8;
static mut FONT_Y_SPACING_VALUE: i32 = 2;
static mut FONT_X_SPACING_VALUE: i32 = 1;
static mut GRAD_FONT_VALUE: i32 = 0;
static mut FINE_DIFFICULTY_VALUE: i32 = 0;

static mut INPUT_KEYS: [i32; 32] = [0; 32];
static mut INPUT_COUNT: usize = 0;
static mut INPUT_HEAD: usize = 0;

static mut TEXT_BUFFERS: [[c_char; 64]; 16] = [[0; 64]; 16];
static mut TEXT_NEXT: usize = 0;

pub fn seen_buff() -> &'static mut GraphicViewPortClass {
    unsafe { &mut *(&raw mut SEEN_BUFF) }
}

pub fn logic_page() -> &'static mut *mut GraphicViewPortClass {
    unsafe { &mut *(&raw mut LOGIC_PAGE) }
}

pub fn all_surfaces() -> &'static mut SurfaceMonitorClass {
    unsafe { &mut *(&raw mut ALL_SURFACES) }
}

pub fn rule() -> &'static mut RuleClass {
    unsafe { &mut *(&raw mut RULE) }
}

pub fn color_remaps() -> &'static mut [RemapControlType; 11] {
    unsafe { &mut *(&raw mut COLOR_REMAPS) }
}

pub fn color_scheme() -> &'static mut RemapControlType {
    unsafe { &mut *(&raw mut COLOR_SCHEME) }
}

pub fn font_ptr() -> &'static mut *const c_void {
    unsafe { &mut *(&raw mut FONT_PTR) }
}

pub fn grad_font6_ptr() -> &'static mut *const c_void {
    unsafe { &mut *(&raw mut GRAD_FONT6_PTR) }
}

pub fn font_height() -> &'static mut i32 {
    unsafe { &mut *(&raw mut FONT_HEIGHT) }
}

pub fn font_y_spacing() -> &'static mut i32 {
    unsafe { &mut *(&raw mut FONT_Y_SPACING) }
}

pub fn font_xspacing() -> &'static mut i32 {
    unsafe { &mut *(&raw mut FONT_X_SPACING) }
}

// ---------------------------------------------------------------------------
// The recorder seam the translated closure calls, mirroring
// `specialstub.cpp` statement for statement.
// ---------------------------------------------------------------------------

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

pub unsafe fn next_input() -> i32 {
    if INPUT_HEAD < INPUT_COUNT {
        let key = INPUT_KEYS[INPUT_HEAD];
        INPUT_HEAD += 1;
        if key == 0x5EED {
            ALL_SURFACES.SurfacesRestored = 1;
            return 0;
        }
        return key;
    }
    0
}

pub unsafe fn special_font_height() -> i32 {
    FONT_HEIGHT_VALUE
}

pub unsafe fn special_font_yspacing() -> i32 {
    FONT_Y_SPACING_VALUE
}

pub unsafe fn special_font_xspacing() -> i32 {
    FONT_X_SPACING_VALUE
}

pub unsafe fn string_pixel_width(text: *const c_char) -> i32 {
    if text.is_null() {
        0
    } else {
        6 * c_string_len(text) as i32
    }
}

pub unsafe fn char_pixel_width(_chr: c_char) -> i32 {
    6
}

pub unsafe fn text_string(text: i32) -> *const c_char {
    let buffer = TEXT_BUFFERS[TEXT_NEXT % 16].as_mut_ptr();
    TEXT_NEXT += 1;
    let source: &[u8] = match text {
        37 => b"OK",
        27 => b"Cancel",
        469 => b"Easy",
        470 => b"Hard",
        471 => b"Normal",
        472 => b"Select a difficulty level.",
        _ => &[],
    };
    let length: usize;
    if source.is_empty()
        && text != 37
        && text != 27
        && text != 469
        && text != 470
        && text != 471
        && text != 472
    {
        let formatted = format!("text{text}");
        let bytes = formatted.as_bytes();
        length = bytes.len();
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer as *mut u8, length);
    } else {
        length = source.len();
        std::ptr::copy_nonoverlapping(source.as_ptr(), buffer as *mut u8, length);
    }
    *buffer.add(length) = 0;
    push_event(
        CNC_Special_EventKind_CNC_EV_TEXT_STRING as i32,
        text,
        length as i32,
        0,
        0,
        0,
        0,
        0,
        0,
        buffer as *const c_void,
        length as i32 + 1,
    );
    buffer
}

pub unsafe fn format_window_string(
    string: *mut c_char,
    maxlinelen: i32,
    width: *mut i32,
    height: *mut i32,
) {
    let length = if string.is_null() {
        0i32
    } else {
        c_string_len(string) as i32
    };
    let mut lines = 1i32;
    let mut longest = 0i32;
    let mut current = 0i32;
    let mut index = 0i32;
    while index < length {
        let chr = *string.add(index as usize);
        if chr == '\n' as c_char {
            if current > longest {
                longest = current;
            }
            current = 0;
            lines += 1;
        } else {
            current += 1;
            if current > maxlinelen {
                if current - 1 > longest {
                    longest = current - 1;
                }
                current = 0;
                lines += 1;
            }
        }
        index += 1;
    }
    if current > longest {
        longest = current;
    }
    *width = longest * 6;
    *height = lines * (FONT_HEIGHT_VALUE + FONT_Y_SPACING_VALUE);
    push_event(
        CNC_Special_EventKind_CNC_EV_FORMAT as i32,
        maxlinelen,
        *width,
        *height,
        lines,
        0,
        0,
        0,
        0,
        string as *const c_void,
        length,
    );
}

pub unsafe fn set_logic_page(page: &mut GraphicViewPortClass) {
    LOGIC_PAGE = page as *mut GraphicViewPortClass;
    push_event(
        CNC_Special_EventKind_CNC_EV_WINDOW as i32,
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

pub unsafe fn dialog_box(x: i32, y: i32, w: i32, h: i32) {
    push_event(
        CNC_Special_EventKind_CNC_EV_WINDOW as i32,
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
    );
}

pub unsafe fn draw_caption(text: i32, x: i32, y: i32, w: i32) {
    push_event(
        CNC_Special_EventKind_CNC_EV_WINDOW as i32,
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
    );
}

pub unsafe fn call_back() {
    push_event(
        CNC_Special_EventKind_CNC_EV_WINDOW as i32,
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
    );
}

pub unsafe fn hide_mouse() {
    push_event(
        CNC_Special_EventKind_CNC_EV_WINDOW as i32,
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
    );
}

pub unsafe fn show_mouse() {
    push_event(
        CNC_Special_EventKind_CNC_EV_WINDOW as i32,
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
    );
}

pub unsafe fn conditional_hide_mouse(x1: i32, y1: i32, x2: i32, y2: i32) {
    push_event(
        CNC_Special_EventKind_CNC_EV_WINDOW as i32,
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
    );
}

pub unsafe fn conditional_show_mouse() {
    push_event(
        CNC_Special_EventKind_CNC_EV_WINDOW as i32,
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
    );
}

pub unsafe fn draw_box(x: i32, y: i32, w: i32, h: i32, style: u32, decorative: bool) {
    push_event(
        CNC_Special_EventKind_CNC_EV_WINDOW as i32,
        11,
        x,
        y,
        w,
        h,
        style as i32,
        if decorative { 1 } else { 0 },
        0,
        std::ptr::null(),
        0,
    );
}

pub unsafe fn fancy_text_print(
    text: *const c_char,
    x: u32,
    y: u32,
    _fore: *mut RemapControlType,
    back: u32,
    flag: u16,
) {
    push_event(
        CNC_Special_EventKind_CNC_EV_PRINT as i32,
        x as i32,
        y as i32,
        back as i32,
        flag as i32,
        -1,
        0,
        0,
        0,
        text as *const c_void,
        c_string_len(text) as i32,
    );
}

pub unsafe fn fancy_text_print_int(
    text: i32,
    x: u32,
    y: u32,
    _fore: *mut RemapControlType,
    back: u32,
    flag: u16,
) {
    let string = text_string(text);
    push_event(
        CNC_Special_EventKind_CNC_EV_PRINT as i32,
        x as i32,
        y as i32,
        back as i32,
        flag as i32,
        text,
        0,
        0,
        0,
        string as *const c_void,
        c_string_len(string) as i32,
    );
}

pub unsafe fn conquer_clip_text_print(
    text: *const c_char,
    x: u32,
    y: u32,
    _fore: *mut RemapControlType,
    back: u32,
    flag: u16,
    width: i32,
    _tabs: *const i32,
) {
    push_event(
        CNC_Special_EventKind_CNC_EV_PRINT as i32,
        x as i32,
        y as i32,
        back as i32,
        flag as i32,
        width,
        0,
        0,
        0,
        text as *const c_void,
        c_string_len(text) as i32,
    );
}

// ---------------------------------------------------------------------------
// The C ABI the differential harness drives.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_special_record() -> *const CNC_Special_Record {
    &raw const RECORD
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_reset() {
    RECORD = std::mem::zeroed();
    INPUT_COUNT = 0;
    INPUT_HEAD = 0;
    FONT_HEIGHT_VALUE = 8;
    FONT_Y_SPACING_VALUE = 2;
    FONT_X_SPACING_VALUE = 1;
    GRAD_FONT_VALUE = 0;
    FINE_DIFFICULTY_VALUE = 0;
    FONT_PTR = std::ptr::null();
    GRAD_FONT6_PTR = std::ptr::null();
    FONT_HEIGHT = 8;
    FONT_Y_SPACING = 2;
    FONT_X_SPACING = 1;
    SEEN_BUFF.Width = 640;
    SEEN_BUFF.Height = 400;
    LOGIC_PAGE = &raw mut SEEN_BUFF;
    ALL_SURFACES.SurfacesRestored = 0;
    COLOR_SCHEME = std::mem::zeroed();
    COLOR_REMAPS = [std::mem::zeroed(); 11];
    TEXT_NEXT = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_input_clear() {
    INPUT_COUNT = 0;
    INPUT_HEAD = 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_input_add(key: i32) {
    if INPUT_COUNT < (*std::ptr::addr_of_mut!(INPUT_KEYS)).len() {
        INPUT_KEYS[INPUT_COUNT] = key;
        INPUT_COUNT += 1;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_font_metrics_set(height: i32, yspacing: i32, xspacing: i32) {
    FONT_HEIGHT_VALUE = height;
    FONT_Y_SPACING_VALUE = yspacing;
    FONT_X_SPACING_VALUE = xspacing;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_grad_font_set(value: i32) {
    GRAD_FONT_VALUE = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_fine_difficulty_set(value: i32) {
    FINE_DIFFICULTY_VALUE = value;
    RULE.IsFineDifficulty = value != 0;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_surfaces_restored_set(value: i32) {
    ALL_SURFACES.SurfacesRestored = value;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_set_fonts(grad: i32) {
    FONT_PTR = &raw const FONT_HEIGHT_VALUE as *const c_void;
    if grad != 0 {
        GRAD_FONT6_PTR = FONT_PTR;
    } else {
        GRAD_FONT6_PTR = &raw const FONT_Y_SPACING_VALUE as *const c_void;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_init_result(out: *mut i32) {
    let mut special: SpecialClass = std::mem::zeroed();
    SpecialClass::Init(&raw mut special);
    let flags = [
        special.IsShadowGrow as i32,
        special.IsSpeedBuild as i32,
        special.IsFromInstall as i32,
        special.IsCaptureTheFlag as i32,
        special.IsInert as i32,
        special.IsThreePoint as i32,
        special.IsTGrowth as i32,
        special.IsTSpread as i32,
        special.UseMCVDeploy as i32,
        special.IsMCVDeploy as i32,
        special.IsEarlyWin as i32,
        special.ModernBalance as i32,
    ];
    if !out.is_null() {
        for index in 0..12 {
            *out.add(index) = flags[index];
        }
    }
    push_event(
        CNC_Special_EventKind_CNC_EV_INIT as i32,
        flags[0],
        flags[1],
        flags[2],
        flags[3],
        flags[4],
        flags[5],
        flags[6],
        flags[7],
        std::ptr::null(),
        0,
    );
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_draw_text(
    text: *const c_char,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    max_len: i32,
    focus: i32,
) {
    let mut edit: PWEditClass = std::mem::zeroed();
    let mut buffer: [c_char; 45] = [0; 45];
    PWEditClass::construct(
        &raw mut edit,
        2,
        buffer.as_mut_ptr(),
        max_len,
        (anon_0_TPF_6PT_GRAD | anon_0_TPF_NOSHADOW) as u16,
        x,
        y,
        width,
        height,
    );
    if focus != 0 {
        (*(&raw mut edit as *mut EditClass)).Set_Focus();
    }
    PWEditClass::Draw_Text(&mut edit, text);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_fetch_password(
    caption: i32,
    message: i32,
    btext: i32,
) -> *const c_char {
    Fetch_Password(caption, message, btext)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_special_fetch_difficulty() -> i32 {
    Fetch_Difficulty()
}

//! `GDI_Ending` and `Nod_Ending` from `TIBERIANDAWN/ENDING.CPP` / `ENDING.H`.
//!
//! This is the Tiberian Dawn ending sequence, and it is **not** the Red Alert
//! twin: `REDALERT/ENDING.CPP` keeps both bodies under `#ifdef NEVER`, so there
//! is no translated counterpart to copy. Measured with
//! `tools/measure_units.py --defines shipped`: the unit is **150 own live
//! lines**, and the `*Class` set is `CCFileClass` (the trailer probe),
//! `CountDownTimerClass` (the three-second delay), `GraphicBufferClass` (the
//! seen and pseudo-seen pages) and `ScorePrintClass` (the "choose a target"
//! text).
//!
//! The module's arithmetic is the movie choice (`TempleIoned` selects
//! `GDIFINB`/`GDIFINA` and `GDIEND2`/`GDIEND1`), the target-selection
//! rectangle at doubled coordinates (`mousey` in `[22*2, 177*2]`, split at
//! `160*2` and `100*2` yielding `NODEND2`..`NODEND4`), the three-second
//! countdown (`TIMER_SECOND*3` = 180), and the `sprintf("NODEND%d")` filename.
//! Everything it calls -- movies, fades, buffers, samples, keyboard, mouse,
//! palette and file probes -- is the closure; the crate records those calls so
//! the differential harness can compare the two sides without a screen.
//!
//! The closure declarations live in `cpp/extracted/ending_td/ending_tdstub.h`;
//! the C++ recorders are in `ending_tdstub.cpp`. The event layout here is the
//! same `#[repr(C)]` layout, and the shims below are the Rust half.

#![allow(non_snake_case)]
#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(dead_code)]
#![allow(unused_parens)]
#![allow(unused_labels)]
#![allow(unused_unsafe)]
#![allow(unused_mut)]
#![allow(unused_assignments)]
#![allow(static_mut_refs)]
#![allow(private_interfaces)]
#![allow(clippy::all)]

pub use cnc_support::postfix;

/// The translated body. `generated.rs` is produced by
/// `tools/regen_ending_td.sh`; the shims it calls are imported from `shims`.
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
    use super::shims::*;
    use crate::postfix::*;
    include!("generated.rs");
}

mod shims;

pub use generated::{
    CCFileClass, CountDownTimerClass, GraphicBufferClass, KeyNumType, KeyNumType_KN_LMOUSE,
    KeyNumType_KN_RLSE_BIT, Keyboard, ScoreClass, ScorePrintClass, TextBlitClass, ThemeType,
    ThemeType_THEME_NONE, ThemeType_THEME_PICK_ANOTHER, WWKeyboardClass,
};

use std::ffi::{c_char, c_void};

/// The maximum recorded events. The two 180-tick countdowns already account
/// for 720 (a `Time` and a `Call_Back` each), so the log is sized well past
/// that.
pub const MAX_EVENTS: usize = 1200;

/// The C++ recorder's layout, verbatim (`ending_tdstub.cpp`).
#[repr(C)]
#[derive(Copy, Clone)]
pub struct EventRecord {
    pub Calls: i32,
    pub Op: [i32; MAX_EVENTS],
    pub A: [[i64; 10]; MAX_EVENTS],
    pub Text: [[u8; 40]; MAX_EVENTS],
}

static mut RECORD: EventRecord = EventRecord {
    Calls: 0,
    Op: [0; MAX_EVENTS],
    A: [[0; 10]; MAX_EVENTS],
    Text: [[0; 40]; MAX_EVENTS],
};

/// The shipped `KN_LMOUSE` / `KN_RLSE_BIT` (`WIN32LIB/KEYBOARD.H:41,518`).
pub const KN_LMOUSE: i32 = 0x1001;
pub const KN_RLSE_BIT: i32 = 0x800;

/// `TIMER_SECOND*3` (`DEFINES.H:2149`, `ENDING.CPP:72,87,231,246`).
pub const ENDING_DELAY: i64 = 60 * 3;

/// `TIMER_SECOND/4` (`DEFINES.H:2153`), the fade delay.
pub const FADE_PALETTE_MEDIUM: u32 = 60 / 4;

/// The object identity `ENDING.CPP` attaches to each record.
pub const OBJ_PSEUDO: i64 = 0;
pub const OBJ_TEXTPRINT: i64 = 1;
pub const OBJ_SEEN: i64 = 2;
pub const OBJ_HID: i64 = 3;
pub const OBJ_SYSMEM: i64 = 4;
pub const OBJ_OTHER: i64 = 5;

/// The shipped palette and sample identities. The values are arbitrary non-null
/// addresses; only their equality is observed.
const BLACK_PALETTE_ADDR: usize = 0x2001;
const PALETTE_ADDR: usize = 0x2002;
const SCORE_FONT_ADDR: usize = 0x2003;
const LOADED_PALETTE_ADDR: usize = 0x1003;
const DUMMY_FONT_ADDR: usize = 0x1004;
const KANEFINL_ADDR: usize = 0x1001;
const LOOPIE6M_ADDR: usize = 0x1002;

// ---------------------------------------------------------------------------
// The translated globals. `generated.rs` writes and reads these through the
// same expressions the C++ unit uses.
// ---------------------------------------------------------------------------

pub static mut SEEN_BUFF: generated::GraphicBufferClass = generated::GraphicBufferClass {
    Width: 640,
    Height: 480,
    Buffer: std::ptr::null_mut(),
};
pub static mut HID_PAGE: generated::GraphicBufferClass = generated::GraphicBufferClass {
    Width: 640,
    Height: 480,
    Buffer: std::ptr::null_mut(),
};
pub static mut SYS_MEM_PAGE: generated::GraphicBufferClass = generated::GraphicBufferClass {
    Width: 320,
    Height: 200,
    Buffer: std::ptr::null_mut(),
};
pub static mut PSEUDO_SEEN_BUFF: *mut generated::GraphicBufferClass = std::ptr::null_mut();
pub static mut TEXT_PRINT_BUFFER: *mut generated::GraphicBufferClass = std::ptr::null_mut();
pub static mut BLIT_LIST: generated::TextBlitClass = generated::TextBlitClass {};
pub static mut SCORE_OBJS: [*mut generated::ScorePrintClass; 8] = [std::ptr::null_mut(); 8];
pub static mut SCORE: generated::ScoreClass = generated::ScoreClass {};

static mut KBD_OBJECT: generated::WWKeyboardClass = generated::WWKeyboardClass {
    MouseQX: 0,
    MouseQY: 0,
};

/// The value `_Kbd` holds in the shipped unit.
pub fn kbd() -> *mut generated::WWKeyboardClass {
    &raw mut KBD_OBJECT
}

pub static mut TEMPLE_IONED: bool = false;
pub static mut INTERPOLATION_PALETTE_CHANGED: bool = false;
pub static mut INTERPOLATION_PALETTE: *mut u8 = std::ptr::null_mut();
pub static mut BLACK_PALETTE: *mut u8 = BLACK_PALETTE_ADDR as *mut u8;
pub static mut PALETTE: *mut u8 = PALETTE_ADDR as *mut u8;
pub static mut SCORE_FONT_PTR: *const c_void = SCORE_FONT_ADDR as *const c_void;
pub static mut FONT_X_SPACING: i32 = 2;
pub static mut PRESERVE_VQA_SCREEN: i32 = 0;

// ---------------------------------------------------------------------------
// The scripted world. The harness sets it before each call.
// ---------------------------------------------------------------------------

static mut TRAILER_AVAILABLE: i32 = 1;
static mut CLOCK_TICKS: i64 = 2;
static mut KEYBOARD_FALSE_CALLS: i32 = 1;
static mut KANEFINL_PLAYING: i32 = 0;
static mut LOOPIE6M_PLAYING: i32 = 1;
static mut KEY_VALUE: i32 = KN_LMOUSE;
static mut MOUSE_X_VALUE: i32 = 200;
static mut MOUSE_Y_VALUE: i32 = 250;
static mut SAMPLE_COUNTER: i32 = 0;
static mut LOADED_PALETTE: *mut c_void = std::ptr::null_mut();

// ---------------------------------------------------------------------------
// The event recorder.
// ---------------------------------------------------------------------------

fn copy_text(dest: &mut [u8; 40], source: *const c_char) {
    for byte in dest.iter_mut() {
        *byte = 0;
    }
    if source.is_null() {
        return;
    }
    let mut i = 0;
    while i < 39 {
        let byte = unsafe { *source.add(i) };
        if byte == 0 {
            break;
        }
        dest[i] = byte as u8;
        i += 1;
    }
}

fn add_event(op: i32, text: *const c_char, args: &[i64]) {
    unsafe {
        let i = RECORD.Calls;
        if i < 0 || i as usize >= MAX_EVENTS {
            return;
        }
        let slot = i as usize;
        RECORD.Op[slot] = op;
        for (j, value) in args.iter().take(10).enumerate() {
            RECORD.A[slot][j] = *value;
        }
        copy_text(&mut RECORD.Text[slot], text);
        RECORD.Calls = i + 1;
    }
}

/// Clear the recorder. The C++ side does the same before every scenario.
pub fn reset_record() {
    unsafe {
        RECORD.Calls = 0;
        for i in 0..MAX_EVENTS {
            RECORD.Op[i] = 0;
            RECORD.A[i] = [0; 10];
            RECORD.Text[i] = [0; 40];
        }
        KBD_OBJECT.MouseQX = MOUSE_X_VALUE;
        KBD_OBJECT.MouseQY = MOUSE_Y_VALUE;
    }
}

/// A copy of the recorder for tests.
pub fn record() -> EventRecord {
    unsafe { RECORD }
}

fn object_id(object: *const generated::GraphicBufferClass) -> i64 {
    unsafe {
        if object == PSEUDO_SEEN_BUFF {
            OBJ_PSEUDO
        } else if object == TEXT_PRINT_BUFFER {
            OBJ_TEXTPRINT
        } else if object == &raw const SEEN_BUFF {
            OBJ_SEEN
        } else if object == &raw const HID_PAGE {
            OBJ_HID
        } else if object == &raw const SYS_MEM_PAGE {
            OBJ_SYSMEM
        } else {
            OBJ_OTHER
        }
    }
}

fn sample_id(sample: *const c_void) -> i64 {
    let value = sample as usize;
    if value == KANEFINL_ADDR {
        1
    } else if value == LOOPIE6M_ADDR {
        2
    } else {
        0
    }
}

fn set_script(
    temple_ioned: i32,
    trailer_available: i32,
    clock_ticks: i32,
    keyboard_false_calls: i32,
    kanefinl_playing: i32,
    loopie6m_playing: i32,
    key: i32,
    mouse_x: i32,
    mouse_y: i32,
) {
    unsafe {
        TEMPLE_IONED = temple_ioned != 0;
        TRAILER_AVAILABLE = trailer_available;
        CLOCK_TICKS = clock_ticks as i64;
        KEYBOARD_FALSE_CALLS = keyboard_false_calls;
        KANEFINL_PLAYING = kanefinl_playing;
        LOOPIE6M_PLAYING = loopie6m_playing;
        KEY_VALUE = key;
        MOUSE_X_VALUE = mouse_x;
        MOUSE_Y_VALUE = mouse_y;
        KBD_OBJECT.MouseQX = mouse_x;
        KBD_OBJECT.MouseQY = mouse_y;
        SAMPLE_COUNTER = 0;
        PSEUDO_SEEN_BUFF = std::ptr::null_mut();
        TEXT_PRINT_BUFFER = std::ptr::null_mut();
        FONT_X_SPACING = 2;
        PRESERVE_VQA_SCREEN = 0;
    }
}

/// Set the scripted world before a call. The differential harness uses the
/// C ABI twin of this.
#[allow(clippy::too_many_arguments)]
pub fn script(
    temple_ioned: i32,
    trailer_available: i32,
    clock_ticks: i32,
    keyboard_false_calls: i32,
    kanefinl_playing: i32,
    loopie6m_playing: i32,
    key: i32,
    mouse_x: i32,
    mouse_y: i32,
) {
    set_script(
        temple_ioned,
        trailer_available,
        clock_ticks,
        keyboard_false_calls,
        kanefinl_playing,
        loopie6m_playing,
        key,
        mouse_x,
        mouse_y,
    );
}

/// The shipped `FontXSpacing` after the call (`EXTERNS.H:180`).
pub fn font_x_spacing() -> i32 {
    unsafe { FONT_X_SPACING }
}

/// The shipped `PreserveVQAScreen` after the call (`EXTERNS.H:114`).
pub fn preserve_vqa() -> i32 {
    unsafe { PRESERVE_VQA_SCREEN }
}

// ---------------------------------------------------------------------------
// The typed API.
// ---------------------------------------------------------------------------

/// `GDI_Ending` (`ENDING.CPP:38-95`).
pub fn gdi_ending() {
    unsafe { generated::GDI_Ending_17() }
}

/// `Nod_Ending` (`ENDING.CPP:111-256`).
pub fn nod_ending() {
    unsafe { generated::Nod_Ending_23() }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_ending_td_gdi_ending() {
    gdi_ending();
}

#[no_mangle]
pub extern "C" fn cnc_ending_td_nod_ending() {
    nod_ending();
}

#[no_mangle]
pub extern "C" fn cnc_ending_td_record() -> *const EventRecord {
    unsafe { &raw const RECORD }
}

#[no_mangle]
pub extern "C" fn cnc_ending_td_record_reset() {
    reset_record();
}

#[no_mangle]
pub extern "C" fn cnc_ending_td_script(
    temple_ioned: i32,
    trailer_available: i32,
    clock_ticks: i32,
    keyboard_false_calls: i32,
    kanefinl_playing: i32,
    loopie6m_playing: i32,
    key: i32,
    mouse_x: i32,
    mouse_y: i32,
) {
    set_script(
        temple_ioned,
        trailer_available,
        clock_ticks,
        keyboard_false_calls,
        kanefinl_playing,
        loopie6m_playing,
        key,
        mouse_x,
        mouse_y,
    );
}

#[no_mangle]
pub extern "C" fn cnc_ending_td_get_font_x_spacing() -> i32 {
    unsafe { FONT_X_SPACING }
}

#[no_mangle]
pub extern "C" fn cnc_ending_td_get_preserve_vqa() -> i32 {
    unsafe { PRESERVE_VQA_SCREEN }
}

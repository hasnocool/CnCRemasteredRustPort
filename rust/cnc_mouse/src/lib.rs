//! `MouseClass` from `REDALERT/MOUSE.CPP` / `MOUSE.H` -- the Red Alert mouse
//! pointer: its animation table, its shape override/revert path, the
//! small-pointer switch, the per-frame animation step, the `MOUSE.SHP` load and
//! the new-scenario reset.
//!
//! `MOUSE.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **132 own live lines**. The `*Class`
//! names its live lines reach are `MouseClass` (the module), `ScrollClass` (its
//! base), `CDTimerClass` / `SystemTimerClass` (the static animation timer),
//! `RawFileClass` and `MixFileClass` (the shape-file load), and
//! `GraphicBufferClass` (two forward declarations that carry no body). The
//! closure is supplied by `cpp/extracted/mouse/mousestub.h`: the base's three
//! reached hooks, `FTIMER.H`'s countdown over a harness-owned tick source, and
//! the display/load calls as recorders.
//!
//! **The constants and the table are the whole risk.**
//!
//! * `MOUSE_COUNT` is **42** (`DEFINES.H:2590-2636`): `MOUSE_NORMAL` 0 through
//!   `MOUSE_CHRONO_DEST` 41. It is the `MouseControl` bound and every index is
//!   a `MouseType`.
//! * `MouseControl` (the shipped table at the bottom of `MOUSE.CPP`) fixes every
//!   start frame, frame count, frame rate, small frame and hotspot. The hotspots
//!   are the shipped `WD/2` and `HT/2` (`29/2`, `23/2`). Four entries are pinned
//!   by `patch_mouse_output.py`; the harness pins all 42.
//! * `MOUSE_NORMAL`'s small frame is **80** and its hotspot is `(0,0)`; the
//!   ordinary arrows have no small frame (`-1`), so `Override_Mouse_Shape`
//!   forces `wsmall` off for them.
//!
//! **The shipped animation quirks the harness pins.**
//!
//! * `Override_Mouse_Shape` and `Mouse_Small` choose `base + Frame/4`, but `AI`
//!   chooses `base + Frame` -- the two spellings of the same counter are
//!   different divisors.
//! * The first `Override_Mouse_Shape` call always succeeds because the
//!   function-local `startup` starts false; afterwards a change needs both a
//!   loaded shape file and a different shape or size.
//! * `AI` advances `Frame` **before** rebuilding the timer and modulo-wraps it
//!   by the entry's `FrameCount`.
//! * A small pointer with no small frame falls back to
//!   `MouseControl[MOUSE_NORMAL]` and frame `MOUSE_NORMAL`.
//! * `Override_Mouse_Shape`'s and `AI`'s `baseshp`/`baseframe` fall back to
//!   `StartFrame` when the chosen base frame is `-1`.
//! * `One_Time` takes `MOUSE.SHP` from the current directory when available,
//!   else from `MFCD::Retrieve`.
//!
//! `Load`/`Save` are declared in `MOUSE.H` but defined by `IOMAP.CPP`, outside
//! this unit, so there is nothing to translate for them.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicI32, AtomicI64, Ordering};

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
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::{MouseClass, MouseType};

/// The shipped `MouseType` values, as `unsigned char`-backed aliases.
pub const MOUSE_NORMAL: MouseType = 0;
pub const MOUSE_ENTER: MouseType = 19;
pub const MOUSE_DEPLOY: MouseType = 20;
pub const MOUSE_CAN_SELECT: MouseType = 21;
pub const MOUSE_CAN_ATTACK: MouseType = 22;
pub const MOUSE_AREA_GUARD: MouseType = 32;
pub const MOUSE_CHRONO_DEST: MouseType = 41;
/// `DEFINES.H:2635`: the table bound, not an index.
pub const MOUSE_COUNT: usize = 42;

/// `MOUSE.SHP` (`MOUSE.CPP:293`, `:297`, `:300`).
pub const MOUSE_SHAPES_FILE: &[u8] = b"MOUSE.SHP";

/// One `MouseControl` entry, copied out for the harness.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MouseControlEntry {
    pub StartFrame: i32,
    pub FrameCount: i32,
    pub FrameRate: i32,
    pub SmallFrame: i32,
    pub X: i32,
    pub Y: i32,
}

/// The display/load recorder. The layout is identical to the C++ recorder in
/// `cpp/extracted/mouse/mousestub.cpp`; the harness compares them field by
/// field.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DisplayRecord {
    pub ExtractCalls: i32,
    pub ExtractShape: [i32; 8],
    pub ExtractNull: [i32; 8],

    pub CursorCalls: i32,
    pub CursorX: [i32; 8],
    pub CursorY: [i32; 8],
    pub CursorPtr: [i64; 8],

    pub LoadCalls: i32,
    pub LoadAvailable: i32,
    pub LoadName: [u8; 16],

    pub MixCalls: i32,
    pub MixNull: i32,
    pub MixName: [u8; 16],
}

/// The `ScrollClass` recorder. Same layout as the C++ `CNC_Mouse_BaseRecord`.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BaseRecord {
    pub AICalls: i32,
    pub AIInput: [u32; 8],
    pub AIX: [i32; 8],
    pub AIY: [i32; 8],

    pub OneTimeCalls: i32,
    pub InitClearCalls: i32,
}

const RECORD_SLOTS: usize = 8;
const SHAPES_SENTINEL: usize = 0x10000;
const CURSOR_SENTINEL: usize = 0x20000;

static EMPTY_DISPLAY: DisplayRecord = DisplayRecord {
    ExtractCalls: 0,
    ExtractShape: [-1; 8],
    ExtractNull: [-1; 8],
    CursorCalls: 0,
    CursorX: [-1; 8],
    CursorY: [-1; 8],
    CursorPtr: [-1; 8],
    LoadCalls: 0,
    LoadAvailable: -1,
    LoadName: [0; 16],
    MixCalls: 0,
    MixNull: -1,
    MixName: [0; 16],
};

static EMPTY_BASE: BaseRecord = BaseRecord {
    AICalls: 0,
    AIInput: [0xFFFF_FFFF; 8],
    AIX: [-1; 8],
    AIY: [-1; 8],
    OneTimeCalls: 0,
    InitClearCalls: 0,
};

static TICKS: AtomicI64 = AtomicI64::new(0);
static FILE_AVAILABLE: AtomicI32 = AtomicI32::new(0);
static LOAD_NULL: AtomicI32 = AtomicI32::new(0);
static MIX_NULL: AtomicI32 = AtomicI32::new(0);

static mut DISPLAY: DisplayRecord = EMPTY_DISPLAY;
static mut BASE: BaseRecord = EMPTY_BASE;

/// `Get_Ticks` for the countdown timer. The harness owns the counter.
pub fn set_ticks(ticks: i64) {
    TICKS.store(ticks, Ordering::Relaxed);
}

pub fn ticks() -> i64 {
    TICKS.load(Ordering::Relaxed)
}

/// Whether `MOUSE.SHP` is present in the current directory (`One_Time`'s
/// `RawFileClass` branch).
pub fn set_file_available(available: bool) {
    FILE_AVAILABLE.store(available as i32, Ordering::Relaxed);
}

/// Whether `Load_Alloc_Data` returns null (a failed current-directory load).
pub fn set_load_null(null: bool) {
    LOAD_NULL.store(null as i32, Ordering::Relaxed);
}

/// Whether `MFCD::Retrieve` returns null (a failed mix lookup).
pub fn set_mix_null(null: bool) {
    MIX_NULL.store(null as i32, Ordering::Relaxed);
}

fn copy_name(dest: &mut [u8; 16], src: *const c_char) {
    let mut i = 0;
    if !src.is_null() {
        while i < 15 {
            let ch = unsafe { *src.add(i) } as u8;
            if ch == 0 {
                break;
            }
            dest[i] = ch;
            i += 1;
        }
    }
    dest[i] = 0;
}

// ---------------------------------------------------------------------------
// The closure hooks the generated code calls. Each mirrors the recorder body in
// `cpp/extracted/mouse/mousestub.cpp`.
// ---------------------------------------------------------------------------

pub fn rec_ticks() -> i64 {
    ticks()
}

pub fn rec_file_name(name: *const c_char) {
    unsafe {
        copy_name(&mut (*(&raw mut DISPLAY)).LoadName, name);
    }
}

pub fn rec_file_available() -> i32 {
    FILE_AVAILABLE.load(Ordering::Relaxed)
}

pub fn rec_load_alloc_data() -> *mut c_void {
    unsafe {
        let record = &raw mut DISPLAY;
        (*record).LoadCalls += 1;
        (*record).LoadAvailable = rec_file_available();
    }
    if LOAD_NULL.load(Ordering::Relaxed) != 0 {
        return std::ptr::null_mut();
    }
    SHAPES_SENTINEL as *mut c_void
}

pub fn rec_mix_retrieve(name: *const c_char) -> *const c_void {
    unsafe {
        let record = &raw mut DISPLAY;
        (*record).MixCalls += 1;
        (*record).MixNull = MIX_NULL.load(Ordering::Relaxed);
        copy_name(&mut (*record).MixName, name);
    }
    if MIX_NULL.load(Ordering::Relaxed) != 0 {
        return std::ptr::null();
    }
    SHAPES_SENTINEL as *const c_void
}

pub fn rec_extract_shape(buffer: *const c_void, shape: i32) -> *mut c_void {
    unsafe {
        let record = &raw mut DISPLAY;
        let index = (*record).ExtractCalls as usize;
        if index < RECORD_SLOTS {
            (*record).ExtractShape[index] = shape;
            (*record).ExtractNull[index] = buffer.is_null() as i32;
        }
        (*record).ExtractCalls += 1;
    }
    if buffer.is_null() {
        return std::ptr::null_mut();
    }
    (CURSOR_SENTINEL + shape as usize) as *mut c_void
}

pub fn rec_set_mouse_cursor(hotx: i32, hoty: i32, cursor: *mut c_void) -> *mut c_void {
    unsafe {
        let record = &raw mut DISPLAY;
        let index = (*record).CursorCalls as usize;
        if index < RECORD_SLOTS {
            (*record).CursorX[index] = hotx;
            (*record).CursorY[index] = hoty;
            (*record).CursorPtr[index] = cursor as i64;
        }
        (*record).CursorCalls += 1;
    }
    cursor
}

pub fn rec_scroll_ai(input: u32, x: i32, y: i32) {
    unsafe {
        let record = &raw mut BASE;
        let index = (*record).AICalls as usize;
        if index < RECORD_SLOTS {
            (*record).AIInput[index] = input;
            (*record).AIX[index] = x;
            (*record).AIY[index] = y;
        }
        (*record).AICalls += 1;
    }
}

pub fn rec_scroll_one_time() {
    unsafe {
        (*(&raw mut BASE)).OneTimeCalls += 1;
    }
}

pub fn rec_scroll_init_clear() {
    unsafe {
        (*(&raw mut BASE)).InitClearCalls += 1;
    }
}

// ---------------------------------------------------------------------------
// The shipped object.
// ---------------------------------------------------------------------------

/// A shipped `MouseClass`. The statics (`MouseShapes`, `Timer`, `MouseControl`,
/// and the function-local `startup`) are process-global in the shipped code, so
/// they are crate globals here too.
pub struct Mouse {
    raw: MouseClass,
}

impl Mouse {
    /// `MouseClass::MouseClass(void)` (`MOUSE.CPP:71-76`). The shipped object
    /// has static storage in the game, so its unmentioned fields are zero; the
    /// wrapper zeroes before constructing to match that.
    pub fn new() -> Self {
        let mut raw: MouseClass = unsafe { std::mem::zeroed() };
        unsafe { MouseClass::construct(&mut raw) };
        Self { raw }
    }

    /// `Set_Default_Mouse(mouse, size)` (`MOUSE.CPP:94-100`).
    pub fn set_default_mouse(&mut self, mouse: MouseType, small: bool) {
        unsafe { self.raw.Set_Default_Mouse(mouse, small) }
    }

    /// `Revert_Mouse_Shape()` (`MOUSE.CPP:118-120`).
    pub fn revert_mouse_shape(&mut self) {
        unsafe { self.raw.Revert_Mouse_Shape() }
    }

    /// `Mouse_Small(wsmall)` (`MOUSE.CPP:140-164`).
    pub fn mouse_small(&mut self, small: bool) {
        unsafe { self.raw.Mouse_Small(small) }
    }

    /// `Override_Mouse_Shape(mouse, wsmall)` (`MOUSE.CPP:187-236`): did the
    /// shape change?
    pub fn override_mouse_shape(&mut self, mouse: MouseType, small: bool) -> bool {
        unsafe { self.raw.Override_Mouse_Shape(mouse, small) }
    }

    /// `One_Time()` (`MOUSE.CPP:284-302`).
    pub fn one_time(&mut self) {
        unsafe { self.raw.One_Time() }
    }

    /// `Init_Clear()` (`MOUSE.CPP:320-325`).
    pub fn init_clear(&mut self) {
        unsafe { self.raw.Init_Clear() }
    }

    /// `AI(input, x, y)` (`MOUSE.CPP:248-270`): one animation step, then the
    /// base input hook. Returns the key unchanged.
    pub fn ai(&mut self, input: u32, x: i32, y: i32) -> u32 {
        let mut key: u32 = input;
        unsafe { self.raw.AI(&mut key, x, y) };
        key
    }

    /// `Get_Mouse_Shape()` (`MOUSE.H:55`).
    pub fn get_mouse_shape(&self) -> MouseType {
        unsafe { self.raw.Get_Mouse_Shape() }
    }

    pub fn current_shape(&self) -> MouseType {
        unsafe { self.raw.current_shape() }
    }

    pub fn normal_shape(&self) -> MouseType {
        unsafe { self.raw.normal_shape() }
    }

    pub fn is_small(&self) -> bool {
        unsafe { self.raw.is_small() != 0 }
    }

    pub fn frame(&self) -> i32 {
        unsafe { self.raw.frame() }
    }
}

impl Default for Mouse {
    fn default() -> Self {
        Self::new()
    }
}

/// One `MouseControl` entry. The table is process-global, as the shipped static
/// array is.
pub fn mouse_control(index: usize) -> MouseControlEntry {
    let table = unsafe { generated::MouseControl_2_get() };
    let entry = table[index];
    MouseControlEntry {
        StartFrame: entry.StartFrame,
        FrameCount: entry.FrameCount,
        FrameRate: entry.FrameRate,
        SmallFrame: entry.SmallFrame,
        X: entry.X,
        Y: entry.Y,
    }
}

/// A copy of the display/load recorder.
pub fn display_record() -> DisplayRecord {
    unsafe { *(&raw const DISPLAY) }
}

/// Clear the display/load recorder to its sentinel state.
pub fn reset_display_record() {
    unsafe {
        *(&raw mut DISPLAY) = EMPTY_DISPLAY;
    }
}

/// A copy of the base (`ScrollClass`) recorder.
pub fn base_record() -> BaseRecord {
    unsafe { *(&raw const BASE) }
}

/// Clear the base recorder to its sentinel state.
pub fn reset_base_record() {
    unsafe {
        *(&raw mut BASE) = EMPTY_BASE;
    }
}

/// The process-global `MouseShapes` pointer; null until `One_Time` loads it.
pub fn mouse_shapes() -> *const c_void {
    unsafe { *generated::MouseShapes_1_get() }
}

/// Reset the animation timer the way the shipped `Timer = 0` initialisation and
/// the C++ harness's `Timer = CDTimerClass<SystemTimerClass>()` construct it.
pub fn reset_timer() {
    unsafe { generated::test_reset_timer() }
}

/// Reset the loaded-shapes pointer.
pub fn reset_shapes() {
    unsafe { generated::test_reset_shapes() }
}

/// Reset the process-global statics (the shipped `startup` flag, the shapes
/// pointer and the animation timer). The differential harness does not use it
/// -- it drives the C++ reference's own function-local `startup` in lockstep --
/// but the crate's tests need a known start regardless of order.
pub fn test_reset_statics() {
    unsafe { generated::test_reset_statics() }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_mouse_create() -> *mut Mouse {
    Box::into_raw(Box::new(Mouse::new()))
}

/// # Safety
/// `mouse` must be a pointer returned by `cnc_mouse_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mouse_destroy(mouse: *mut Mouse) {
    if !mouse.is_null() {
        drop(Box::from_raw(mouse));
    }
}

/// # Safety
/// `mouse` must be a live pointer from `cnc_mouse_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mouse_one_time(mouse: *mut Mouse) {
    (*mouse).one_time();
}

/// # Safety
/// `mouse` must be a live pointer from `cnc_mouse_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mouse_init_clear(mouse: *mut Mouse) {
    (*mouse).init_clear();
}

/// # Safety
/// `mouse` must be a live pointer from `cnc_mouse_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mouse_ai(mouse: *mut Mouse, input: u32, x: i32, y: i32) -> u32 {
    (*mouse).ai(input, x, y)
}

/// # Safety
/// `mouse` must be a live pointer from `cnc_mouse_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mouse_override_mouse_shape(
    mouse: *mut Mouse,
    shape: i32,
    small: i32,
) -> i32 {
    (*mouse).override_mouse_shape(shape as MouseType, small != 0) as i32
}

/// # Safety
/// `mouse` must be a live pointer from `cnc_mouse_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mouse_revert_mouse_shape(mouse: *mut Mouse) {
    (*mouse).revert_mouse_shape();
}

/// # Safety
/// `mouse` must be a live pointer from `cnc_mouse_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mouse_mouse_small(mouse: *mut Mouse, small: i32) {
    (*mouse).mouse_small(small != 0);
}

/// # Safety
/// `mouse` must be a live pointer from `cnc_mouse_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mouse_set_default_mouse(mouse: *mut Mouse, shape: i32, small: i32) {
    (*mouse).set_default_mouse(shape as MouseType, small != 0);
}

/// # Safety
/// `mouse` must be a live pointer from `cnc_mouse_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mouse_get_mouse_shape(mouse: *mut Mouse) -> i32 {
    (*mouse).get_mouse_shape() as i32
}

/// # Safety
/// `mouse` must be a live pointer from `cnc_mouse_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mouse_current_shape(mouse: *mut Mouse) -> i32 {
    (*mouse).current_shape() as i32
}

/// # Safety
/// `mouse` must be a live pointer from `cnc_mouse_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mouse_normal_shape(mouse: *mut Mouse) -> i32 {
    (*mouse).normal_shape() as i32
}

/// # Safety
/// `mouse` must be a live pointer from `cnc_mouse_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mouse_is_small(mouse: *mut Mouse) -> i32 {
    (*mouse).is_small() as i32
}

/// # Safety
/// `mouse` must be a live pointer from `cnc_mouse_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_mouse_frame(mouse: *mut Mouse) -> i32 {
    (*mouse).frame()
}

#[no_mangle]
pub extern "C" fn cnc_mouse_set_ticks(value: i64) {
    set_ticks(value);
}

#[no_mangle]
pub extern "C" fn cnc_mouse_set_file_available(value: i32) {
    set_file_available(value != 0);
}

#[no_mangle]
pub extern "C" fn cnc_mouse_set_load_null(value: i32) {
    set_load_null(value != 0);
}

#[no_mangle]
pub extern "C" fn cnc_mouse_set_mix_null(value: i32) {
    set_mix_null(value != 0);
}

#[no_mangle]
pub extern "C" fn cnc_mouse_display_reset() {
    reset_display_record();
}

#[no_mangle]
pub extern "C" fn cnc_mouse_base_reset() {
    reset_base_record();
}

#[no_mangle]
pub extern "C" fn cnc_mouse_display_record() -> *const DisplayRecord {
    (&raw const DISPLAY) as *const DisplayRecord
}

#[no_mangle]
pub extern "C" fn cnc_mouse_base_record() -> *const BaseRecord {
    (&raw const BASE) as *const BaseRecord
}

#[no_mangle]
pub extern "C" fn cnc_mouse_reset_timer() {
    reset_timer();
}

#[no_mangle]
pub extern "C" fn cnc_mouse_reset_shapes() {
    reset_shapes();
}

#[no_mangle]
pub extern "C" fn cnc_mouse_control_start_frame(index: i32) -> i32 {
    mouse_control(index as usize).StartFrame
}

#[no_mangle]
pub extern "C" fn cnc_mouse_control_frame_count(index: i32) -> i32 {
    mouse_control(index as usize).FrameCount
}

#[no_mangle]
pub extern "C" fn cnc_mouse_control_frame_rate(index: i32) -> i32 {
    mouse_control(index as usize).FrameRate
}

#[no_mangle]
pub extern "C" fn cnc_mouse_control_small_frame(index: i32) -> i32 {
    mouse_control(index as usize).SmallFrame
}

#[no_mangle]
pub extern "C" fn cnc_mouse_control_x(index: i32) -> i32 {
    mouse_control(index as usize).X
}

#[no_mangle]
pub extern "C" fn cnc_mouse_control_y(index: i32) -> i32 {
    mouse_control(index as usize).Y
}

#[no_mangle]
pub extern "C" fn cnc_mouse_shapes_is_null() -> i32 {
    mouse_shapes().is_null() as i32
}

//! `ScrollClass` from `TIBERIANDAWN/SCROLL.CPP` / `SCROLL.H` -- the map
//! scroll's autoscroll flag, its static `CountDownTimerClass` and the four
//! inherited input hooks.
//!
//! `SCROLL.CPP` includes `function.h`, the umbrella that pulls in the whole
//! game. Measured: the unit is **25 own live lines** -- the static counter
//! definition, the constructor, `AI`, `Set_Autoscroll` and the inline
//! `Init_IO` -- and the three `*Class` names it reaches are `ScrollClass` (the
//! module), `HelpClass` (its base) and `CountDownTimerClass` (the type of the
//! static counter). The base is supplied by `scrollstub.h` de-virtualised; the
//! clock is the narrowed `CountDownTimerClass` over `TimerClass`
//! (`WIN32LIB/TIMER.H`), transcribed in `scrollstub.cpp`.
//!
//! **The shipped behaviour is four values and an ordering.**
//!
//! * `SCROLL_DELAY` is the unconditional **1** (`SCROLL.CPP:41`).
//! * The constructor starts autoscroll on, arms the static counter with
//!   `Counter.Set(SCROLL_DELAY)`, clears `Inertia` and calls `Counter.Start()`
//!   (`SCROLL.CPP:60-66`).
//! * `Set_Autoscroll(-1)` toggles, any other value assigns, and it returns the
//!   **old** flag (`SCROLL.CPP:238-252`).
//! * `AI` is a single forward to `HelpClass::AI(input, x, y)` -- every
//!   scrolling branch above it is compiled out by the shipped `#if 0`
//!   (`SCROLL.CPP:90-214`) -- and `Init_IO` resets the counter to 0 **before**
//!   calling `HelpClass::Init_IO()` (`SCROLL.H:74`). `Code_Pointers` and
//!   `Decode_Pointers` chain to the base (`IOMAP.CPP:569-596`).
//!
//! The clock's tick source is the harness's writable knob, the same seam the
//! `cnc_connect` crate uses for `TickCount`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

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

pub use generated::CNC_Scroll_BaseRecord as BaseRecord;

/// `SCROLL.CPP:41`: the shipped unconditional delay.
pub const SCROLL_DELAY: i32 = 1; // cnc_long pin: long -> i32

/// `WIN32LIB/KEYBOARD.H`'s `KeyNumType`; the harness forwards raw values.
pub const KN_NONE: u32 = 0;
pub const KN_BUTTON: u32 = 0x8000;

/// A copy of the base hook record. The storage is process-global, as the
/// shipped `HelpClass` object state is.
pub fn base_record() -> BaseRecord {
    unsafe { std::ptr::read(generated::cnc_scroll_td_base_record()) }
}

/// Clear the base hook record and put a sentinel in every argument slot, so an
/// unrecorded call can never be mistaken for a forwarded zero.
pub fn reset_base_record() {
    unsafe { generated::cnc_scroll_td_base_reset() }
}

/// The static `ScrollClass::Counter` (`SCROLL.CPP:43`).
pub fn counter() -> i32 {
    unsafe { generated::cnc_scroll_td_counter() }
}

/// Set the clock's tick source, beside the read the C++ stub mirrors.
pub fn set_ticks(ticks: i32) {
    unsafe { generated::cnc_scroll_td_set_ticks(ticks) }
}

pub fn ticks() -> i32 {
    unsafe { generated::cnc_scroll_td_get_ticks() }
}

/// The shipped scroll object: the two own fields and the reached members.
pub struct Scroll {
    raw: generated::ScrollClass,
}

impl Scroll {
    /// `ScrollClass::ScrollClass(void)` from `SCROLL.CPP:60-66`: autoscroll on,
    /// the static counter armed to `SCROLL_DELAY` and started, inertia zero.
    pub fn new() -> Self {
        let mut raw: generated::ScrollClass = unsafe { std::mem::zeroed() };
        unsafe { generated::ScrollClass::construct_0(&mut raw) };
        Self { raw }
    }

    /// `Set_Autoscroll(control)`: returns the old flag, toggles on `-1`, and
    /// assigns any other value.
    pub fn set_autoscroll(&mut self, control: i32) -> bool {
        unsafe { generated::ScrollClass::Set_Autoscroll(&mut self.raw, control) }
    }

    /// `ScrollClass::AI(input, x, y)`: forwards the key by reference to the
    /// base hook and returns it unchanged. The recorder sees the arguments.
    pub fn ai(&mut self, input: u32, x: i32, y: i32) -> u32 {
        let mut key = input;
        unsafe { generated::ScrollClass::AI(&mut self.raw, &mut key, x, y) };
        key
    }

    /// `ScrollClass::Init_IO()`: the counter store precedes the base hook.
    pub fn init_io(&mut self) {
        unsafe { generated::ScrollClass::Init_IO(&mut self.raw) }
    }

    /// `ScrollClass::Code_Pointers()`: the base hook follows the override.
    pub fn code_pointers(&mut self) {
        unsafe { generated::ScrollClass::Code_Pointers(&mut self.raw) }
    }

    /// `ScrollClass::Decode_Pointers()`: the base hook follows the override.
    pub fn decode_pointers(&mut self) {
        unsafe { generated::ScrollClass::Decode_Pointers(&mut self.raw) }
    }

    pub fn is_auto_scroll(&self) -> bool {
        unsafe { generated::cnc_scroll_td_get_auto_scroll(&self.raw) }
    }

    pub fn inertia(&self) -> i32 {
        unsafe { generated::cnc_scroll_td_get_inertia(&self.raw) }
    }

    /// The process-global counter, as the shipped static.
    pub fn counter(&self) -> i32 {
        counter()
    }
}

impl Default for Scroll {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_scroll_td_create() -> *mut Scroll {
    Box::into_raw(Box::new(Scroll::new()))
}

/// # Safety
/// `scroll` must come from `cnc_scroll_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_td_destroy(scroll: *mut Scroll) {
    if !scroll.is_null() {
        drop(Box::from_raw(scroll));
    }
}

/// # Safety
/// `scroll` must be a live pointer from `cnc_scroll_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_td_set_autoscroll(scroll: *mut Scroll, control: i32) -> i32 {
    if scroll.is_null() {
        return 0;
    }
    (*scroll).set_autoscroll(control) as i32
}

/// # Safety
/// `scroll` must be a live pointer from `cnc_scroll_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_td_ai(scroll: *mut Scroll, input: u32, x: i32, y: i32) -> u32 {
    if scroll.is_null() {
        return input;
    }
    (*scroll).ai(input, x, y)
}

/// # Safety
/// `scroll` must be a live pointer from `cnc_scroll_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_td_init_io(scroll: *mut Scroll) {
    if !scroll.is_null() {
        (*scroll).init_io();
    }
}

/// # Safety
/// `scroll` must be a live pointer from `cnc_scroll_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_td_code_pointers(scroll: *mut Scroll) {
    if !scroll.is_null() {
        (*scroll).code_pointers();
    }
}

/// # Safety
/// `scroll` must be a live pointer from `cnc_scroll_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_td_decode_pointers(scroll: *mut Scroll) {
    if !scroll.is_null() {
        (*scroll).decode_pointers();
    }
}

/// # Safety
/// `scroll` must be a live pointer from `cnc_scroll_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_td_get_auto_scroll(scroll: *const Scroll) -> i32 {
    if scroll.is_null() {
        return 0;
    }
    (*scroll).is_auto_scroll() as i32
}

/// # Safety
/// `scroll` must be a live pointer from `cnc_scroll_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_td_get_inertia(scroll: *const Scroll) -> i32 {
    if scroll.is_null() {
        return 0;
    }
    (*scroll).inertia()
}

#[no_mangle]
pub extern "C" fn cnc_scroll_td_counter() -> i32 {
    counter()
}

#[no_mangle]
pub extern "C" fn cnc_scroll_td_base_record() -> *const BaseRecord {
    unsafe { generated::cnc_scroll_td_base_record() }
}

#[no_mangle]
pub extern "C" fn cnc_scroll_td_base_reset() {
    reset_base_record();
}

#[no_mangle]
pub extern "C" fn cnc_scroll_td_set_ticks(value: i32) {
    set_ticks(value);
}

#[no_mangle]
pub extern "C" fn cnc_scroll_td_get_ticks() -> i32 {
    ticks()
}

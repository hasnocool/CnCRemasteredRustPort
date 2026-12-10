//! `ScrollClass` from `REDALERT/SCROLL.CPP` / `SCROLL.H` -- the map scroll's
//! autoscroll flag, its static delay counter and its two inherited input
//! hooks.
//!
//! `SCROLL.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **24 own live lines** -- the static
//! counter definition, the constructor, `AI` and `Set_Autoscroll` -- and the
//! two `*Class` names it reaches are `ScrollClass` (the module) and
//! `HelpClass` (its base); `CDTimerClass`/`SystemTimerClass` are the type of
//! the static counter. The base is supplied by `scrollstub.h` de-virtualised:
//! the constructor plus the two reached members, `AI` (`HELP.CPP:161-196`) and
//! `Init_IO` (`SIDEBAR.CPP:300-345`), recorded in `scrollstub.cpp` because the
//! help/tab/sidebar chain behind them is UI state outside this unit.
//!
//! **The shipped behaviour is three values and an ordering.**
//!
//! * `SCROLL_DELAY` is **1** in the shipped Win32 build (`SCROLL.CPP:38-42`);
//!   the constructor arms the static counter to it, starts autoscroll on, and
//!   clears `Inertia` to 0 (`SCROLL.CPP:56-59`).
//! * `Set_Autoscroll(-1)` toggles, any other value assigns, and it returns the
//!   **old** flag (`SCROLL.CPP:238-255`).
//! * `AI` is a single forward to `HelpClass::AI(input, x, y)` -- every
//!   scrolling branch above it is compiled out by the shipped `#if 0`
//!   (`SCROLL.CPP:121-216`) -- and `Init_IO` resets the static counter to 0
//!   **before** calling `HelpClass::Init_IO()` (`SCROLL.H:68`).
//!
//! The base recorder observes the forwarded arguments and the base-call count;
//! it does not model the tab/sidebar input chain, which is display state.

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

/// `SCROLL.CPP:38-42`: the shipped Win32 delay.
pub const SCROLL_DELAY: u32 = 1;

/// `WIN32LIB/KEYBOARD.H`'s `KeyNumType`; the harness forwards raw values.
pub const KN_NONE: u32 = 0;
pub const KN_BUTTON: u32 = 0x8000;

/// A copy of the base hook record. The storage is process-global, as the
/// shipped `HelpClass` object state is.
pub fn base_record() -> BaseRecord {
    unsafe { std::ptr::read(generated::cnc_scroll_base_record()) }
}

/// Clear the base hook record and put a sentinel in every argument slot, so an
/// unrecorded call can never be mistaken for a forwarded zero.
pub fn reset_base_record() {
    unsafe { generated::cnc_scroll_base_reset() }
}

/// The static `ScrollClass::Counter` (`FTIMER.H:460-491`).
pub fn counter() -> u32 {
    unsafe { generated::cnc_scroll_counter() }
}

/// The shipped scroll object: the two own fields and the two reached members.
pub struct Scroll {
    raw: generated::ScrollClass,
}

impl Scroll {
    /// `ScrollClass::ScrollClass(void)` from `SCROLL.CPP:56-59`: autoscroll on,
    /// the static counter armed to `SCROLL_DELAY`, inertia zero.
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

    pub fn is_auto_scroll(&self) -> bool {
        unsafe { generated::cnc_scroll_get_auto_scroll(&self.raw) }
    }

    pub fn inertia(&self) -> i32 {
        unsafe { generated::cnc_scroll_get_inertia(&self.raw) }
    }

    /// The process-global counter, as the shipped static.
    pub fn counter(&self) -> u32 {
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
pub extern "C" fn cnc_scroll_create() -> *mut Scroll {
    Box::into_raw(Box::new(Scroll::new()))
}

/// # Safety
/// `scroll` must come from `cnc_scroll_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_destroy(scroll: *mut Scroll) {
    if !scroll.is_null() {
        drop(Box::from_raw(scroll));
    }
}

/// # Safety
/// `scroll` must be a live pointer from `cnc_scroll_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_set_autoscroll(scroll: *mut Scroll, control: i32) -> i32 {
    if scroll.is_null() {
        return 0;
    }
    (*scroll).set_autoscroll(control) as i32
}

/// # Safety
/// `scroll` must be a live pointer from `cnc_scroll_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_ai(scroll: *mut Scroll, input: u32, x: i32, y: i32) -> u32 {
    if scroll.is_null() {
        return input;
    }
    (*scroll).ai(input, x, y)
}

/// # Safety
/// `scroll` must be a live pointer from `cnc_scroll_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_init_io(scroll: *mut Scroll) {
    if !scroll.is_null() {
        (*scroll).init_io();
    }
}

/// # Safety
/// `scroll` must be a live pointer from `cnc_scroll_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_get_auto_scroll(scroll: *const Scroll) -> i32 {
    (*scroll).is_auto_scroll() as i32
}

/// # Safety
/// `scroll` must be a live pointer from `cnc_scroll_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_scroll_get_inertia(scroll: *const Scroll) -> i32 {
    (*scroll).inertia()
}

#[no_mangle]
pub extern "C" fn cnc_scroll_counter() -> u32 {
    counter()
}

#[no_mangle]
pub extern "C" fn cnc_scroll_base_record() -> *const BaseRecord {
    unsafe { generated::cnc_scroll_base_record() }
}

#[no_mangle]
pub extern "C" fn cnc_scroll_base_reset() {
    reset_base_record();
}

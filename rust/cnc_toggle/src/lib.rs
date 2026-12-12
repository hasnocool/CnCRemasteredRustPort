//! `ToggleClass` from `REDALERT/TOGGLE.CPP` / `TOGGLE.H`.
//!
//! `TOGGLE.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **55 own live lines**, and its live
//! bodies are the constructor, `Turn_On`, `Turn_Off` and the overridden
//! `Action`. The two `*Class` names it reaches are `ToggleClass` (the module)
//! and `ControlClass` (its base). The base is supplied by `togglestub.h` with
//! the shipped constructor, `Action`, `Sticky_Process`, `Flag_To_Redraw` and
//! `Draw_Me`, and with `GadgetClass`'s reached members flattened in. Its
//! one-bit fields are full-width here because this unit only reads and writes
//! them as booleans.
//!
//! **The constants are the whole risk.** `LEFTPRESS` is **1** and
//! `LEFTRELEASE` is **4** (`GADGET.H:102-107`); `KN_NONE` is **0** and
//! `KN_BUTTON` is `WWKEY_BTN_BIT` = **0x8000** (`KEY.H:63`, `KEY.H:535,649`).
//! The toggle's own constructor passes the sticky left-button pair
//! (`TOGGLE.CPP:62-68`). `patch_toggle_output.py` asserts each value and the
//! harness pins the resulting state on both sides.
//!
//! The cursor is the only external input this unit reads. `Get_Mouse_X` /
//! `Get_Mouse_Y` route onto the recorded cursor below, so the differential
//! harness drives the same position into both implementations.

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

/// `GADGET.H:102-107`'s flags, the two this unit tests.
pub const LEFTPRESS: u32 = 1;
pub const LEFTRELEASE: u32 = 4;
pub const RIGHTPRESS: u32 = 16;

/// `KEY.H:63,535,649`: the pseudo-key this control returns.
pub const KN_NONE: u32 = 0;
pub const KN_BUTTON: u32 = 0x8000;

/// The shipped `Checker`/toggle constructor's flags (`TOGGLE.CPP:63`).
pub const TOGGLE_FLAGS: u32 = LEFTPRESS | LEFTRELEASE;

// ---------------------------------------------------------------------------
// The mouse cursor the base closure reads (`WIN32LIB/MOUSE.H:120-121`).
// ---------------------------------------------------------------------------

static mut MOUSE_X: i32 = 0;
static mut MOUSE_Y: i32 = 0;

/// Put the recorded cursor at `x, y`.
pub fn set_mouse(x: i32, y: i32) {
    unsafe {
        MOUSE_X = x;
        MOUSE_Y = y;
    }
}

/// The recorded cursor, for tests and the C ABI read.
pub fn mouse() -> (i32, i32) {
    unsafe { (MOUSE_X, MOUSE_Y) }
}

pub(crate) fn get_mouse_x() -> i32 {
    unsafe { MOUSE_X }
}

pub(crate) fn get_mouse_y() -> i32 {
    unsafe { MOUSE_Y }
}

/// Clear the shipped static sticky pointer. The differential harness runs
/// many objects through one process; this keeps a dropped object's address
/// from being compared against the next one.
pub fn reset_stuck_on() {
    unsafe {
        generated::StuckOn_1 = std::ptr::null_mut();
    }
}

/// Is the shipped static sticky pointer set?
pub fn stuck_on_is_set() -> bool {
    unsafe { !generated::StuckOn_1.is_null() }
}

/// A toggle button: the shipped constructor's state and its three methods.
pub struct Toggle {
    raw: generated::ToggleClass,
}

impl Toggle {
    /// `ToggleClass(unsigned id, int x, int y, int w, int h)`: a sticky
    /// left-button toggle at `x, y`, up and off (`TOGGLE.CPP:62-68`).
    pub fn new(id: u32, x: i32, y: i32, w: i32, h: i32) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::ToggleClass::construct(&mut raw, id, x, y, w, h) };
        Self { raw }
    }

    /// `Turn_On`: set the on bit and flag a redraw (`TOGGLE.CPP:86-90`).
    pub fn turn_on(&mut self) {
        unsafe { generated::ToggleClass::Turn_On(&mut self.raw) }
    }

    /// `Turn_Off`: clear the on bit and flag a redraw (`TOGGLE.CPP:108-112`).
    pub fn turn_off(&mut self) {
        unsafe { generated::ToggleClass::Turn_Off(&mut self.raw) }
    }

    /// `Action(flags, key)`: the forced-call hover update, sticky processing,
    /// the left press/release handling, and the base action
    /// (`TOGGLE.CPP:137-194`).
    pub fn action(&mut self, flags: u32, key: &mut u32) -> bool {
        unsafe { generated::ToggleClass::Action(&mut self.raw, flags, key as *mut u32) != 0 }
    }

    pub fn id(&self) -> u32 {
        self.raw.ID
    }

    pub fn x(&self) -> i32 {
        self.raw.X
    }

    pub fn y(&self) -> i32 {
        self.raw.Y
    }

    pub fn width(&self) -> i32 {
        self.raw.Width
    }

    pub fn height(&self) -> i32 {
        self.raw.Height
    }

    pub fn flags(&self) -> u32 {
        self.raw.Flags
    }

    pub fn is_pressed(&self) -> bool {
        self.raw.get_IsPressed() != 0
    }

    pub fn is_on(&self) -> bool {
        self.raw.get_IsOn() != 0
    }

    pub fn is_toggle_type(&self) -> bool {
        self.raw.get_IsToggleType() != 0
    }

    pub fn set_toggle_type(&mut self, on: bool) {
        self.raw.set_IsToggleType(on as u32);
    }

    pub fn is_to_repaint(&self) -> bool {
        self.raw.IsToRepaint != 0
    }

    pub fn is_sticky(&self) -> bool {
        self.raw.IsSticky != 0
    }

    pub fn is_disabled(&self) -> bool {
        self.raw.IsDisabled != 0
    }
}

impl Default for Toggle {
    fn default() -> Self {
        Self::new(0, 0, 0, 0, 0)
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_toggle_create(id: u32, x: i32, y: i32, w: i32, h: i32) -> *mut Toggle {
    Box::into_raw(Box::new(Toggle::new(id, x, y, w, h)))
}

/// # Safety
/// `toggle` must come from `cnc_toggle_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_destroy(toggle: *mut Toggle) {
    if !toggle.is_null() {
        drop(Box::from_raw(toggle));
    }
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_action(toggle: *mut Toggle, flags: u32, key: *mut u32) -> i32 {
    if toggle.is_null() || key.is_null() {
        return 0;
    }
    (*toggle).action(flags, &mut *key) as i32
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_turn_on(toggle: *mut Toggle) {
    if !toggle.is_null() {
        (*toggle).turn_on();
    }
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_turn_off(toggle: *mut Toggle) {
    if !toggle.is_null() {
        (*toggle).turn_off();
    }
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_set_toggle_type(toggle: *mut Toggle, on: i32) {
    if !toggle.is_null() {
        (*toggle).set_toggle_type(on != 0);
    }
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_get_pressed(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).is_pressed() as i32
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_get_on(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).is_on() as i32
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_get_toggle_type(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).is_toggle_type() as i32
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_get_to_repaint(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).is_to_repaint() as i32
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_get_sticky(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).is_sticky() as i32
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_get_disabled(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).is_disabled() as i32
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_get_flags(toggle: *mut Toggle) -> u32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).flags()
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_get_id(toggle: *mut Toggle) -> u32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).id()
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_get_x(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).x()
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_get_y(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).y()
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_get_width(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).width()
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_get_height(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).height()
}

#[no_mangle]
pub extern "C" fn cnc_toggle_set_mouse(x: i32, y: i32) {
    set_mouse(x, y);
}

#[no_mangle]
pub extern "C" fn cnc_toggle_reset_stuck_on() {
    reset_stuck_on();
}

#[no_mangle]
pub extern "C" fn cnc_toggle_stuck_on() -> i32 {
    stuck_on_is_set() as i32
}

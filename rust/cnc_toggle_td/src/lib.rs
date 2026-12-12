//! `ToggleClass` from `TIBERIANDAWN/TOGGLE.CPP` / `TOGGLE.H` -- the Tiberian
//! Dawn twin.
//!
//! `TOGGLE.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **53 own live lines** -- the
//! constructor, `Turn_On`, `Turn_Off` and the overridden `Action` -- and the two
//! `*Class` names it reaches are `ToggleClass` (the module) and `ControlClass`
//! (its base). The base is supplied by `togglestub.h` de-virtualised the way
//! `checkboxstub.h` de-virtualises the sibling checkbox: the shipped
//! constructor, `Flag_To_Redraw`, `Sticky_Process`, and `Action` with the
//! unreachable `Peer` branch reduced away and `GadgetClass::Action` inlined.
//!
//! **The flags and the pseudo-key are the whole risk.** `LEFTPRESS` is 1,
//! `LEFTRELEASE` 4, `KN_NONE` 0 and `KN_BUTTON` 0x8000; the base `Action` sets
//! `key = ID | KN_BUTTON` only when the flags are non-zero, and the module's
//! left-press path clears `LEFTPRESS` and then erases the key entirely. A
//! carried-over Red Alert spelling would still compile and still act, so the
//! values are re-derived here (and asserted by `patch_toggle_td_output.py`),
//! and the differential harness pins the returned key and flags on both sides.
//!
//! The only state outside the object is the gadget input system's `StuckOn`
//! pointer (`GADGET.CPP:64`) and the cursor the forced-call path tests against
//! the gadget region (`WIN32LIB/MOUSE.H:114-117`). Both live in
//! `togglestub.cpp`, which is translated with the module.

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

/// `GADGET.H:105`'s `LEFTPRESS`.
pub const LEFT_PRESS: u32 = 0x0001;
/// `GADGET.H:107`'s `LEFTRELEASE`.
pub const LEFT_RELEASE: u32 = 0x0004;
/// `WIN32LIB/KEYBOARD.H:530`'s `KN_NONE`.
pub const KN_NONE: i32 = 0;
/// `WIN32LIB/KEYBOARD.H:655`'s `KN_BUTTON` (`WWKEY_BTN_BIT`, 0x8000).
pub const KN_BUTTON: i32 = 0x8000;

/// The constructor's sticky mask: `LEFTPRESS|LEFTRELEASE` (`TOGGLE.CPP:63`).
pub const STICKY_FLAGS: u32 = LEFT_PRESS | LEFT_RELEASE;

/// A toggle button: the state the shipped constructor sets, and the four
/// shipped methods.
pub struct Toggle {
    raw: generated::ToggleClass,
}

impl Toggle {
    /// `ToggleClass(unsigned id, int x, int y, int w, int h)`: a sticky
    /// left-button gadget at `x, y`, off, unpressed and not flagged for paint.
    pub fn new(id: u32, x: i32, y: i32, w: i32, h: i32) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::ToggleClass::construct(&mut raw, id, x, y, w, h) };
        Self { raw }
    }

    /// `Turn_On()`: set the on state and flag a repaint.
    pub fn turn_on(&mut self) {
        unsafe { generated::ToggleClass::Turn_On(&mut self.raw) };
    }

    /// `Turn_Off()`: clear the on state and flag a repaint.
    pub fn turn_off(&mut self) {
        unsafe { generated::ToggleClass::Turn_Off(&mut self.raw) };
    }

    /// `Action(flags, key)`: the press/release state machine. `key` is the
    /// in/out pseudo-key the input system carries.
    pub fn action(&mut self, flags: u32, key: &mut i32) -> bool {
        unsafe { generated::ToggleClass::Action(&mut self.raw, flags, key as *mut i32) != 0 }
    }

    /// `Action` behind a raw key pointer, for the C ABI boundary.
    ///
    /// # Safety
    /// `key` must be a valid `int`.
    pub unsafe fn action_ptr(&mut self, flags: u32, key: *mut i32) -> i32 {
        generated::ToggleClass::Action(&mut self.raw, flags, key)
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

    pub fn is_to_repaint(&self) -> bool {
        self.raw.IsToRepaint != 0
    }

    pub fn is_sticky(&self) -> bool {
        self.raw.IsSticky != 0
    }

    pub fn is_disabled(&self) -> bool {
        self.raw.IsDisabled != 0
    }

    pub fn set_pressed(&mut self, pressed: bool) {
        self.raw.set_IsPressed(pressed as u32);
    }

    pub fn set_on(&mut self, on: bool) {
        self.raw.set_IsOn(on as u32);
    }

    pub fn set_toggle_type(&mut self, toggle_type: bool) {
        self.raw.set_IsToggleType(toggle_type as u32);
    }

    pub fn set_to_repaint(&mut self, repaint: bool) {
        self.raw.IsToRepaint = repaint as u32;
    }

    pub fn set_sticky(&mut self, sticky: bool) {
        self.raw.IsSticky = sticky as u32;
    }

    /// Whether the shipped `StuckOn` static points at this object: 0 = null,
    /// 1 = this object, 2 = another object.
    pub fn stuck_state(&self) -> i32 {
        let stuck = unsafe { generated::cnc_toggle_stuck_get() };
        if stuck.is_null() {
            0
        } else if stuck as *mut u8 == &self.raw as *const _ as *mut u8 {
            1
        } else {
            2
        }
    }
}

impl Default for Toggle {
    fn default() -> Self {
        Self::new(0, 0, 0, 5, 5)
    }
}

/// Place the cursor the forced-call path reads (`WIN32LIB/MOUSE.H:114-117`).
pub fn set_mouse(x: i32, y: i32) {
    unsafe { generated::cnc_toggle_mouse_set(x, y) };
}

/// Clear the shipped `StuckOn` static (`GADGET.CPP:64`).
pub fn reset_stuck_on() {
    unsafe { generated::cnc_toggle_stuck_reset() };
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_toggle_td_create(id: u32, x: i32, y: i32, w: i32, h: i32) -> *mut Toggle {
    Box::into_raw(Box::new(Toggle::new(id, x, y, w, h)))
}

/// # Safety
/// `toggle` must come from `cnc_toggle_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_destroy(toggle: *mut Toggle) {
    if !toggle.is_null() {
        drop(Box::from_raw(toggle));
    }
}

#[no_mangle]
pub extern "C" fn cnc_toggle_td_set_mouse(x: i32, y: i32) {
    set_mouse(x, y);
}

#[no_mangle]
pub extern "C" fn cnc_toggle_td_reset_stuck() {
    reset_stuck_on();
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`; `key` must be
/// a valid `int`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_action(
    toggle: *mut Toggle,
    flags: u32,
    key: *mut i32,
) -> i32 {
    if toggle.is_null() || key.is_null() {
        return 0;
    }
    (*toggle).action_ptr(flags, key)
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_turn_on(toggle: *mut Toggle) {
    if !toggle.is_null() {
        (*toggle).turn_on();
    }
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_turn_off(toggle: *mut Toggle) {
    if !toggle.is_null() {
        (*toggle).turn_off();
    }
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_get_pressed(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).is_pressed() as i32
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_get_on(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).is_on() as i32
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_get_toggle_type(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).is_toggle_type() as i32
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_set_toggle_type(toggle: *mut Toggle, on: i32) {
    if !toggle.is_null() {
        (*toggle).set_toggle_type(on != 0);
    }
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_set_pressed(toggle: *mut Toggle, on: i32) {
    if !toggle.is_null() {
        (*toggle).set_pressed(on != 0);
    }
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_set_on(toggle: *mut Toggle, on: i32) {
    if !toggle.is_null() {
        (*toggle).set_on(on != 0);
    }
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_set_to_repaint(toggle: *mut Toggle, on: i32) {
    if !toggle.is_null() {
        (*toggle).set_to_repaint(on != 0);
    }
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_set_sticky(toggle: *mut Toggle, on: i32) {
    if !toggle.is_null() {
        (*toggle).set_sticky(on != 0);
    }
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_get_to_repaint(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).is_to_repaint() as i32
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_get_sticky(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).is_sticky() as i32
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_get_disabled(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).is_disabled() as i32
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_get_flags(toggle: *mut Toggle) -> u32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).flags()
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_get_id(toggle: *mut Toggle) -> u32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).id()
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_get_x(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).x()
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_get_y(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).y()
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_get_width(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).width()
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_get_height(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).height()
}

/// # Safety
/// `toggle` must be a live pointer from `cnc_toggle_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_toggle_td_stuck_state(toggle: *mut Toggle) -> i32 {
    if toggle.is_null() {
        return 0;
    }
    (*toggle).stuck_state()
}

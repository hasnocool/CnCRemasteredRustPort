//! `CheckBoxClass` from `REDALERT/CHECKBOX.CPP` / `CHECKBOX.H`.
//!
//! `CHECKBOX.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **25 own live lines**, and its two live
//! bodies are `CheckBoxClass::Draw_Me` and `CheckBoxClass::Action`. The two
//! `*Class` names it reaches are `CheckBoxClass` (the module) and
//! `ToggleClass` (its base). The base is supplied by `checkboxstub.h` with the
//! shipped constructor, `Turn_On`/`Turn_Off`, the overridden `Action`, and the
//! `GadgetClass::Draw_Me` flag gate; its one-bit fields are full-width there
//! because this unit only reads and writes them as booleans.
//!
//! **The constants are the whole risk.** The checkbox is fixed at **7 by 7**
//! (`CHECKBOX.H:44`), the border style is `BOXSTYLE_DOWN` = **0**
//! (`DEFINES.H:2651`), the fill is `DKGREY` = `GREY` = **13**
//! (`COMPAT.H:129`, `WIN32LIB/wwstd.h:334`), the checked fill is `LTGREEN` =
//! **4**, `BLACK` is **12**, `LEFTRELEASE` is **0x0004**, and
//! `KN_BUTTON` is **0x8000** (`GADGET.H:102-107`, `KEY.H:534`). The Tiberian
//! Dawn twin carries a different style (green) and draws diagonals instead of
//! a light-green fill, so the values are re-derived here rather than assumed;
//! `patch_checkbox_output.py` asserts each one and the harness pins the painted
//! arguments on both sides.
//!
//! The display calls are not this unit's arithmetic. `LogicPage`'s `Fill_Rect`,
//! `Hide_Mouse`/`Show_Mouse`, `Draw_Box` and the cursor queries are routed onto
//! the recorders below, so the differential harness observes the shipped
//! arguments without a screen, the way the sibling text label routes its
//! printers.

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

/// The shipped `ColorType` values this unit passes (`WIN32LIB/wwstd.h:322-339`).
pub const LTGREEN: u8 = 4;
pub const BLACK: u8 = 12;
pub const DKGREY: u8 = 13;

/// `BOXSTYLE_DOWN`, the first `BoxStyleEnum` enumerator
/// (`DEFINES.H:2650-2659`).
pub const BOXSTYLE_DOWN: u32 = 0;

/// The checkbox's shipped 7-by-7 extent (`CHECKBOX.H:44`).
pub const CHECKBOX_EXTENT: i32 = 7;

/// `GadgetClass::FlagEnum` bits (`GADGET.H:102-107`).
pub const LEFTPRESS: u32 = 0x0001;
pub const LEFTRELEASE: u32 = 0x0004;
pub const KEYBOARD: u32 = 0x0100;

/// `KeyNumType` values this unit writes (`KEY.H:534`, `KEY.H:649`).
pub const KN_NONE: u32 = 0;
pub const KN_BUTTON: u32 = 0x8000;

/// What the display closure was asked to paint. The layout is identical to the
/// C++ recorder in `cpp/extracted/checkbox/checkboxstub.cpp`; the harness
/// compares them field by field.
#[repr(C)]
#[derive(Copy, Clone, Default)]
#[allow(non_snake_case)]
pub struct DrawRecord {
    pub HideMouse: i32,
    pub ShowMouse: i32,

    pub BoxCalls: i32,
    pub BoxX: i32,
    pub BoxY: i32,
    pub BoxW: i32,
    pub BoxH: i32,
    pub BoxStyle: i32,
    pub BoxFilled: i32,

    pub FillCalls: i32,
    pub FillX1: [i32; 4],
    pub FillY1: [i32; 4],
    pub FillX2: [i32; 4],
    pub FillY2: [i32; 4],
    pub FillColor: [i32; 4],
}

static mut DRAW_RECORD: DrawRecord = DrawRecord {
    HideMouse: 0,
    ShowMouse: 0,
    BoxCalls: 0,
    BoxX: 0,
    BoxY: 0,
    BoxW: 0,
    BoxH: 0,
    BoxStyle: 0,
    BoxFilled: 0,
    FillCalls: 0,
    FillX1: [0; 4],
    FillY1: [0; 4],
    FillX2: [0; 4],
    FillY2: [0; 4],
    FillColor: [0; 4],
};

static mut MOUSE: (i32, i32) = (0, 0);

/// Clear the recorder and put a sentinel in every argument slot, so an
/// unrecorded call can never be mistaken for a painted zero.
#[allow(clippy::field_reassign_with_default)]
pub fn reset_draw_record() {
    let mut blank = DrawRecord::default();
    blank.BoxX = -1;
    blank.BoxY = -1;
    blank.BoxW = -1;
    blank.BoxH = -1;
    blank.BoxStyle = -1;
    blank.BoxFilled = -1;
    for i in 0..4 {
        blank.FillX1[i] = -1;
        blank.FillY1[i] = -1;
        blank.FillX2[i] = -1;
        blank.FillY2[i] = -1;
        blank.FillColor[i] = -1;
    }
    unsafe {
        DRAW_RECORD = blank;
    }
}

/// A copy of the recorder for tests and the C ABI read.
pub fn draw_record() -> DrawRecord {
    unsafe { DRAW_RECORD }
}

/// Place the cursor the base `Action` reads through `Get_Mouse_X`/`Y`.
pub fn set_mouse(x: i32, y: i32) {
    unsafe {
        MOUSE = (x, y);
    }
}

pub fn mouse_x() -> i32 {
    unsafe { MOUSE.0 }
}

pub(crate) fn get_mouse_x() -> i32 {
    mouse_x()
}

pub(crate) fn get_mouse_y() -> i32 {
    mouse_y()
}

pub fn mouse_y() -> i32 {
    unsafe { MOUSE.1 }
}

pub(crate) fn rec_hide_mouse() {
    unsafe {
        DRAW_RECORD.HideMouse += 1;
    }
}

pub(crate) fn rec_show_mouse() {
    unsafe {
        DRAW_RECORD.ShowMouse += 1;
    }
}

pub(crate) fn rec_draw_box(x: i32, y: i32, w: i32, h: i32, style: u32, filled: bool) {
    unsafe {
        if DRAW_RECORD.BoxCalls < 1 {
            DRAW_RECORD.BoxX = x;
            DRAW_RECORD.BoxY = y;
            DRAW_RECORD.BoxW = w;
            DRAW_RECORD.BoxH = h;
            DRAW_RECORD.BoxStyle = style as i32;
            DRAW_RECORD.BoxFilled = filled as i32;
        }
        DRAW_RECORD.BoxCalls += 1;
    }
}

pub(crate) fn rec_fill_rect(sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
    unsafe {
        let i = DRAW_RECORD.FillCalls;
        if (0..4).contains(&i) {
            DRAW_RECORD.FillX1[i as usize] = sx;
            DRAW_RECORD.FillY1[i as usize] = sy;
            DRAW_RECORD.FillX2[i as usize] = dx;
            DRAW_RECORD.FillY2[i as usize] = dy;
            DRAW_RECORD.FillColor[i as usize] = color as i32;
        }
        DRAW_RECORD.FillCalls += 1;
    }
}

/// A checkbox: the toggle state and extent the shipped constructor sets, and
/// the two shipped methods.
pub struct CheckBox {
    raw: generated::CheckBoxClass,
}

impl CheckBox {
    /// `CheckBoxClass(unsigned id, int x, int y)`: a 7x7 toggle at `x, y`,
    /// off, unpressed, and not yet flagged for repaint.
    pub fn new(id: u32, x: i32, y: i32) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::CheckBoxClass::construct(&mut raw, id, x, y) };
        Self { raw }
    }

    /// `Draw_Me(forced)`: the redraw gate, then the depressed border, the dark
    /// fill, and the light-green fill when the box is checked.
    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { generated::CheckBoxClass::Draw_Me(&mut self.raw, forced as i32) != 0 }
    }

    /// `Action(flags, key)`: toggle the check on a left release, then return
    /// what the base `ToggleClass::Action` decides. `key` is written through
    /// exactly as the shipped reference parameter is.
    pub fn action(&mut self, flags: u32, key: &mut u32) -> bool {
        unsafe { generated::CheckBoxClass::Action(&mut self.raw, flags, key as *mut u32) != 0 }
    }

    pub fn turn_on(&mut self) {
        unsafe {
            generated::ToggleClass::Turn_On(
                &mut self.raw as *mut generated::CheckBoxClass as *mut generated::ToggleClass,
            )
        }
    }

    pub fn turn_off(&mut self) {
        unsafe {
            generated::ToggleClass::Turn_Off(
                &mut self.raw as *mut generated::CheckBoxClass as *mut generated::ToggleClass,
            )
        }
    }

    pub fn is_on(&self) -> bool {
        self.raw.IsOn != 0
    }

    pub fn set_on(&mut self, on: bool) {
        self.raw.IsOn = on as u32;
    }

    pub fn is_pressed(&self) -> bool {
        self.raw.IsPressed != 0
    }

    pub fn set_pressed(&mut self, pressed: bool) {
        self.raw.IsPressed = pressed as u32;
    }

    pub fn is_toggle_type(&self) -> bool {
        self.raw.IsToggleType != 0
    }

    pub fn set_toggle_type(&mut self, toggle_type: bool) {
        self.raw.IsToggleType = toggle_type as u32;
    }

    pub fn is_to_repaint(&self) -> bool {
        self.raw.IsToRepaint != 0
    }

    pub fn set_to_repaint(&mut self, repaint: bool) {
        self.raw.IsToRepaint = repaint as u32;
    }

    pub fn flags(&self) -> u32 {
        self.raw.Flags
    }

    pub fn is_sticky(&self) -> bool {
        self.raw.IsSticky != 0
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
}

impl Default for CheckBox {
    fn default() -> Self {
        Self::new(0, 0, 0)
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_checkbox_create(id: u32, x: i32, y: i32) -> *mut CheckBox {
    Box::into_raw(Box::new(CheckBox::new(id, x, y)))
}

/// # Safety
/// `checkbox` must come from `cnc_checkbox_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_destroy(checkbox: *mut CheckBox) {
    if !checkbox.is_null() {
        drop(Box::from_raw(checkbox));
    }
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_draw_me(checkbox: *mut CheckBox, forced: i32) -> i32 {
    if checkbox.is_null() {
        return 0;
    }
    (*checkbox).draw_me(forced != 0) as i32
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`; `key` must
/// point to a writable `u32`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_action(
    checkbox: *mut CheckBox,
    flags: u32,
    key: *mut u32,
) -> i32 {
    if checkbox.is_null() || key.is_null() {
        return 0;
    }
    (*checkbox).action(flags, &mut *key) as i32
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_turn_on(checkbox: *mut CheckBox) {
    if !checkbox.is_null() {
        (*checkbox).turn_on();
    }
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_turn_off(checkbox: *mut CheckBox) {
    if !checkbox.is_null() {
        (*checkbox).turn_off();
    }
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_set_on(checkbox: *mut CheckBox, on: i32) {
    if !checkbox.is_null() {
        (*checkbox).set_on(on != 0);
    }
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_get_on(checkbox: *mut CheckBox) -> i32 {
    if checkbox.is_null() {
        return 0;
    }
    (*checkbox).is_on() as i32
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_set_pressed(checkbox: *mut CheckBox, pressed: i32) {
    if !checkbox.is_null() {
        (*checkbox).set_pressed(pressed != 0);
    }
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_get_pressed(checkbox: *mut CheckBox) -> i32 {
    if checkbox.is_null() {
        return 0;
    }
    (*checkbox).is_pressed() as i32
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_set_toggle_type(checkbox: *mut CheckBox, on: i32) {
    if !checkbox.is_null() {
        (*checkbox).set_toggle_type(on != 0);
    }
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_get_toggle_type(checkbox: *mut CheckBox) -> i32 {
    if checkbox.is_null() {
        return 0;
    }
    (*checkbox).is_toggle_type() as i32
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_set_to_repaint(checkbox: *mut CheckBox, repaint: i32) {
    if !checkbox.is_null() {
        (*checkbox).set_to_repaint(repaint != 0);
    }
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_get_to_repaint(checkbox: *mut CheckBox) -> i32 {
    if checkbox.is_null() {
        return 0;
    }
    (*checkbox).is_to_repaint() as i32
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_get_flags(checkbox: *mut CheckBox) -> u32 {
    if checkbox.is_null() {
        return 0;
    }
    (*checkbox).flags()
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_get_x(checkbox: *mut CheckBox) -> i32 {
    if checkbox.is_null() {
        return 0;
    }
    (*checkbox).x()
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_get_y(checkbox: *mut CheckBox) -> i32 {
    if checkbox.is_null() {
        return 0;
    }
    (*checkbox).y()
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_get_width(checkbox: *mut CheckBox) -> i32 {
    if checkbox.is_null() {
        return 0;
    }
    (*checkbox).width()
}

/// # Safety
/// `checkbox` must be a live pointer from `cnc_checkbox_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_checkbox_get_height(checkbox: *mut CheckBox) -> i32 {
    if checkbox.is_null() {
        return 0;
    }
    (*checkbox).height()
}

#[no_mangle]
pub extern "C" fn cnc_checkbox_set_mouse(x: i32, y: i32) {
    set_mouse(x, y);
}

#[no_mangle]
pub extern "C" fn cnc_checkbox_draw_record() -> *const DrawRecord {
    &raw const DRAW_RECORD
}

#[no_mangle]
pub extern "C" fn cnc_checkbox_draw_reset() {
    reset_draw_record();
}

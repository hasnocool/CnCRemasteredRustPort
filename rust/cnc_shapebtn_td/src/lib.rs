//! `ShapeButtonClass` from `TIBERIANDAWN/SHAPEBTN.CPP` / `SHAPEBTN.H` -- the
//! Tiberian Dawn twin.
//!
//! `SHAPEBTN.CPP` includes `function.h`, the umbrella that pulls in the whole
//! object model. Measured: the unit is **49 own live lines**, and its live
//! bodies are the two `ShapeButtonClass` constructors, `Set_Shape` and
//! `Draw_Me`. The three `*Class` names it reaches are `ShapeButtonClass` (the
//! module), `ToggleClass` (its immediate base) and `ControlClass` (the base
//! whose `Draw_Me` the live body calls explicitly). The bases are supplied by
//! `shapebtnstub.h` with the shipped constructors, the gadget flag gate and the
//! shape-file helpers, de-virtualised the way `checkboxstub.h` does for the
//! sibling checkbox.
//!
//! **The shape indices are the whole risk.** `UP_SHAPE`, `DOWN_SHAPE` and
//! `DISABLED_SHAPE` are 0, 1 and 2 (`SHAPEBTN.H:49-51`); the drawn window is
//! `WINDOW_MAIN` = 0 (`DEFINES.H:2056`) and the flags are `SHAPE_NORMAL` = 0
//! (`WIN32LIB/SHAPE.H:66`). A carried-over Red Alert value would still compile
//! and still draw, which is why `patch_shapebtn_td_output.py` asserts each one
//! and the differential harness pins the drawn index on both sides.
//!
//! The shape-file and display calls are not this unit's arithmetic. The
//! `Get_Build_Frame_Width`/`Get_Build_Frame_Height` bodies are the shipped ones
//! (`KEYFRAME.CPP:543-570`) over `KeyFrameHeaderType`; `LogicPage == &SeenBuff`,
//! `Conditional_Hide_Mouse`/`Conditional_Show_Mouse` and `CC_Draw_Shape` are
//! routed onto the recorders below, so the differential harness observes the
//! shipped arguments without a screen.

pub use cnc_support::postfix;

use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};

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

/// `SHAPEBTN.H:49-51`'s `ShapeButtonClassEnums`, the first three enumerators.
pub const UP_SHAPE: i32 = 0;
pub const DOWN_SHAPE: i32 = 1;
pub const DISABLED_SHAPE: i32 = 2;

/// `DEFINES.H:2056`'s first `WindowNumberType`.
pub const WINDOW_MAIN: u32 = 0;

/// `WIN32LIB/SHAPE.H:66`'s `SHAPE_NORMAL`.
pub const SHAPE_NORMAL: u32 = 0;

/// What the display closure was asked to paint. The layout is identical to the
/// C++ recorder in `cpp/extracted/shapebtn_td/shapebtnstub.cpp`; the harness
/// compares them field by field.
#[repr(C)]
#[derive(Copy, Clone, Default)]
#[allow(non_snake_case)]
pub struct DrawRecord {
    pub HideCalls: i32,
    pub HideX1: [i32; 4],
    pub HideY1: [i32; 4],
    pub HideX2: [i32; 4],
    pub HideY2: [i32; 4],

    pub ShowCalls: i32,

    pub ShapeCalls: i32,
    pub ShapeNum: [i32; 4],
    pub ShapeX: [i32; 4],
    pub ShapeY: [i32; 4],
    pub ShapeWindow: [i32; 4],
    pub ShapeFlags: [i32; 4],
    pub ShapeNull: [i32; 4],
}

static mut DRAW_RECORD: DrawRecord = DrawRecord {
    HideCalls: 0,
    HideX1: [0; 4],
    HideY1: [0; 4],
    HideX2: [0; 4],
    HideY2: [0; 4],
    ShowCalls: 0,
    ShapeCalls: 0,
    ShapeNum: [0; 4],
    ShapeX: [0; 4],
    ShapeY: [0; 4],
    ShapeWindow: [0; 4],
    ShapeFlags: [0; 4],
    ShapeNull: [0; 4],
};

/// Clear the recorder and put a sentinel in every argument slot, so an
/// unrecorded call can never be mistaken for a painted zero.
pub fn reset_draw_record() {
    let mut blank = DrawRecord::default();
    for i in 0..4 {
        blank.HideX1[i] = -1;
        blank.HideY1[i] = -1;
        blank.HideX2[i] = -1;
        blank.HideY2[i] = -1;
        blank.ShapeNum[i] = -1;
        blank.ShapeX[i] = -1;
        blank.ShapeY[i] = -1;
        blank.ShapeWindow[i] = -1;
        blank.ShapeFlags[i] = -1;
        blank.ShapeNull[i] = -1;
    }
    unsafe {
        DRAW_RECORD = blank;
    }
}

/// A copy of the recorder for tests and the C ABI read.
pub fn draw_record() -> DrawRecord {
    unsafe { DRAW_RECORD }
}

/// The shipped `LogicPage == &SeenBuff` test. `true` means the button is
/// painting the seen page, so it brackets its drawing with the conditional
/// mouse hide/show.
static LOGIC_PAGE_IS_SEEN_BUFF: AtomicBool = AtomicBool::new(false);

pub fn logic_page_is_seen_buff() -> bool {
    LOGIC_PAGE_IS_SEEN_BUFF.load(Ordering::Relaxed)
}

pub fn set_logic_page_is_seen_buff(on: bool) {
    LOGIC_PAGE_IS_SEEN_BUFF.store(on, Ordering::Relaxed);
}

pub(crate) fn rec_hide_mouse(x1: i32, y1: i32, x2: i32, y2: i32) {
    unsafe {
        let i = DRAW_RECORD.HideCalls;
        if (0..4).contains(&i) {
            let i = i as usize;
            DRAW_RECORD.HideX1[i] = x1;
            DRAW_RECORD.HideY1[i] = y1;
            DRAW_RECORD.HideX2[i] = x2;
            DRAW_RECORD.HideY2[i] = y2;
        }
        DRAW_RECORD.HideCalls += 1;
    }
}

pub(crate) fn rec_show_mouse() {
    unsafe {
        DRAW_RECORD.ShowCalls += 1;
    }
}

pub(crate) fn rec_draw_shape(
    shapefile: *const c_void,
    shapenum: i32,
    x: i32,
    y: i32,
    window: u32,
    flags: u32,
) {
    unsafe {
        let i = DRAW_RECORD.ShapeCalls;
        if (0..4).contains(&i) {
            let i = i as usize;
            DRAW_RECORD.ShapeNum[i] = shapenum;
            DRAW_RECORD.ShapeX[i] = x;
            DRAW_RECORD.ShapeY[i] = y;
            DRAW_RECORD.ShapeWindow[i] = window as i32;
            DRAW_RECORD.ShapeFlags[i] = flags as i32;
            DRAW_RECORD.ShapeNull[i] = shapefile.is_null() as i32;
        }
        DRAW_RECORD.ShapeCalls += 1;
    }
}

/// A shape button: the toggle state and shape pointer the shipped constructors
/// set, and the three shipped methods.
pub struct ShapeButton {
    raw: generated::ShapeButtonClass,
}

impl ShapeButton {
    /// `ShapeButtonClass(unsigned id, void const * shapes, int x, int y)`:
    /// `ToggleClass(id, x, y, 0, 0)`, then the shape's own extent when the
    /// pointer is non-null (`SHAPEBTN.CPP:84-91`).
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn new(id: u32, shape: *const c_void, x: i32, y: i32) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe { generated::ShapeButtonClass::construct_1(&mut raw, id, shape, x, y) };
        Self { raw }
    }

    /// `Set_Shape(data)`: stores the pointer and, when non-null, takes the
    /// first frame's width and height (`SHAPEBTN.CPP:94-101`).
    /// # Safety
    /// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
    pub unsafe fn set_shape(&mut self, shape: *const c_void) {
        unsafe { self.raw.Set_Shape(shape) };
    }

    /// `Draw_Me(forced)`: the redraw gate, then the state-selected shape.
    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { self.raw.Draw_Me(forced as i32) != 0 }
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

    pub fn is_sticky(&self) -> bool {
        self.raw.IsSticky != 0
    }

    pub fn is_to_repaint(&self) -> bool {
        self.raw.IsToRepaint != 0
    }

    pub fn set_to_repaint(&mut self, repaint: bool) {
        self.raw.IsToRepaint = repaint as u32;
    }

    pub fn is_disabled(&self) -> bool {
        self.raw.IsDisabled != 0
    }

    pub fn set_disabled(&mut self, disabled: bool) {
        self.raw.IsDisabled = disabled as u32;
    }

    pub fn is_pressed(&self) -> bool {
        self.raw.IsPressed != 0
    }

    pub fn set_pressed(&mut self, pressed: bool) {
        self.raw.IsPressed = pressed as u32;
    }

    pub fn is_on(&self) -> bool {
        self.raw.IsOn != 0
    }

    pub fn set_on(&mut self, on: bool) {
        self.raw.IsOn = on as u32;
    }

    pub fn reflect_button_state(&self) -> bool {
        self.raw.ReflectButtonState != 0
    }

    pub fn set_reflect_button_state(&mut self, reflect: bool) {
        self.raw.ReflectButtonState = reflect as u32;
    }
}

impl Default for ShapeButton {
    fn default() -> Self {
        unsafe { Self::new(0, std::ptr::null(), 0, 0) }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// `shape` must be valid for the accesses the shipped constructor performs, for the duration of the call.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_create(
    id: u32,
    shape: *const c_void,
    x: i32,
    y: i32,
) -> *mut ShapeButton {
    Box::into_raw(Box::new(unsafe { ShapeButton::new(id, shape, x, y) }))
}

/// # Safety
/// `button` must come from `cnc_shapebtn_td_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_destroy(button: *mut ShapeButton) {
    if !button.is_null() {
        drop(Box::from_raw(button));
    }
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_draw_me(button: *mut ShapeButton, forced: i32) -> i32 {
    if button.is_null() {
        return 0;
    }
    (*button).draw_me(forced != 0) as i32
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_set_shape(button: *mut ShapeButton, shape: *const c_void) {
    if !button.is_null() {
        (*button).set_shape(shape);
    }
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_get_x(button: *mut ShapeButton) -> i32 {
    if button.is_null() {
        return 0;
    }
    (*button).x()
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_get_y(button: *mut ShapeButton) -> i32 {
    if button.is_null() {
        return 0;
    }
    (*button).y()
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_get_width(button: *mut ShapeButton) -> i32 {
    if button.is_null() {
        return 0;
    }
    (*button).width()
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_get_height(button: *mut ShapeButton) -> i32 {
    if button.is_null() {
        return 0;
    }
    (*button).height()
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_get_flags(button: *mut ShapeButton) -> u32 {
    if button.is_null() {
        return 0;
    }
    (*button).flags()
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_get_sticky(button: *mut ShapeButton) -> i32 {
    if button.is_null() {
        return 0;
    }
    (*button).is_sticky() as i32
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_set_to_repaint(button: *mut ShapeButton, repaint: i32) {
    if !button.is_null() {
        (*button).set_to_repaint(repaint != 0);
    }
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_get_to_repaint(button: *mut ShapeButton) -> i32 {
    if button.is_null() {
        return 0;
    }
    (*button).is_to_repaint() as i32
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_set_disabled(button: *mut ShapeButton, disabled: i32) {
    if !button.is_null() {
        (*button).set_disabled(disabled != 0);
    }
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_get_disabled(button: *mut ShapeButton) -> i32 {
    if button.is_null() {
        return 0;
    }
    (*button).is_disabled() as i32
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_set_pressed(button: *mut ShapeButton, pressed: i32) {
    if !button.is_null() {
        (*button).set_pressed(pressed != 0);
    }
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_get_pressed(button: *mut ShapeButton) -> i32 {
    if button.is_null() {
        return 0;
    }
    (*button).is_pressed() as i32
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_set_on(button: *mut ShapeButton, on: i32) {
    if !button.is_null() {
        (*button).set_on(on != 0);
    }
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_get_on(button: *mut ShapeButton) -> i32 {
    if button.is_null() {
        return 0;
    }
    (*button).is_on() as i32
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_set_reflect(button: *mut ShapeButton, reflect: i32) {
    if !button.is_null() {
        (*button).set_reflect_button_state(reflect != 0);
    }
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_td_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_td_get_reflect(button: *mut ShapeButton) -> i32 {
    if button.is_null() {
        return 0;
    }
    (*button).reflect_button_state() as i32
}

#[no_mangle]
pub extern "C" fn cnc_shapebtn_td_set_logic_page_seen(on: i32) {
    set_logic_page_is_seen_buff(on != 0);
}

#[no_mangle]
pub extern "C" fn cnc_shapebtn_td_draw_record() -> *const DrawRecord {
    &raw const DRAW_RECORD
}

#[no_mangle]
pub extern "C" fn cnc_shapebtn_td_draw_reset() {
    reset_draw_record();
}

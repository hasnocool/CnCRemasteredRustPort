//! `ShapeButtonClass` from `REDALERT/SHAPEBTN.CPP` / `SHAPEBTN.H`.
//!
//! The unit is 47 own live lines: two constructors, `Set_Shape` and
//! `Draw_Me`. It includes `function.h`, the umbrella that pulls in the whole
//! object model; the three `*Class` names its live lines reach are
//! `ShapeButtonClass` (the module), `ToggleClass` (its direct base) and
//! `ControlClass` (the base whose `Draw_Me` the module calls by name).
//!
//! The bases are supplied by `cpp/extracted/shapebtn/shapebtnstub.h` with the
//! shipped constructors and the `GadgetClass::Draw_Me` flag gate. cpp2rust
//! follows only the direct base, so `tools/patch_shapebtn_output.py` restores
//! the full `GadgetClass`/`ControlClass`/`ToggleClass` flattened prefix and
//! every base initialiser.
//!
//! **The constants are the whole risk.** `UP_SHAPE`, `DOWN_SHAPE` and
//! `DISABLED_SHAPE` are the module header's enumerators, 0/1/2.
//! `WINDOW_MAIN` is the first `WindowNumberType` (`DEFINES.H:3016`), 0, and
//! `SHAPE_NORMAL` is `WIN32LIB/SHAPE.H:65`, 0x0000. They are re-derived here
//! rather than assumed; the patch pins each enum in the generated code and the
//! tests pin the values.
//!
//! `Set_Shape` reads the shipped `KeyFrameHeaderType` through
//! `Get_Build_Frame_Width/Height` (`2KEYFRAM.CPP:46-54,543`): width at byte 6,
//! height at byte 8. The drawing calls are not this unit's arithmetic --
//! `Conditional_Hide_Mouse`/`Show_Mouse` and `CC_Draw_Shape` route onto the
//! recorders below, so the differential harness observes the shipped
//! arguments without a screen.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::postfix;

use std::ffi::c_void;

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

pub use generated::*;

/// `ShapeButtonClassEnums::UP_SHAPE`, the shipped 0.
pub const UP_SHAPE: u32 = generated::ShapeButtonClass_ShapeButtonClassEnums_UP_SHAPE;
/// `ShapeButtonClassEnums::DOWN_SHAPE`, the shipped 1.
pub const DOWN_SHAPE: u32 = generated::ShapeButtonClass_ShapeButtonClassEnums_DOWN_SHAPE;
/// `ShapeButtonClassEnums::DISABLED_SHAPE`, the shipped 2.
pub const DISABLED_SHAPE: u32 = generated::ShapeButtonClass_ShapeButtonClassEnums_DISABLED_SHAPE;
/// `WindowNumberType::WINDOW_MAIN`, the shipped 0.
pub const WINDOW_MAIN: u32 = generated::WindowNumberType_WINDOW_MAIN;
/// `ShapeFlags_Type::SHAPE_NORMAL`, the shipped 0x0000.
pub const SHAPE_NORMAL: u32 = generated::ShapeFlags_Type_SHAPE_NORMAL;

/// What the display closure was asked to paint. The layout is identical to the
/// C++ recorder in `cpp/extracted/shapebtn/shapebtnstub.cpp`; the harness
/// compares them field by field.
#[repr(C)]
#[derive(Copy, Clone)]
#[allow(non_snake_case)]
pub struct DrawRecord {
    pub HideMouse: i32,
    pub HideX1: i32,
    pub HideY1: i32,
    pub HideX2: i32,
    pub HideY2: i32,
    pub ShowMouse: i32,

    pub ShapeCalls: i32,
    pub ShapeData: *const c_void,
    pub ShapeNum: i32,
    pub ShapeX: i32,
    pub ShapeY: i32,
    pub ShapeWindow: i32,
    pub ShapeFlags: i32,
}

static mut DRAW_RECORD: DrawRecord = DrawRecord {
    HideMouse: 0,
    HideX1: 0,
    HideY1: 0,
    HideX2: 0,
    HideY2: 0,
    ShowMouse: 0,
    ShapeCalls: 0,
    ShapeData: std::ptr::null(),
    ShapeNum: 0,
    ShapeX: 0,
    ShapeY: 0,
    ShapeWindow: 0,
    ShapeFlags: 0,
};

/// Clear the recorder and put a sentinel in every argument slot, so an
/// unrecorded call can never be mistaken for a painted zero.
pub fn reset_draw_record() {
    unsafe {
        DRAW_RECORD.HideMouse = 0;
        DRAW_RECORD.HideX1 = -1;
        DRAW_RECORD.HideY1 = -1;
        DRAW_RECORD.HideX2 = -1;
        DRAW_RECORD.HideY2 = -1;
        DRAW_RECORD.ShowMouse = 0;
        DRAW_RECORD.ShapeCalls = 0;
        DRAW_RECORD.ShapeData = std::ptr::null();
        DRAW_RECORD.ShapeNum = -1;
        DRAW_RECORD.ShapeX = -1;
        DRAW_RECORD.ShapeY = -1;
        DRAW_RECORD.ShapeWindow = -1;
        DRAW_RECORD.ShapeFlags = -1;
    }
}

/// A copy of the recorder for tests and the C ABI read.
pub fn draw_record() -> DrawRecord {
    unsafe { DRAW_RECORD }
}

pub(crate) fn rec_hide_mouse(x1: i32, y1: i32, x2: i32, y2: i32) {
    unsafe {
        if DRAW_RECORD.HideMouse < 1 {
            DRAW_RECORD.HideX1 = x1;
            DRAW_RECORD.HideY1 = y1;
            DRAW_RECORD.HideX2 = x2;
            DRAW_RECORD.HideY2 = y2;
        }
        DRAW_RECORD.HideMouse += 1;
    }
}

pub(crate) fn rec_show_mouse() {
    unsafe { DRAW_RECORD.ShowMouse += 1 }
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
        if DRAW_RECORD.ShapeCalls < 1 {
            DRAW_RECORD.ShapeData = shapefile;
            DRAW_RECORD.ShapeNum = shapenum;
            DRAW_RECORD.ShapeX = x;
            DRAW_RECORD.ShapeY = y;
            DRAW_RECORD.ShapeWindow = window as i32;
            DRAW_RECORD.ShapeFlags = flags as i32;
        }
        DRAW_RECORD.ShapeCalls += 1;
    }
}

/// Move the shipped `LogicPage` off (`false`) or back onto the seen buffer
/// (`true`), the only condition in `Draw_Me` besides the redraw gate.
pub fn set_logic_page(on_seen: bool) {
    unsafe { generated::shapebtn_set_logic_page_raw(on_seen as i32) }
}

/// A shape button: the toggle state, the flattened gadget prefix and the
/// shipped `ShapeData` pointer.
#[derive(Clone)]
pub struct ShapeButton {
    inner: ShapeButtonClass,
}

impl ShapeButton {
    /// The shipped default constructor: `ToggleClass(0, 0, 0, 0, 0)` and
    /// `ReflectButtonState(false)`. `ShapeData` is uninitialised by the shipped
    /// constructor and is observed as null here.
    pub fn new_default() -> Self {
        let mut button = ShapeButton {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe { ShapeButtonClass::construct(&raw mut button.inner) }
        button
    }

    /// The shipped four-argument constructor: `ToggleClass(id, x, y, 0, 0)`,
    /// `ReflectButtonState(false)`, then `Set_Shape(shape)`.
    pub fn new(id: u32, shape: *const c_void, x: i32, y: i32) -> Self {
        let mut button = ShapeButton {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe { ShapeButtonClass::construct_1(&raw mut button.inner, id, shape, x, y) }
        button
    }

    /// `Draw_Me`: true when the button was redrawn, false when it was not due
    /// or carries no shape.
    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { self.inner.Draw_Me(forced as i32) != 0 }
    }

    /// `Set_Shape`: assign the shape and, when it is not null, take the width
    /// and height from the shipped keyframe header.
    pub fn set_shape(&mut self, data: *const c_void) {
        unsafe { self.inner.Set_Shape(data) }
    }

    pub fn shape_data(&self) -> *const c_void {
        self.inner.ShapeData
    }

    pub fn id(&self) -> u32 {
        self.inner.ID
    }

    pub fn position(&self) -> (i32, i32) {
        (self.inner.X, self.inner.Y)
    }

    pub fn size(&self) -> (i32, i32) {
        (self.inner.Width, self.inner.Height)
    }

    pub fn flags(&self) -> u32 {
        self.inner.Flags
    }

    pub fn is_pressed(&self) -> bool {
        self.inner.IsPressed != 0
    }

    pub fn is_on(&self) -> bool {
        self.inner.IsOn != 0
    }

    pub fn is_toggle_type(&self) -> bool {
        self.inner.IsToggleType != 0
    }

    pub fn is_sticky(&self) -> bool {
        self.inner.IsSticky != 0
    }

    pub fn is_disabled(&self) -> bool {
        self.inner.IsDisabled != 0
    }

    pub fn reflect_button_state(&self) -> bool {
        self.inner.ReflectButtonState != 0
    }

    pub fn is_to_repaint(&self) -> bool {
        self.inner.IsToRepaint != 0
    }

    pub fn set_pressed(&mut self, flag: bool) {
        self.inner.IsPressed = flag as u32;
    }

    pub fn set_on(&mut self, flag: bool) {
        self.inner.IsOn = flag as u32;
    }

    pub fn set_disabled(&mut self, flag: bool) {
        self.inner.IsDisabled = flag as u32;
    }

    pub fn set_reflect_button_state(&mut self, flag: bool) {
        self.inner.ReflectButtonState = flag as u32;
    }

    pub fn set_to_repaint(&mut self, flag: bool) {
        self.inner.IsToRepaint = flag as u32;
    }
}

impl Default for ShapeButton {
    fn default() -> Self {
        Self::new_default()
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_create(
    id: u32,
    shape: *const c_void,
    x: i32,
    y: i32,
) -> *mut ShapeButton {
    Box::into_raw(Box::new(ShapeButton::new(id, shape, x, y)))
}

#[no_mangle]
pub extern "C" fn cnc_shapebtn_create_default() -> *mut ShapeButton {
    Box::into_raw(Box::new(ShapeButton::new_default()))
}

/// # Safety
/// `button` must come from a `cnc_shapebtn_create*` call and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_destroy(button: *mut ShapeButton) {
    if !button.is_null() {
        drop(Box::from_raw(button));
    }
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_create*`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_draw_me(button: *mut ShapeButton, forced: i32) -> i32 {
    (*button).draw_me(forced != 0) as i32
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_create*`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_set_shape(button: *mut ShapeButton, shape: *const c_void) {
    (*button).set_shape(shape);
}

/// # Safety
/// `button` must be a live pointer from `cnc_shapebtn_create*`.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_shape_data(button: *const ShapeButton) -> *const c_void {
    (*button).shape_data()
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_id(button: *const ShapeButton) -> u32 {
    (*button).id()
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_x(button: *const ShapeButton) -> i32 {
    (*button).position().0
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_y(button: *const ShapeButton) -> i32 {
    (*button).position().1
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_width(button: *const ShapeButton) -> i32 {
    (*button).size().0
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_height(button: *const ShapeButton) -> i32 {
    (*button).size().1
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_flags(button: *const ShapeButton) -> u32 {
    (*button).flags()
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_is_pressed(button: *const ShapeButton) -> i32 {
    (*button).is_pressed() as i32
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_is_on(button: *const ShapeButton) -> i32 {
    (*button).is_on() as i32
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_is_sticky(button: *const ShapeButton) -> i32 {
    (*button).is_sticky() as i32
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_is_disabled(button: *const ShapeButton) -> i32 {
    (*button).is_disabled() as i32
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_reflect_button_state(button: *const ShapeButton) -> i32 {
    (*button).reflect_button_state() as i32
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_is_to_repaint(button: *const ShapeButton) -> i32 {
    (*button).is_to_repaint() as i32
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_set_pressed(button: *mut ShapeButton, flag: i32) {
    (*button).set_pressed(flag != 0);
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_set_on(button: *mut ShapeButton, flag: i32) {
    (*button).set_on(flag != 0);
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_set_disabled(button: *mut ShapeButton, flag: i32) {
    (*button).set_disabled(flag != 0);
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_set_reflect_button_state(
    button: *mut ShapeButton,
    flag: i32,
) {
    (*button).set_reflect_button_state(flag != 0);
}

/// # Safety `button` must be live.
#[no_mangle]
pub unsafe extern "C" fn cnc_shapebtn_set_to_repaint(button: *mut ShapeButton, flag: i32) {
    (*button).set_to_repaint(flag != 0);
}

#[no_mangle]
pub extern "C" fn cnc_shapebtn_set_logic_page(on_seen: i32) {
    set_logic_page(on_seen != 0);
}

#[no_mangle]
pub extern "C" fn cnc_shapebtn_draw_reset() {
    reset_draw_record();
}

#[no_mangle]
pub extern "C" fn cnc_shapebtn_draw_record() -> *const DrawRecord {
    &raw const DRAW_RECORD
}

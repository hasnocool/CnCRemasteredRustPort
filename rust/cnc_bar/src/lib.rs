//! `ProgressBarClass` — `REDALERT/BAR.CPP`, translated.
//!
//! A progress bar is a filled rectangle over a background rectangle, with an
//! optional one-pixel outline. The shipped unit is **71 own live lines** and
//! defines exactly one class; there is no base class. It includes
//! `function.h`, but the live lines reach only three things through it:
//!
//! * `fixed` — the 16-fractional-bit value. The bar stores the current value and
//!   the value last rendered; `Update` redraws when the shipped
//!   `value - LastDisplayCurrent >= fixed(1, 10)` threshold is reached, and
//!   `Redraw` converts `CurrentValue * size` to the pixel fill, rounding through
//!   `operator unsigned`.
//! * `Hide_Mouse` / `Show_Mouse` — `WIN32LIB/MOUSE.H:114-115`.
//! * `LogicPage` — the display surface, whose `Fill_Rect` and `Draw_Line` are
//!   `WIN32LIB/GBUFFER.H:297-299`.
//!
//! The `fixed` closure is carried in `cpp/extracted/bar/barstub.h` (the two
//! constructors, `operator unsigned`, `operator * (int)`, `operator -` and
//! `operator >=`, with the `(int, int)` body verbatim from `FIXED.CPP:56-63`).
//! The display calls are recorders so the differential harness can compare
//! what was painted without a screen.
//!
//! Shipped behaviours pinned by the translation and the tests:
//!
//! * `Is_Horizontal()` is `Width > Height`.
//! * `Is_Outlined()` is `BorderColor != 0`.
//! * `Update` assigns the value first, then redraws when
//!   `!IsDrawn || value - LastDisplayCurrent >= fixed(1, 10)`.
//! * `Redraw` insets the working rectangle by one pixel on every side when the
//!   bar is outlined; the outline itself uses the un-inset coordinates.
//! * A horizontal bar works along the width, a vertical one along the height;
//!   the background rectangle's vertical end is `y + fill - 1` while the fill
//!   rectangle's end is `y + h`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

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
    include!("generated.rs");
}

/// What the display closure was asked to paint. The layout is identical to the
/// C++ recorder in `cpp/harness/bar_diff.cpp`; the harness compares both.
#[repr(C)]
#[derive(Copy, Clone)]
#[allow(non_snake_case)]
pub struct DrawRecord {
    pub HideMouse: i32,
    pub ShowMouse: i32,

    pub LineCalls: i32,
    pub LineX1: [i32; 4],
    pub LineY1: [i32; 4],
    pub LineX2: [i32; 4],
    pub LineY2: [i32; 4],
    pub LineColor: [i32; 4],

    pub FillCalls: i32,
    pub FillX1: [i32; 4],
    pub FillY1: [i32; 4],
    pub FillX2: [i32; 4],
    pub FillY2: [i32; 4],
    pub FillColor: [i32; 4],
}

impl Default for DrawRecord {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

static mut DRAW_RECORD: DrawRecord = DrawRecord {
    HideMouse: 0,
    ShowMouse: 0,
    LineCalls: 0,
    LineX1: [0; 4],
    LineY1: [0; 4],
    LineX2: [0; 4],
    LineY2: [0; 4],
    LineColor: [0; 4],
    FillCalls: 0,
    FillX1: [0; 4],
    FillY1: [0; 4],
    FillX2: [0; 4],
    FillY2: [0; 4],
    FillColor: [0; 4],
};

/// Clear the recorder and put a sentinel in every argument slot, so an
/// unrecorded call can never be mistaken for a painted zero.
pub fn reset_draw_record() {
    let mut blank = DrawRecord::default();
    for i in 0..4 {
        blank.LineX1[i] = -1;
        blank.LineY1[i] = -1;
        blank.LineX2[i] = -1;
        blank.LineY2[i] = -1;
        blank.LineColor[i] = -1;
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
    unsafe { std::ptr::read(&raw const DRAW_RECORD) }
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

pub(crate) fn rec_fill_rect(sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
    unsafe {
        let i = DRAW_RECORD.FillCalls;
        if i >= 0 && i < 4 {
            DRAW_RECORD.FillX1[i as usize] = sx;
            DRAW_RECORD.FillY1[i as usize] = sy;
            DRAW_RECORD.FillX2[i as usize] = dx;
            DRAW_RECORD.FillY2[i as usize] = dy;
            DRAW_RECORD.FillColor[i as usize] = color as i32;
        }
        DRAW_RECORD.FillCalls += 1;
    }
}

pub(crate) fn rec_draw_line(sx: i32, sy: i32, dx: i32, dy: i32, color: u8) {
    unsafe {
        let i = DRAW_RECORD.LineCalls;
        if i >= 0 && i < 4 {
            DRAW_RECORD.LineX1[i as usize] = sx;
            DRAW_RECORD.LineY1[i as usize] = sy;
            DRAW_RECORD.LineX2[i as usize] = dx;
            DRAW_RECORD.LineY2[i as usize] = dy;
            DRAW_RECORD.LineColor[i as usize] = color as i32;
        }
        DRAW_RECORD.LineCalls += 1;
    }
}

/// A progress bar: the shipped constructor's state and its three operations.
pub struct ProgressBar {
    raw: generated::ProgressBarClass,
}

impl ProgressBar {
    /// `ProgressBarClass(x, y, width, height, forecolor, backcolor,
    /// bordercolor)`; `CurrentValue` and `LastDisplayCurrent` start at zero and
    /// `IsDrawn` at false.
    pub fn new(
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        forecolor: i32,
        backcolor: i32,
        bordercolor: i32,
    ) -> Self {
        let mut raw = unsafe { std::mem::zeroed() };
        unsafe {
            generated::ProgressBarClass::construct(
                &mut raw,
                x,
                y,
                width,
                height,
                forecolor,
                backcolor,
                bordercolor,
            )
        };
        Self { raw }
    }

    /// `Update(value)` with the value supplied as its shipped 32-bit word.
    pub fn update_raw(&mut self, bits: u32) -> bool {
        let mut value = unsafe { generated::fixed::from_raw_bits(bits) };
        unsafe { generated::ProgressBarClass::Update(&mut self.raw, &mut value) }
    }

    /// `Redraw()`: the outline, the fill, the background, and the bookkeeping.
    pub fn redraw(&mut self) {
        unsafe { generated::ProgressBarClass::Redraw(&self.raw) }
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

    pub fn bar_color(&self) -> i32 {
        self.raw.BarColor
    }

    pub fn back_color(&self) -> i32 {
        self.raw.BackColor
    }

    pub fn border_color(&self) -> i32 {
        self.raw.BorderColor
    }

    pub fn current_bits(&self) -> u32 {
        unsafe { generated::fixed::raw_bits(&raw const self.raw.CurrentValue) }
    }

    pub fn last_bits(&self) -> u32 {
        unsafe { generated::fixed::raw_bits(&raw const self.raw.LastDisplayCurrent) }
    }

    pub fn is_drawn(&self) -> bool {
        self.raw.IsDrawn != 0
    }

    pub fn is_horizontal(&self) -> bool {
        unsafe { generated::ProgressBarClass::Is_Horizontal(&self.raw) }
    }

    pub fn is_outlined(&self) -> bool {
        unsafe { generated::ProgressBarClass::Is_Outlined(&self.raw) }
    }
}

impl Default for ProgressBar {
    fn default() -> Self {
        Self::new(0, 0, 0, 0, 0, 0, 0)
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_bar_create(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    forecolor: i32,
    backcolor: i32,
    bordercolor: i32,
) -> *mut ProgressBar {
    Box::into_raw(Box::new(ProgressBar::new(
        x,
        y,
        width,
        height,
        forecolor,
        backcolor,
        bordercolor,
    )))
}

/// # Safety
/// `bar` must come from `cnc_bar_create` and not be used after.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_destroy(bar: *mut ProgressBar) {
    if !bar.is_null() {
        drop(Box::from_raw(bar));
    }
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_update_raw(bar: *mut ProgressBar, bits: u32) -> i32 {
    if bar.is_null() {
        return 0;
    }
    (*bar).update_raw(bits) as i32
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_redraw(bar: *mut ProgressBar) {
    if !bar.is_null() {
        (*bar).redraw();
    }
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_get_x(bar: *const ProgressBar) -> i32 {
    (*bar).x()
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_get_y(bar: *const ProgressBar) -> i32 {
    (*bar).y()
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_get_width(bar: *const ProgressBar) -> i32 {
    (*bar).width()
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_get_height(bar: *const ProgressBar) -> i32 {
    (*bar).height()
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_get_bar_color(bar: *const ProgressBar) -> i32 {
    (*bar).bar_color()
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_get_back_color(bar: *const ProgressBar) -> i32 {
    (*bar).back_color()
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_get_border_color(bar: *const ProgressBar) -> i32 {
    (*bar).border_color()
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_get_current_bits(bar: *const ProgressBar) -> u32 {
    (*bar).current_bits()
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_get_last_bits(bar: *const ProgressBar) -> u32 {
    (*bar).last_bits()
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_get_drawn(bar: *const ProgressBar) -> i32 {
    (*bar).is_drawn() as i32
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_get_horizontal(bar: *const ProgressBar) -> i32 {
    (*bar).is_horizontal() as i32
}

/// # Safety
/// `bar` must be a live pointer from `cnc_bar_create`.
#[no_mangle]
pub unsafe extern "C" fn cnc_bar_get_outlined(bar: *const ProgressBar) -> i32 {
    (*bar).is_outlined() as i32
}

#[no_mangle]
pub extern "C" fn cnc_bar_reset_record() {
    reset_draw_record();
}

#[no_mangle]
pub extern "C" fn cnc_bar_record() -> *const DrawRecord {
    &raw const DRAW_RECORD
}

#[test]
fn the_crate_is_wired() {
    let bar = ProgressBar::new(1, 2, 3, 4, 5, 6, 7);
    assert_eq!(bar.x(), 1);
    assert_eq!(bar.border_color(), 7);
}

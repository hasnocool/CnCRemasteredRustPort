//! `StaticButtonClass` — `REDALERT/STATBTN.CPP`, translated.
//!
//! A static text button: a `char *` to print, a `TextPrintType` style, a
//! position and size, and a `Buffer` that captures the screen behind the
//! button so every redraw restores it before printing. The shipped unit is 82
//! own live lines:
//!
//! * the parameterised constructor chains to `GadgetClass(x, y, w, h,
//!   FlagEnum(0))`, duplicates the text through `Set_Text(text, false)`, and
//!   then fits `-1` width/height to `String_Pixel_Width(String)` and
//!   `FontHeight` (only `FontHeight` here — the `+ FontYSpacing` belongs to
//!   `Set_Text`'s resize branch);
//! * the default constructor is `GadgetClass(0, 0, 0, 0, FlagEnum(0))`,
//!   `String(NULL)`, `PrintFlags(TPF_8POINT)`;
//! * `Draw_Me` asks the base redraw gate, hides the mouse only when
//!   `LogicPage == &SeenBuff`, draws the background and the text, shows the
//!   mouse under the same gate, and answers whether it drew;
//! * `Set_Text` replaces the duplicated string, flags the gadget for redraw,
//!   and — on `resize` — draws the old background, refits the size with
//!   `FontHeight + FontYSpacing`, and resets `Background = Buffer()`;
//! * `Draw_Background` allocates and captures `Width*Height` once, then
//!   restores the captured bytes through `Buffer_To_Page` on every call;
//! * `Draw_Text` gates on `String` (not on its argument), offsets `x` for the
//!   shipped `TPF_CENTER` / `TPF_RIGHT` bits, and prints with the gadget's
//!   colour scheme.
//!
//! **The constructor trap.** `Set_Text(text, false)` calls
//! `Flag_To_Redraw()`, so a freshly constructed button already has
//! `IsToRepaint` set — an unforced `Draw_Me` draws it. A first reading of the
//! constructor tends to miss the flag being set through the callee.
//!
//! `cpp2rust` cannot spell concrete inheritance: the translation flattens the
//! `GadgetClass` fields into the button (they are the same `#[repr(C)]` prefix)
//! and `tools/patch_statbtn_output.py` restores the base initialiser, the
//! default constructor and the base `Draw_Me` call it dropped. It also fixes
//! the placement new: the shipped `new(&Background) Buffer(Width*Height)`
//! constructs into the member, while the raw translation leaked a temporary.
//!
//! The display and font calls are not this unit's arithmetic. They are
//! recorded by stand-ins so the differential harness can compare what the
//! button asked for without a screen.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

use std::ffi::{c_char, c_void};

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
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

/// Everything the closure observed during one or more calls, `#[repr(C)]` so
/// the C++ harness can read the same layout. The field order is repeated
/// verbatim in `cpp/extracted/statbtn/statbtnstub.cpp` and
/// `cpp/harness/statbtn_diff.cpp`.
#[repr(C)]
pub struct StatbtnRecord {
    pub hide_calls: i32,
    pub hide_x1: i32,
    pub hide_y1: i32,
    pub hide_x2: i32,
    pub hide_y2: i32,
    pub show_calls: i32,

    pub to_buffer_calls: i32,
    pub to_buffer_x: i32,
    pub to_buffer_y: i32,
    pub to_buffer_w: i32,
    pub to_buffer_h: i32,
    pub to_buffer_size: i64,
    pub to_buffer_null: i32,

    pub lock_calls: i32,
    pub unlock_calls: i32,
    pub lock_result: i32,

    pub buffer_to_page_calls: i32,
    pub buffer_to_page_x: i32,
    pub buffer_to_page_y: i32,
    pub buffer_to_page_w: i32,
    pub buffer_to_page_h: i32,
    pub buffer_to_page_null: i32,

    pub fancy_calls: i32,
    pub fancy_x: u32,
    pub fancy_y: u32,
    pub fancy_fore_null: i32,
    pub fancy_fore_is_scheme: i32,
    pub fancy_back: u32,
    pub fancy_flag: u16,
    pub fancy_text: *const c_char,

    pub pixel_calls: i32,
    pub pixel_width: u32,
    pub pixel_text: *const c_char,
}

/// One recorder, shared by the module's stand-ins.
pub static mut STATBTN_RECORD: StatbtnRecord = StatbtnRecord {
    hide_calls: 0,
    hide_x1: 0,
    hide_y1: 0,
    hide_x2: 0,
    hide_y2: 0,
    show_calls: 0,
    to_buffer_calls: 0,
    to_buffer_x: 0,
    to_buffer_y: 0,
    to_buffer_w: 0,
    to_buffer_h: 0,
    to_buffer_size: 0,
    to_buffer_null: 0,
    lock_calls: 0,
    unlock_calls: 0,
    lock_result: 1,
    buffer_to_page_calls: 0,
    buffer_to_page_x: 0,
    buffer_to_page_y: 0,
    buffer_to_page_w: 0,
    buffer_to_page_h: 0,
    buffer_to_page_null: 0,
    fancy_calls: 0,
    fancy_x: 0,
    fancy_y: 0,
    fancy_fore_null: 0,
    fancy_fore_is_scheme: 0,
    fancy_back: 0,
    fancy_flag: 0,
    fancy_text: std::ptr::null(),
    pixel_calls: 0,
    pixel_width: 0,
    pixel_text: std::ptr::null(),
};

/// Clear the recorder between calls.
pub unsafe fn reset_record() {
    STATBTN_RECORD = StatbtnRecord {
        hide_calls: 0,
        hide_x1: -1,
        hide_y1: -1,
        hide_x2: -1,
        hide_y2: -1,
        show_calls: 0,
        to_buffer_calls: 0,
        to_buffer_x: -1,
        to_buffer_y: -1,
        to_buffer_w: -1,
        to_buffer_h: -1,
        to_buffer_size: -1,
        to_buffer_null: 0,
        lock_calls: 0,
        unlock_calls: 0,
        lock_result: 1,
        buffer_to_page_calls: 0,
        buffer_to_page_x: -1,
        buffer_to_page_y: -1,
        buffer_to_page_w: -1,
        buffer_to_page_h: -1,
        buffer_to_page_null: 0,
        fancy_calls: 0,
        fancy_x: 0,
        fancy_y: 0,
        fancy_fore_null: 0,
        fancy_fore_is_scheme: 0,
        fancy_back: 0,
        fancy_flag: 0,
        fancy_text: std::ptr::null(),
        pixel_calls: 0,
        pixel_width: 0,
        pixel_text: std::ptr::null(),
    };
}

// ---------------------------------------------------------------------------
// The closure's recorders, called by the generated stand-ins in `generated.rs`.
// The formula for `String_Pixel_Width` is the harness's: the shipped function
// measures glyphs, and the display layer owns that metric; both sides use six
// pixels per byte so the width arithmetic is comparable.
// ---------------------------------------------------------------------------

pub unsafe fn rec_string_pixel_width(string: *const c_char) -> u32 {
    let width = if string.is_null() {
        0
    } else {
        (libcshim::cnc_strlen(string) * 6) as u32
    };
    STATBTN_RECORD.pixel_calls += 1;
    STATBTN_RECORD.pixel_width = width;
    STATBTN_RECORD.pixel_text = string;
    width
}

pub unsafe fn rec_fancy_text_print(
    text: *const c_char,
    x: u32,
    y: u32,
    fore: *mut RemapControlType,
    scheme: *mut RemapControlType,
    back: u32,
    flag: u16,
) {
    if STATBTN_RECORD.fancy_calls < 1 {
        STATBTN_RECORD.fancy_x = x;
        STATBTN_RECORD.fancy_y = y;
        STATBTN_RECORD.fancy_fore_null = (fore.is_null()) as i32;
        STATBTN_RECORD.fancy_fore_is_scheme = (fore == scheme) as i32;
        STATBTN_RECORD.fancy_back = back;
        STATBTN_RECORD.fancy_flag = flag;
        STATBTN_RECORD.fancy_text = text;
    }
    STATBTN_RECORD.fancy_calls += 1;
}

pub unsafe fn rec_buffer_to_page(x: i32, y: i32, w: i32, h: i32, buffer: *mut c_void) {
    if STATBTN_RECORD.buffer_to_page_calls < 1 {
        STATBTN_RECORD.buffer_to_page_x = x;
        STATBTN_RECORD.buffer_to_page_y = y;
        STATBTN_RECORD.buffer_to_page_w = w;
        STATBTN_RECORD.buffer_to_page_h = h;
        STATBTN_RECORD.buffer_to_page_null = (buffer.is_null()) as i32;
    }
    STATBTN_RECORD.buffer_to_page_calls += 1;
}

pub unsafe fn rec_hide_mouse(x1: i32, y1: i32, x2: i32, y2: i32) {
    if STATBTN_RECORD.hide_calls < 1 {
        STATBTN_RECORD.hide_x1 = x1;
        STATBTN_RECORD.hide_y1 = y1;
        STATBTN_RECORD.hide_x2 = x2;
        STATBTN_RECORD.hide_y2 = y2;
    }
    STATBTN_RECORD.hide_calls += 1;
}

pub unsafe fn rec_show_mouse() {
    STATBTN_RECORD.show_calls += 1;
}

pub unsafe fn rec_to_buffer(x: i32, y: i32, w: i32, h: i32, buffer: *mut c_void, size: i32) {
    if STATBTN_RECORD.to_buffer_calls < 1 {
        STATBTN_RECORD.to_buffer_x = x;
        STATBTN_RECORD.to_buffer_y = y;
        STATBTN_RECORD.to_buffer_w = w;
        STATBTN_RECORD.to_buffer_h = h;
        STATBTN_RECORD.to_buffer_size = size as i64;
        STATBTN_RECORD.to_buffer_null = (buffer.is_null()) as i32;
    }
    STATBTN_RECORD.to_buffer_calls += 1;
}

pub unsafe fn rec_lock() -> i32 {
    STATBTN_RECORD.lock_calls += 1;
    STATBTN_RECORD.lock_result
}

pub unsafe fn rec_unlock() -> i32 {
    STATBTN_RECORD.unlock_calls += 1;
    1
}

/// The button, with the flattened `GadgetClass` prefix.
pub struct StaticButton {
    inner: StaticButtonClass,
}

impl StaticButton {
    /// The shipped parameterised constructor.
    pub fn new(id: u32, text: *const c_char, style: u16, x: i32, y: i32, w: i32, h: i32) -> Self {
        let mut button = StaticButton {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe {
            StaticButtonClass::construct_1(&raw mut button.inner, id, text, style, x, y, w, h);
        }
        button
    }

    /// The shipped default constructor.
    pub fn default_button() -> Self {
        let mut button = StaticButton {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe {
            StaticButtonClass::construct(&raw mut button.inner);
        }
        button
    }

    /// `Draw_Me`: true when the gadget was redrawn, false when it was not due.
    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { self.inner.Draw_Me(forced as i32) != 0 }
    }

    /// `Set_Text`: duplicate the string, flag for redraw, optionally resize.
    pub fn set_text(&mut self, text: *const c_char, resize: bool) {
        unsafe { self.inner.Set_Text(text, resize) }
    }

    /// `Draw_Background`: capture once, restore on every call.
    pub fn draw_background(&mut self) {
        unsafe { self.inner.Draw_Background() }
    }

    /// `Draw_Text`: print the argument when the stored string is non-null.
    pub fn draw_text(&mut self, text: *const c_char) {
        unsafe { self.inner.Draw_Text(text) }
    }

    pub fn x(&self) -> i32 {
        self.inner.X
    }
    pub fn y(&self) -> i32 {
        self.inner.Y
    }
    pub fn width(&self) -> i32 {
        self.inner.Width
    }
    pub fn height(&self) -> i32 {
        self.inner.Height
    }
    pub fn flags(&self) -> u32 {
        self.inner.Flags
    }
    pub fn is_to_repaint(&self) -> bool {
        self.inner.IsToRepaint != 0
    }
    pub fn print_flags(&self) -> u16 {
        self.inner.PrintFlags
    }
    pub fn string(&self) -> *mut c_char {
        self.inner.String
    }

    /// The stored string as bytes, for comparison without a screen.
    pub fn string_bytes(&self) -> &[u8] {
        if self.inner.String.is_null() {
            return &[];
        }
        let len = unsafe { libcshim::cnc_strlen(self.inner.String) };
        unsafe { std::slice::from_raw_parts(self.inner.String as *const u8, len) }
    }

    /// Set the size the background capture uses.
    pub fn set_size(&mut self, width: i32, height: i32) {
        self.inner.Width = width;
        self.inner.Height = height;
    }

    /// Set the redraw flag the way `GadgetClass::Flag_To_Redraw` does.
    pub fn set_to_repaint(&mut self, flag: bool) {
        self.inner.IsToRepaint = flag as u32;
    }

    /// Whether the captured background exists yet.
    pub fn background_is_null(&self) -> bool {
        unsafe { Buffer::Get_Buffer(&raw const self.inner.Background).is_null() }
    }

    /// The captured background's byte size, zero when empty.
    pub fn background_size(&self) -> i32 {
        unsafe { Buffer::Get_Size(&raw const self.inner.Background) }
    }
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

pub type Handle = StaticButton;

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_make(
    id: u32,
    text: *const c_char,
    style: u16,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> *mut Handle {
    Box::into_raw(Box::new(StaticButton::new(id, text, style, x, y, w, h)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_make_default() -> *mut Handle {
    Box::into_raw(Box::new(StaticButton::default_button()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_free(button: *mut Handle) {
    if !button.is_null() {
        drop(Box::from_raw(button));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_x(button: *const Handle) -> i32 {
    (*button).x()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_y(button: *const Handle) -> i32 {
    (*button).y()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_width(button: *const Handle) -> i32 {
    (*button).width()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_height(button: *const Handle) -> i32 {
    (*button).height()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_flags(button: *const Handle) -> u32 {
    (*button).flags()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_is_to_repaint(button: *const Handle) -> i32 {
    (*button).is_to_repaint() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_print_flags(button: *const Handle) -> u16 {
    (*button).print_flags()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_string(button: *const Handle) -> *const c_char {
    (*button).string()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_set_to_repaint(button: *mut Handle, flag: i32) {
    (*button).set_to_repaint(flag != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_set_size(button: *mut Handle, width: i32, height: i32) {
    (*button).set_size(width, height);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_set_text(
    button: *mut Handle,
    text: *const c_char,
    resize: i32,
) {
    (*button).set_text(text, resize != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_draw_me(button: *mut Handle, forced: i32) -> i32 {
    (*button).draw_me(forced != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_draw_background(button: *mut Handle) {
    (*button).draw_background();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_draw_text(button: *mut Handle, text: *const c_char) {
    (*button).draw_text(text);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_background_is_null(button: *const Handle) -> i32 {
    (*button).background_is_null() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_background_size(button: *const Handle) -> i32 {
    (*button).background_size()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_set_font(height: i8, y_spacing: i32) {
    generated::statbtn_set_font(height, y_spacing);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_set_color_scheme(scheme: *mut RemapControlType) {
    generated::statbtn_set_color_scheme(scheme);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_set_logic_page(on_seen: i32) {
    generated::statbtn_set_logic_page_raw(on_seen);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_set_lock_result(result: i32) {
    STATBTN_RECORD.lock_result = result;
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_reset_record() {
    reset_record();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_record() -> *const StatbtnRecord {
    &raw const STATBTN_RECORD
}

#[no_mangle]
pub unsafe extern "C" fn cnc_statbtn_pixel_width_of(text: *const c_char) -> u32 {
    if text.is_null() {
        0
    } else {
        (libcshim::cnc_strlen(text) * 6) as u32
    }
}

#[test]
fn the_crate_is_wired() {
    let mut text = b"label\0".to_vec();
    let mut button = StaticButton::new(
        7,
        text.as_mut_ptr() as *const c_char,
        0x0102,
        10,
        20,
        -1,
        -1,
    );
    // Constructor: `GadgetClass(x, y, w, h, 0)` then `Set_Text(text, false)`.
    assert_eq!(button.x(), 10);
    assert_eq!(button.y(), 20);
    assert_eq!(button.width(), 30, "`label` is five bytes, six pixels each");
    assert_eq!(button.height(), 12, "the constructor uses FontHeight alone");
    assert_eq!(button.print_flags(), 0x0102);
    assert_eq!(button.string_bytes(), b"label");
    // `Set_Text` called `Flag_To_Redraw`, so even a fresh button draws
    // unforced.
    assert!(button.is_to_repaint());
    assert!(button.draw_me(false));
    assert!(!button.is_to_repaint());

    // A deterministic display recorder over a button whose background is not
    // captured yet: `Draw_Background` captures once and restores once.
    let mut center = StaticButton::new(
        0,
        text.as_mut_ptr() as *const c_char,
        0x0100,
        10,
        20,
        30,
        12,
    );
    unsafe { reset_record() };
    assert!(center.draw_me(true));
    let record = unsafe { &*cnc_statbtn_record() };
    assert_eq!(record.hide_calls, 1);
    assert_eq!(record.show_calls, 1);
    assert_eq!(record.to_buffer_calls, 1);
    assert_eq!(record.to_buffer_size, 30 * 12);
    assert_eq!(record.buffer_to_page_calls, 1);
    assert_eq!(record.buffer_to_page_w, 30);
    assert_eq!(record.fancy_calls, 1);
    // TPF_CENTER is set, TPF_RIGHT is not: x = 10 + 30/2.
    assert_eq!(record.fancy_x, 25);
}

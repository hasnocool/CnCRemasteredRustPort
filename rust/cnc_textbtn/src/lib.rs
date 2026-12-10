//! `TextButtonClass` — `REDALERT/TEXTBTN.CPP`, translated.
//!
//! A toggle button with a `char const *` to print, a `TextPrintType` style
//! and an optional black border. The shipped unit is 102 own live lines: three
//! constructors, `Draw_Me`, both `Set_Text` overloads, `Draw_Background` and
//! `Draw_Text`.
//!
//! The shipped bodies, read off the source:
//!
//! * the `char const *` constructor chains to `ToggleClass(id, x, y, w, h)`,
//!   stores the text pointer and the style, copies `blackborder` into the
//!   one-bit `IsBlackBorder`, and fits a `-1` width to
//!   `String_Pixel_Width(String) + 8` and a `-1` height to
//!   `FontHeight + FontYSpacing + 2`;
//! * the default constructor is `ToggleClass(0, 0, 0, 0, 0)`,
//!   `IsBlackBorder(false)`, `String(NULL)`, `PrintFlags(TPF_8POINT)`;
//! * the text-id constructor is the same, but starts with a null `String`,
//!   calls `Set_Text(text)` (which routes through `Text_String`), and ignores
//!   `TXT_NONE`;
//! * `Draw_Me` asks `ControlClass::Draw_Me` (the `GadgetClass` flag gate with
//!   a null `Peer`), hides the mouse only when `LogicPage == &SeenBuff`,
//!   calls the virtual `Draw_Background` and `Draw_Text(String)` in that
//!   order, shows the mouse under the same gate, and answers whether it drew;
//! * `Set_Text(char const *)` stores the pointer (no copy), calls
//!   `Flag_To_Redraw`, and — on `resize` with a non-null string — refits the
//!   size with the same `+8` / `FontHeight + FontYSpacing + 2` arithmetic;
//! * `Set_Text(int)` is a no-op for `TXT_NONE`, otherwise it forwards
//!   `Text_String(text)`;
//! * `Draw_Background` draws the black border when `IsBlackBorder` is set,
//!   picks `BOXSTYLE_DIS_RAISED` when disabled, `BOXSTYLE_DOWN` when pressed
//!   and `BOXSTYLE_RAISED` otherwise, then draws a filled box;
//! * `Draw_Text` gates on the stored `String` (not on its argument), selects
//!   `TPF_USE_GRAD_PAL|TPF_BRIGHT_COLOR` when pressed or on and
//!   `TPF_USE_GRAD_PAL|TPF_MEDIUM_COLOR` otherwise (zero when disabled), and
//!   prints at `X + (Width >> 1) - 1`, `Y + 1` with the ORed style and
//!   `TPF_CENTER`.
//!
//! **The constructor flag trap.** The text-id constructor calls
//! `Set_Text(text)`, which calls `Flag_To_Redraw`, so that button is already
//! flagged for repaint even though the constructor body never sets the flag
//! itself. The `char const *` constructor only stores the pointer and is not
//! flagged; the default constructor is not flagged either.
//!
//! `cpp2rust` cannot spell the three-deep concrete inheritance: the raw
//! translation flattens only the immediate `ToggleClass` fields and turns the
//! base redraw call into recursion. `tools/patch_textbtn_output.py` completes
//! the flattening (`GadgetClass` + `ControlClass` + `ToggleClass` prefix),
//! restores the base initialisers, the base `Draw_Me` call and the default
//! constructor, and spells the closure globals.
//!
//! The display, font and string calls are not this unit's arithmetic. They are
//! recorded by stand-ins so the differential harness can compare what the
//! button asked for without a screen.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;

use std::ffi::c_char;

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
    include!("generated.rs");
}

pub use generated::*;

/// Everything the closure observed during one or more calls, `#[repr(C)]` so
/// the C++ harness can read the same layout. The field order is repeated
/// verbatim in `cpp/extracted/textbtn/textbtnstub.cpp` and
/// `cpp/harness/textbtn_diff.cpp`.
#[repr(C)]
pub struct TextbtnRecord {
    pub hide_calls: i32,
    pub hide_x1: i32,
    pub hide_y1: i32,
    pub hide_x2: i32,
    pub hide_y2: i32,
    pub show_calls: i32,

    pub rect_calls: i32,
    pub rect_x1: i32,
    pub rect_y1: i32,
    pub rect_x2: i32,
    pub rect_y2: i32,
    pub rect_color: i32,

    pub box_calls: i32,
    pub box_x: i32,
    pub box_y: i32,
    pub box_w: i32,
    pub box_h: i32,
    pub box_style: i32,
    pub box_filled: i32,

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

    pub text_string_calls: i32,
    pub text_string_id: i32,
    pub text_string_result: *const c_char,
}

/// One recorder, shared by the module's stand-ins.
pub static mut TEXTBTN_RECORD: TextbtnRecord = TextbtnRecord {
    hide_calls: 0,
    hide_x1: 0,
    hide_y1: 0,
    hide_x2: 0,
    hide_y2: 0,
    show_calls: 0,
    rect_calls: 0,
    rect_x1: 0,
    rect_y1: 0,
    rect_x2: 0,
    rect_y2: 0,
    rect_color: 0,
    box_calls: 0,
    box_x: 0,
    box_y: 0,
    box_w: 0,
    box_h: 0,
    box_style: 0,
    box_filled: 0,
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
    text_string_calls: 0,
    text_string_id: 0,
    text_string_result: std::ptr::null(),
};

/// Clear the recorder between calls.
pub unsafe fn reset_record() {
    TEXTBTN_RECORD = TextbtnRecord {
        hide_calls: 0,
        hide_x1: -1,
        hide_y1: -1,
        hide_x2: -1,
        hide_y2: -1,
        show_calls: 0,
        rect_calls: 0,
        rect_x1: -1,
        rect_y1: -1,
        rect_x2: -1,
        rect_y2: -1,
        rect_color: -1,
        box_calls: 0,
        box_x: -1,
        box_y: -1,
        box_w: -1,
        box_h: -1,
        box_style: -1,
        box_filled: -1,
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
        text_string_calls: 0,
        text_string_id: -1,
        text_string_result: std::ptr::null(),
    };
}

// ---------------------------------------------------------------------------
// The closure's recorders, called by the generated stand-ins in
// `generated.rs`. `String_Pixel_Width` is the harness's formula (six pixels
// per byte); `Text_String` is the deterministic per-id mapping the C++
// `textbtnstub.cpp` also uses, because the shipped string tables are not this
// unit's arithmetic.
// ---------------------------------------------------------------------------

static mut TEXT_STRING_BUFFER: [u8; 32] = [0; 32];

pub unsafe fn rec_text_string(string: i32) -> *const c_char {
    let mut digits = [0u8; 16];
    let mut n = string;
    let mut count = 0usize;
    let mut pos = 0usize;
    let negative = n < 0;

    if negative {
        n = n.wrapping_neg();
    }
    loop {
        digits[count] = b'0'.wrapping_add((n % 10) as u8);
        count += 1;
        n /= 10;
        if n == 0 {
            break;
        }
    }

    if negative {
        TEXT_STRING_BUFFER[pos] = b'-';
        pos += 1;
    }
    TEXT_STRING_BUFFER[pos] = b'T';
    pos += 1;
    while count != 0 {
        count -= 1;
        TEXT_STRING_BUFFER[pos] = digits[count];
        pos += 1;
    }
    TEXT_STRING_BUFFER[pos] = 0;

    if TEXTBTN_RECORD.text_string_calls < 1 {
        TEXTBTN_RECORD.text_string_id = string;
        TEXTBTN_RECORD.text_string_result = (&raw const TEXT_STRING_BUFFER) as *const c_char;
    }
    TEXTBTN_RECORD.text_string_calls += 1;
    (&raw const TEXT_STRING_BUFFER) as *const c_char
}

pub unsafe fn rec_string_pixel_width(string: *const c_char) -> u32 {
    let width = if string.is_null() {
        0
    } else {
        (libcshim::cnc_strlen(string) * 6) as u32
    };
    TEXTBTN_RECORD.pixel_calls += 1;
    TEXTBTN_RECORD.pixel_width = width;
    TEXTBTN_RECORD.pixel_text = string;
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
    if TEXTBTN_RECORD.fancy_calls < 1 {
        TEXTBTN_RECORD.fancy_x = x;
        TEXTBTN_RECORD.fancy_y = y;
        TEXTBTN_RECORD.fancy_fore_null = fore.is_null() as i32;
        TEXTBTN_RECORD.fancy_fore_is_scheme = (fore == scheme) as i32;
        TEXTBTN_RECORD.fancy_back = back;
        TEXTBTN_RECORD.fancy_flag = flag;
        TEXTBTN_RECORD.fancy_text = text;
    }
    TEXTBTN_RECORD.fancy_calls += 1;
}

pub unsafe fn rec_draw_box(x: i32, y: i32, w: i32, h: i32, style: u32, filled: bool) {
    if TEXTBTN_RECORD.box_calls < 1 {
        TEXTBTN_RECORD.box_x = x;
        TEXTBTN_RECORD.box_y = y;
        TEXTBTN_RECORD.box_w = w;
        TEXTBTN_RECORD.box_h = h;
        TEXTBTN_RECORD.box_style = style as i32;
        TEXTBTN_RECORD.box_filled = filled as i32;
    }
    TEXTBTN_RECORD.box_calls += 1;
}

pub unsafe fn rec_draw_rect(x1: i32, y1: i32, x2: i32, y2: i32, color: u8) {
    if TEXTBTN_RECORD.rect_calls < 1 {
        TEXTBTN_RECORD.rect_x1 = x1;
        TEXTBTN_RECORD.rect_y1 = y1;
        TEXTBTN_RECORD.rect_x2 = x2;
        TEXTBTN_RECORD.rect_y2 = y2;
        TEXTBTN_RECORD.rect_color = color as i32;
    }
    TEXTBTN_RECORD.rect_calls += 1;
}

pub unsafe fn rec_hide_mouse(x1: i32, y1: i32, x2: i32, y2: i32) {
    if TEXTBTN_RECORD.hide_calls < 1 {
        TEXTBTN_RECORD.hide_x1 = x1;
        TEXTBTN_RECORD.hide_y1 = y1;
        TEXTBTN_RECORD.hide_x2 = x2;
        TEXTBTN_RECORD.hide_y2 = y2;
    }
    TEXTBTN_RECORD.hide_calls += 1;
}

pub unsafe fn rec_show_mouse() {
    TEXTBTN_RECORD.show_calls += 1;
}

/// The button, with the flattened `GadgetClass` + `ControlClass` +
/// `ToggleClass` prefix.
pub struct TextButton {
    inner: TextButtonClass,
}

impl TextButton {
    /// `TextButtonClass(unsigned id, char const * text, TextPrintType style,
    /// int x, int y, int w, int h, int blackborder)`.
    pub unsafe fn new(
        id: u32,
        text: *const c_char,
        style: u16,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        blackborder: bool,
    ) -> Self {
        let mut button = TextButton {
            inner: std::mem::zeroed(),
        };
        TextButtonClass::construct_1(
            &raw mut button.inner,
            id,
            text,
            style,
            x,
            y,
            w,
            h,
            blackborder as i32,
        );
        button
    }

    /// `TextButtonClass(void)`.
    pub unsafe fn new_default() -> Self {
        let mut button = TextButton {
            inner: std::mem::zeroed(),
        };
        TextButtonClass::construct(&raw mut button.inner);
        button
    }

    /// `TextButtonClass(unsigned id, int text, TextPrintType style, ...)`.
    pub unsafe fn new_text_id(
        id: u32,
        text_id: i32,
        style: u16,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        blackborder: bool,
    ) -> Self {
        let mut button = TextButton {
            inner: std::mem::zeroed(),
        };
        TextButtonClass::construct_2(
            &raw mut button.inner,
            id,
            text_id,
            style,
            x,
            y,
            w,
            h,
            blackborder as i32,
        );
        button
    }

    /// `Draw_Me(forced)`: true when the button was redrawn.
    pub unsafe fn draw_me(&mut self, forced: bool) -> bool {
        TextButtonClass::Draw_Me(&mut self.inner, forced as i32) != 0
    }

    /// `Draw_Background()`: the border, then the filled state box.
    pub unsafe fn draw_background(&mut self) {
        TextButtonClass::Draw_Background(&mut self.inner)
    }

    /// `Draw_Text(text)`: the style selection and the print.
    pub unsafe fn draw_text(&mut self, text: *const c_char) {
        TextButtonClass::Draw_Text(&mut self.inner, text)
    }

    /// `Set_Text(char const *, bool)`.
    pub unsafe fn set_text(&mut self, text: *const c_char, resize: bool) {
        TextButtonClass::Set_Text_5(&mut self.inner, text, resize)
    }

    /// `Set_Text(int, bool)`.
    pub unsafe fn set_text_id(&mut self, text_id: i32, resize: bool) {
        TextButtonClass::Set_Text_6(&mut self.inner, text_id, resize)
    }

    /// `Set_Style(TextPrintType)`.
    pub unsafe fn set_style(&mut self, style: u16) {
        TextButtonClass::Set_Style(&mut self.inner, style)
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
    pub fn id(&self) -> u32 {
        self.inner.ID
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
    pub fn is_disabled(&self) -> bool {
        self.inner.IsDisabled != 0
    }
    pub fn is_to_repaint(&self) -> bool {
        self.inner.IsToRepaint != 0
    }
    pub fn is_black_border(&self) -> bool {
        self.inner.IsBlackBorder != 0
    }
    pub fn print_flags(&self) -> u16 {
        self.inner.PrintFlags
    }
    pub fn string(&self) -> *const c_char {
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

    pub fn set_pressed(&mut self, pressed: bool) {
        self.inner.IsPressed = pressed as u32;
    }

    pub fn set_on(&mut self, on: bool) {
        self.inner.IsOn = on as u32;
    }

    pub fn set_disabled(&mut self, disabled: bool) {
        self.inner.IsDisabled = disabled as u32;
    }

    pub fn set_to_repaint(&mut self, repaint: bool) {
        self.inner.IsToRepaint = repaint as u32;
    }
}

impl Default for TextButton {
    fn default() -> Self {
        unsafe { Self::new_default() }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

pub type Handle = TextButton;

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_make(
    id: u32,
    text: *const c_char,
    style: u16,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    blackborder: i32,
) -> *mut Handle {
    Box::into_raw(Box::new(TextButton::new(
        id,
        text,
        style,
        x,
        y,
        w,
        h,
        blackborder != 0,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_make_default() -> *mut Handle {
    Box::into_raw(Box::new(TextButton::new_default()))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_make_id(
    id: u32,
    text_id: i32,
    style: u16,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    blackborder: i32,
) -> *mut Handle {
    Box::into_raw(Box::new(TextButton::new_text_id(
        id,
        text_id,
        style,
        x,
        y,
        w,
        h,
        blackborder != 0,
    )))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_free(button: *mut Handle) {
    if !button.is_null() {
        drop(Box::from_raw(button));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_x(button: *const Handle) -> i32 {
    (*button).x()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_y(button: *const Handle) -> i32 {
    (*button).y()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_width(button: *const Handle) -> i32 {
    (*button).width()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_height(button: *const Handle) -> i32 {
    (*button).height()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_id(button: *const Handle) -> u32 {
    (*button).id()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_flags(button: *const Handle) -> u32 {
    (*button).flags()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_is_pressed(button: *const Handle) -> i32 {
    (*button).is_pressed() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_is_on(button: *const Handle) -> i32 {
    (*button).is_on() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_is_disabled(button: *const Handle) -> i32 {
    (*button).is_disabled() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_is_to_repaint(button: *const Handle) -> i32 {
    (*button).is_to_repaint() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_is_black_border(button: *const Handle) -> i32 {
    (*button).is_black_border() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_print_flags(button: *const Handle) -> u16 {
    (*button).print_flags()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_string(button: *const Handle) -> *const c_char {
    (*button).string()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_set_pressed(button: *mut Handle, pressed: i32) {
    (*button).set_pressed(pressed != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_set_on(button: *mut Handle, on: i32) {
    (*button).set_on(on != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_set_disabled(button: *mut Handle, disabled: i32) {
    (*button).set_disabled(disabled != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_set_to_repaint(button: *mut Handle, repaint: i32) {
    (*button).set_to_repaint(repaint != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_set_style(button: *mut Handle, style: u16) {
    (*button).set_style(style);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_set_text(
    button: *mut Handle,
    text: *const c_char,
    resize: i32,
) {
    (*button).set_text(text, resize != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_set_text_id(button: *mut Handle, text_id: i32, resize: i32) {
    (*button).set_text_id(text_id, resize != 0);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_draw_me(button: *mut Handle, forced: i32) -> i32 {
    (*button).draw_me(forced != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_draw_background(button: *mut Handle) {
    (*button).draw_background();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_draw_text(button: *mut Handle, text: *const c_char) {
    (*button).draw_text(text);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_set_font(height: i8, y_spacing: i32) {
    generated::textbtn_set_font(height, y_spacing);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_set_color_scheme(scheme: *mut RemapControlType) {
    generated::textbtn_set_color_scheme(scheme);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_set_logic_page(on_seen: i32) {
    generated::textbtn_set_logic_page_raw(on_seen);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_reset_record() {
    reset_record();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_record() -> *const TextbtnRecord {
    &raw const TEXTBTN_RECORD
}

#[no_mangle]
pub unsafe extern "C" fn cnc_textbtn_pixel_width_of(text: *const c_char) -> u32 {
    if text.is_null() {
        0
    } else {
        (libcshim::cnc_strlen(text) * 6) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crate_is_wired() {
        let mut text = b"button\0".to_vec();
        let button = unsafe {
            TextButton::new(
                7,
                text.as_mut_ptr() as *const c_char,
                0x0102,
                10,
                20,
                -1,
                -1,
                false,
            )
        };
        assert_eq!(button.x(), 10);
        assert_eq!(button.y(), 20);
        assert_eq!(
            button.width(),
            44,
            "`button` is six bytes, six pixels each + 8"
        );
        assert_eq!(button.height(), 17, "12 + 3 + 2");
        assert_eq!(button.print_flags(), 0x0102);
        assert_eq!(button.string_bytes(), b"button");
        assert_eq!(button.flags(), 5);
        assert!(
            !button.is_to_repaint(),
            "the char-pointer constructor never calls Set_Text"
        );
        assert!(!button.is_black_border());
        text[0] = b'B';
        assert_eq!(button.string_bytes(), b"Button", "the text is not copied");
    }

    #[test]
    fn the_default_constructor_is_not_flagged() {
        let button = unsafe { TextButton::new_default() };
        assert_eq!(
            (button.x(), button.y(), button.width(), button.height()),
            (0, 0, 0, 0)
        );
        assert_eq!(button.print_flags(), 2);
        assert_eq!(button.flags(), 5);
        assert!(!button.is_to_repaint());
        assert!(button.string().is_null());
    }

    #[test]
    fn the_text_id_constructor_ignores_txt_none() {
        let none = unsafe { TextButton::new_text_id(1, 0, 2, 0, 0, -1, -1, false) };
        assert!(none.string().is_null(), "TXT_NONE is 0");
        assert!(
            !none.is_to_repaint(),
            "TXT_NONE never reaches Set_Text(char)"
        );

        let named = unsafe { TextButton::new_text_id(2, 77, 2, 0, 0, -1, -1, false) };
        assert_eq!(named.string_bytes(), b"T77");
        assert_eq!(
            named.width(),
            26,
            "`T77` is three bytes, six pixels each + 8"
        );
    }

    #[test]
    fn a_forced_draw_paints_the_box_and_the_text() {
        let mut text = b"Go\0".to_vec();
        let scheme = &mut RemapControlType::default() as *mut RemapControlType;
        unsafe {
            generated::textbtn_set_color_scheme(scheme);
            reset_record();
            let mut button = TextButton::new(
                1,
                text.as_mut_ptr() as *const c_char,
                0x0002,
                10,
                20,
                30,
                12,
                false,
            );
            assert!(button.draw_me(true));
            let record = &*cnc_textbtn_record();
            assert_eq!(record.hide_calls, 1);
            assert_eq!(
                (
                    record.hide_x1,
                    record.hide_y1,
                    record.hide_x2,
                    record.hide_y2
                ),
                (10, 20, 39, 31)
            );
            assert_eq!(record.show_calls, 1);
            assert_eq!(record.rect_calls, 0);
            assert_eq!(record.box_calls, 1);
            assert_eq!(
                (record.box_x, record.box_y, record.box_w, record.box_h),
                (10, 20, 30, 12)
            );
            assert_eq!(record.box_style, 1);
            assert_eq!(record.box_filled, 1);
            assert_eq!(record.fancy_calls, 1);
            assert_eq!((record.fancy_x, record.fancy_y), (24, 21));
            assert_eq!(record.fancy_back, 0);
            assert_eq!(record.fancy_flag, 0x0002 | 0x4000 | 0x1000 | 0x0100);
            assert_eq!(record.fancy_fore_is_scheme, 1);
        }
    }
}

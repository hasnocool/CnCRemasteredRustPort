//! `TextLabelClass` — `TIBERIANDAWN/TXTLABEL.CPP`, translated.
//!
//! A text label is the smallest gadget in the game: a `char *` to print, a
//! position, a colour and a `TextPrintType` style. The shipped unit is 22 own
//! live lines, a constructor and an overridden `Draw_Me`:
//!
//! * the constructor chains to `GadgetClass(x, y, 1, 1, 0, 0)` — a one-pixel
//!   gadget at the label's position — and then records the text, colour, style,
//!   `UserData = 0`, `PixWidth = -1` and `Segments = 0`;
//! * `Draw_Me` asks the base class whether the gadget is due a redraw, and only
//!   then prints. `PixWidth == -1` selects the unclipped `Fancy_Text_Print`;
//!   any other width selects `Conquer_Clip_Text_Print`.
//!
//! **This is the Tiberian Dawn twin, and its shape is not Red Alert's.** The TD
//! `TXTLABEL.CPP` is two members; the Red Alert copy is a larger unit with its
//! own `Set_Text`/`Measure` arithmetic. Both derive from `GadgetClass`, which
//! cpp2rust cannot translate as concrete inheritance: the translation flattens
//! the base fields into the label (they are the same `#[repr(C)]` prefix, in
//! the same order), routes the base `Draw_Me` at the shipped flag gate, and
//! restores the base initialiser the translation dropped. `tools/
//! patch_txtlabel_td_output.py` asserts each of those before it rewrites.
//!
//! The one shipped width trap: `UserData` is `unsigned long`, which is 4 bytes
//! on the Win32 target and 8 on this host. It is pinned to `uint32_t` in the
//! extraction and `u32` here.
//!
//! The two renderers are not this unit's arithmetic. They are recorded by
//! stand-ins so the differential harness can check which one `Draw_Me` chose
//! and with what arguments, without a screen.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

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
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

/// A text label, with the flattened `GadgetClass` prefix.
#[derive(Clone)]
pub struct TextLabel {
    inner: TextLabelClass,
}

impl TextLabel {
    /// The shipped constructor: `GadgetClass(x, y, 1, 1, 0, 0)` and the five
    /// member assignments, transcribed.
    pub fn new(text: *mut c_char, x: i32, y: i32, color: i32, style: u16) -> Self {
        let mut label = TextLabel {
            inner: unsafe { std::mem::zeroed() },
        };
        unsafe {
            TextLabelClass::construct(&raw mut label.inner, text, x, y, color, style);
        }
        label
    }

    /// `Draw_Me`: true when the gadget was redrawn, false when it was not due.
    ///
    /// The base `GadgetClass::Draw_Me` gate answers `forced || IsToRepaint` and
    /// clears `IsToRepaint`; the label prints only on the true branch.
    pub fn draw_me(&mut self, forced: bool) -> bool {
        unsafe { self.inner.Draw_Me(forced as i32) != 0 }
    }

    /// The shipped inline `Set_Text`, which only re-points the text.
    pub fn set_text(&mut self, text: *mut c_char) {
        unsafe { self.inner.Set_Text(text) }
    }

    /// The label's text pointer, as the renderer receives it.
    pub fn text(&self) -> *mut c_char {
        self.inner.Text
    }

    /// `GadgetClass`'s position and one-pixel size.
    pub fn position(&self) -> (i32, i32) {
        (self.inner.X, self.inner.Y)
    }

    /// The base's one-pixel size, which is always `(1, 1)` for a label.
    pub fn size(&self) -> (i32, i32) {
        (self.inner.Width, self.inner.Height)
    }

    /// `UserData`, the general-purpose field the caller owns.
    pub fn user_data(&self) -> u32 {
        self.inner.UserData
    }

    /// `Style`, the `TextPrintType` the label prints with.
    pub fn style(&self) -> u16 {
        self.inner.Style
    }

    /// `Color`, the foreground the label prints in.
    pub fn color(&self) -> i32 {
        self.inner.Color
    }

    /// `PixWidth`: `-1` means unclipped, anything else is the clipping width.
    pub fn pix_width(&self) -> i32 {
        self.inner.PixWidth
    }

    /// `Segments`, the shipped `char`.
    pub fn segments(&self) -> i8 {
        self.inner.Segments
    }

    /// The base's redraw flag, which `Draw_Me` clears on a successful draw.
    pub fn is_to_repaint(&self) -> bool {
        self.inner.IsToRepaint != 0
    }

    /// Set the redraw flag the way `GadgetClass::Flag_To_Redraw` does.
    pub fn set_to_repaint(&mut self, flag: bool) {
        self.inner.IsToRepaint = flag as u32;
    }

    /// Set the clipping width, the only branch selector in `Draw_Me`.
    pub fn set_pix_width(&mut self, width: i32) {
        self.inner.PixWidth = width;
    }
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

/// The opaque label handle the C++ harness holds.
pub type Label = TextLabel;

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_make_label(
    text: *mut c_char,
    x: i32,
    y: i32,
    color: i32,
    style: u16,
) -> *mut Label {
    Box::into_raw(Box::new(TextLabel::new(text, x, y, color, style)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_free_label(label: *mut Label) {
    if !label.is_null() {
        drop(Box::from_raw(label));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_text(label: *const Label) -> *mut c_char {
    (*label).text()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_set_text(label: *mut Label, text: *mut c_char) {
    (*label).set_text(text);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_draw_me(label: *mut Label, forced: i32) -> i32 {
    (*label).draw_me(forced != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_x(label: *const Label) -> i32 {
    (*label).position().0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_y(label: *const Label) -> i32 {
    (*label).position().1
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_width(label: *const Label) -> i32 {
    (*label).size().0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_height(label: *const Label) -> i32 {
    (*label).size().1
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_user_data(label: *const Label) -> u32 {
    (*label).user_data()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_style(label: *const Label) -> u16 {
    (*label).style()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_color(label: *const Label) -> i32 {
    (*label).color()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_pix_width(label: *const Label) -> i32 {
    (*label).pix_width()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_segments(label: *const Label) -> i32 {
    (*label).segments() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_is_to_repaint(label: *const Label) -> i32 {
    (*label).is_to_repaint() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_set_pix_width(label: *mut Label, width: i32) {
    (*label).set_pix_width(width);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_set_to_repaint(label: *mut Label, flag: i32) {
    (*label).set_to_repaint(flag != 0);
}

// The renderer recorders' read side, so the harness can compare what the
// translation printed with what the C++ reference printed.

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_reset_call() {
    crate::generated::cnc_txtlabel_td_reset_call();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_call_kind() -> i32 {
    CNC_TXT_CALL_KIND
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_call_x() -> u32 {
    CNC_TXT_CALL_X
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_call_y() -> u32 {
    CNC_TXT_CALL_Y
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_call_fore() -> u32 {
    CNC_TXT_CALL_FORE
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_call_back() -> u32 {
    CNC_TXT_CALL_BACK
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_call_flag() -> u16 {
    CNC_TXT_CALL_FLAG
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_call_width() -> u32 {
    CNC_TXT_CALL_WIDTH
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_td_call_text() -> *const c_char {
    CNC_TXT_CALL_TEXT
}

#[test]
fn the_crate_is_wired() {
    let mut text = b"label\0".to_vec();
    let mut label = TextLabel::new(text.as_mut_ptr() as *mut c_char, 10, 20, 3, 0x0022);
    // The constructor is `GadgetClass(x, y, 1, 1, 0, 0)` plus the five members.
    assert_eq!(label.position(), (10, 20));
    assert_eq!(label.size(), (1, 1));
    assert_eq!(label.user_data(), 0);
    assert_eq!(label.style(), 0x0022);
    assert_eq!(label.color(), 3);
    assert_eq!(
        label.pix_width(),
        -1,
        "unclipped until a caller sets a width"
    );
    assert_eq!(label.segments(), 0);

    // `Draw_Me` on a fresh label: not due, so the base gate answers false and
    // nothing is printed.
    assert!(!label.draw_me(false));
    // Forced, so the base gate answers true and the unclipped renderer runs.
    assert!(label.draw_me(true));
    assert_eq!(
        unsafe { cnc_txtlabel_td_call_kind() },
        1,
        "PixWidth -1 selects Fancy_Text_Print"
    );
    // A width selects the clipping renderer instead.
    label.set_pix_width(120);
    assert!(label.draw_me(true));
    assert_eq!(
        unsafe { cnc_txtlabel_td_call_kind() },
        2,
        "a width selects Conquer_Clip_Text_Print"
    );
    assert_eq!(unsafe { cnc_txtlabel_td_call_width() }, 120);
    // The redraw flag makes an unforced draw happen, and the draw clears it.
    label.set_to_repaint(true);
    assert!(label.is_to_repaint());
    assert!(label.draw_me(false));
    assert!(!label.is_to_repaint(), "the base gate clears the flag");
}

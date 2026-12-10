//! `TextLabelClass` — `REDALERT/TXTLABEL.CPP`, translated.
//!
//! A text label is the smallest gadget in the game: a `char *` to print, a
//! position, a `RemapControlType *` colour and a `TextPrintType` style. The
//! shipped unit is 22 own live lines, a constructor and an overridden
//! `Draw_Me`:
//!
//! * the constructor chains to `GadgetClass(x, y, 1, 1, 0, 0)` — a one-pixel
//!   gadget at the label's position — and then records the text, colour, style,
//!   `UserData1 = 0`, `UserData2 = 0` and `PixWidth = -1`;
//! * `Draw_Me` asks the base class whether the gadget is due a redraw, and only
//!   then prints. `PixWidth == -1` selects the unclipped `Simple_Text_Print`;
//!   any other width selects `Conquer_Clip_Text_Print`.
//!
//! **This is the Red Alert copy, and its contract differs from Tiberian Dawn's
//! twin.** RA takes `RemapControlType * color`, carries `UserData1`/`UserData2`,
//! calls the non-variadic `Simple_Text_Print`, and has no `Segments`. Both
//! derive from `GadgetClass`, which cpp2rust cannot translate as concrete
//! inheritance: the translation flattens the base fields into the label (they
//! are the same `#[repr(C)]` prefix, in the same order), routes the base
//! `Draw_Me` at the shipped flag gate, and restores the base initialiser the
//! translation dropped. `tools/patch_txtlabel_output.py` asserts each of those
//! before it rewrites.
//!
//! The shipped width trap: `UserData1`/`UserData2` are `unsigned long`, 4 bytes
//! on the Win32 target and 8 on this host. They are pinned to `uint32_t` in the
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
    pub fn new(
        text: *mut c_char,
        x: i32,
        y: i32,
        color: *mut RemapControlType,
        style: u16,
    ) -> Self {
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

    /// `UserData1`, the first general-purpose field the caller owns.
    pub fn user_data1(&self) -> u32 {
        self.inner.UserData1
    }

    /// `UserData2`, the second general-purpose field the caller owns.
    pub fn user_data2(&self) -> u32 {
        self.inner.UserData2
    }

    /// `Style`, the `TextPrintType` the label prints with.
    pub fn style(&self) -> u16 {
        self.inner.Style
    }

    /// `Color`, the `RemapControlType *` the label prints in.
    pub fn color(&self) -> *mut RemapControlType {
        self.inner.Color
    }

    /// `PixWidth`: `-1` means unclipped, anything else is the clipping width.
    pub fn pix_width(&self) -> i32 {
        self.inner.PixWidth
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
pub unsafe extern "C" fn cnc_txtlabel_make_label(
    text: *mut c_char,
    x: i32,
    y: i32,
    color: *mut RemapControlType,
    style: u16,
) -> *mut Label {
    Box::into_raw(Box::new(TextLabel::new(text, x, y, color, style)))
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_free_label(label: *mut Label) {
    if !label.is_null() {
        drop(Box::from_raw(label));
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_text(label: *const Label) -> *mut c_char {
    (*label).text()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_set_text(label: *mut Label, text: *mut c_char) {
    (*label).set_text(text);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_draw_me(label: *mut Label, forced: i32) -> i32 {
    (*label).draw_me(forced != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_x(label: *const Label) -> i32 {
    (*label).position().0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_y(label: *const Label) -> i32 {
    (*label).position().1
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_width(label: *const Label) -> i32 {
    (*label).size().0
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_height(label: *const Label) -> i32 {
    (*label).size().1
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_user_data1(label: *const Label) -> u32 {
    (*label).user_data1()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_user_data2(label: *const Label) -> u32 {
    (*label).user_data2()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_style(label: *const Label) -> u16 {
    (*label).style()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_color(label: *const Label) -> *mut RemapControlType {
    (*label).color()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_pix_width(label: *const Label) -> i32 {
    (*label).pix_width()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_is_to_repaint(label: *const Label) -> i32 {
    (*label).is_to_repaint() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_set_pix_width(label: *mut Label, width: i32) {
    (*label).set_pix_width(width);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_set_to_repaint(label: *mut Label, flag: i32) {
    (*label).set_to_repaint(flag != 0);
}

// The renderer recorders' read side, so the harness can compare what the
// translation printed with what the C++ reference printed.

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_reset_call() {
    crate::generated::cnc_txtlabel_reset_call();
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_call_kind() -> i32 {
    CNC_TXT_CALL_KIND
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_call_x() -> u32 {
    CNC_TXT_CALL_X
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_call_y() -> u32 {
    CNC_TXT_CALL_Y
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_call_fore() -> *mut RemapControlType {
    CNC_TXT_CALL_FORE
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_call_back() -> u32 {
    CNC_TXT_CALL_BACK
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_call_flag() -> u16 {
    CNC_TXT_CALL_FLAG
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_call_width() -> i32 {
    CNC_TXT_CALL_WIDTH
}

#[no_mangle]
pub unsafe extern "C" fn cnc_txtlabel_call_text() -> *const c_char {
    CNC_TXT_CALL_TEXT
}

#[test]
fn the_crate_is_wired() {
    let mut text = b"label\0".to_vec();
    let mut remap: RemapControlType = unsafe { std::mem::zeroed() };
    remap.Color = 42;
    let mut label = TextLabel::new(
        text.as_mut_ptr() as *mut c_char,
        10,
        20,
        &raw mut remap,
        0x0022,
    );
    // The constructor is `GadgetClass(x, y, 1, 1, 0, 0)` plus the five members.
    assert_eq!(label.position(), (10, 20));
    assert_eq!(label.size(), (1, 1));
    assert_eq!(label.user_data1(), 0);
    assert_eq!(label.user_data2(), 0);
    assert_eq!(label.style(), 0x0022);
    assert_eq!(label.color(), &raw mut remap);
    assert_eq!(
        label.pix_width(),
        -1,
        "unclipped until a caller sets a width"
    );

    // `Draw_Me` on a fresh label: not due, so the base gate answers false and
    // nothing is printed.
    assert!(!label.draw_me(false));
    // Forced, so the base gate answers true and the unclipped renderer runs.
    assert!(label.draw_me(true));
    assert_eq!(
        unsafe { cnc_txtlabel_call_kind() },
        1,
        "PixWidth -1 selects Simple_Text_Print"
    );
    // A width selects the clipping renderer instead.
    label.set_pix_width(120);
    assert!(label.draw_me(true));
    assert_eq!(
        unsafe { cnc_txtlabel_call_kind() },
        2,
        "a width selects Conquer_Clip_Text_Print"
    );
    assert_eq!(unsafe { cnc_txtlabel_call_width() }, 120);
    // The redraw flag makes an unforced draw happen, and the draw clears it.
    label.set_to_repaint(true);
    assert!(label.is_to_repaint());
    assert!(label.draw_me(false));
    assert!(!label.is_to_repaint(), "the base gate clears the flag");
}

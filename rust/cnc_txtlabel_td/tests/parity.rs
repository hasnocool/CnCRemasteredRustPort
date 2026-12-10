//! `TextLabelClass` from `TIBERIANDAWN/TXTLABEL.CPP`, checked against the
//! shipped source.
//!
//! Every expectation here was **read off the shipped function, not guessed** —
//! either from the shipped constructor's initialiser list or from the shipped
//! `Draw_Me` and `GadgetClass` bodies, and every one is also compared against
//! the C++ extraction by `cpp/harness/txtlabel_td_diff.cpp` (`37008 checks, 0
//! failures`).
//!
//! The TD unit is deliberately tiny: a constructor and an overridden
//! `Draw_Me`. The behaviour worth pinning is the one that is easy to get wrong
//! when copying the Red Alert twin:
//!
//! * the base is `GadgetClass(x, y, 1, 1, 0, 0)` — a one-pixel gadget — and the
//!   translation must carry those fields even though cpp2rust drops them;
//! * `Draw_Me` prints only when the base gate (`forced || IsToRepaint`) answers
//!   true, and the base gate clears `IsToRepaint`;
//! * `PixWidth == -1` selects `Fancy_Text_Print`, anything else selects
//!   `Conquer_Clip_Text_Print` with `PixWidth` converted to `unsigned`;
//! * `UserData` is the shipped `unsigned long`, four bytes on Win32, pinned to
//!   `u32` here.
#![allow(static_mut_refs)]

use cnc_txtlabel_td::*;
use std::ffi::CString;

fn label(text: &CString, x: i32, y: i32, color: i32, style: u16) -> TextLabel {
    TextLabel::new(text.as_ptr() as *mut _, x, y, color, style)
}

fn reset() {
    unsafe { cnc_txtlabel_td_reset_call() }
}

/// The renderer recorders are process-wide, so the cases run one at a time.
/// Cargo runs test functions in parallel by default; without this guard two
/// cases would read each other's recorded call.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn call(kind: i32) -> (i32, u32, u32, u32, u32, u16, u32, *const i8) {
    unsafe {
        assert_eq!(CNC_TXT_CALL_KIND, kind, "the renderer chosen");
        (
            CNC_TXT_CALL_KIND,
            CNC_TXT_CALL_X,
            CNC_TXT_CALL_Y,
            CNC_TXT_CALL_FORE,
            CNC_TXT_CALL_BACK,
            CNC_TXT_CALL_FLAG,
            CNC_TXT_CALL_WIDTH,
            CNC_TXT_CALL_TEXT,
        )
    }
}

/// The constructor is `GadgetClass(x, y, 1, 1, 0, 0)` plus the five member
/// assignments (`TIBERIANDAWN/TXTLABEL.CPP:63-72`).
#[test]
fn the_constructor_is_the_shipped_one_pixel_gadget_and_five_members() {
    let _serial = serial();
    let text = CString::new("hello").unwrap();
    let l = label(&text, 10, 20, 3, 0x0022);
    assert_eq!(l.position(), (10, 20), "X and Y are the arguments");
    assert_eq!(l.size(), (1, 1), "GadgetClass(x, y, 1, 1, 0, 0)");
    assert_eq!(l.text(), text.as_ptr() as *mut _, "Text = txt");
    assert_eq!(l.color(), 3, "Color = color");
    assert_eq!(l.style(), 0x0022, "Style = style");
    assert_eq!(l.user_data(), 0, "UserData = 0");
    assert_eq!(l.pix_width(), -1, "PixWidth = -1");
    assert_eq!(l.segments(), 0, "Segments = 0");
    assert!(
        !l.is_to_repaint(),
        "the base constructor clears IsToRepaint"
    );
}

/// The flattened base's field widths are the shipped ones. `UserData` is the
/// trap: the shipped `unsigned long` is four bytes on Win32 and eight on this
/// host, so the translation pins it to `u32`.
#[test]
fn the_flattened_base_widths_are_the_shipped_ones() {
    let _serial = serial();
    use std::mem::{offset_of, size_of};
    assert_eq!(
        size_of::<TextLabelClass>(),
        64,
        "the flattened #[repr(C)] layout, base first"
    );
    assert_eq!(offset_of!(TextLabelClass, X), 0);
    assert_eq!(offset_of!(TextLabelClass, Y), 4);
    assert_eq!(offset_of!(TextLabelClass, Width), 8);
    assert_eq!(offset_of!(TextLabelClass, Height), 12);
    assert_eq!(
        offset_of!(TextLabelClass, UserData),
        32,
        "unsigned long, pinned to 32 bits"
    );
    assert_eq!(
        offset_of!(TextLabelClass, Style),
        36,
        "TextPrintType, unsigned short"
    );
    assert_eq!(offset_of!(TextLabelClass, Text), 40);
    assert_eq!(offset_of!(TextLabelClass, Color), 48);
    assert_eq!(offset_of!(TextLabelClass, PixWidth), 52);
    assert_eq!(offset_of!(TextLabelClass, Segments), 56);
    assert_eq!(offset_of!(TextLabelClass, CRC), 58);
}

/// A fresh label is not due a redraw: the base gate answers false and nothing
/// is printed (`GADGET.CPP:383-391`).
#[test]
fn a_fresh_label_drawn_unforced_prints_nothing() {
    let _serial = serial();
    let text = CString::new("quiet").unwrap();
    let mut l = label(&text, 0, 0, 1, 0);
    reset();
    assert!(!l.draw_me(false));
    unsafe { assert_eq!(CNC_TXT_CALL_KIND, 0, "no renderer was called") }
}

/// A forced draw passes the gate and takes the unclipped branch, because the
/// constructor's `PixWidth` is `-1`.
#[test]
fn a_forced_draw_takes_the_unclipped_renderer() {
    let _serial = serial();
    let text = CString::new("loud").unwrap();
    let mut l = label(&text, 11, 22, 0x1234, 0x0100);
    reset();
    assert!(l.draw_me(true));
    let (kind, x, y, fore, back, flag, width, printed) = call(1);
    assert_eq!(
        (kind, x, y, fore, back, flag, width),
        (1, 11, 22, 0x1234, 0, 0x0100, 0),
        "Fancy_Text_Print(\"%s\", X, Y, Color, TBLACK, Style, Text)"
    );
    assert_eq!(
        printed,
        l.text() as *const i8,
        "the only vararg is the label's own text"
    );
}

/// Any `PixWidth` other than `-1` selects the clipping renderer, and the width
/// is the shipped `int` to `unsigned` conversion.
#[test]
fn any_other_pix_width_takes_the_clipping_renderer() {
    let _serial = serial();
    let text = CString::new("clip").unwrap();
    let mut l = label(&text, 7, 9, 12, 0x0102);
    l.set_pix_width(120);
    reset();
    assert!(l.draw_me(true));
    let (_, x, y, fore, back, flag, width, printed) = call(2);
    assert_eq!(
        (x, y, fore, back, flag, width),
        (7, 9, 12, 0, 0x0102, 120),
        "Conquer_Clip_Text_Print(Text, X, Y, Color, TBLACK, Style, PixWidth)"
    );
    assert_eq!(printed, l.text() as *const i8);

    // The width is cast exactly as the shipped call casts `int` to `unsigned`.
    l.set_pix_width(-2);
    reset();
    assert!(l.draw_me(true));
    unsafe {
        assert_eq!(CNC_TXT_CALL_KIND, 2);
        assert_eq!(CNC_TXT_CALL_WIDTH, 0xFFFF_FFFE);
    }
}

/// `IsToRepaint` makes an unforced draw happen, and the base gate clears it —
/// which is the whole of the inherited redraw contract (`GADGET.CPP:383-391`).
#[test]
fn the_redraw_flag_drives_an_unforced_draw_and_is_cleared() {
    let _serial = serial();
    let text = CString::new("flag").unwrap();
    let mut l = label(&text, 1, 2, 3, 0x0020);
    l.set_to_repaint(true);
    assert!(l.is_to_repaint());
    reset();
    assert!(
        l.draw_me(false),
        "a set flag lets the unforced draw through"
    );
    assert!(!l.is_to_repaint(), "and the satisfied gate clears it");
    let (kind, ..) = call(1);
    assert_eq!(kind, 1);
}

/// `Set_Text` only re-points the pointer (`TXTLABEL.H:76`), and the next draw
/// prints the replacement.
#[test]
fn set_text_repoints_and_the_next_draw_uses_it() {
    let _serial = serial();
    let first = CString::new("first").unwrap();
    let second = CString::new("second").unwrap();
    let mut l = label(&first, 4, 5, 6, 0);
    l.set_text(second.as_ptr() as *mut _);
    assert_eq!(l.text(), second.as_ptr() as *mut _);
    reset();
    assert!(l.draw_me(true));
    unsafe {
        assert_eq!(
            CNC_TXT_CALL_TEXT,
            second.as_ptr(),
            "the renderer receives the replacement"
        );
    }
}

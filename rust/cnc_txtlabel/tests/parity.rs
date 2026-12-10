//! `TextLabelClass` from `REDALERT/TXTLABEL.CPP`, checked against the shipped
//! source.
//!
//! Every expectation here was **read off the shipped function, not guessed** —
//! either from the shipped constructor's initialiser list or from the shipped
//! `Draw_Me` and `GadgetClass` bodies, and every one is also compared against
//! the C++ extraction by `cpp/harness/txtlabel_diff.cpp`.
//!
//! The unit is deliberately tiny: a constructor and an overridden `Draw_Me`.
//! The behaviour worth pinning is the Red Alert contract, which differs from
//! the Tiberian Dawn twin:
//!
//! * the base is `GadgetClass(x, y, 1, 1, 0, 0)` — a one-pixel gadget — and the
//!   translation must carry those fields even though cpp2rust drops them;
//! * `Draw_Me` prints only when the base gate (`forced || IsToRepaint`) answers
//!   true, and the base gate clears `IsToRepaint`;
//! * `PixWidth == -1` selects `Simple_Text_Print`, anything else selects
//!   `Conquer_Clip_Text_Print` with `PixWidth` as an `int` width;
//! * `Color` is a `RemapControlType *`, and `UserData1`/`UserData2` are the
//!   shipped `unsigned long`, four bytes on Win32, pinned to `u32` here.
#![allow(static_mut_refs)]

use cnc_txtlabel::*;
use std::ffi::c_char;
use std::ffi::CString;

fn label(text: &CString, x: i32, y: i32, color: *mut RemapControlType, style: u16) -> TextLabel {
    TextLabel::new(text.as_ptr() as *mut _, x, y, color, style)
}

fn reset() {
    unsafe { cnc_txtlabel_reset_call() }
}

/// The renderer recorders are process-wide, so the cases run one at a time.
/// Cargo runs test functions in parallel by default; without this guard two
/// cases would read each other's recorded call.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn call(
    kind: i32,
) -> (
    i32,
    u32,
    u32,
    *mut RemapControlType,
    u32,
    u16,
    i32,
    *const c_char,
) {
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
/// assignments (`REDALERT/TXTLABEL.CPP:59-69`).
#[test]
fn the_constructor_is_the_shipped_one_pixel_gadget_and_five_members() {
    let _serial = serial();
    let text = CString::new("hello").unwrap();
    let mut remap: RemapControlType = unsafe { std::mem::zeroed() };
    let color = &raw mut remap;
    let l = label(&text, 10, 20, color, 0x0022);
    assert_eq!(l.position(), (10, 20), "X and Y are the arguments");
    assert_eq!(l.size(), (1, 1), "GadgetClass(x, y, 1, 1, 0, 0)");
    assert_eq!(l.text(), text.as_ptr() as *mut _, "Text = txt");
    assert_eq!(l.color(), color, "Color = color, a RemapControlType *");
    assert_eq!(l.style(), 0x0022, "Style = style");
    assert_eq!(l.user_data1(), 0, "UserData1 = 0");
    assert_eq!(l.user_data2(), 0, "UserData2 = 0");
    assert_eq!(l.pix_width(), -1, "PixWidth = -1");
    assert!(
        !l.is_to_repaint(),
        "the base constructor clears IsToRepaint"
    );
}

/// The flattened base's field widths are the shipped ones. `UserData1` and
/// `UserData2` are the trap: the shipped `unsigned long` is four bytes on
/// Win32 and eight on this host, so the translation pins them to `u32`.
#[test]
fn the_flattened_base_widths_are_the_shipped_ones() {
    let _serial = serial();
    use std::mem::{offset_of, size_of};
    assert_eq!(
        size_of::<RemapControlType>(),
        282,
        "DEFINES.H:3498's byte-only struct"
    );
    assert_eq!(
        size_of::<TextLabelClass>(),
        72,
        "the flattened #[repr(C)] layout, base first"
    );
    assert_eq!(offset_of!(TextLabelClass, X), 0);
    assert_eq!(offset_of!(TextLabelClass, Y), 4);
    assert_eq!(offset_of!(TextLabelClass, Width), 8);
    assert_eq!(offset_of!(TextLabelClass, Height), 12);
    assert_eq!(offset_of!(TextLabelClass, Flags), 16);
    assert_eq!(
        offset_of!(TextLabelClass, UserData1),
        32,
        "unsigned long, pinned to 32 bits"
    );
    assert_eq!(
        offset_of!(TextLabelClass, UserData2),
        36,
        "unsigned long, pinned to 32 bits"
    );
    assert_eq!(
        offset_of!(TextLabelClass, Style),
        40,
        "TextPrintType, unsigned short"
    );
    assert_eq!(offset_of!(TextLabelClass, Text), 48);
    assert_eq!(offset_of!(TextLabelClass, Color), 56, "RemapControlType *");
    assert_eq!(offset_of!(TextLabelClass, PixWidth), 64);
}

/// A fresh label is not due a redraw: the base gate answers false and nothing
/// is printed (`GADGET.CPP:423-431`).
#[test]
fn a_fresh_label_drawn_unforced_prints_nothing() {
    let _serial = serial();
    let text = CString::new("quiet").unwrap();
    let mut remap: RemapControlType = unsafe { std::mem::zeroed() };
    let mut l = label(&text, 0, 0, &raw mut remap, 0);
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
    let mut remap: RemapControlType = unsafe { std::mem::zeroed() };
    let color = &raw mut remap;
    let mut l = label(&text, 11, 22, color, 0x0100);
    reset();
    assert!(l.draw_me(true));
    let (kind, x, y, fore, back, flag, width, printed) = call(1);
    assert_eq!(
        (kind, x, y, back, flag, width),
        (1, 11, 22, 0, 0x0100, 0),
        "Simple_Text_Print(Text, X, Y, Color, TBLACK, Style)"
    );
    assert_eq!(
        fore, color,
        "the renderer receives the label's colour pointer"
    );
    assert_eq!(
        printed,
        l.text() as *const c_char,
        "the text is the label's own pointer"
    );
}

/// Any `PixWidth` other than `-1` selects the clipping renderer, and the width
/// stays the shipped `int` (it is not converted to `unsigned` in Red Alert).
#[test]
fn any_other_pix_width_takes_the_clipping_renderer() {
    let _serial = serial();
    let text = CString::new("clip").unwrap();
    let mut remap: RemapControlType = unsafe { std::mem::zeroed() };
    let color = &raw mut remap;
    let mut l = label(&text, 7, 9, color, 0x0102);
    l.set_pix_width(120);
    reset();
    assert!(l.draw_me(true));
    let (_, x, y, fore, back, flag, width, printed) = call(2);
    assert_eq!(
        (x, y, back, flag, width),
        (7, 9, 0, 0x0102, 120),
        "Conquer_Clip_Text_Print(Text, X, Y, Color, TBLACK, Style, PixWidth)"
    );
    assert_eq!(fore, color);
    assert_eq!(printed, l.text() as *const c_char);

    // The width is the shipped signed `int`, so `-2` reaches the renderer as
    // `-2` -- the Red Alert header declares `int width`, not `unsigned`.
    l.set_pix_width(-2);
    reset();
    assert!(l.draw_me(true));
    unsafe {
        assert_eq!(CNC_TXT_CALL_KIND, 2);
        assert_eq!(CNC_TXT_CALL_WIDTH, -2);
    }
}

/// `IsToRepaint` makes an unforced draw happen, and the base gate clears it —
/// which is the whole of the inherited redraw contract (`GADGET.CPP:423-431`).
#[test]
fn the_redraw_flag_drives_an_unforced_draw_and_is_cleared() {
    let _serial = serial();
    let text = CString::new("flag").unwrap();
    let mut remap: RemapControlType = unsafe { std::mem::zeroed() };
    let mut l = label(&text, 1, 2, &raw mut remap, 0x0020);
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

/// `Set_Text` only re-points the pointer (`TXTLABEL.H:55`), and the next draw
/// prints the replacement.
#[test]
fn set_text_repoints_and_the_next_draw_uses_it() {
    let _serial = serial();
    let first = CString::new("first").unwrap();
    let second = CString::new("second").unwrap();
    let mut remap: RemapControlType = unsafe { std::mem::zeroed() };
    let mut l = label(&first, 4, 5, &raw mut remap, 0);
    l.set_text(second.as_ptr() as *mut _);
    assert_eq!(l.text(), second.as_ptr() as *mut _);
    reset();
    assert!(l.draw_me(true));
    unsafe {
        assert_eq!(
            CNC_TXT_CALL_TEXT,
            second.as_ptr() as *const c_char,
            "the renderer receives the replacement"
        );
    }
}

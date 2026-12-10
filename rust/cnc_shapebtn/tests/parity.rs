// read off the shipped function, not guessed
//
// `REDALERT/SHAPEBTN.CPP:120-160` and `SHAPEBTN.H:40-63`, with the base flag
// gate read off `GADGET.CPP:423-430`. The shape extent is read off the shipped
// `KeyFrameHeaderType` (`2KEYFRAM.CPP:46-54`), width at byte 6 and height at
// byte 8; the shape numbers are the module header's 0/1/2, and `WINDOW_MAIN`
// and `SHAPE_NORMAL` are pinned to their shipped 0. The display recorder
// stands in for the screen.

use std::ffi::c_void;
use std::sync::{Mutex, MutexGuard};

use cnc_shapebtn::{
    draw_record, reset_draw_record, set_logic_page, ShapeButton, DISABLED_SHAPE, DOWN_SHAPE,
    SHAPE_NORMAL, UP_SHAPE, WINDOW_MAIN,
};

/// The display recorder and the logic-page global are process-wide, so every
/// test that draws holds this for its whole body.
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    let guard = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    set_logic_page(true);
    reset_draw_record();
    guard
}

/// `2KEYFRAM.CPP:46-54`: seven words, width at byte 6 and height at byte 8.
#[repr(C)]
struct KeyFrameHeader {
    frames: u16,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    largest_frame_size: u16,
    flags: i16,
}

const SMALL: KeyFrameHeader = KeyFrameHeader {
    frames: 1,
    x: 0,
    y: 0,
    width: 24,
    height: 17,
    largest_frame_size: 408,
    flags: 0,
};

const LARGE: KeyFrameHeader = KeyFrameHeader {
    frames: 1,
    x: 0,
    y: 0,
    width: 640,
    height: 480,
    largest_frame_size: 0,
    flags: 0,
};

fn shape(h: &KeyFrameHeader) -> *const c_void {
    h as *const KeyFrameHeader as *const c_void
}

#[test]
fn the_shipped_shape_numbers_are_pinned() {
    let _serial = serial();
    assert_eq!(UP_SHAPE, 0, "ShapeButtonClassEnums::UP_SHAPE");
    assert_eq!(DOWN_SHAPE, 1, "ShapeButtonClassEnums::DOWN_SHAPE");
    assert_eq!(DISABLED_SHAPE, 2, "ShapeButtonClassEnums::DISABLED_SHAPE");
    assert_eq!(WINDOW_MAIN, 0, "WindowNumberType::WINDOW_MAIN");
    assert_eq!(SHAPE_NORMAL, 0, "ShapeFlags_Type::SHAPE_NORMAL");
}

#[test]
fn the_constructor_reads_the_shipped_keyframe_header() {
    let _serial = serial();
    let button = ShapeButton::new(7, shape(&SMALL), 30, 40);
    assert_eq!(button.position(), (30, 40));
    assert_eq!(
        button.size(),
        (24, 17),
        "Width/Height come from bytes 6 and 8"
    );
    assert_eq!(button.id(), 7);
    assert_eq!(button.flags(), 5, "LEFTPRESS|LEFTRELEASE");
    assert!(button.is_sticky(), "the toggle constructor is sticky");
    assert!(!button.is_pressed());
    assert!(!button.is_on());
    assert!(!button.is_toggle_type());
    assert!(!button.is_disabled());
    assert!(!button.reflect_button_state());
    assert_eq!(button.shape_data(), shape(&SMALL));
}

#[test]
fn the_default_constructor_leaves_the_shipped_zero_prefix() {
    let _serial = serial();
    let button = ShapeButton::new_default();
    assert_eq!(button.position(), (0, 0));
    assert_eq!(button.size(), (0, 0));
    assert_eq!(button.id(), 0);
    assert_eq!(button.flags(), 5);
    assert!(button.is_sticky());
    assert!(!button.is_pressed());
    assert!(!button.is_on());
    assert!(!button.is_disabled());
    assert!(!button.reflect_button_state());
    assert!(
        button.shape_data().is_null(),
        "a zeroed object has no shape"
    );

    // The `ShapeData` gate means a forced draw still does nothing.
    let mut button = ShapeButton::new_default();
    assert!(!button.draw_me(true));
    let record = draw_record();
    assert_eq!(record.HideMouse, 0);
    assert_eq!(record.ShapeCalls, 0);
}

#[test]
fn a_null_shape_keeps_the_previous_dimensions() {
    let _serial = serial();
    let mut button = ShapeButton::new(1, shape(&SMALL), 10, 20);
    button.set_shape(std::ptr::null());
    assert!(button.shape_data().is_null());
    assert_eq!(
        button.size(),
        (24, 17),
        "Set_Shape only assigns when non-null"
    );
    assert!(!button.draw_me(true), "no shape means no draw");

    button.set_shape(shape(&LARGE));
    assert_eq!(button.size(), (640, 480));
}

#[test]
fn a_forced_up_draw_paints_the_shipped_arguments() {
    let _serial = serial();
    let mut button = ShapeButton::new(3, shape(&SMALL), 30, 40);
    assert!(button.draw_me(true));

    let record = draw_record();
    assert_eq!(record.HideMouse, 1);
    assert_eq!(
        (record.HideX1, record.HideY1, record.HideX2, record.HideY2),
        (30, 40, 53, 56),
        "X, Y, X+Width-1, Y+Height-1"
    );
    assert_eq!(record.ShowMouse, 1);
    assert_eq!(record.ShapeCalls, 1);
    assert_eq!(record.ShapeData, shape(&SMALL));
    assert_eq!(record.ShapeNum, UP_SHAPE as i32);
    assert_eq!(record.ShapeX, 30);
    assert_eq!(record.ShapeY, 40);
    assert_eq!(record.ShapeWindow, WINDOW_MAIN as i32);
    assert_eq!(record.ShapeFlags, SHAPE_NORMAL as i32);
    assert!(!button.is_to_repaint(), "the draw clears the flag");
}

#[test]
fn an_unforced_draw_with_no_flag_paints_nothing() {
    let _serial = serial();
    let mut button = ShapeButton::new(3, shape(&SMALL), 30, 40);
    assert!(!button.draw_me(false));
    let record = draw_record();
    assert_eq!(record.HideMouse, 0);
    assert_eq!(record.ShowMouse, 0);
    assert_eq!(record.ShapeCalls, 0);
}

#[test]
fn the_repaint_flag_forces_exactly_one_draw() {
    let _serial = serial();
    let mut button = ShapeButton::new(3, shape(&SMALL), 0, 0);
    button.set_to_repaint(true);
    assert!(button.draw_me(false));
    assert!(!button.is_to_repaint());
    assert_eq!(draw_record().ShapeCalls, 1);

    reset_draw_record();
    assert!(!button.draw_me(false), "the consumed flag draws nothing");
    assert_eq!(draw_record().ShapeCalls, 0);
}

#[test]
fn the_shape_number_follows_pressed_disabled_and_reflected_state() {
    let _serial = serial();
    let mut button = ShapeButton::new(3, shape(&SMALL), 1, 2);

    button.set_pressed(true);
    reset_draw_record();
    assert!(button.draw_me(true));
    assert_eq!(draw_record().ShapeNum, DOWN_SHAPE as i32);

    button.set_disabled(true);
    reset_draw_record();
    assert!(button.draw_me(true));
    assert_eq!(
        draw_record().ShapeNum,
        DISABLED_SHAPE as i32,
        "disabled wins"
    );

    button.set_disabled(false);
    button.set_reflect_button_state(true);
    button.set_on(true);
    reset_draw_record();
    assert!(button.draw_me(true));
    assert_eq!(draw_record().ShapeNum, 1, "IsOn is the shape number");

    button.set_on(false);
    button.set_pressed(true);
    reset_draw_record();
    assert!(button.draw_me(true));
    assert_eq!(
        draw_record().ShapeNum,
        0,
        "the reflect branch ignores IsPressed"
    );
}

#[test]
fn the_page_gate_skips_only_the_mouse() {
    let _serial = serial();
    let mut button = ShapeButton::new(3, shape(&SMALL), 5, 6);

    set_logic_page(false);
    assert!(button.draw_me(true));
    let record = draw_record();
    assert_eq!(record.HideMouse, 0, "off the seen buffer there is no hide");
    assert_eq!(record.ShowMouse, 0, "off the seen buffer there is no show");
    assert_eq!(record.ShapeCalls, 1, "the shape is still drawn");
    assert_eq!(record.ShapeNum, UP_SHAPE as i32);
}

#[test]
fn the_mouse_rectangle_follows_a_replacement_shape() {
    let _serial = serial();
    let mut button = ShapeButton::new(3, shape(&SMALL), 100, 200);
    assert!(button.draw_me(true));
    let record = draw_record();
    assert_eq!(
        (record.HideX1, record.HideY1, record.HideX2, record.HideY2),
        (100, 200, 123, 216)
    );

    button.set_shape(shape(&LARGE));
    reset_draw_record();
    assert!(button.draw_me(true));
    let record = draw_record();
    assert_eq!(
        (record.HideX1, record.HideY1, record.HideX2, record.HideY2),
        (100, 200, 739, 679),
        "the 640x480 extent moves the right and bottom edges"
    );
}

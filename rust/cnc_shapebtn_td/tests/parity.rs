// read off the shipped function, not guessed
//
// `TIBERIANDAWN/SHAPEBTN.CPP:54-160` and `SHAPEBTN.H:40-62`, with the base
// constructors read off `TOGGLE.CPP:62-67` / `GADGET.CPP:101-117` and the
// shape header width/height off `KEYFRAME.CPP:543-570`. The painted arguments
// are pinned to the shipped `X`, `Y` and `X+Width-1`/`Y+Height-1` arithmetic
// and the shipped 0/1/2 shape indices; the display recorder stands in for the
// screen.

use cnc_shapebtn_td::{
    draw_record, reset_draw_record, set_logic_page_is_seen_buff, ShapeButton, DISABLED_SHAPE,
    DOWN_SHAPE, SHAPE_NORMAL, UP_SHAPE, WINDOW_MAIN,
};
use std::ffi::c_void;

/// `KEYFRAME.CPP:46-54`'s header, the struct the shipped
/// `Get_Build_Frame_Width`/`Get_Build_Frame_Height` read.
#[repr(C)]
struct ShapeHeader {
    frames: u16,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    largest_frame_size: u16,
    flags: i16,
}

fn shape(width: u16, height: u16) -> ShapeHeader {
    ShapeHeader {
        frames: 3,
        x: 0,
        y: 0,
        width,
        height,
        largest_frame_size: 0,
        flags: 0,
    }
}

fn shape_ptr(header: &ShapeHeader) -> *const c_void {
    header as *const ShapeHeader as *const c_void
}

/// The display recorder and the `LogicPage` flag are process-global (the
/// differential harness needs that), so every test that draws holds this for
/// its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn the_shipped_shape_indices_and_flags_are_the_values_the_button_draws() {
    let _serial = serial();
    assert_eq!(UP_SHAPE, 0);
    assert_eq!(DOWN_SHAPE, 1);
    assert_eq!(DISABLED_SHAPE, 2);
    assert_eq!(WINDOW_MAIN, 0);
    assert_eq!(SHAPE_NORMAL, 0);
}

#[test]
fn the_constructor_takes_the_first_shapes_extent() {
    let _serial = serial();
    set_logic_page_is_seen_buff(false);
    let header = shape(21, 13);
    let button = unsafe { ShapeButton::new(7, shape_ptr(&header), 30, 40) };

    assert_eq!(button.x(), 30);
    assert_eq!(button.y(), 40);
    assert_eq!(button.width(), 21, "the shipped first-shape width");
    assert_eq!(button.height(), 13, "the shipped first-shape height");
    assert_eq!(button.flags(), 0x0001 | 0x0004, "LEFTPRESS|LEFTRELEASE");
    assert!(button.is_sticky(), "ToggleClass passes sticky = true");
    assert!(!button.is_pressed());
    assert!(!button.is_on());
    assert!(!button.is_disabled());
    assert!(!button.reflect_button_state());
    assert!(!button.is_to_repaint());
}

#[test]
fn a_forced_draw_on_the_seen_page_brackets_the_shape_with_the_mouse() {
    let _serial = serial();
    set_logic_page_is_seen_buff(true);
    reset_draw_record();
    let header = shape(21, 13);
    let mut button = unsafe { ShapeButton::new(1, shape_ptr(&header), 10, 20) };

    assert!(button.draw_me(true));

    let record = draw_record();
    assert_eq!(record.HideCalls, 1);
    assert_eq!(
        (
            record.HideX1[0],
            record.HideY1[0],
            record.HideX2[0],
            record.HideY2[0]
        ),
        (10, 20, 30, 32),
        "Conditional_Hide_Mouse(X, Y, X+Width-1, Y+Height-1)"
    );
    assert_eq!(record.ShowCalls, 1);
    assert_eq!(record.ShapeCalls, 1);
    assert_eq!(
        record.ShapeNum[0], UP_SHAPE,
        "not pressed, not reflected -> UP_SHAPE"
    );
    assert_eq!((record.ShapeX[0], record.ShapeY[0]), (10, 20));
    assert_eq!(record.ShapeWindow[0], WINDOW_MAIN as i32);
    assert_eq!(record.ShapeFlags[0], SHAPE_NORMAL as i32);
    assert_eq!(record.ShapeNull[0], 0);
    assert!(!button.is_to_repaint());
}

#[test]
fn an_unseen_page_draws_the_shape_without_the_mouse_bracket() {
    let _serial = serial();
    set_logic_page_is_seen_buff(false);
    reset_draw_record();
    let header = shape(9, 8);
    let mut button = unsafe { ShapeButton::new(1, shape_ptr(&header), 10, 20) };

    assert!(button.draw_me(true));

    let record = draw_record();
    assert_eq!(record.HideCalls, 0, "LogicPage is not SeenBuff");
    assert_eq!(record.ShowCalls, 0);
    assert_eq!(record.ShapeCalls, 1);
    assert_eq!(record.ShapeNum[0], UP_SHAPE);
}

#[test]
fn an_unforced_unaltered_draw_renders_nothing() {
    let _serial = serial();
    set_logic_page_is_seen_buff(true);
    reset_draw_record();
    let header = shape(5, 5);
    let mut button = unsafe { ShapeButton::new(1, shape_ptr(&header), 10, 20) };

    assert!(!button.draw_me(false));

    let record = draw_record();
    assert_eq!(record.HideCalls, 0);
    assert_eq!(record.ShowCalls, 0);
    assert_eq!(record.ShapeCalls, 0);
}

#[test]
fn the_repaint_flag_forces_one_draw_and_is_cleared() {
    let _serial = serial();
    set_logic_page_is_seen_buff(true);
    reset_draw_record();
    let header = shape(5, 5);
    let mut button = unsafe { ShapeButton::new(1, shape_ptr(&header), 0, 0) };
    button.set_to_repaint(true);

    assert!(button.draw_me(false));
    assert!(!button.is_to_repaint(), "the gate clears the flag");
    assert_eq!(draw_record().ShapeCalls, 1);

    assert!(!button.draw_me(false), "the consumed flag renders nothing");
    assert_eq!(draw_record().ShapeCalls, 1);
}

#[test]
fn pressed_selects_the_down_shape() {
    let _serial = serial();
    set_logic_page_is_seen_buff(false);
    reset_draw_record();
    let header = shape(5, 5);
    let mut button = unsafe { ShapeButton::new(1, shape_ptr(&header), 0, 0) };
    button.set_pressed(true);

    assert!(button.draw_me(true));
    assert_eq!(draw_record().ShapeNum[0], DOWN_SHAPE);
}

#[test]
fn disabled_selects_the_disabled_shape_before_pressed() {
    let _serial = serial();
    set_logic_page_is_seen_buff(false);
    reset_draw_record();
    let header = shape(5, 5);
    let mut button = unsafe { ShapeButton::new(1, shape_ptr(&header), 0, 0) };
    button.set_pressed(true);
    button.set_disabled(true);

    assert!(button.draw_me(true));
    assert_eq!(draw_record().ShapeNum[0], DISABLED_SHAPE);
}

#[test]
fn reflecting_the_button_state_uses_is_on_and_ignores_pressed() {
    let _serial = serial();
    set_logic_page_is_seen_buff(false);
    let header = shape(5, 5);
    let mut button = unsafe { ShapeButton::new(1, shape_ptr(&header), 0, 0) };
    button.set_reflect_button_state(true);

    reset_draw_record();
    button.set_pressed(true);
    assert!(button.draw_me(true));
    assert_eq!(
        draw_record().ShapeNum[0],
        UP_SHAPE,
        "the reflect branch reads IsOn, not IsPressed"
    );

    reset_draw_record();
    button.set_on(true);
    assert!(button.draw_me(true));
    assert_eq!(
        draw_record().ShapeNum[0],
        DOWN_SHAPE,
        "IsOn is used as the index"
    );
}

#[test]
fn a_null_shape_never_draws() {
    let _serial = serial();
    set_logic_page_is_seen_buff(true);
    reset_draw_record();
    let mut button = unsafe { ShapeButton::new(1, std::ptr::null(), 5, 6) };

    assert_eq!(button.width(), 0, "the constructor zeroes the extent");
    assert_eq!(button.height(), 0);
    assert!(!button.draw_me(true), "the ShapeData guard fails");

    let record = draw_record();
    assert_eq!(record.HideCalls, 0);
    assert_eq!(record.ShowCalls, 0);
    assert_eq!(record.ShapeCalls, 0);
}

#[test]
fn set_shape_takes_the_new_extent_and_a_null_leaves_it_alone() {
    let _serial = serial();
    set_logic_page_is_seen_buff(false);
    let mut button = unsafe { ShapeButton::new(1, std::ptr::null(), 0, 0) };
    let first = shape(17, 12);

    unsafe { button.set_shape(shape_ptr(&first)) };
    assert_eq!((button.width(), button.height()), (17, 12));

    unsafe { button.set_shape(std::ptr::null()) };
    assert_eq!(
        (button.width(), button.height()),
        (17, 12),
        "Set_Shape only assigns the extent when the pointer is non-null"
    );
}

#[test]
fn the_mouse_rect_follows_the_button_origin() {
    let _serial = serial();
    set_logic_page_is_seen_buff(true);
    reset_draw_record();
    let header = shape(20, 11);
    let mut button = unsafe { ShapeButton::new(1, shape_ptr(&header), 100, 200) };

    assert!(button.draw_me(true));

    let record = draw_record();
    assert_eq!(
        (
            record.HideX1[0],
            record.HideY1[0],
            record.HideX2[0],
            record.HideY2[0]
        ),
        (100, 200, 119, 210)
    );
    assert_eq!((record.ShapeX[0], record.ShapeY[0]), (100, 200));
}

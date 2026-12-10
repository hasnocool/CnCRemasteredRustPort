// read off the shipped function, not guessed
//
// `TIBERIANDAWN/SLIDER.CPP` (measured 150 own live lines), `SLIDER.H:56-105`,
// `GAUGE.CPP:63-437`, `CONTROL.CPP:70-74,107-131,145-148,193-199`,
// `GADGET.CPP:101-117,351-365,383-391,668-671,691-700` and `COORDA.ASM:71-118`.
// The painted arguments are pinned to the shipped fixed-point arithmetic and
// the shipped 6/7 border styles; the display recorder stands in for the screen.

use cnc_slider_td::{
    record, reset_record, set_mouse, set_seen_page, Slider, BOXSTYLE_GREEN_DOWN,
    BOXSTYLE_GREEN_RAISED, CC_BRIGHT_GREEN, GAUGE_MAXIMUM, THUMB_MIN_PIXELS,
};

/// The closure state is process-global (the differential needs that), so every
/// test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

const LEFTPRESS: u32 = 0x0001;
const LEFTHELD: u32 = 0x0002;
const LEFTRELEASE: u32 = 0x0004;

#[test]
fn the_shipped_constructor_builds_the_non_list_slider() {
    let _serial = serial();
    let slider = Slider::new(7, 10, 20, 100, 20, false);

    assert_eq!(slider.id(), 7);
    assert_eq!(
        (slider.x(), slider.y(), slider.width(), slider.height()),
        (10, 20, 100, 20)
    );
    assert_eq!(slider.maximum(), GAUGE_MAXIMUM);
    assert_eq!(slider.value(), 0);
    assert_eq!(slider.thumb(), 1);
    assert_eq!(slider.thumb_size(), THUMB_MIN_PIXELS);
    assert_eq!(slider.thumb_start(), 0);
    assert!(slider.is_horizontal());
    assert!(!slider.is_colorized(), "the slider clears IsColorized");
    assert!(slider.has_thumb());
    assert!(!slider.belong_to_list());
    assert!(slider.is_to_repaint(), "the constructor flags a repaint");

    assert!(!slider.plus_gadget().is_null());
    assert!(!slider.minus_gadget().is_null());
    assert!(slider.plus_peer_is_slider());
    assert!(slider.minus_peer_is_slider());
}

#[test]
fn a_list_slider_builds_no_peers() {
    let _serial = serial();
    let slider = Slider::new(3, 5, 6, 100, 20, true);
    assert!(slider.belong_to_list());
    assert!(slider.plus_gadget().is_null());
    assert!(slider.minus_gadget().is_null());
}

#[test]
fn the_two_border_styles_and_the_color_are_the_shipped_values() {
    let _serial = serial();
    assert_eq!(BOXSTYLE_GREEN_DOWN, 6);
    assert_eq!(BOXSTYLE_GREEN_RAISED, 7);
    assert_eq!(CC_BRIGHT_GREEN, 167);
    assert_eq!(GAUGE_MAXIMUM, 255);
    assert_eq!(THUMB_MIN_PIXELS, 4);
}

#[test]
fn recalc_thumb_is_the_shipped_fixed_point_arithmetic() {
    let _serial = serial();
    let mut slider = Slider::new(1, 0, 0, 100, 20, true);
    assert!(slider.set_maximum(100));
    slider.set_thumb_size(10);
    assert!(slider.set_value(50));

    assert_eq!(slider.thumb(), 10);
    assert_eq!(slider.thumb_size(), 10, "10 of 100 across 100 pixels");
    assert_eq!(slider.thumb_start(), 50, "50 of 100 across 100 pixels");
}

#[test]
fn set_value_clips_to_the_maximum_minus_the_thumb() {
    let _serial = serial();
    let mut slider = Slider::new(1, 0, 0, 100, 20, true);
    slider.set_maximum(100);
    assert!(slider.set_value(250));
    assert_eq!(slider.value(), 99, "MaxValue - Thumb is 99");
    assert_eq!(slider.thumb_start(), 96, "capped by length - ThumbSize");
}

#[test]
fn thumb_units_clamp_to_the_shipped_range() {
    let _serial = serial();
    let mut slider = Slider::new(1, 0, 0, 100, 20, true);
    slider.set_maximum(5);
    slider.set_thumb_size(10);
    assert_eq!(slider.thumb(), 5, "the thumb clamps to the maximum");
    slider.set_thumb_size(0);
    assert_eq!(slider.thumb(), 1, "the thumb floors at 1");
    slider.set_thumb_size(2);
    assert_eq!(slider.thumb(), 2);
    assert_eq!(slider.thumb_size(), 40, "2 of 5 across 100 pixels is 40");
}

#[test]
fn bump_and_step_move_by_the_shipped_units() {
    let _serial = serial();
    let mut slider = Slider::new(1, 0, 0, 100, 20, true);
    slider.set_maximum(100);
    slider.set_thumb_size(10);
    slider.set_value(50);

    assert!(slider.bump(true));
    assert_eq!(slider.value(), 40, "bump up subtracts one thumb");
    assert!(slider.bump(false));
    assert_eq!(slider.value(), 50, "bump down adds one thumb");
    assert!(slider.step(true));
    assert_eq!(slider.value(), 49);
    assert!(slider.step(false));
    assert_eq!(slider.value(), 50);

    slider.set_value(0);
    assert!(!slider.bump(true), "bumping below zero does not change");
    assert_eq!(slider.value(), 0);
}

#[test]
fn a_forced_list_draw_paints_the_body_and_the_thumb() {
    let _serial = serial();
    set_seen_page(true);
    reset_record();
    let mut slider = Slider::new(1, 10, 20, 100, 20, true);
    assert!(slider.draw_me(true));

    let r = record();
    assert_eq!(r.HideCalls, 1);
    assert_eq!(r.ShowCalls, 1);
    assert_eq!(r.BoxCalls, 2, "the body and the slider thumb");
    assert_eq!(
        (r.BoxX[0], r.BoxY[0], r.BoxW[0], r.BoxH[0]),
        (10, 20, 100, 20)
    );
    assert_eq!(r.BoxStyle[0], BOXSTYLE_GREEN_DOWN as i32);
    assert_eq!(r.BoxFilled[0], 1);
    assert_eq!(
        (r.BoxX[1], r.BoxY[1], r.BoxW[1], r.BoxH[1]),
        (10, 20, 4, 20)
    );
    assert_eq!(r.BoxStyle[1], BOXSTYLE_GREEN_RAISED as i32);
    assert_eq!(r.FillCalls, 0, "the list slider does not colorize");
}

#[test]
fn the_constructor_leaves_the_repaint_flag_for_the_next_draw() {
    let _serial = serial();
    set_seen_page(true);
    let mut slider = Slider::new(1, 10, 20, 100, 20, true);
    assert!(slider.is_to_repaint(), "Set_Maximum/Set_Thumb_Size flag it");
    assert!(slider.draw_me(false), "the flag forces the first draw");
    assert!(!slider.is_to_repaint());

    reset_record();
    assert!(!slider.draw_me(false), "the flag was consumed");
    assert_eq!(record().BoxCalls, 0);
    assert_eq!(record().HideCalls, 0);
    assert_eq!(record().ShowCalls, 0);
}

#[test]
fn a_non_list_slider_draws_through_the_gauge_base() {
    let _serial = serial();
    set_seen_page(true);
    reset_record();
    let mut slider = Slider::new(1, 10, 20, 100, 20, false);
    assert!(slider.draw_me(true));

    let r = record();
    assert_eq!(r.HideCalls, 1);
    assert_eq!(r.ShowCalls, 1);
    assert_eq!(r.BoxCalls, 2, "the body and the gauge thumb");
    assert_eq!(r.BoxStyle[0], BOXSTYLE_GREEN_DOWN as i32);
    assert_eq!(r.BoxStyle[1], BOXSTYLE_GREEN_RAISED as i32);
    assert_eq!(r.BoxW[1], 4, "the gauge thumb is 4 pixels wide");
    assert_eq!(r.FillCalls, 0, "the slider cleared IsColorized");
}

#[test]
fn the_colorized_gauge_path_fills_with_cc_bright_green() {
    let _serial = serial();
    set_seen_page(true);
    let mut slider = Slider::new(1, 10, 20, 100, 20, false);
    slider.set_value(100);
    slider.set_colorized(true);
    reset_record();
    assert!(slider.draw_me(true));

    let r = record();
    assert_eq!(r.FillCalls, 1);
    assert_eq!((r.FillX1[0], r.FillY1[0]), (11, 21));
    assert_eq!((r.FillX2[0], r.FillY2[0]), (48, 38));
    assert_eq!(r.FillColor[0], CC_BRIGHT_GREEN);
}

#[test]
fn leaving_the_seen_buff_skips_the_mouse_bracket() {
    let _serial = serial();
    set_seen_page(false);
    reset_record();
    let mut slider = Slider::new(1, 10, 20, 100, 20, true);
    assert!(slider.draw_me(true));

    let r = record();
    assert_eq!(r.HideCalls, 0);
    assert_eq!(r.ShowCalls, 0);
    assert_eq!(r.BoxCalls, 2, "the body and thumb are still drawn");
}

#[test]
fn action_bumps_when_the_click_is_outside_the_thumb() {
    let _serial = serial();
    let mut slider = Slider::new(1, 10, 20, 100, 20, true);
    slider.set_maximum(100);
    slider.set_value(50);

    set_mouse(5, 25);
    let mut key = 0;
    assert!(slider.action(LEFTPRESS, &mut key));
    assert_eq!(key, 0, "KN_NONE");
    assert_eq!(
        slider.value(),
        49,
        "a click below the thumb bumps up by Thumb=1"
    );

    set_mouse(90, 25);
    let mut key = 0;
    assert!(slider.action(LEFTPRESS, &mut key));
    assert_eq!(key, 0);
    assert_eq!(slider.value(), 50, "a click above the thumb bumps down");
}

#[test]
fn a_left_release_returns_the_gadget_pseudo_key() {
    let _serial = serial();
    let mut slider = Slider::new(9, 10, 20, 100, 20, true);
    let mut key = 0;
    assert!(slider.action(LEFTRELEASE, &mut key));
    assert_eq!(key, 9 | 0x8000, "ID | KN_BUTTON");
    assert!(slider.is_to_repaint());
}

#[test]
fn a_thumb_press_sticks_and_the_drag_follows_the_cursor() {
    let _serial = serial();
    let mut slider = Slider::new(1, 10, 20, 100, 20, true);
    slider.set_maximum(100);
    slider.set_value(50);

    set_mouse(62, 25);
    let mut key = 0;
    assert!(slider.action(LEFTPRESS, &mut key));
    assert_eq!(key, 0);
    assert_eq!(slider.value(), 50, "the press on the thumb does not bump");

    set_mouse(70, 25);
    let mut key = 0;
    assert!(slider.action(LEFTHELD, &mut key));
    assert_eq!(key, 1 | 0x8000, "the changed gauge returns ID | KN_BUTTON");
    assert_eq!(slider.value(), 58, "the held drag follows the cursor");
}

#[test]
fn peer_to_peer_steps_for_the_plus_and_minus_buttons() {
    let _serial = serial();
    let mut slider = Slider::new(1, 10, 20, 100, 20, false);
    slider.set_maximum(100);
    slider.set_thumb_size(10);
    slider.set_value(50);

    let plus = slider.plus_gadget();
    let minus = slider.minus_gadget();
    let mut key = 0;
    slider.peer_to_peer(LEFTRELEASE, &mut key, plus);
    assert_eq!(slider.value(), 51, "the plus button steps up");
    slider.peer_to_peer(LEFTRELEASE, &mut key, minus);
    assert_eq!(slider.value(), 50, "the minus button steps down");
    slider.peer_to_peer(LEFTPRESS, &mut key, plus);
    assert_eq!(slider.value(), 50, "a non-release event does not step");
}

#[test]
fn a_vertical_slider_uses_the_height_for_the_thumb() {
    let _serial = serial();
    set_seen_page(true);
    let mut slider = Slider::new(1, 10, 20, 20, 100, true);
    assert!(!slider.is_horizontal());
    slider.set_maximum(100);
    slider.set_value(50);
    assert_eq!(slider.thumb_start(), 50, "the vertical start uses Height");

    reset_record();
    assert!(slider.draw_me(true));
    let r = record();
    assert_eq!(
        (r.BoxX[0], r.BoxY[0], r.BoxW[0], r.BoxH[0]),
        (10, 20, 20, 100)
    );
    assert_eq!(
        (r.BoxX[1], r.BoxY[1]),
        (10, 70),
        "the thumb is Y+ThumbStart"
    );
}

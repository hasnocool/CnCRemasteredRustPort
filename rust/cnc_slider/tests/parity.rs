// read off the shipped function, not guessed
//
// `REDALERT/SLIDER.CPP:72-96` (constructor), `:199-218` (`Set_Maximum`/
// `Set_Thumb_Size`/`Set_Value`), `:252-283` (`Recalc_Thumb`), `:303-355`
// (`Action`), `:376-409` (`Bump`/`Step`), `:426-439` (`Draw_Thumb`),
// `:452-495` (`Draw_Me`), `:515-530` (`Peer_To_Peer`) and `:117-130`
// (destructor). The base values come from `GAUGE.CPP:59-127,208-378`,
// `GADGET.CPP:109-117,391-431,713-743` and `CONTROL.CPP:70-142,217-224`.
// The stale spellings are pinned to the shipped ones: `BOXSTYLE_DOWN` 0,
// `BOXSTYLE_RAISED` 1, `LEFTPRESS` 1, `LEFTHELD` 2, `LEFTRELEASE` 4,
// `KN_NONE` 0, `KN_BUTTON` 0x8000, gauge maximum 255 and value 0.

use cnc_slider::{
    draw_record, reset_draw_record, reset_stuck_on, set_mouse, stuck_on, Slider, BOXSTYLE_DOWN,
    BOXSTYLE_RAISED, GAUGE_DEFAULT_MAXIMUM, GAUGE_DEFAULT_VALUE, KN_BUTTON, KN_NONE, LEFTHELD,
    LEFTPRESS, LEFTRELEASE,
};

/// The display recorder and `StuckOn` are process-global (the differential
/// needs that), so every test that draws or acts holds this for its body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// The FNV-1a token `MFCD::Retrieve` answers for the two shipped shape names,
/// forced odd (`bbdatastub.h` uses the same closure for the same reason).
const PLUS_SHAPE: usize = 0xddb13f65;
const MINUS_SHAPE: usize = 0xb02b1a3d;

#[test]
fn the_shipped_constants_are_pinned() {
    assert_eq!(BOXSTYLE_DOWN, 0);
    assert_eq!(BOXSTYLE_RAISED, 1);
    assert_eq!(LEFTPRESS, 1);
    assert_eq!(LEFTHELD, 2);
    assert_eq!(LEFTRELEASE, 4);
    assert_eq!(KN_NONE, 0);
    assert_eq!(KN_BUTTON, 0x8000);
    assert_eq!(GAUGE_DEFAULT_MAXIMUM, 255);
    assert_eq!(GAUGE_DEFAULT_VALUE, 0);
}

#[test]
fn a_list_slider_starts_on_the_shipped_gauge_state() {
    let _serial = serial();
    let slider = Slider::new(7, 10, 20, 100, 20, true);

    assert_eq!(slider.maximum(), 255);
    assert_eq!(slider.value(), 0);
    assert_eq!(slider.thumb(), 1);
    assert_eq!(slider.thumb_start(), 0);
    assert!(slider.is_horizontal());
    assert!(slider.belongs_to_list());
    assert!(
        !slider.is_colorized(),
        "sliders clear the gauge's colorization"
    );
    assert_eq!(
        (slider.x(), slider.y(), slider.width(), slider.height()),
        (10, 20, 100, 20)
    );
    assert!(
        slider.gadget(true).is_none(),
        "list sliders allocate no peers"
    );
    assert!(slider.gadget(false).is_none());
}

#[test]
fn recalc_thumb_is_four_pixels_for_the_default_255_scale() {
    let _serial = serial();
    let mut slider = Slider::new(1, 10, 20, 100, 20, true);
    assert_eq!(slider.thumb_size(), 4, "the shipped floor is 4 pixels");

    slider.set_maximum(100);
    slider.set_thumb_size(25);
    assert_eq!(slider.thumb(), 25);
    assert_eq!(slider.thumb_size(), 25);
    assert_eq!(slider.thumb_start(), 0);

    slider.set_value(80);
    assert_eq!(slider.value(), 75, "Set_Value clamps to MaxValue-Thumb");
    assert_eq!(slider.thumb_start(), 75);
}

#[test]
fn the_vertical_slider_uses_the_height_and_a_four_pixel_thumb() {
    let _serial = serial();
    let mut slider = Slider::new(1, 10, 20, 20, 100, true);
    assert!(!slider.is_horizontal());
    assert_eq!(slider.thumb_size(), 4);
    assert_eq!(slider.thumb_start(), 0);
}

#[test]
fn bump_moves_by_the_thumb_and_step_by_one_value() {
    let _serial = serial();
    let mut slider = Slider::new(1, 0, 0, 100, 20, true);
    slider.set_maximum(100);
    slider.set_thumb_size(25);
    slider.set_value(75);
    assert_eq!(slider.value(), 75);

    assert!(!slider.bump(false), "CurValue+Thumb clamps back to 75");
    assert_eq!(slider.value(), 75);

    assert!(slider.bump(true), "CurValue-Thumb moves down");
    assert_eq!(slider.value(), 50);

    assert!(slider.step(false), "CurValue+1 moves up");
    assert_eq!(slider.value(), 51);
    assert!(slider.step(true), "CurValue-1 moves down");
    assert_eq!(slider.value(), 50);
}

#[test]
fn the_shipped_constructor_allocates_both_peer_buttons() {
    let _serial = serial();
    let slider = Slider::new(3, 30, 40, 60, 20, false);

    let plus = slider.gadget(true).expect("the plus button was allocated");
    assert_eq!(plus.id, 3);
    assert_eq!((plus.x, plus.y), (92, 40), "plus sits at X+Width+2, Y");
    assert_eq!((plus.width, plus.height), (0, 0));
    assert_eq!(plus.shape, PLUS_SHAPE);
    assert_eq!(
        (plus.peer_calls, plus.add_calls, plus.redraw_calls),
        (1, 1, 1)
    );

    let minus = slider
        .gadget(false)
        .expect("the minus button was allocated");
    assert_eq!(minus.id, 3);
    assert_eq!((minus.x, minus.y), (24, 40), "minus sits at X-6, Y");
    assert_eq!((minus.width, minus.height), (0, 0));
    assert_eq!(minus.shape, MINUS_SHAPE);
    assert_eq!(
        (minus.peer_calls, minus.add_calls, minus.redraw_calls),
        (1, 1, 1)
    );
}

#[test]
fn the_shipped_destructor_drops_both_peer_buttons() {
    let _serial = serial();
    let mut slider = Slider::new(3, 30, 40, 60, 20, false);
    assert!(slider.gadget(true).is_some());
    assert!(slider.gadget(false).is_some());

    slider.destroy_peers();
    assert!(
        slider.gadget(true).is_none(),
        "the destructor clears the pointer"
    );
    assert!(slider.gadget(false).is_none());
}

#[test]
fn the_list_slider_draws_the_body_then_the_thumb() {
    let _serial = serial();
    reset_draw_record();
    let mut slider = Slider::new(1, 10, 20, 100, 20, true);

    assert!(slider.draw_me(true));
    let record = draw_record();
    assert_eq!(record.HideCalls, 1);
    assert_eq!(
        (
            record.HideX1[0],
            record.HideY1[0],
            record.HideX2[0],
            record.HideY2[0]
        ),
        (10, 20, 110, 40)
    );
    assert_eq!(record.ShowCalls, 1);
    assert_eq!(record.BoxCalls, 2);
    assert_eq!(
        (
            record.BoxX[0],
            record.BoxY[0],
            record.BoxW[0],
            record.BoxH[0]
        ),
        (10, 20, 100, 20)
    );
    assert_eq!(record.BoxStyle[0], BOXSTYLE_DOWN as i32);
    assert_eq!(record.BoxFilled[0], 1);
    assert_eq!(
        (
            record.BoxX[1],
            record.BoxY[1],
            record.BoxW[1],
            record.BoxH[1]
        ),
        (10, 20, 4, 20)
    );
    assert_eq!(record.BoxStyle[1], BOXSTYLE_RAISED as i32);
    assert_eq!(record.BoxFilled[1], 1);
    assert_eq!(record.FillCalls, 0, "the slider cleared IsColorized");
}

#[test]
fn the_non_list_slider_draws_through_the_gauge_body() {
    let _serial = serial();
    reset_draw_record();
    let mut slider = Slider::new(1, 10, 20, 100, 20, false);

    assert!(
        slider.draw_me(false),
        "the fresh slider is flagged to repaint"
    );
    let record = draw_record();
    assert_eq!(record.BoxCalls, 2);
    assert_eq!(
        (
            record.BoxX[0],
            record.BoxY[0],
            record.BoxW[0],
            record.BoxH[0]
        ),
        (10, 20, 100, 20)
    );
    assert_eq!(record.BoxStyle[0], BOXSTYLE_DOWN as i32);
    assert_eq!(
        (
            record.BoxX[1],
            record.BoxY[1],
            record.BoxW[1],
            record.BoxH[1]
        ),
        (10, 20, 4, 20)
    );
    assert_eq!(record.BoxStyle[1], BOXSTYLE_RAISED as i32);
    assert_eq!(record.FillCalls, 0);
}

#[test]
fn the_vertical_thumb_is_drawn_from_the_y_axis() {
    let _serial = serial();
    reset_draw_record();
    let mut slider = Slider::new(1, 10, 20, 20, 100, true);
    slider.set_maximum(100);
    slider.set_thumb_size(20);
    slider.set_value(40);
    assert_eq!(slider.thumb_start(), 40);

    reset_draw_record();
    assert!(slider.draw_me(true));
    let record = draw_record();
    assert_eq!(
        (
            record.BoxX[1],
            record.BoxY[1],
            record.BoxW[1],
            record.BoxH[1]
        ),
        (10, 60, 20, 20)
    );
}

#[test]
fn action_outside_the_thumb_bumps_once_and_swallows_the_key() {
    let _serial = serial();
    reset_draw_record();
    reset_stuck_on();
    let mut slider = Slider::new(7, 10, 10, 100, 20, true);

    set_mouse(5, 0);
    let mut key = 0xFFFF_FFFFu32;
    assert!(slider.action(LEFTPRESS, &mut key));
    assert_eq!(key, KN_NONE);
    assert_eq!(slider.value(), 0, "the thumb already sits at the low end");
    assert!(stuck_on().is_null(), "an outside press never sticks");

    set_mouse(50, 0);
    key = 0xFFFF_FFFF;
    assert!(slider.action(LEFTPRESS, &mut key));
    assert_eq!(key, KN_NONE);
    assert_eq!(slider.value(), 1, "the right-side bump adds one thumb");
    assert!(stuck_on().is_null());
}

#[test]
fn action_inside_the_thumb_sticks_and_drags_the_value() {
    let _serial = serial();
    reset_draw_record();
    reset_stuck_on();
    let mut slider = Slider::new(7, 10, 10, 100, 20, true);

    set_mouse(13, 0);
    let mut key = 0xFFFF_FFFFu32;
    assert!(slider.action(LEFTPRESS, &mut key));
    assert_eq!(key, KN_NONE, "a same-value press swallows the key");
    assert_eq!(slider.value(), 0);
    assert!(!stuck_on().is_null(), "the press over the thumb sticks");

    set_mouse(40, 0);
    key = 0xFFFF_FFFF;
    assert!(slider.action(LEFTHELD, &mut key));
    assert_eq!(key, 7 | KN_BUTTON, "the held drag returns the gadget id");
    assert_eq!(slider.value(), 68, "Pixel_To_Value at pixel 37 of 98");
    assert_eq!(slider.thumb_start(), 27);
    assert!(slider.is_to_repaint());

    key = 0xFFFF_FFFF;
    assert!(slider.action(LEFTRELEASE, &mut key));
    assert_eq!(key, 7 | KN_BUTTON);
    assert!(stuck_on().is_null(), "the release clears the sticky gadget");
}

#[test]
fn peer_to_peer_steps_the_two_buttons_in_opposite_directions() {
    let _serial = serial();
    reset_stuck_on();
    let mut slider = Slider::new(7, 10, 10, 100, 20, false);
    slider.set_maximum(100);
    slider.set_thumb_size(10);
    slider.set_value(50);

    slider.peer_to_peer(LEFTRELEASE, 1);
    assert_eq!(slider.value(), 51, "PlusGadget steps the value up");

    slider.peer_to_peer(LEFTRELEASE, 2);
    assert_eq!(slider.value(), 50, "MinusGadget steps the value down");

    slider.peer_to_peer(LEFTPRESS, 1);
    assert_eq!(slider.value(), 50, "only a release steps");
}

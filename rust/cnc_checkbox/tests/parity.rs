// read off the shipped function, not guessed
//
// `REDALERT/CHECKBOX.CPP:55-69` and `:89-99`, `CHECKBOX.H:40-51`, with the
// base flag gate read off `GADGET.CPP:423-431`, the toggle `Action` read off
// `TOGGLE.CPP:146-199`, and the constructor read off `TOGGLE.CPP:62-68` +
// `CONTROL.CPP:71-76`. The painted arguments are pinned to the shipped
// `X+1`/`X+Width-2` arithmetic and the shipped 7x7 extent; the display
// recorder stands in for the screen.

use cnc_checkbox::{
    draw_record, reset_draw_record, set_mouse, CheckBox, BLACK, BOXSTYLE_DOWN, CHECKBOX_EXTENT,
    DKGREY, KEYBOARD, KN_BUTTON, KN_NONE, LEFTPRESS, LEFTRELEASE, LTGREEN,
};

/// The display recorder and the cursor are process-global (the differential
/// needs that), so every test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn the_shipped_constructor_is_seven_by_seven() {
    let _serial = serial();
    let box_ = CheckBox::new(7, 30, 40);
    assert_eq!(box_.x(), 30);
    assert_eq!(box_.y(), 40);
    assert_eq!(box_.width(), CHECKBOX_EXTENT);
    assert_eq!(box_.height(), CHECKBOX_EXTENT);
    assert!(!box_.is_on());
    assert!(!box_.is_pressed());
    assert!(!box_.is_to_repaint());
    assert!(!box_.is_toggle_type());
    assert!(
        box_.is_sticky(),
        "the toggle constructor passes sticky=true"
    );
    assert_eq!(box_.flags(), LEFTPRESS | LEFTRELEASE);
}

#[test]
fn the_style_and_colors_are_the_shipped_values() {
    let _serial = serial();
    assert_eq!(BOXSTYLE_DOWN, 0);
    assert_eq!(DKGREY, 13);
    assert_eq!(LTGREEN, 4);
    assert_eq!(BLACK, 12);
    assert_eq!(LEFTPRESS, 0x0001);
    assert_eq!(LEFTRELEASE, 0x0004);
    assert_eq!(KEYBOARD, 0x0100);
    assert_eq!(KN_NONE, 0);
    assert_eq!(KN_BUTTON, 0x8000);
}

#[test]
fn forced_draw_paints_the_border_and_the_dark_fill() {
    let _serial = serial();
    reset_draw_record();
    let mut box_ = CheckBox::new(1, 10, 20);
    assert!(box_.draw_me(true));

    let record = draw_record();
    assert_eq!(record.HideMouse, 1);
    assert_eq!(record.ShowMouse, 1);
    assert_eq!(record.BoxCalls, 1);
    assert_eq!(
        (record.BoxX, record.BoxY, record.BoxW, record.BoxH),
        (10, 20, 7, 7)
    );
    assert_eq!(record.BoxStyle, BOXSTYLE_DOWN as i32);
    assert_eq!(record.BoxFilled, 0);
    assert_eq!(record.FillCalls, 1, "an unchecked box fills once");
    assert_eq!(
        (
            record.FillX1[0],
            record.FillY1[0],
            record.FillX2[0],
            record.FillY2[0]
        ),
        (11, 21, 15, 25)
    );
    assert_eq!(record.FillColor[0], DKGREY as i32);
    assert!(!box_.is_to_repaint());
}

#[test]
fn an_unforced_unflagged_draw_paints_nothing() {
    let _serial = serial();
    reset_draw_record();
    let mut box_ = CheckBox::new(1, 10, 20);
    assert!(!box_.draw_me(false));

    let record = draw_record();
    assert_eq!(record.HideMouse, 0);
    assert_eq!(record.ShowMouse, 0);
    assert_eq!(record.BoxCalls, 0);
    assert_eq!(record.FillCalls, 0);
}

#[test]
fn the_repaint_flag_forces_the_next_draw_and_is_cleared() {
    let _serial = serial();
    reset_draw_record();
    let mut box_ = CheckBox::new(1, 0, 0);
    box_.set_to_repaint(true);
    assert!(box_.draw_me(false));
    assert!(!box_.is_to_repaint());
    assert_eq!(draw_record().BoxCalls, 1);

    assert!(
        !box_.draw_me(false),
        "the flag was consumed by the first draw"
    );
    assert_eq!(draw_record().BoxCalls, 1);
}

#[test]
fn a_checked_box_is_filled_light_green() {
    let _serial = serial();
    reset_draw_record();
    let mut box_ = CheckBox::new(1, 10, 20);
    box_.set_on(true);
    assert!(box_.draw_me(true));

    let record = draw_record();
    assert_eq!(record.FillCalls, 2, "the dark fill, then the green one");
    assert_eq!(
        (
            record.FillX1[0],
            record.FillY1[0],
            record.FillX2[0],
            record.FillY2[0]
        ),
        (11, 21, 15, 25)
    );
    assert_eq!(record.FillColor[0], DKGREY as i32);
    assert_eq!(
        (
            record.FillX1[1],
            record.FillY1[1],
            record.FillX2[1],
            record.FillY2[1]
        ),
        (11, 21, 15, 25)
    );
    assert_eq!(record.FillColor[1], LTGREEN as i32);
}

#[test]
fn the_paint_coordinates_are_the_shipped_offsets() {
    let _serial = serial();
    reset_draw_record();
    let mut box_ = CheckBox::new(1, 100, 200);
    box_.set_on(true);
    assert!(box_.draw_me(true));

    let record = draw_record();
    assert_eq!((record.BoxX, record.BoxY), (100, 200));
    assert_eq!(
        (
            record.FillX1[0],
            record.FillY1[0],
            record.FillX2[0],
            record.FillY2[0]
        ),
        (101, 201, 105, 205)
    );
    assert_eq!(
        (
            record.FillX1[1],
            record.FillY1[1],
            record.FillX2[1],
            record.FillY2[1]
        ),
        (101, 201, 105, 205)
    );
}

#[test]
fn a_left_release_toggles_the_check() {
    let _serial = serial();
    set_mouse(10, 20);
    let mut box_ = CheckBox::new(1, 10, 20);
    let mut key = 0xABCD;

    // Pressed is false, so the base strips the release and returns false; the
    // checkbox has already toggled the check and flagged the repaint.
    assert!(!box_.action(LEFTRELEASE, &mut key));
    assert!(box_.is_on());
    assert_eq!(
        key, 0xABCD,
        "the base never writes the key with no flags left"
    );
    assert!(box_.is_to_repaint(), "Turn_On flags the redraw");

    let mut key = 0xABCD;
    assert!(!box_.action(LEFTRELEASE, &mut key));
    assert!(!box_.is_on(), "a second release toggles it back off");
}

#[test]
fn a_left_press_is_pressed_and_consumes_the_event() {
    let _serial = serial();
    set_mouse(10, 20);
    let mut box_ = CheckBox::new(1, 10, 20);
    let mut key = 0xABCD;

    assert!(box_.action(LEFTPRESS, &mut key));
    assert!(box_.is_pressed());
    assert_eq!(key, KN_NONE, "the press branch erases the event");
    assert!(!box_.is_on(), "a press alone never checks the box");
    assert!(box_.is_to_repaint());
}

#[test]
fn a_keyboard_event_passes_through_and_returns_the_gadget_id() {
    let _serial = serial();
    set_mouse(10, 20);
    let mut box_ = CheckBox::new(7, 10, 20);
    let mut key = 0xABCD;

    assert!(box_.action(KEYBOARD, &mut key));
    assert_eq!(key, 7 | KN_BUTTON);
    assert!(!box_.is_on());
    assert!(box_.is_to_repaint());
}

#[test]
fn a_forced_call_outside_the_button_clears_the_pressed_bit() {
    let _serial = serial();
    set_mouse(17, 20); // X+Width is 17, so 17-10 is not < 7
    let mut box_ = CheckBox::new(1, 10, 20);
    box_.set_pressed(true);
    let mut key = 0xABCD;

    assert!(!box_.action(0, &mut key));
    assert!(!box_.is_pressed());
    assert_eq!(key, 0xABCD);
    assert!(box_.is_to_repaint());
}

#[test]
fn a_forced_call_inside_sets_the_pressed_bit() {
    let _serial = serial();
    set_mouse(10, 20);
    let mut box_ = CheckBox::new(1, 10, 20);
    let mut key = 0xABCD;

    assert!(!box_.action(0, &mut key));
    assert!(box_.is_pressed());
    assert_eq!(key, 0xABCD);
    assert!(box_.is_to_repaint());
}

#[test]
fn a_release_over_a_pressed_toggle_returns_the_id() {
    let _serial = serial();
    set_mouse(10, 20);
    let mut box_ = CheckBox::new(3, 10, 20);
    box_.set_pressed(true);
    let mut key = 0xABCD;

    assert!(box_.action(LEFTRELEASE, &mut key));
    assert_eq!(key, 3 | KN_BUTTON);
    assert!(box_.is_on(), "the checkbox toggles first");
    assert!(!box_.is_pressed());
    assert!(box_.is_to_repaint());
}

#[test]
fn a_toggle_type_box_double_toggles_on_a_release() {
    let _serial = serial();
    set_mouse(10, 20);
    let mut box_ = CheckBox::new(1, 10, 20);
    box_.set_toggle_type(true);
    box_.set_pressed(true);
    let mut key = 0;

    // CheckBoxClass toggles to on, then the base's IsToggleType branch toggles
    // it back off: both bodies are the shipped ones.
    assert!(box_.action(LEFTRELEASE, &mut key));
    assert!(!box_.is_on());
    assert!(!box_.is_pressed());
}

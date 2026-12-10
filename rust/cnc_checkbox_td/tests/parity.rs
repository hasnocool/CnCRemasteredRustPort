// read off the shipped function, not guessed
//
// `TIBERIANDAWN/CHECKBOX.CPP:54-67` and `CHECKBOX.H:40-48`, with the base flag
// gate read off `GADGET.CPP:383-391`. The painted arguments are pinned to the
// shipped `X+1`/`X+Width-2` arithmetic and the shipped 7x7 extent; the display
// recorder stands in for the screen.

use cnc_checkbox_td::{
    draw_record, reset_draw_record, CheckBox, BLACK, BOXSTYLE_GREEN_DOWN, CHECKBOX_EXTENT, DKGREY,
};

/// The display recorder is process-global (the differential needs that), so
/// every test that draws holds this for its whole body.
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
    assert!(!box_.is_to_repaint());
}

#[test]
fn the_style_and_colors_are_the_shipped_values() {
    let _serial = serial();
    assert_eq!(BOXSTYLE_GREEN_DOWN, 6);
    assert_eq!(DKGREY, 13);
    assert_eq!(BLACK, 12);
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
    assert_eq!(record.BoxStyle, BOXSTYLE_GREEN_DOWN as i32);
    assert_eq!(record.BoxFilled, 0);
    assert_eq!(record.FillCalls, 1);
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
    assert_eq!(record.LineCalls, 0, "an unchecked box draws no diagonals");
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
    assert_eq!(record.LineCalls, 0);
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
fn a_checked_box_draws_both_black_diagonals() {
    let _serial = serial();
    reset_draw_record();
    let mut box_ = CheckBox::new(1, 10, 20);
    box_.set_on(true);
    assert!(box_.draw_me(true));

    let record = draw_record();
    assert_eq!(record.LineCalls, 2);
    assert_eq!(
        (
            record.LineX1[0],
            record.LineY1[0],
            record.LineX2[0],
            record.LineY2[0]
        ),
        (11, 21, 15, 25)
    );
    assert_eq!(
        (
            record.LineX1[1],
            record.LineY1[1],
            record.LineX2[1],
            record.LineY2[1]
        ),
        (15, 21, 11, 25)
    );
    assert_eq!(record.LineColor[0], BLACK as i32);
    assert_eq!(record.LineColor[1], BLACK as i32);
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
            record.LineX1[1],
            record.LineY1[1],
            record.LineX2[1],
            record.LineY2[1]
        ),
        (105, 201, 101, 205)
    );
}

// read off the shipped function, not guessed
//
// `REDALERT/BAR.CPP`'s constructor, `Update`, `Outline` and `Redraw`, with the
// `fixed` arithmetic read off `FIXED.H` / `FIXED.CPP`. The painted arguments are
// pinned to the shipped `X`/`Y`/`Width`/`Height` arithmetic, the one-pixel
// inset, the `fixed(1, 10)` redraw step and the rounding `operator unsigned`
// applies. Every one is also compared against the C++ extraction by
// `cpp/harness/bar_diff.cpp`.

use cnc_bar::{draw_record, reset_draw_record, ProgressBar};

/// The display recorder is process-global, so every drawing test holds this for
/// its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// The shipped `fixed(1, 10)` is `(1 * 65536) / 10` truncated: 6553.
const ONE_TENTH: u32 = 6553;

/// `fixed(1, 2)` is exactly one half.
const ONE_HALF: u32 = 32768;

#[test]
fn the_constructor_is_the_shipped_member_list() {
    let bar = ProgressBar::new(10, 20, 30, 40, 1, 2, 3);
    assert_eq!(bar.x(), 10);
    assert_eq!(bar.y(), 20);
    assert_eq!(bar.width(), 30);
    assert_eq!(bar.height(), 40);
    assert_eq!(bar.bar_color(), 1);
    assert_eq!(bar.back_color(), 2);
    assert_eq!(bar.border_color(), 3);
    assert_eq!(bar.current_bits(), 0);
    assert_eq!(bar.last_bits(), 0);
    assert!(!bar.is_drawn());
    assert!(bar.is_outlined());
}

#[test]
fn horizontal_is_width_greater_than_height() {
    assert!(ProgressBar::new(0, 0, 100, 10, 1, 2, 0).is_horizontal());
    assert!(!ProgressBar::new(0, 0, 10, 100, 1, 2, 0).is_horizontal());
    assert!(!ProgressBar::new(0, 0, 20, 20, 1, 2, 0).is_horizontal());
}

#[test]
fn outlined_is_a_nonzero_border_color() {
    assert!(!ProgressBar::new(0, 0, 10, 10, 1, 2, 0).is_outlined());
    assert!(ProgressBar::new(0, 0, 10, 10, 1, 2, 1).is_outlined());
}

#[test]
fn a_fresh_bar_draws_on_the_first_update_and_records_the_bookkeeping() {
    let _serial = serial();
    reset_draw_record();
    let mut bar = ProgressBar::new(10, 20, 40, 30, 1, 2, 0);
    assert!(bar.update_raw(0));

    let record = draw_record();
    assert_eq!(record.HideMouse, 1);
    assert_eq!(record.ShowMouse, 1);
    assert_eq!(record.LineCalls, 0, "no border when the color is zero");
    assert_eq!(record.FillCalls, 1, "zero fill, only the background");
    assert_eq!(
        (
            record.FillX1[0],
            record.FillY1[0],
            record.FillX2[0],
            record.FillY2[0]
        ),
        (10, 20, 50, 50)
    );
    assert_eq!(record.FillColor[0], 2);
    assert!(bar.is_drawn());
    assert_eq!(bar.current_bits(), 0);
    assert_eq!(bar.last_bits(), 0);
}

#[test]
fn the_one_tenth_step_is_the_shipped_threshold() {
    let _serial = serial();
    let mut bar = ProgressBar::new(0, 0, 100, 10, 1, 2, 0);
    assert!(bar.update_raw(0)); // first draw sets LastDisplayCurrent
    reset_draw_record();

    assert!(!bar.update_raw(ONE_TENTH - 1));
    assert_eq!(bar.current_bits(), ONE_TENTH - 1);
    assert_eq!(bar.last_bits(), 0);
    assert_eq!(draw_record().FillCalls, 0, "below the step, no redraw");

    assert!(bar.update_raw(ONE_TENTH));
    assert_eq!(bar.current_bits(), ONE_TENTH);
    assert_eq!(bar.last_bits(), ONE_TENTH);
    assert_eq!(draw_record().FillCalls, 2);
}

#[test]
fn a_small_update_still_stores_the_value_without_drawing() {
    let _serial = serial();
    let mut bar = ProgressBar::new(0, 0, 100, 10, 1, 2, 0);
    assert!(bar.update_raw(0));
    reset_draw_record();

    assert!(!bar.update_raw(100));
    assert_eq!(bar.current_bits(), 100);
    assert_eq!(bar.last_bits(), 0);
    assert_eq!(draw_record().HideMouse, 0);
    assert_eq!(draw_record().FillCalls, 0);
}

#[test]
fn the_outline_uses_the_uninset_coordinates() {
    let _serial = serial();
    reset_draw_record();
    let mut bar = ProgressBar::new(10, 20, 100, 20, 1, 2, 9);
    assert!(bar.update_raw(0));

    let record = draw_record();
    assert_eq!(record.LineCalls, 4);
    assert_eq!(
        (
            record.LineX1[0],
            record.LineY1[0],
            record.LineX2[0],
            record.LineY2[0]
        ),
        (10, 20, 110, 20)
    );
    assert_eq!(
        (
            record.LineX1[1],
            record.LineY1[1],
            record.LineX2[1],
            record.LineY2[1]
        ),
        (10, 20, 10, 40)
    );
    assert_eq!(
        (
            record.LineX1[2],
            record.LineY1[2],
            record.LineX2[2],
            record.LineY2[2]
        ),
        (10, 40, 10, 40)
    );
    assert_eq!(
        (
            record.LineX1[3],
            record.LineY1[3],
            record.LineX2[3],
            record.LineY2[3]
        ),
        (110, 20, 110, 40)
    );
    for &color in record.LineColor.iter() {
        assert_eq!(color, 9);
    }

    // The working rectangle is inset by one pixel on every side.
    assert_eq!(record.FillCalls, 1);
    assert_eq!(
        (
            record.FillX1[0],
            record.FillY1[0],
            record.FillX2[0],
            record.FillY2[0]
        ),
        (11, 21, 109, 39)
    );
    assert_eq!(record.FillColor[0], 2);
}

#[test]
fn a_half_full_horizontal_bar_splits_at_the_rounded_pixel() {
    let _serial = serial();
    reset_draw_record();
    let mut bar = ProgressBar::new(10, 20, 100, 10, 5, 6, 0);
    assert!(bar.update_raw(ONE_HALF));

    let record = draw_record();
    assert_eq!(record.FillCalls, 2);
    assert_eq!(
        (
            record.FillX1[0],
            record.FillY1[0],
            record.FillX2[0],
            record.FillY2[0]
        ),
        (10, 20, 60, 30)
    );
    assert_eq!(record.FillColor[0], 5);
    assert_eq!(
        (
            record.FillX1[1],
            record.FillY1[1],
            record.FillX2[1],
            record.FillY2[1]
        ),
        (60, 20, 110, 30)
    );
    assert_eq!(record.FillColor[1], 6);
}

#[test]
fn a_half_full_vertical_bar_fills_from_the_bottom() {
    let _serial = serial();
    reset_draw_record();
    let mut bar = ProgressBar::new(10, 20, 100, 100, 5, 6, 0);
    assert!(bar.update_raw(ONE_HALF));

    let record = draw_record();
    assert_eq!(record.FillCalls, 2);
    assert_eq!(
        (
            record.FillX1[0],
            record.FillY1[0],
            record.FillX2[0],
            record.FillY2[0]
        ),
        (10, 70, 110, 120)
    );
    assert_eq!(record.FillColor[0], 5);
    // The background's vertical end is `y + fill - 1`, the shipped quirk.
    assert_eq!(
        (
            record.FillX1[1],
            record.FillY1[1],
            record.FillX2[1],
            record.FillY2[1]
        ),
        (10, 20, 110, 69)
    );
    assert_eq!(record.FillColor[1], 6);
}

#[test]
fn the_fill_is_the_rounded_fixed_product() {
    let _serial = serial();
    let mut bar = ProgressBar::new(0, 0, 1, 1, 1, 2, 0);
    assert!(bar.update_raw(0));
    // (32767 * 1 + 32768) / 65536 == 0, so the fill is empty; 32768 rounds up.
    reset_draw_record();
    assert!(bar.update_raw(32768));
    let record = draw_record();
    assert_eq!(record.FillCalls, 1, "the fill consumes the only pixel");
    assert_eq!(record.FillX2[0], 1, "the rounded fill is one pixel");
    assert_eq!(record.FillColor[0], 1);

    // 1000 * 100 in the raw word: (100000 + 32768) / 65536 == 2.
    reset_draw_record();
    let mut bar = ProgressBar::new(0, 0, 100, 10, 1, 2, 0);
    assert!(bar.update_raw(1000));
    let record = draw_record();
    assert_eq!(
        (record.FillX1[0], record.FillX2[0]),
        (0, 2),
        "the shipped operator unsigned truncates after adding one half"
    );
}

#[test]
fn the_background_test_uses_the_width_even_when_vertical() {
    let _serial = serial();
    reset_draw_record();
    // The shipped `Redraw` tests `w - fill > 0` for both orientations, so a
    // narrow vertical bar with a half-height fill paints no background at all.
    let mut bar = ProgressBar::new(10, 20, 10, 100, 5, 6, 0);
    assert!(bar.update_raw(ONE_HALF));

    let record = draw_record();
    assert_eq!(record.FillCalls, 1);
    assert_eq!(
        (
            record.FillX1[0],
            record.FillY1[0],
            record.FillX2[0],
            record.FillY2[0]
        ),
        (10, 70, 20, 120)
    );
    assert_eq!(record.FillColor[0], 5);
}

// Parity tests for `GaugeClass` / `TriColorGaugeClass`, read off
// `TIBERIANDAWN/GAUGE.CPP`. Every expected number below is the shipped body's
// arithmetic, not a guess: the citations name the lines it came from.

use cnc_gauge_td::{
    reset_record, set_mouse, set_seen_page, Gauge, GaugeRecord, TriColorGauge,
    BOXSTYLE_GREEN_DOWN, BOXSTYLE_GREEN_RAISED, CC_BRIGHT_GREEN, COLOR_GREEN,
    COLOR_PINK, COLOR_YELLOW,
};

fn serial() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn fresh() -> GaugeRecord {
    reset_record();
    set_seen_page(true);
    set_mouse(0, 0);
    cnc_gauge_td::record()
}

/// `GAUGE.CPP:59-71`: maximum 255, value 0, a thumb, horizontal when `w > h`,
/// colorized, `Flags` = `LEFTHELD|LEFTPRESS|LEFTRELEASE` = 7, sticky, and
/// `Set_Maximum(255)` flags the first repaint.
#[test]
fn the_shipped_constructor_builds_a_colorized_horizontal_gauge() {
    let _guard = serial();
    let mut gauge = Gauge::new(7, 10, 20, 100, 20);

    assert_eq!(gauge.maximum(), 255);
    assert_eq!(gauge.value(), 0);
    assert!(gauge.has_thumb());
    assert!(gauge.is_horizontal());
    assert!(gauge.is_colorized());
    assert_eq!(gauge.click_diff(), 0);
    assert!(gauge.is_to_repaint());

    assert_eq!(gauge.id(), 7);
    assert_eq!(gauge.x(), 10);
    assert_eq!(gauge.y(), 20);
    assert_eq!(gauge.width(), 100);
    assert_eq!(gauge.height(), 20);

    // `GAUGE.CPP:59-60`: ControlClass(args..., LEFTHELD|LEFTPRESS|LEFTRELEASE, true).
    assert_eq!(gauge.flags(), 7);
    assert!(gauge.is_sticky());

    // `GAUGE.H:54-56`: the Tiberian Dawn thumb is eight pixels (the Red Alert
    // twin returns four).
    assert_eq!(gauge.thumb_pixels(), 8);
}

/// `GAUGE.CPP:59-71`: `IsHorizontal = (w > h)`.
#[test]
fn a_tall_gauge_is_vertical() {
    let _guard = serial();
    let gauge = Gauge::new(1, 10, 20, 20, 100);
    assert!(!gauge.is_horizontal());
}

/// `GAUGE.CPP:90-101`: the maximum only changes when it differs, and a change
/// flags a repaint.
#[test]
fn set_maximum_changes_once_and_flags_the_repaint() {
    let _guard = serial();
    let mut gauge = Gauge::new(1, 0, 0, 100, 20);
    gauge.draw_me(true); // clear the constructor's repaint flag

    assert!(gauge.set_maximum(1000));
    assert_eq!(gauge.maximum(), 1000);
    assert!(gauge.is_to_repaint());

    gauge.draw_me(true);
    assert!(!gauge.set_maximum(1000));
    assert!(!gauge.is_to_repaint());
}

/// `GAUGE.CPP:117-127`: `value = Bound(value, 0, MaxValue)`.
#[test]
fn set_value_clips_to_the_shipped_bounds() {
    let _guard = serial();
    let mut gauge = Gauge::new(1, 0, 0, 100, 20);

    assert!(gauge.set_value(300));
    assert_eq!(gauge.value(), 255);

    assert!(gauge.set_value(-40));
    assert_eq!(gauge.value(), 0);

    assert!(!gauge.set_value(0));
}

/// `GAUGE.CPP:181-200`: `start + Fixed_To_Cardinal(extent, Cardinal_To_Fixed(MaxValue, value))`.
/// For `x=10, w=100`: the extent is 98 and the base is the 255 maximum, so
/// value 0 -> 10 and value 255 -> 10 + 98.
#[test]
fn value_to_pixel_is_the_shipped_fixed_point_arithmetic() {
    let _guard = serial();
    let mut gauge = Gauge::new(1, 10, 20, 100, 20);

    assert_eq!(gauge.value_to_pixel(0), 10);
    assert_eq!(gauge.value_to_pixel(255), 108);
    // `Cardinal_To_Fixed(255, 255)` is 256; `Fixed_To_Cardinal(98, 256)` is 98.
    assert_eq!(gauge.value_to_pixel(255), 10 + 98);
    assert_eq!(gauge.value_to_pixel(128), 10 + 49);
}

/// `GAUGE.CPP:146-174`: pixel 60 on a gauge at `x=10, w=100` is offset 49 of
/// 98, which is exactly half: value 128.
#[test]
fn pixel_to_value_is_the_shipped_fixed_point_arithmetic() {
    let _guard = serial();
    let mut gauge = Gauge::new(1, 10, 20, 100, 20);

    assert_eq!(gauge.pixel_to_value(60), 128);
    assert_eq!(gauge.pixel_to_value(11), 0);
    assert_eq!(gauge.pixel_to_value(1000), 255);
    assert_eq!(gauge.pixel_to_value(-100), 0);
}

/// `GAUGE.CPP:210-255`: a forced horizontal draw paints the down box, the fill
/// out to the value's pixel in `CC_BRIGHT_GREEN` (167), then the raised thumb.
#[test]
fn a_forced_draw_paints_the_box_the_fill_and_the_thumb() {
    let _guard = serial();
    let mut gauge = Gauge::new(1, 10, 20, 100, 20);
    gauge.set_value(255);

    let _ = fresh();
    assert!(gauge.draw_me(true));
    let record = cnc_gauge_td::record();

    assert_eq!(record.HideCalls, 1);
    assert_eq!(record.ShowCalls, 1);
    assert_eq!(record.BoxCalls, 2);
    assert_eq!(
        &record.BoxX[..2],
        &[10, 106],
        "the body box at X and the thumb at Value_To_Pixel(255)-2"
    );
    assert_eq!(&record.BoxY[..2], &[20, 20]);
    assert_eq!(&record.BoxW[..2], &[100, 4]);
    assert_eq!(&record.BoxH[..2], &[20, 20]);
    assert_eq!(
        &record.BoxStyle[..2],
        &[BOXSTYLE_GREEN_DOWN as i32, BOXSTYLE_GREEN_RAISED as i32]
    );
    assert_eq!(&record.BoxFilled[..2], &[1, 1]);

    assert_eq!(record.FillCalls, 1);
    assert_eq!(&record.FillX1[..1], &[11]);
    assert_eq!(&record.FillY1[..1], &[21]);
    assert_eq!(&record.FillX2[..1], &[108]);
    assert_eq!(&record.FillY2[..1], &[38]);
    assert_eq!(&record.FillColor[..1], &[CC_BRIGHT_GREEN]);
    assert_eq!(CC_BRIGHT_GREEN, 167);
}

/// `GAUGE.CPP:226-239`: the vertical path fills down the Y axis.
#[test]
fn a_vertical_draw_fills_down_the_y_axis() {
    let _guard = serial();
    let mut gauge = Gauge::new(1, 10, 20, 20, 100);
    gauge.set_value(255);

    let _ = fresh();
    assert!(gauge.draw_me(true));
    let record = cnc_gauge_td::record();

    assert_eq!(&record.FillX1[..1], &[11]);
    assert_eq!(&record.FillY1[..1], &[21]);
    assert_eq!(&record.FillX2[..1], &[28]);
    assert_eq!(&record.FillY2[..1], &[118]);
    assert_eq!(&record.FillColor[..1], &[167]);
    // The thumb: (118 + 4) > 118, so x = 118 - 2 and the box is drawn
    // vertically at (X, x, Width, 4).
    assert_eq!(&record.BoxX[..2], &[10, 10]);
    assert_eq!(&record.BoxY[..2], &[20, 116]);
    assert_eq!(&record.BoxW[..2], &[20, 20]);
    assert_eq!(&record.BoxH[..2], &[100, 4]);
}

/// `GAUGE.CPP:210-212`: the draw gate leaves the box unpainted when the
/// gadget is clean.
#[test]
fn a_clean_gauge_draws_nothing() {
    let _guard = serial();
    let mut gauge = Gauge::new(1, 10, 20, 100, 20);
    gauge.draw_me(true);

    let _record = fresh();
    assert!(!gauge.draw_me(false));
    let record = cnc_gauge_td::record();
    assert_eq!(record.BoxCalls, 0);
    assert_eq!(record.FillCalls, 0);
    assert_eq!(record.HideCalls, 0);
}

/// `GAUGE.CPP:272-289`: with no thumb the gauge is display-only: it swallows
/// the event, returns true and clears the key. (The Red Alert twin returns
/// false instead.)
#[test]
fn a_thumbless_gauge_swallows_the_input() {
    let _guard = serial();
    let mut gauge = Gauge::new(5, 10, 20, 100, 20);
    gauge.use_thumb(false);

    let mut key = 0x1234;
    assert!(gauge.action(cnc_gauge_td::LEFTPRESS, &mut key));
    assert_eq!(key, cnc_gauge_td::KN_NONE);
    assert_eq!(gauge.value(), 0);
}

/// `GAUGE.CPP:300-360`: a left press at pixel 60 sets the value to 128 and
/// returns the gadget pseudo-key; the click was outside the eight-pixel thumb,
/// so `ClickDiff` stays 0.
#[test]
fn a_left_press_sets_the_value_and_returns_the_pseudo_key() {
    let _guard = serial();
    let mut gauge = Gauge::new(7, 10, 20, 100, 20);
    gauge.set_value(0);
    gauge.draw_me(true);
    set_mouse(60, 25);

    let mut key = 0;
    assert!(gauge.action(cnc_gauge_td::LEFTPRESS, &mut key));
    assert_eq!(gauge.value(), 128);
    assert_eq!(gauge.click_diff(), 0);
    assert_eq!(key, (7 | cnc_gauge_td::KN_BUTTON));

    // Release clears the sticky gadget.
    let mut release = 0;
    gauge.action(cnc_gauge_td::LEFTRELEASE, &mut release);
}

/// `GAUGE.CPP:308-323`: a press inside the thumb records the offset, and when
/// the value does not change the event is swallowed with `KN_NONE`.
#[test]
fn a_thumb_press_that_does_not_move_swallows_the_event() {
    let _guard = serial();
    let mut gauge = Gauge::new(7, 10, 20, 100, 20);
    gauge.set_value(0);
    gauge.draw_me(true);
    set_mouse(14, 25);

    let mut key = 0x55;
    assert!(gauge.action(cnc_gauge_td::LEFTPRESS, &mut key));
    assert_eq!(gauge.value(), 0);
    assert_eq!(gauge.click_diff(), 4);
    assert_eq!(key, cnc_gauge_td::KN_NONE);

    let mut release = 0;
    gauge.action(cnc_gauge_td::LEFTRELEASE, &mut release);
}

/// `GAUGE.CPP:312-315`: the drag follows the cursor once the gauge is stuck.
#[test]
fn a_held_drag_follows_the_cursor() {
    let _guard = serial();
    let mut gauge = Gauge::new(7, 10, 20, 100, 20);
    gauge.set_value(0);
    gauge.draw_me(true);
    set_mouse(60, 25);

    let mut key = 0;
    gauge.action(cnc_gauge_td::LEFTPRESS, &mut key);
    assert_eq!(gauge.value(), 128);

    set_mouse(30, 25);
    let mut held = 0;
    gauge.action(cnc_gauge_td::LEFTHELD, &mut held);
    // Offset 30 - (X+1) = 19 of 98 -> 49 (the shipped fixed point rounds down).
    assert_eq!(gauge.value(), 49);

    let mut release = 0;
    gauge.action(cnc_gauge_td::LEFTRELEASE, &mut release);
}

/// `GAUGE.CPP:399-406`: both limits start at 0.
#[test]
fn the_tri_color_limits_start_at_zero() {
    let _guard = serial();
    let gauge = TriColorGauge::new(3, 10, 20, 100, 20);
    assert_eq!(gauge.red_limit(), 0);
    assert_eq!(gauge.yellow_limit(), 0);
    assert_eq!(gauge.maximum(), 255);
    assert!(gauge.is_horizontal());
}

/// `GAUGE.CPP:418-436`, `446-464`: a limit is accepted only when
/// `0 <= value < MaxValue`.
#[test]
fn the_tri_color_limits_are_bounded_by_the_maximum() {
    let _guard = serial();
    let mut gauge = TriColorGauge::new(3, 10, 20, 100, 20);

    assert!(!gauge.set_red_limit(-1));
    assert!(!gauge.set_red_limit(255));
    assert!(gauge.set_red_limit(50));
    assert_eq!(gauge.red_limit(), 50);

    assert!(!gauge.set_yellow_limit(255));
    assert!(gauge.set_yellow_limit(100));
    assert_eq!(gauge.yellow_limit(), 100);

    assert!(gauge.is_to_repaint());
}

/// `GAUGE.CPP:493-512`: `red < value <= yellow` paints the pink band up to
/// `red` and the yellow band up to the value.
#[test]
fn the_tri_color_yellow_band_paints_two_bands() {
    let _guard = serial();
    let mut gauge = TriColorGauge::new(3, 10, 20, 100, 20);
    gauge.set_red_limit(50);
    gauge.set_yellow_limit(100);
    gauge.set_value(75);

    let _ = fresh();
    assert!(gauge.draw_me(true));
    let record = cnc_gauge_td::record();

    assert_eq!(record.BoxCalls, 2);
    assert_eq!(&record.BoxX[..2], &[10, 39]);
    assert_eq!(
        &record.BoxStyle[..2],
        &[BOXSTYLE_GREEN_DOWN as i32, BOXSTYLE_GREEN_RAISED as i32]
    );

    assert_eq!(record.FillCalls, 2);
    // RedLimit 50 -> pixel 29; CurValue 75 -> pixel 39.
    assert_eq!(&record.FillX1[..2], &[11, 29]);
    assert_eq!(&record.FillY1[..2], &[21, 21]);
    assert_eq!(&record.FillX2[..2], &[29, 39]);
    assert_eq!(&record.FillY2[..2], &[38, 38]);
    assert_eq!(
        &record.FillColor[..2],
        &[COLOR_PINK as i32, COLOR_YELLOW as i32]
    );
    assert_eq!((COLOR_PINK, COLOR_YELLOW, COLOR_GREEN), (6, 5, 3));
}

/// `GAUGE.CPP:495-501`: `value <= red` paints one pink band.
#[test]
fn the_tri_color_red_band_paints_one_band() {
    let _guard = serial();
    let mut gauge = TriColorGauge::new(3, 10, 20, 100, 20);
    gauge.set_red_limit(50);
    gauge.set_yellow_limit(100);
    gauge.set_value(30);

    let _ = fresh();
    assert!(gauge.draw_me(true));
    let record = cnc_gauge_td::record();

    assert_eq!(record.FillCalls, 1);
    assert_eq!(&record.FillX1[..1], &[11]);
    assert_eq!(&record.FillX2[..1], &[21]);
    assert_eq!(&record.FillColor[..1], &[COLOR_PINK as i32]);
}

/// `GAUGE.CPP:502-514`: `value > yellow` paints pink, yellow and green.
#[test]
fn the_tri_color_green_band_paints_three_bands() {
    let _guard = serial();
    let mut gauge = TriColorGauge::new(3, 10, 20, 100, 20);
    gauge.set_red_limit(50);
    gauge.set_yellow_limit(100);
    gauge.set_value(200);

    let _ = fresh();
    assert!(gauge.draw_me(true));
    let record = cnc_gauge_td::record();

    assert_eq!(record.FillCalls, 3);
    // RedLimit 50 -> 29, YellowLimit 100 -> 48, CurValue 200 -> 87.
    assert_eq!(&record.FillX1[..3], &[11, 29, 48]);
    assert_eq!(&record.FillX2[..3], &[29, 48, 87]);
    assert_eq!(
        &record.FillColor[..3],
        &[COLOR_PINK as i32, COLOR_YELLOW as i32, COLOR_GREEN as i32]
    );
}

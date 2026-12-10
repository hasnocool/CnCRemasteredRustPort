// read off the shipped function, not guessed
//
// `REDALERT/MAPSEL.CPP:96-101,315-334,336-371,373-401`, with the closure bodies
// read off `FTIMER.H:101-196,460-...`, `RGB.CPP:67-87` and `PALETTEC.H:45-77`.
// Measured: the unit is **110 own live lines**; the whole map-selection UI is
// inside the shipped `#if (0)`, so `Map_Selection` returns `NULL`.
//
// The three statics of `Cycle_Call_Back_Delay` (`_ftimer`, `_up`, `val`) are
// process-global, so every test holds the same mutex for its whole body.

use cnc_mapsel::{
    cycle_call_back_delay, delay_calls, delay_total, map_point, map_selection, mouse_over_spot,
    reset_delays, reset_game_palette, reset_state, set_game_palette_entry, set_mouse,
    set_mouse_position, set_system_tick, MapPalette, MouseType_MOUSE_CAN_ATTACK,
    MouseType_MOUSE_NORMAL,
};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset_pulse(tick: i32) {
    reset_delays();
    reset_game_palette();
    set_system_tick(tick);
    reset_state();
}

#[test]
fn the_shipped_ui_is_dead_so_map_selection_is_null() {
    let _serial = serial();
    assert!(map_selection().is_null());
}

#[test]
fn the_point_table_is_the_shipped_2x14x3_one() {
    let _serial = serial();
    assert_eq!(map_point(0, 0, 0), Some((185, 123)));
    assert_eq!(map_point(0, 2, 1), Some((200, 112)));
    assert_eq!(map_point(0, 4, 2), Some((206, 105)));
    assert_eq!(map_point(1, 0, 0), Some((178, 105)));
    assert_eq!(map_point(1, 13, 0), Some((108, 97)));
    assert_eq!(map_point(0, 0, 1), None, "a -1 slot is not a point");
}

#[test]
fn the_hit_box_is_eleven_by_nine_around_the_point() {
    let _serial = serial();

    // `(185,123)` is the first point. The cursor is divided by RESFACTOR = 2.
    set_mouse_position(370, 246);
    assert_eq!(mouse_over_spot(0, 0), 0);

    set_mouse_position(2 * (185 + 11), 2 * (123 + 9));
    assert_eq!(mouse_over_spot(0, 0), 0, "the box includes its far corner");

    set_mouse_position(2 * (185 - 1), 2 * 123);
    assert_eq!(mouse_over_spot(0, 0), -1, "one pixel left is outside");
    set_mouse_position(2 * (185 + 12), 2 * 123);
    assert_eq!(mouse_over_spot(0, 0), -1, "one pixel right is outside");
    set_mouse_position(2 * 185, 2 * (123 - 1));
    assert_eq!(mouse_over_spot(0, 0), -1, "one pixel up is outside");
    set_mouse_position(2 * 185, 2 * (123 + 10));
    assert_eq!(mouse_over_spot(0, 0), -1, "one pixel down is outside");
}

#[test]
fn the_second_and_third_slots_are_scanned_in_order() {
    let _serial = serial();

    // Scenario 2 has two slots at (196,100) and (200,112).
    set_mouse_position(2 * 198, 2 * 102);
    assert_eq!(mouse_over_spot(0, 2), 0);
    set_mouse_position(2 * 202, 2 * 114);
    assert_eq!(mouse_over_spot(0, 2), 1);

    // Scenario 4 is the only allied row with three slots: (187,91),
    // (202,93) and (206,105).
    set_mouse_position(2 * 189, 2 * 93);
    assert_eq!(mouse_over_spot(0, 4), 0);
    set_mouse_position(2 * 204, 2 * 95);
    assert_eq!(mouse_over_spot(0, 4), 1);
    set_mouse_position(2 * 208, 2 * 107);
    assert_eq!(mouse_over_spot(0, 4), 2);
}

#[test]
fn the_soviet_table_is_the_second_house() {
    let _serial = serial();
    set_mouse_position(2 * 180, 2 * 107);
    assert_eq!(mouse_over_spot(1, 0), 0, "the Soviet table is house 1");
    assert_eq!(
        mouse_over_spot(0, 0),
        -1,
        "the same cursor misses the allied table"
    );

    set_mouse_position(2 * 186, 2 * 124);
    assert_eq!(mouse_over_spot(0, 0), 0, "the allied table is house 0");
}

#[test]
fn set_mouse_maps_the_two_shipped_geometries() {
    let _serial = serial();
    let (mut start, mut count, mut delay, mut xspot, mut yspot) = (-1, -1, -1, -1, -1);

    set_mouse(
        MouseType_MOUSE_NORMAL,
        &mut start,
        &mut count,
        &mut delay,
        &mut xspot,
        &mut yspot,
    );
    assert_eq!((start, count, delay, xspot, yspot), (0, 1, 0, 0, 0));

    set_mouse(
        MouseType_MOUSE_CAN_ATTACK,
        &mut start,
        &mut count,
        &mut delay,
        &mut xspot,
        &mut yspot,
    );
    assert_eq!((start, count, delay, xspot, yspot), (21, 8, 4, 14, 11));

    // Every other shape takes the shipped `default` arm.
    set_mouse(
        1, &mut start, &mut count, &mut delay, &mut xspot, &mut yspot,
    );
    assert_eq!((start, count, delay, xspot, yspot), (21, 8, 4, 14, 11));
}

#[test]
fn the_first_pulse_copies_white_and_adjusts_toward_black() {
    let _serial = serial();
    reset_pulse(0);
    set_game_palette_entry(15, 255, 128, 64);
    let mut pal = MapPalette::new();

    cycle_call_back_delay(1, &mut pal);

    // GamePalette[15] is (63,32,16) in the 0..63 gun scale; the pulse starts
    // at 255 and the shipped branch subtracts 20, then adjusts at ratio 235.
    assert_eq!(pal.color(254), (6, 3, 2));
    assert_eq!(pal.set_calls(), 1, "the palette is pushed once");
    assert_eq!(delay_calls(), 1, "Call_Back_Delay(1) runs once");
    assert_eq!(delay_total(), 1);
    assert_eq!(pal.color(0), (0, 0, 0), "only slot 254 is written");
}

#[test]
fn the_pulse_waits_for_the_timer() {
    let _serial = serial();
    reset_pulse(0);
    set_game_palette_entry(15, 255, 128, 64);
    let mut pal = MapPalette::new();

    cycle_call_back_delay(1, &mut pal);
    assert_eq!((pal.color(254), pal.set_calls()), ((6, 3, 2), 1));

    // TIMER_SECOND/6 = 10 ticks; five ticks is not enough to pulse again.
    set_system_tick(5);
    cycle_call_back_delay(1, &mut pal);
    assert_eq!(
        pal.color(254),
        (6, 3, 2),
        "no pulse before the timer expires"
    );
    assert_eq!(pal.set_calls(), 1);
    assert_eq!(delay_calls(), 2, "the delay pump still runs");

    set_system_tick(10);
    cycle_call_back_delay(1, &mut pal);
    assert_eq!(
        pal.color(254),
        (11, 6, 3),
        "the second pulse steps down by 20"
    );
    assert_eq!(pal.set_calls(), 2);
    assert_eq!(delay_calls(), 3);
}

#[test]
fn the_pulse_steps_by_twenty_and_clamps_at_both_ends() {
    let _serial = serial();
    reset_pulse(0);
    set_game_palette_entry(15, 255, 128, 64);
    let mut pal = MapPalette::new();

    for index in 0..18 {
        set_system_tick(index * 10);
        cycle_call_back_delay(1, &mut pal);

        // 255,235,215,195,175,155,135,115,95,75,55,35 then 15 clamps to 32.
        if index == 11 {
            assert_eq!(pal.color(254), (56, 28, 14), "the low clamp is 0x20");
        }
        if index == 12 {
            assert_eq!(pal.color(254), (51, 26, 13), "the pulse turns upward");
        }
        if index == 17 {
            assert_eq!(pal.color(254), (27, 14, 7), "the high clamp is 150");
        }
    }
    assert_eq!(pal.set_calls(), 18);
    assert_eq!(delay_calls(), 18);
    assert_eq!(delay_total(), 18);
}

#[test]
fn the_shipped_constants_are_pinned() {
    let _serial = serial();
    assert_eq!(MouseType_MOUSE_NORMAL, 0);
    assert_eq!(MouseType_MOUSE_CAN_ATTACK, 22);
    assert_eq!(cnc_mapsel::RESFACTOR, 2);
    assert_eq!(cnc_mapsel::TIMER_SECOND, 60);
    assert_eq!(cnc_mapsel::ColorType_WHITE, 15);
}

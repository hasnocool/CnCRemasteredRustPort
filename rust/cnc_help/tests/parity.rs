//! `HelpClass` from `REDALERT/HELP.CPP`, checked against the shipped source.
//!
//! Every expectation here was **read off the shipped function, not guessed**:
//! the differential harness (`cpp/harness/help_diff.cpp`) runs the real shipped
//! `HELP.CPP` and the translation on the same inputs, and the values pinned
//! below are the ones that harness measured. The four that a first reading is
//! likely to get wrong:
//!
//! * `Help_Text` ignores its colour argument and always stores
//!   `HELP_TEXT_COLOR` (80); it also resets `Cost` to 0.
//! * `Draw_It` assigns `forced = false` after the base call, so a `true`
//!   argument never forces a draw — only an expired timer (`0`) draws.
//! * `X_OFFSET` is 12 and the edge clamps scale by `RESFACTOR` 2, so the
//!   left-placed draw X is `X + 12`, not the Tiberian Dawn `+ 10`.
//! * `AI`'s mouse-move branch records `(x, y)`, then calls
//!   `Help_Text(TXT_NONE)`, whose default `-1` arguments replace both with the
//!   recorded mouse position; the text is cleared.

use cnc_help::*;
use std::sync::{LazyLock, Mutex, MutexGuard};

/// The unit has process-wide recorder and buffer state; serialise the tests.
fn lock() -> MutexGuard<'static, ()> {
    static LOCK: LazyLock<Mutex<()>> = LazyLock::new(|| Mutex::new(()));
    LOCK.lock().unwrap()
}

fn fresh() -> Help {
    reset_records();
    set_inputs(-7, -9, 8, 1);
    Help::new()
}

fn record() -> &'static HelpRecord {
    unsafe { &*record_ptr() }
}

#[test]
fn constructor_matches_the_shipped_initialisers() {
    let _guard = lock();
    let help = fresh();
    assert_eq!(help.text(), TXT_NONE);
    assert_eq!(help.color(), LTGREY);
    assert_eq!(help.x(), 0);
    assert_eq!(help.y(), 0);
    assert_eq!(help.draw_x(), 0);
    assert_eq!(help.draw_y(), 0);
    assert_eq!(help.width(), 0);
    assert_eq!(help.cost(), 0);
    assert!(!help.is_right());
}

#[test]
fn help_text_always_uses_the_red_alert_colour_and_clears_cost() {
    let _guard = lock();
    let mut help = fresh();
    help.set_cost(777);
    help.help_text(1234, 40, 50, BLACK, false);

    // `HELP.CPP:232-248`: the colour argument is ignored; `Color` is 80 and
    // `Cost` is reset to 0.
    assert_eq!(help.text(), 1234);
    assert_eq!(help.x(), 40);
    assert_eq!(help.y(), 50);
    assert_eq!(help.color(), HELP_TEXT_COLOR);
    assert_eq!(help.color(), 80);
    assert_eq!(help.cost(), 0);
    assert!(help.is_right(), "explicit coordinates are right-justified");

    // The delay is 60, so even a forced draw prints nothing. `Set_Text`
    // itself prints through the recorder, so the draw is measured on a fresh
    // record.
    help.set_text(1234);
    reset_records();
    help.draw_it(true);
    assert_eq!(record().PrintCalls, 0);
    assert_eq!(record().LockCalls, 0);
}

#[test]
fn draw_it_clears_forced_and_draws_only_on_an_expired_timer() {
    let _guard = lock();
    let mut help = fresh();
    help.help_text(100, 10, 20, 5, false);
    help.set_text(100);
    help.set_timer(0);
    reset_records();
    help.draw_it(true);

    // `HELP.CPP:265-291`: `forced = false` before the test; the expired timer
    // lets the text print.
    assert_eq!(record().LockCalls, 1);
    assert_eq!(record().PrintCalls, 1);
    assert_eq!(record().PrintKind[0], 0);
    assert_eq!(record().PrintTextNum[0], 100);
    assert_eq!(record().PrintBack[0], 12);
    assert_eq!(record().PrintFore[0], 80);
    assert_eq!(record().PrintFlag[0], 23);
    assert_eq!(record().RectCalls, 1);
    assert_eq!(record().UnlockCalls, 1);
    assert_eq!(record().LineCalls, 0);
}

#[test]
fn the_cost_line_prints_dollar_cost_and_underlines_black() {
    let _guard = lock();
    let mut help = fresh();
    help.help_text(100, 10, 20, 5, false);
    help.set_text(100);
    help.set_cost(1234);
    help.set_timer(0);
    reset_records();
    help.draw_it(true);

    assert_eq!(record().PrintCalls, 2);
    assert_eq!(record().PrintKind[1], 1);
    let cost: Vec<u8> = record().PrintString[1]
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| *c as u8)
        .collect();
    assert_eq!(cost, b"$1234");
    assert_eq!(record().RectCalls, 2);
    assert_eq!(record().LineCalls, 1);
    assert_eq!(record().LineColor[0], BLACK);
}

#[test]
fn set_text_uses_offset_12_and_the_refactor_2_clamps() {
    let _guard = lock();
    let mut help = fresh();

    // Right-justified: "T#100" is 5 characters, 35 pixels.
    help.set_is_right(true);
    help.set_x(100);
    help.set_y(30);
    help.set_text(100);
    assert_eq!(help.width(), 35);
    assert_eq!(help.draw_x(), 65);
    assert_eq!(help.draw_y(), 30);

    // Left placement: `X_OFFSET` is 12 (`HELP.H:129`).
    help.set_is_right(false);
    help.set_x(5);
    help.set_y(5);
    help.set_tac_pixel(0, 0);
    help.set_tac_lepton(640, 400);
    help.set_text(100);
    assert_eq!(help.draw_x(), 17);
    assert_eq!(help.draw_y(), 5);

    // Past the right/bottom edges: Lepton_To_Pixel(200) = 19 and
    // Lepton_To_Pixel(160) = 15, so the right edge is 10+19-3*2 = 23 and the
    // bottom 10+15-1*2 = 23. Both clamps land on the map's left/top edge (11).
    help.set_x(300);
    help.set_y(180);
    help.set_tac_pixel(10, 10);
    help.set_tac_lepton(200, 160);
    help.set_text(200);
    assert_eq!(help.draw_x(), 11);
    assert_eq!(help.draw_y(), 11);

    // The Red Alert buffer is 60 entries and `Set_Text` terminates entry 59.
    let list = help.overlap_list_values();
    assert_eq!(list.len(), 60);
    assert_eq!(list[59], REFRESH_EOL);
}

#[test]
fn overlap_list_with_no_text_starts_with_refresh_eol() {
    let _guard = lock();
    let help = fresh();
    // `Overlap_List` is what writes the terminator into the shared buffer.
    let list = help.overlap_list();
    assert_eq!(unsafe { *list.add(0) }, REFRESH_EOL);
    assert_eq!(help.overlap_list_values()[0], REFRESH_EOL);
}

#[test]
fn ai_mouse_move_restarts_the_timer_and_takes_the_mouse_position() {
    let _guard = lock();
    let mut help = fresh();
    help.help_text(100, 10, 20, 5, false);
    help.set_is_right(false);
    set_inputs(99, 99, 8, 1);
    let mut key = 0u32;
    help.ai(&mut key, 77, 78);

    // `HELP.CPP:176-190`: the branch records (77, 78), assigns the timer the
    // 60-tick delay and calls `Help_Text(TXT_NONE)`, which stores the mouse
    // position and clears the text.
    assert_eq!(help.x(), 99);
    assert_eq!(help.y(), 99);
    assert_eq!(help.text(), TXT_NONE);
    assert_eq!(record().BaseAICalls, 1);
}

#[test]
fn a_real_scroll_and_a_new_tactical_position_clear_the_text() {
    let _guard = lock();
    let mut help = fresh();
    help.help_text(100, 10, 20, 5, false);
    let mut distance = 9;
    assert!(help.scroll_map(0, &mut distance, true));
    assert_eq!(help.text(), TXT_NONE);
    assert_eq!(record().BaseScrollMapCalls, 1);

    help.help_text(100, 10, 20, 5, false);
    help.set_tactical_coord(0x0001_0002);
    help.set_tactical_position(0x0003_0004);
    assert_eq!(help.text(), TXT_NONE);
    assert_eq!(record().BaseSetTacticalCalls, 1);
}

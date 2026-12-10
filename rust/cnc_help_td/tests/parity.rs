//! `HelpClass` from `TIBERIANDAWN/HELP.CPP`, checked against the shipped
//! source.
//!
//! Every expectation here was **read off the shipped function, not guessed** —
//! the constructor from `HELP.CPP:80-88`, the pop-up gate from `:167-196`, the
//! `Help_Text` assignments from `:217-248`, `Draw_It` from `:268-293`,
//! `Set_Text` from `:314-341`, `Scroll_Map` from `:365-371` and
//! `Set_Tactical_Position` from `:397-403`. Every one is also compared against
//! the C++ extraction by `cpp/harness/help_td_diff.cpp` (`all ok: 5098 checks,
//! 0 failures`).
//!
//! The behaviour worth pinning is the behaviour that is easy to get wrong:
//!
//! * the constructor's `Color = LTGREY` (14) and `CountDownTimer.Set(0)`, both
//!   of which cpp2rust's dropped-constructor default loses;
//! * `Set_Text(TXT_NONE)` is a no-op (`HELP.CPP:316`), so `Init_Clear` and the
//!   mouse-move branch of `AI` do **not** clear `Text` — only `Help_Text` does;
//! * the right-justified placement (`DrawX = X - Width`) versus the offset
//!   placement with the `(10, 0)` offsets and the tactical-edge clamps;
//! * the cost line: `$<cost>` printed with the string renderer, its box, and
//!   the underline at `MIN(width+1, Width) - 1` in `BLACK`;
//! * `TPF_MAP|TPF_NOSHADOW` is `0x0007|0x0010` = 0x17 and `BLACK` is 12.

use cnc_help_td::*;
use std::mem::{offset_of, size_of};

/// The display, timer and string recorders are process-wide, so the cases run
/// one at a time. Cargo runs test functions in parallel by default.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset() {
    reset_records();
    set_inputs(0, -7, -9, 8, 1);
}

fn rec() -> &'static HelpRecord {
    unsafe { &*record_ptr() }
}

/// The shipped constructor: `X`, `Y`, `Width`, `Text`, `Color`,
/// `CountDownTimer.Set(0)`, `IsRight` and `Cost` (`HELP.CPP:80-88`).
#[test]
fn the_constructor_is_the_shipped_ltgrey_and_timer_start() {
    let _serial = serial();
    reset();
    let help = Help::new();
    assert_eq!(help.text(), TXT_NONE, "Text = TXT_NONE (0)");
    assert_eq!(help.color(), LTGREY, "Color = LTGREY");
    assert_eq!(14, help.color(), "WWSTD.H's LTGREY is 14");
    assert_eq!(help.x(), 0, "X = 0");
    assert_eq!(help.y(), 0, "Y = 0");
    assert_eq!(help.width(), 0, "Width = 0");
    assert_eq!(help.cost(), 0, "Cost = 0");
    assert!(!help.is_right(), "IsRight = false");
    assert_eq!(rec().TimerSetCalls, 1, "CountDownTimer.Set(0)");
    assert_eq!(rec().TimerSetValue[0], 0, "the timer starts at 0");
    assert_eq!(rec().TimerSetStart[0], 1, "Set's start default is true");
}

/// The flattened `TabClass`/`DisplayClass` prefix plus the twelve module words,
/// all 4 bytes wide on the Win32 target.
#[test]
fn the_flattened_layout_is_the_shipped_one() {
    let _serial = serial();
    assert_eq!(size_of::<u32>(), 4, "COORDINATE is the Win32 unsigned long");
    assert_eq!(size_of::<i16>(), 2, "CELL is signed short");
    assert_eq!(
        offset_of!(HelpClass, TacticalCoord),
        0,
        "the prefix starts here"
    );
    assert_eq!(
        offset_of!(HelpClass, IsToRedraw),
        20,
        "the DisplayClass fields are first"
    );
    assert_eq!(offset_of!(HelpClass, X), 52, "the module's position field");
    assert_eq!(offset_of!(HelpClass, Text), 72, "the module's text field");
    assert_eq!(
        size_of::<HelpClass>(),
        80,
        "48 bytes of prefix plus twelve words"
    );
}

/// `Overlap_List` puts `REFRESH_EOL` first with no text or a live timer
/// (`HELP.CPP:128-134`).
#[test]
fn the_overlap_list_starts_with_refresh_eol_while_the_timer_runs() {
    let _serial = serial();
    reset();
    set_inputs(60, 0, 0, 8, 1);
    let mut help = Help::new();
    let mut list = [0i16; 30];
    unsafe { std::ptr::copy_nonoverlapping(help.overlap_list(), list.as_mut_ptr(), 30) };
    assert_eq!(list[0], REFRESH_EOL, "no text puts REFRESH_EOL first");
    assert_eq!(REFRESH_EOL, 32767, "DEFINES.H's REFRESH_EOL");

    // With text and an expired timer the list is left alone.
    help.help_text(100, 10, 20, 5, false, 0);
    help.set_text(100);
    let filled = help.overlap_list_values();
    assert_ne!(
        filled[0], REFRESH_EOL,
        "a measured list replaces the sentinel"
    );
    set_inputs(60, 0, 0, 8, 1);
    let kept = help.overlap_list_values();
    assert_eq!(kept[0], filled[0], "a live timer keeps the measured list");
}

/// `Help_Text` records the position, the right-justified flag, the timer delay
/// and the cost, and only when the text changes (`HELP.CPP:217-248`).
#[test]
fn help_text_records_the_position_timer_and_cost_only_on_change() {
    let _serial = serial();
    reset();
    let mut help = Help::new();
    help.help_text(100, -1, -1, 5, false, 0);
    assert_eq!(help.x(), -7, "x == -1 takes Get_Mouse_X");
    assert_eq!(help.y(), -9, "y == -1 takes Get_Mouse_Y");
    assert!(!help.is_right(), "movement coordinates are left-placed");
    assert_eq!(
        rec().TimerSetValue[1],
        HELP_DELAY,
        "the delayed pop-up is 60"
    );
    assert_eq!(HELP_DELAY, 60, "TIMER_SECOND * 1");

    help.help_text(101, 40, 50, BLACK, true, 1234);
    assert_eq!(help.x(), 40, "the explicit x");
    assert_eq!(help.y(), 50, "the explicit y");
    assert!(help.is_right(), "explicit coordinates are right-placed");
    assert_eq!(help.cost(), 1234, "the cost is stored");
    assert_eq!(help.color(), BLACK, "the explicit colour");
    assert_eq!(rec().TimerSetValue[2], 1, "quick sets the timer to 1");

    // The same text changes nothing, timer included.
    let sets = rec().TimerSetCalls;
    help.help_text(101, 1, 2, 3, false, 0);
    assert_eq!(help.x(), 40, "an unchanged text keeps the position");
    assert_eq!(
        rec().TimerSetCalls,
        sets,
        "an unchanged text keeps the timer"
    );
}

/// `Help_Text` refreshes the cells under the old text (`HELP.CPP:225-227`).
#[test]
fn help_text_refreshes_the_previous_text_cells() {
    let _serial = serial();
    reset();
    let mut help = Help::new();
    help.help_text(100, 10, 20, 5, false, 0);
    help.set_tactical_coord(0x0002_0003);
    help.help_text(200, 10, 20, 5, false, 0);
    assert_eq!(rec().RefreshCalls, 1, "one refresh for the old text");
    assert_eq!(rec().RefreshCell[0], 0, "Coord_Cell(0x00020003)");
}

/// `AI`'s two gates (`HELP.CPP:167-196`).
#[test]
fn the_ai_gates_reset_restart_and_remeasure() {
    let _serial = serial();
    reset();
    set_inputs(0, 10, 20, 8, 1);
    let mut help = Help::new();
    help.help_text(100, 10, 20, 5, false, 0);

    // An expired timer, left-placed, with a moved mouse: Help_Text(TXT_NONE)
    // resets the text through the first gate.
    help.set_is_right(false);
    let mut key = 0u32;
    help.ai(&mut key, 77, 78);
    assert_eq!(help.text(), 0, "the expired-timer gate resets the text");
    // `Help_Text(TXT_NONE)` is called with the default (-1, -1), so the
    // recorded position comes from the mouse, not from the AI arguments.
    assert_eq!(help.x(), 10, "Help_Text takes Get_Mouse_X");
    assert_eq!(help.y(), 20, "Help_Text takes Get_Mouse_Y");

    // A live timer with a moved mouse restarts the timer and re-measures; the
    // reset through Set_Text(TXT_NONE) is a no-op for Text.
    reset();
    set_inputs(60, 10, 20, 8, 1);
    help.help_text(100, 10, 20, 5, false, 0);
    help.set_is_right(false);
    help.ai(&mut key, 77, 78);
    assert_eq!(help.text(), 100, "Set_Text(TXT_NONE) leaves Text alone");
    assert_eq!(help.x(), 77, "the moved x is recorded");
    assert_eq!(rec().TimerSetValue[0], HELP_DELAY, "the delay restarts");
    assert_eq!(rec().BaseAICalls, 1, "the base AI is called");
}

/// `Draw_It`'s gate, lock, prints and cost underline (`HELP.CPP:268-293`).
#[test]
fn draw_it_prints_under_the_shipped_gate_and_colours() {
    let _serial = serial();
    reset();
    let mut help = Help::new();
    help.help_text(100, 10, 20, 5, false, 0);
    help.set_text(100);
    reset();
    help.draw_it(true);
    assert_eq!(rec().LockCalls, 1, "the logic page is locked");
    assert_eq!(rec().FancyCalls, 1, "one text print");
    assert_eq!(rec().FancyKind[0], 0, "the text-number renderer");
    assert_eq!(rec().FancyTextNum[0], 100, "the text number");
    assert_eq!(rec().FancyBack[0], BLACK as u32, "back is BLACK");
    assert_eq!(
        rec().FancyFlag[0],
        HELP_TEXT_FLAGS as u32,
        "TPF_MAP|TPF_NOSHADOW"
    );
    assert_eq!(HELP_TEXT_FLAGS, 0x17, "0x0007|0x0010");
    assert_eq!(rec().RectCalls, 1, "the text box");
    assert_eq!(
        rec().RectColor[0],
        help.color(),
        "the box is the text colour"
    );
    assert_eq!(rec().UnlockCalls, 1, "the logic page is unlocked");

    // A cost adds `$<cost>`, a second box, and the underline.
    reset();
    help.set_cost(1234);
    reset();
    help.draw_it(true);
    assert_eq!(rec().FancyCalls, 2, "the cost adds a print");
    assert_eq!(rec().FancyKind[1], 1, "the cost uses the string renderer");
    let text = unsafe { std::ffi::CStr::from_ptr(rec().FancyString[1].as_ptr()) };
    assert_eq!(text.to_str().unwrap(), "$1234", "the shipped cost format");
    assert_eq!(rec().RectCalls, 2, "the cost adds a box");
    assert_eq!(rec().LineCalls, 1, "the cost adds the underline");
    assert_eq!(rec().LineColor[0], BLACK, "the underline is BLACK");
    // `$1234` measures 5 * 7 = 35, so `MIN(width+1, Width) - 1` is Width - 1.
    assert_eq!(
        rec().LineDX[0],
        help.draw_x() + help.width() - 1,
        "the underline is MIN(width+1, Width) - 1"
    );

    // A failed lock prints nothing; an unexpired unforced draw prints nothing.
    reset();
    set_inputs(0, 0, 0, 8, 0);
    help.draw_it(true);
    assert_eq!(rec().LockCalls, 1, "the lock is attempted");
    assert_eq!(rec().FancyCalls, 0, "a failed lock prints nothing");
    reset();
    set_inputs(60, 0, 0, 8, 1);
    help.draw_it(false);
    assert_eq!(
        rec().LockCalls,
        0,
        "an unexpired unforced draw prints nothing"
    );
}

/// `Set_Text`'s three placements and the cost's line count (`HELP.CPP:314-341`).
#[test]
fn set_text_places_right_offset_and_clamped() {
    let _serial = serial();
    reset();
    let mut help = Help::new();
    // Right-justified: DrawX = X - Width, DrawY = Y.
    help.set_is_right(true);
    help.set_x(100);
    help.set_y(30);
    help.set_text(100);
    assert_eq!(help.width(), 35, "Text_String(\"T#100\") is 5 * 7 pixels");
    assert_eq!(help.draw_x(), 65, "X - Width");
    assert_eq!(help.draw_y(), 30, "Y");

    // Left placement: the shipped (10, 0) offsets.
    reset();
    help.set_is_right(false);
    help.set_x(5);
    help.set_y(5);
    help.set_tac_pixel(0, 0);
    help.set_tac_lepton(640, 400);
    help.set_text(100);
    assert_eq!(help.draw_x(), 15, "X + X_OFFSET");
    assert_eq!(help.draw_y(), 5, "Y + Y_OFFSET");
    assert_eq!(X_OFFSET, 10, "the shipped X offset");
    assert_eq!(Y_OFFSET, 0, "the shipped Y offset");

    // The tactical-edge clamp (`HELP.CPP:325-337`).
    reset();
    help.set_is_right(false);
    help.set_x(300);
    help.set_y(180);
    help.set_tac_pixel(10, 10);
    help.set_tac_lepton(200, 160);
    help.set_text(200);
    assert_eq!(help.draw_x(), 11, "clamped to TacPixelX + 1");
    assert_eq!(help.draw_y(), 16, "clamped up to the bottom edge");

    // A cost asks the overlap list for two lines.
    reset();
    help.set_cost(50);
    help.set_text(300);
    assert_eq!(rec().OverlapLines[0], 2, "Cost selects two lines");

    // TXT_NONE is ignored.
    let width = help.width();
    help.set_text(TXT_NONE);
    assert_eq!(help.width(), width, "TXT_NONE is a no-op");
}

/// `Scroll_Map`, `Set_Tactical_Position` and `Init_Clear` (`HELP.CPP:314-403`).
#[test]
fn the_map_resets_pass_through_the_base_and_none_is_a_no_op() {
    let _serial = serial();
    reset();
    let mut help = Help::new();
    help.help_text(100, 10, 20, 5, false, 0);

    let mut distance = 7;
    assert!(
        help.scroll_map(0, &mut distance, false),
        "a dry scroll succeeds"
    );
    assert_eq!(help.text(), 100, "a dry scroll keeps the text");
    assert_eq!(rec().BaseScrollMapCalls, 1, "the base scroll is called");
    assert_eq!(
        rec().BaseScrollDistance[0],
        7,
        "the distance passes through"
    );

    let mut distance = 9;
    assert!(
        help.scroll_map(0, &mut distance, true),
        "a real scroll succeeds"
    );
    assert_eq!(help.text(), 0, "a real scroll resets through Help_Text");

    reset();
    help.set_tactical_coord(0x0001_0002);
    help.help_text(100, 10, 20, 5, false, 0);
    help.set_tactical_position(0x0003_0004);
    assert_eq!(help.text(), 0, "a new tactical position resets the text");
    assert_eq!(rec().BaseSetTacticalCalls, 1, "the base position is called");

    reset();
    help.help_text(100, 10, 20, 5, false, 0);
    help.init_clear();
    assert_eq!(
        help.text(),
        100,
        "Init_Clear's Set_Text(TXT_NONE) is a no-op"
    );
    assert_eq!(rec().BaseInitClearCalls, 1, "the base clear is called");
}

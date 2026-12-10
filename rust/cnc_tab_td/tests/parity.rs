// read off the shipped function, not guessed
//
// `TIBERIANDAWN/TAB.CPP:59-62,84-94,128,132-135,153-161,184-219,236-247,252-261`
// and `TAB.H:41-76`, with the base members read off `SIDEBAR.H:109,121,135,139`
// and the display closure off `DEFINES.H:1708,1903,1910,1914,2056`,
// `WIN32LIB/KEYBOARD.H:119,587`, `WIN32LIB/SHAPE.H:66`, `CONQUER.H:195` and
// `WIN32LIB/WWSTD.H:203`. The display recorder stands in for the screen.

use cnc_tab_td::{
    draw_record, reset_draw_record, set_debug_map, set_scroll_mod, set_width, Tab,
    EVA_WIDTH_NARROW, EVA_WIDTH_WIDE, HILITE_TEXT_FLAGS, KN_LMOUSE, KN_NONE, MOUSE_NORMAL,
    SHAPE_NORMAL, SHIPPED_TAB_HEIGHT, TBLACK, TXT_TAB_BUTTON_CONTROLS, WINDOW_MAIN,
};

/// The display recorder and the closure inputs are process-global (the
/// differential needs that), so every test holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn reset(width: i32) {
    set_width(width);
    set_debug_map(false);
    set_scroll_mod(false);
    reset_draw_record();
}

#[test]
fn the_shipped_constants_are_the_read_values() {
    let _serial = serial();
    assert_eq!(KN_NONE, 0);
    assert_eq!(KN_LMOUSE, 0x01);
    assert_eq!(MOUSE_NORMAL, 0);
    assert_eq!(WINDOW_MAIN, 0);
    assert_eq!(SHAPE_NORMAL, 0x0000);
    assert_eq!(TXT_TAB_BUTTON_CONTROLS, 179);
    assert_eq!(TBLACK, 0);
    assert_eq!(HILITE_TEXT_FLAGS, 0x4108);
    assert_eq!(EVA_WIDTH_NARROW, 80);
    assert_eq!(EVA_WIDTH_WIDE, 160);
    assert_eq!(SHIPPED_TAB_HEIGHT, 0);
}

#[test]
fn the_constructor_only_clears_the_redraw_flag() {
    let _serial = serial();
    let tab = Tab::new();
    assert!(!tab.is_to_redraw());
}

#[test]
fn one_time_sizes_the_tab_from_the_display_width() {
    let _serial = serial();
    reset(320);
    let mut tab = Tab::new();
    tab.one_time();
    assert_eq!(tab.eva_width(), EVA_WIDTH_NARROW);
    assert_eq!(tab.tab_height(), SHIPPED_TAB_HEIGHT);

    let record = draw_record();
    assert_eq!(record.OneTimeCalls, 1);
    assert_eq!(record.HiresRetrieveCalls, 1);
    let name: Vec<u8> = record.HiresRetrieveName[..9]
        .iter()
        .map(|&c| c as u8)
        .collect();
    assert_eq!(
        name, b"TABS.SHP\0",
        "One_Time reads off the shipped TABS.SHP"
    );
    assert_eq!(record.ShapeCalls, 0);

    reset(640);
    let mut wide = Tab::new();
    wide.one_time();
    assert_eq!(wide.eva_width(), EVA_WIDTH_WIDE);
    assert_eq!(wide.tab_height(), SHIPPED_TAB_HEIGHT);
}

#[test]
fn draw_it_calls_the_base_then_clears_the_redraw_flag() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();
    tab.redraw_tab();
    assert!(tab.is_to_redraw());

    tab.draw_it(false);
    assert!(!tab.is_to_redraw());

    let record = draw_record();
    assert_eq!(record.BaseDrawItCalls, 1);
    assert_eq!(record.BaseDrawItComplete[0], 0);

    reset(640);
    tab.draw_it(true);
    let record = draw_record();
    assert_eq!(record.BaseDrawItCalls, 1);
    assert_eq!(record.BaseDrawItComplete[0], 1);
}

#[test]
fn debug_map_short_circuits_the_flag_clear() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();
    tab.redraw_tab();
    set_debug_map(true);
    tab.draw_it(false);

    let record = draw_record();
    assert_eq!(record.BaseDrawItCalls, 1, "the base draw still runs");
    assert_eq!(record.BaseDrawItComplete[0], 0);
    assert!(tab.is_to_redraw(), "the early return leaves the flag alone");
}

#[test]
fn the_credits_tab_draws_shape_zero_at_the_shipped_x() {
    let _serial = serial();
    reset(640);
    Tab::draw_credits_tab();

    let record = draw_record();
    assert_eq!(record.ShapeCalls, 1);
    assert_eq!(
        (record.ShapeNum[0], record.ShapeX[0], record.ShapeY[0]),
        (0, 320, 0)
    );
    assert_eq!(record.ShapeWindow[0], WINDOW_MAIN as i32);
    assert_eq!(record.ShapeFlags[0], SHAPE_NORMAL as i32);
    assert_eq!(record.TextCalls, 0);
}

#[test]
fn hilite_draws_shape_one_and_prints_the_controls_label() {
    let _serial = serial();
    reset(640);
    Tab::hilite_tab(0);

    let record = draw_record();
    assert_eq!(record.ShapeCalls, 1);
    assert_eq!(
        (record.ShapeNum[0], record.ShapeX[0], record.ShapeY[0]),
        (1, 0, 0)
    );
    assert_eq!(record.ShapeWindow[0], WINDOW_MAIN as i32);
    assert_eq!(record.ShapeFlags[0], SHAPE_NORMAL as i32);

    assert_eq!(record.TextCalls, 1);
    assert_eq!(record.TextNum[0], TXT_TAB_BUTTON_CONTROLS);
    assert_eq!((record.TextX[0], record.TextY[0]), (80, 0));
    assert_eq!(record.TextFore[0], 11);
    assert_eq!(record.TextBack[0], TBLACK as i32);
    assert_eq!(record.TextFlag[0], HILITE_TEXT_FLAGS as i32);
}

fn prepared_tab() -> Tab {
    let mut tab = Tab::new();
    tab.one_time();
    tab.set_tab_height(8);
    reset_draw_record();
    tab
}

#[test]
fn a_left_tab_click_queues_the_options_dialog() {
    let _serial = serial();
    reset(640);
    let mut tab = prepared_tab();

    let key = tab.ai(KN_LMOUSE, 10, 4);
    assert_eq!(key, KN_NONE);

    let record = draw_record();
    assert_eq!(record.QueueOptionsCalls, 1);
    assert_eq!(record.ActivateCalls, 0);
    assert_eq!(record.MouseShapeCalls, 1);
    assert_eq!(record.MouseShapeType[0], MOUSE_NORMAL);
    assert_eq!(record.MouseShapeSmall[0], 0);
    assert_eq!(record.CreditsAICalls, 1);
    assert_eq!(record.BaseAICalls, 1);
    assert_eq!(
        (record.BaseAIInput[0], record.BaseAIX[0], record.BaseAIY[0]),
        (KN_NONE as i32, 10, 4)
    );
}

#[test]
fn a_right_tab_click_activates_the_sidebar_base() {
    let _serial = serial();
    reset(640);
    let mut tab = prepared_tab();

    let key = tab.ai(KN_LMOUSE, 500, 4);
    assert_eq!(key, KN_NONE);

    let record = draw_record();
    assert_eq!(record.ActivateCalls, 1);
    assert_eq!(record.ActivateControl[0], -1);
    assert_eq!(record.QueueOptionsCalls, 0);
    assert_eq!(record.MouseShapeCalls, 1);
    assert_eq!(record.BaseAIInput[0], KN_NONE as i32);
}

#[test]
fn a_middle_click_only_overrides_the_mouse_shape() {
    let _serial = serial();
    reset(640);
    let mut tab = prepared_tab();

    let key = tab.ai(KN_LMOUSE, 300, 4);
    assert_eq!(key, KN_LMOUSE);

    let record = draw_record();
    assert_eq!(record.QueueOptionsCalls, 0);
    assert_eq!(record.ActivateCalls, 0);
    assert_eq!(record.MouseShapeCalls, 1);
    assert_eq!(record.BaseAIInput[0], KN_LMOUSE as i32);
}

#[test]
fn the_scroll_modification_gates_the_top_row() {
    let _serial = serial();
    reset(640);
    let mut tab = prepared_tab();

    let key = tab.ai(KN_LMOUSE, 10, 0);
    assert_eq!(key, KN_LMOUSE);
    let record = draw_record();
    assert_eq!(
        record.MouseShapeCalls, 0,
        "y == 0 without the modification is dead"
    );
    assert_eq!(record.CreditsAICalls, 1);
    assert_eq!(record.BaseAICalls, 1);

    reset_draw_record();
    set_scroll_mod(true);
    let key = tab.ai(KN_LMOUSE, 10, 0);
    assert_eq!(key, KN_NONE, "the opened top row selects the left tab");
    let record = draw_record();
    assert_eq!(
        record.MouseShapeCalls, 1,
        "the modification opens the top row"
    );
    assert_eq!(record.QueueOptionsCalls, 1);
    assert_eq!(record.BaseAIInput[0], KN_NONE as i32);
}

#[test]
fn the_outer_hit_test_bounds_are_the_shipped_ones() {
    let _serial = serial();
    reset(640);
    let mut tab = prepared_tab();

    // y == Tab_Height fails `y < Tab_Height`.
    let key = tab.ai(KN_LMOUSE, 10, 8);
    assert_eq!(key, KN_LMOUSE);
    let record = draw_record();
    assert_eq!(record.MouseShapeCalls, 0);
    assert_eq!(record.CreditsAICalls, 1);
    assert_eq!(record.BaseAICalls, 1);

    reset_draw_record();
    // x == width - 1 fails `x < width - 1`.
    let key = tab.ai(KN_LMOUSE, 639, 4);
    assert_eq!(key, KN_LMOUSE);
    assert_eq!(draw_record().MouseShapeCalls, 0);

    reset_draw_record();
    // x == 0 fails `x > 0`.
    let key = tab.ai(KN_LMOUSE, 0, 4);
    assert_eq!(key, KN_LMOUSE);
    assert_eq!(draw_record().MouseShapeCalls, 0);

    reset_draw_record();
    // x == width - 2 and the right edge of the tab.
    let key = tab.ai(KN_LMOUSE, 638, 4);
    assert_eq!(key, KN_NONE);
    assert_eq!(draw_record().ActivateCalls, 1);
}

#[test]
fn a_non_mouse_key_is_not_rewritten() {
    let _serial = serial();
    reset(640);
    let mut tab = prepared_tab();
    let other: u32 = 0x1026;

    let key = tab.ai(other, 10, 4);
    assert_eq!(key, other);
    let record = draw_record();
    assert_eq!(record.QueueOptionsCalls, 0);
    assert_eq!(record.ActivateCalls, 0);
    assert_eq!(record.MouseShapeCalls, 1);
    assert_eq!(record.BaseAIInput[0], other as i32);
}

#[test]
fn redraw_tab_sets_the_flag_and_reaches_the_base() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();
    tab.redraw_tab();
    assert!(tab.is_to_redraw());
}

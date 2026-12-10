// read off the shipped function, not guessed
//
// `REDALERT/TAB.CPP:60-65,88-141,144-163,166-191,214-255,273-287,305-318` and
// `TAB.H:41-73`, with the base members read off `SIDEBAR.H:109,121,135,139`
// and the closure off `DEFINES.H:221-222,2592,2862,2871,2875,3016,3123-3124`,
// `WIN32LIB/KEYBOARD.H:42,119,518,587`, `WIN32LIB/SHAPE.H:65`,
// `WIN32LIB/wwstd.h:321-322`, `CONQUER.H:157-158` and `RULES.CPP:204`. The
// recorders stand in for the screen, the mix file and the countdown clock.

use cnc_tab::{
    draw_record, metal_scheme_color, reset_draw_record, set_debug_map, set_map_flasher_timer,
    set_map_money_flash_timer, set_mission_timer, set_timer_warning, set_width, Tab,
    CREDITS_SHAPE_X, EVA_WIDTH, HILITE_TEXT_FLAGS, KN_LMOUSE, KN_NONE, MOUSE_NORMAL, RESFACTOR,
    SHAPE_NORMAL, SHIPPED_TIMER_WARNING, TAB_HEIGHT, TBLACK, TICKS_PER_MINUTE,
    TXT_TAB_BUTTON_CONTROLS, TXT_TAB_SIDEBAR, WINDOW_MAIN,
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
    set_mission_timer(0, false);
    set_map_money_flash_timer(0);
    set_map_flasher_timer(0);
    set_timer_warning(SHIPPED_TIMER_WARNING);
    reset_draw_record();
}

fn name_of(slot: &[std::ffi::c_char; 32], len: usize) -> Vec<u8> {
    slot[..len].iter().map(|&c| c as u8).collect()
}

#[test]
fn the_shipped_constants_are_the_read_values() {
    let _serial = serial();
    assert_eq!(KN_NONE, 0);
    assert_eq!(KN_LMOUSE, 0x1001, "KA_LMOUSE is VK_LBUTTON | WWKEY_VK_BIT");
    assert_eq!(MOUSE_NORMAL, 0);
    assert_eq!(WINDOW_MAIN, 0);
    assert_eq!(SHAPE_NORMAL, 0x0000);
    assert_eq!(TBLACK, 0);
    assert_eq!(TXT_TAB_BUTTON_CONTROLS, 142);
    assert_eq!(TXT_TAB_SIDEBAR, 141);
    assert_eq!(HILITE_TEXT_FLAGS, 0x4108);
    assert_eq!(RESFACTOR, 2);
    assert_eq!(EVA_WIDTH, 80);
    assert_eq!(TAB_HEIGHT, 8);
    assert_eq!(CREDITS_SHAPE_X, 480);
    assert_eq!(TICKS_PER_MINUTE, 900);
    assert_eq!(SHIPPED_TIMER_WARNING, 2);
}

#[test]
fn the_constructor_only_clears_the_state_it_reads() {
    let _serial = serial();
    reset(640);
    let tab = Tab::new();
    assert!(!tab.is_to_redraw());
    assert_eq!(tab.money_flash_timer(), 0);
    assert_eq!(tab.flasher_timer(), 0);
}

#[test]
fn one_time_calls_the_base_and_reads_tabs_shp() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();
    tab.one_time();

    let record = draw_record();
    assert_eq!(record.OneTimeCalls, 1, "SidebarClass::One_Time runs once");
    assert_eq!(record.RawFileCalls, 1, "the tabs.shp local is constructed");
    assert_eq!(name_of(&record.RawFileName, 9), b"tabs.shp\0".to_vec());
    assert_eq!(record.RetrieveCalls, 1, "TABS.SHP is retrieved once");
    assert_eq!(name_of(&record.RetrieveName, 9), b"TABS.SHP\0".to_vec());
    assert_eq!(record.ShapeCalls, 0, "One_Time draws no shape");
}

#[test]
fn draw_it_calls_the_base_then_clears_the_redraw_flag() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();
    tab.redraw_tab();
    assert!(tab.is_to_redraw());
    assert_eq!(draw_record().FlagToRedrawCalls, 1);

    reset_draw_record();
    tab.draw_it(false);
    assert!(!tab.is_to_redraw());
    let record = draw_record();
    assert_eq!(record.BaseDrawItCalls, 1);
    assert_eq!(record.BaseDrawItComplete[0], 0);

    reset_draw_record();
    tab.draw_it(true);
    let record = draw_record();
    assert_eq!(record.BaseDrawItCalls, 1);
    assert_eq!(record.BaseDrawItComplete[0], 1);

    reset_draw_record();
    tab.redraw_tab();
    tab.draw_it(false);
    let record = draw_record();
    assert_eq!(record.FlagToRedrawCalls, 1);
    assert_eq!(record.FlagToRedrawComplete[0], 0);
}

#[test]
fn debug_map_short_circuits_the_flag_clear() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();
    tab.redraw_tab();
    set_debug_map(true);
    reset_draw_record();
    tab.draw_it(false);

    let record = draw_record();
    assert_eq!(record.BaseDrawItCalls, 1, "the base draw still runs");
    assert_eq!(record.BaseDrawItComplete[0], 0);
    assert!(tab.is_to_redraw(), "the early return leaves the flag alone");
}

#[test]
fn the_credits_tab_draws_the_flash_shape_at_480() {
    let _serial = serial();
    reset(640);
    set_map_money_flash_timer(0);
    Tab::draw_credits_tab();

    let record = draw_record();
    assert_eq!(record.ShapeCalls, 1, "a stopped mission timer draws once");
    assert_eq!(
        record.ShapeNum[0], 6,
        "MoneyFlashTimer <= 1 selects shape 6"
    );
    assert_eq!((record.ShapeX[0], record.ShapeY[0]), (480, 0));
    assert_eq!(record.ShapeWindow[0], WINDOW_MAIN as i32);
    assert_eq!(record.ShapeFlags[0], SHAPE_NORMAL as i32);
    assert_eq!(record.TextCalls, 0);

    reset_draw_record();
    set_map_money_flash_timer(2);
    Tab::draw_credits_tab();
    let record = draw_record();
    assert_eq!(record.ShapeCalls, 1);
    assert_eq!(record.ShapeNum[0], 8, "MoneyFlashTimer > 1 selects shape 8");
    assert_eq!(record.ShapeX[0], 480);
}

#[test]
fn the_warning_shape_is_selected_by_the_mission_timer() {
    let _serial = serial();
    reset(640);
    set_mission_timer(100, true);
    set_timer_warning(2);
    set_map_flasher_timer(0);
    Tab::draw_credits_tab();

    let record = draw_record();
    assert_eq!(
        record.ShapeCalls, 2,
        "an active timer draws the warning too"
    );
    assert_eq!(record.ShapeNum[0], 6);
    assert_eq!(record.ShapeNum[1], 4, "100 < 900*2 flashes the warning");
    assert_eq!((record.ShapeX[1], record.ShapeY[1]), (320, 0));

    reset_draw_record();
    set_mission_timer(2000, true);
    set_map_flasher_timer(0);
    Tab::draw_credits_tab();
    let record = draw_record();
    assert_eq!(record.ShapeCalls, 2);
    assert_eq!(record.ShapeNum[1], 2, "2000 < 900*2 is false, so shape 2");

    reset_draw_record();
    set_mission_timer(2000, true);
    set_map_flasher_timer(1);
    Tab::draw_credits_tab();
    let record = draw_record();
    assert_eq!(record.ShapeNum[1], 4, "Map.FlasherTimer > 0 also flashes");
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
    assert_eq!(record.TextForeColor[0], 134, "MetalScheme.Color is 128+6");
    assert_eq!(record.TextBack[0], TBLACK as i32);
    assert_eq!(record.TextFlag[0], HILITE_TEXT_FLAGS as i32);
    assert_eq!(metal_scheme_color(), 128, "the shipped restore write");
}

#[test]
fn hilite_moves_the_selected_tab_but_keeps_the_controls_label() {
    let _serial = serial();
    reset(640);
    Tab::hilite_tab(1);

    let record = draw_record();
    assert_eq!(record.ShapeCalls, 1);
    assert_eq!((record.ShapeNum[0], record.ShapeX[0]), (1, 480));
    assert_eq!(record.TextCalls, 1);
    assert_eq!(
        record.TextNum[0], TXT_TAB_BUTTON_CONTROLS,
        "the WIN32 branch always prints TXT_TAB_BUTTON_CONTROLS"
    );
    assert_eq!(record.TextX[0], 80);
    assert_eq!(record.TextForeColor[0], 134);
    assert_eq!(record.TextFlag[0], HILITE_TEXT_FLAGS as i32);
}

#[test]
fn a_left_tab_click_queues_the_options_dialog() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();
    tab.one_time();
    reset_draw_record();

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
fn the_shipped_win32_ai_never_reaches_the_right_tab() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();
    let key = tab.ai(KN_LMOUSE, 500, 4);
    assert_eq!(key, KN_LMOUSE, "the right tab is #ifndef WIN32");
    let record = draw_record();
    assert_eq!(record.ActivateCalls, 0);
    assert_eq!(record.QueueOptionsCalls, 0);
    assert_eq!(record.MouseShapeCalls, 1);
    assert_eq!(record.BaseAIInput[0], KN_LMOUSE as i32);
}

#[test]
fn a_middle_click_only_overrides_the_mouse_shape() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();
    let key = tab.ai(KN_LMOUSE, 300, 4);
    assert_eq!(key, KN_LMOUSE);
    let record = draw_record();
    assert_eq!(record.QueueOptionsCalls, 0);
    assert_eq!(record.ActivateCalls, 0);
    assert_eq!(record.MouseShapeCalls, 1);
    assert_eq!(record.BaseAIInput[0], KN_LMOUSE as i32);
}

#[test]
fn the_outer_hit_test_bounds_are_the_shipped_ones() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();

    // y == TAB_HEIGHT * RESFACTOR fails `y < 16`.
    let key = tab.ai(KN_LMOUSE, 10, 16);
    assert_eq!(key, KN_LMOUSE);
    let record = draw_record();
    assert_eq!(record.MouseShapeCalls, 0);
    assert_eq!(record.CreditsAICalls, 1);
    assert_eq!(record.BaseAICalls, 1);

    reset_draw_record();
    // y == 0 is inside the strip but dead without a scroll modification.
    let key = tab.ai(KN_LMOUSE, 10, 0);
    assert_eq!(key, KN_LMOUSE);
    assert_eq!(draw_record().MouseShapeCalls, 0);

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
    // x == width - 2 is inside the outer gate; the left region is x < 160.
    let key = tab.ai(KN_LMOUSE, 638, 4);
    assert_eq!(key, KN_LMOUSE);
    assert_eq!(draw_record().MouseShapeCalls, 1, "inside the gate");
}

#[test]
fn the_narrow_display_still_uses_the_shipped_scale() {
    let _serial = serial();
    reset(320);
    let mut tab = Tab::new();
    let key = tab.ai(KN_LMOUSE, 100, 8);
    assert_eq!(key, KN_NONE, "100 < EVA_WIDTH * RESFACTOR");
    let record = draw_record();
    assert_eq!(record.QueueOptionsCalls, 1);
    assert_eq!(record.MouseShapeCalls, 1);
    assert_eq!(record.BaseAIInput[0], 0);
}

#[test]
fn a_non_mouse_key_is_not_rewritten() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();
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
fn the_money_flash_countdown_flags_the_redraw() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();
    tab.set_money_flash_timer(1);
    tab.ai(KN_LMOUSE, 500, 4);
    let record = draw_record();
    assert!(tab.is_to_redraw());
    assert_eq!(record.FlagToRedrawCalls, 1);
    assert_eq!(record.FlagToRedrawComplete[0], 0);
}

#[test]
fn flash_money_starts_the_seven_tick_countdown() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();
    tab.flash_money();
    assert!(tab.is_to_redraw());
    assert_eq!(tab.money_flash_timer(), 7);
    let record = draw_record();
    assert_eq!(record.FlagToRedrawCalls, 1);
    assert_eq!(record.FlagToRedrawComplete[0], 0);
}

#[test]
fn set_active_reaches_both_shipped_arms() {
    let _serial = serial();
    reset(640);
    let mut tab = Tab::new();
    tab.set_active(0);
    let record = draw_record();
    assert_eq!(record.QueueOptionsCalls, 1);
    assert_eq!(record.ActivateCalls, 0);

    reset_draw_record();
    tab.set_active(1);
    let record = draw_record();
    assert_eq!(record.ActivateCalls, 1);
    assert_eq!(record.ActivateControl[0], -1);
    assert_eq!(record.QueueOptionsCalls, 0);

    reset_draw_record();
    tab.set_active(2);
    let record = draw_record();
    assert_eq!(record.ActivateCalls, 0);
    assert_eq!(record.QueueOptionsCalls, 0);
}

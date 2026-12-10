// read off the shipped function, not guessed
//
// `TIBERIANDAWN/POWER.CPP` and `POWER.H`, with the closure arithmetic read
// off `GADGET.CPP`, `HOUSE.CPP`, `CONQUER.CPP`, `RADAR.H`, `DEFINES.H` and
// `CONQUER.H`. Every pinned value below is shipped: the null-state
// constructor's fields (`POWER.CPP:60-72`), `Init_Clear` (`:82-96`), the
// `One_Time` geometry (`:104-125`), the `Draw_It` gate, clip windows and
// shape frames (`:133-247`), the `AI` bounce animation (`:264-335`), the
// `Refresh_Cells` intercept (`:356-364`) and `Power_Height`'s
// diminishing-steps curve (`:373-403`).

use cnc_power_td::{
    cnc_power_td_ai, cnc_power_td_draw_it, cnc_power_td_init_clear, cnc_power_td_one_time,
    cnc_power_td_power_height, cnc_power_td_record, cnc_power_td_record_reset,
    cnc_power_td_refresh_cells, cnc_power_td_set_house, cnc_power_td_set_lock,
    cnc_power_td_set_map, cnc_power_td_set_screen, cnc_power_td_set_sidebar,
    cnc_power_td_window_get,
};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn record() -> &'static cnc_power_td::CNC_Power_Record {
    unsafe { &*cnc_power_td_record() }
}

fn power() -> &'static cnc_power_td::PowerClass {
    unsafe { &*std::ptr::addr_of!(cnc_power_td::POWER) }
}

/// Reset + seed the closure state. The caller holds the serial guard.
fn reset(screen: (i32, i32), sidebar: i32, house: (i32, i32), lock: i32) {
    unsafe {
        cnc_power_td_record_reset();
        cnc_power_td_set_screen(screen.0, screen.1);
        cnc_power_td_set_sidebar(sidebar);
        cnc_power_td_set_house(house.0, house.1);
        cnc_power_td_set_lock(lock);
    }
}

/// The factor-1 bar geometry: 320x200, map 24/20/96 (PowX 296, PowY 129,
/// PowWidth 8, PowHeight 71).
fn bar_320() -> (i32, i32, i32, i32) {
    unsafe { cnc_power_td_set_map(24, 20, 96) };
    (296, 129, 8, 71)
}

const REFRESH_SIDEBAR: i16 = 32766; // DEFINES.H:280

// ---------------------------------------------------------------------
// The null-state constructor (`POWER.CPP:60-72`).
// ---------------------------------------------------------------------

#[test]
fn constructor_clears_to_the_null_state() {
    let _g = serial();
    unsafe {
        cnc_power_td_record_reset();
    }
    let state = power().state();
    assert_eq!(state[0], 0); // IsToRedraw = false
    assert_eq!(state[1], -1); // RecordedDrain = -1
    assert_eq!(state[2], -1); // RecordedPower = -1
    assert_eq!(state[3], 0); // DesiredDrainHeight
    assert_eq!(state[4], 0); // DesiredPowerHeight
    assert_eq!(state[5], 0); // DrainHeight
    assert_eq!(state[6], 0); // PowerHeight
    assert_eq!(state[7], 0); // DrainBounce
    assert_eq!(state[8], 0); // PowerBounce
    assert_eq!(state[9], 0); // DrainDir
    assert_eq!(state[10], 0); // PowerDir
}

// ---------------------------------------------------------------------
// `Init_Clear` (`POWER.CPP:82-96`) resets and calls the base.
// ---------------------------------------------------------------------

#[test]
fn init_clear_resets_and_records_the_base() {
    let _g = serial();
    reset((320, 200), 1, (100, 50), 1);
    unsafe {
        cnc_power_td_init_clear();
    }
    let r = record();
    assert_eq!(r.BaseCalls, 1);
    assert_eq!(r.BaseKind[0], 2); // RadarClass::Init_Clear
    let state = power().state();
    assert_eq!(state[1], -1); // RecordedDrain
    assert_eq!(state[8], 0); // PowerBounce
}

// ---------------------------------------------------------------------
// `One_Time`'s geometry (`POWER.CPP:104-125`) at both factors.
// ---------------------------------------------------------------------

#[test]
fn one_time_factor1_geometry() {
    let _g = serial();
    reset((320, 200), 1, (0, 0), 1);
    bar_320();
    unsafe {
        cnc_power_td_one_time();
    }
    // factor = 0 (320 wide): PowX = 320-24, PowY = 20+96+13,
    // PowWidth = 8, PowHeight = 200-PowY, PowLineSpace = 5,
    // PowLineWidth = 4.
    let g = power().geometry();
    assert_eq!(g[0], 320 - 24); // PowX
    assert_eq!(g[1], 20 + 96 + (13 << 0)); // PowY
    assert_eq!(g[2], 8 << 0); // PowWidth
    assert_eq!(g[3], 200 - (20 + 96 + 13)); // PowHeight
    assert_eq!(g[4], 5 << 0); // PowLineSpace
    assert_eq!(g[5], (8 << 0) - 4); // PowLineWidth
                                    // The shape lookups: POWER.SHP (factor 0) through the mix file and
                                    // PWRBAR.SHP through the hires layer.
    let r = record();
    assert_eq!(r.RetrieveCalls, 2);
    assert_eq!(r.RetrieveWhich[0], 0); // mix
    assert_eq!(r.RetrieveName[0], 0); // POWER.SHP
    assert_eq!(r.RetrieveWhich[1], 1); // hires
                                       // The base One_Time recorded first.
    assert_eq!(r.BaseKind[0], 1);
}

#[test]
fn one_time_factor2_uses_hpower() {
    let _g = serial();
    reset((640, 400), 1, (0, 0), 1);
    unsafe {
        cnc_power_td_set_map(48, 40, 192);
        cnc_power_td_one_time();
    }
    // factor = 1 (640 wide).
    let g = power().geometry();
    assert_eq!(g[0], 640 - 48); // PowX
    assert_eq!(g[1], 40 + 192 + (13 << 1)); // PowY
    assert_eq!(g[2], 8 << 1); // PowWidth
    assert_eq!(g[4], 5 << 1); // PowLineSpace
    let r = record();
    assert_eq!(r.RetrieveName[0], 1); // HPOWER.SHP at factor 1
}

// ---------------------------------------------------------------------
// `Draw_It` (`POWER.CPP:133-247`).
// ---------------------------------------------------------------------

#[test]
fn draw_it_skips_without_the_flag_or_complete() {
    let _g = serial();
    reset((320, 200), 1, (0, 0), 1);
    bar_320();
    unsafe {
        cnc_power_td_one_time();
        cnc_power_td_record_reset();
        cnc_power_td_one_time();
        cnc_power_td_draw_it(0);
    }
    // The shipped gate: `if (complete || IsToRedraw)`. After One_Time the
    // flag is clear and complete is false, so only the base call happens.
    let r = record();
    assert_eq!(r.LockCalls, 0);
    assert_eq!(r.DrawCalls, 0);
    assert_eq!(r.BaseCalls, 2); // One_Time's base + Draw_It's base
    assert_eq!(r.BaseKind[1], 3); // RadarClass::Draw_It
    assert_eq!(r.BaseA[1], 0); // complete = false
}

#[test]
fn draw_it_complete_pins_shapes_windows_and_marker() {
    let _g = serial();
    reset((320, 200), 1, (100, 200), 1);
    bar_320();
    unsafe {
        cnc_power_td_one_time();
        cnc_power_td_draw_it(1);
    }
    let r = record();
    // One lock, one unlock, then the base Draw_It.
    assert_eq!(r.LockCalls, 1);
    assert_eq!(r.LockResult[0], 1);
    assert_eq!(r.UnlockCalls, 1);
    assert_eq!(r.BaseCalls, 2);
    assert_eq!(r.BaseKind[1], 3);
    assert_eq!(r.BaseA[1], 1);
    // Three draws: bar frames 0 and 1 (window-relative), then the drain
    // marker frame 0 in WINDOW_MAIN with SHAPE_NORMAL. The filled section
    // is skipped because the animated `PowerHeight` is still 0 (the
    // `if (power_height)` gate).
    assert_eq!(r.DrawCalls, 3);
    assert_eq!(r.DrawWhich[0], 2); // the hires bar
    assert_eq!(r.DrawShapeNum[0], 0);
    assert_eq!(r.DrawX[0], 296); // PowX
    assert_eq!(r.DrawY[0], 129); // PowY
    assert_eq!(r.DrawWindow[0], 6); // WINDOW_CUSTOM
    assert_eq!(r.DrawFlags[0], 0x10); // SHAPE_WIN_REL
    assert_eq!(r.DrawShapeNum[1], 1);
    assert_eq!(r.DrawY[1], 229); // PowY + 100
    assert_eq!(r.DrawWhich[2], 1); // the mix power shape
    assert_eq!(r.DrawShapeNum[2], 0);
    assert_eq!(r.DrawY[2], 200); // bottom - drain_height + 1 = 199 - 0 + 1
    assert_eq!(r.DrawWindow[2], 0); // WINDOW_MAIN
    assert_eq!(r.DrawFlags[2], 0); // SHAPE_NORMAL
                                   // The clip windows: first `[0, 0, 320, bottom-power_height = 199]`,
                                   // then the filled-region `[.., 199, 320, 1]` (`WINDOW_CUSTOM` row 6).
    let win = unsafe { std::slice::from_raw_parts(cnc_power_td_window_get(), 64) };
    assert_eq!(&win[48..56], &[0, 199, 320, 1, 0, 0, 0, 0]);
    // PowHeight 71: bottom = 129 + 71 - 1 = 199.
    assert_eq!(power().geometry()[3], 71);
}

#[test]
fn draw_it_without_sidebar_draws_nothing_inside() {
    let _g = serial();
    reset((320, 200), 0, (100, 200), 1);
    bar_320();
    unsafe {
        cnc_power_td_one_time();
        cnc_power_td_draw_it(1);
    }
    // `if (Map.IsSidebarActive)` gates the drawing; the lock and unlock
    // still run, and both base calls record.
    let r = record();
    assert_eq!(r.LockCalls, 1);
    assert_eq!(r.UnlockCalls, 1);
    assert_eq!(r.DrawCalls, 0);
    assert_eq!(r.BaseCalls, 2);
}

#[test]
fn draw_it_color_rule_zero_when_power_covers_drain() {
    let _g = serial();
    reset((320, 200), 1, (200, 100), 1);
    bar_320();
    unsafe {
        cnc_power_td_one_time();
        // One AI seeds the animation; the filled section then draws because
        // the animated height is non-zero (`POWER.CPP:186`).
        cnc_power_td_ai(0, 0, 0);
        cnc_power_td_draw_it(1);
    }
    let r = record();
    // Power 200 covers Drain 100: `Drain > Power` is false and
    // `Drain > Power*2` is false, so color 0 -> frames 2 and 3.
    assert_eq!(r.DrawCalls, 5);
    assert_eq!(r.DrawShapeNum[2], 2 + 0);
    assert_eq!(r.DrawShapeNum[3], 3 + 0);
}

#[test]
fn draw_it_color_rule_two_when_drain_exceeds_power() {
    let _g = serial();
    reset((320, 200), 1, (100, 200), 1);
    bar_320();
    unsafe {
        cnc_power_td_one_time();
        cnc_power_td_ai(0, 0, 0);
        cnc_power_td_draw_it(1);
    }
    let r = record();
    // Drain 200 > Power 100 -> color 2; 200 > 2*100? No, so never 4.
    assert_eq!(r.DrawCalls, 5);
    assert_eq!(r.DrawShapeNum[2], 2 + 2);
    assert_eq!(r.DrawShapeNum[3], 3 + 2);
}

// ---------------------------------------------------------------------
// `AI` (`POWER.CPP:264-335`): the bounce animation.
// ---------------------------------------------------------------------

#[test]
fn ai_seeds_the_bounce_toward_the_desired_heights() {
    let _g = serial();
    reset((320, 200), 1, (100, 200), 1);
    bar_320();
    unsafe {
        cnc_power_td_one_time();
        // Power 100 -> desired 11 (see the curve test); Drain 200 -> 20;
        // both bounces seed at 12 with direction +1, and the first pass
        // moves each height one step (they are not at the desired heights,
        // so the decrement branch does not fire).
        cnc_power_td_ai(0, 0, 0);
    }
    let state = power().state();
    assert_eq!(state[4], 11); // DesiredPowerHeight
    assert_eq!(state[3], 20); // DesiredDrainHeight
    assert_eq!(state[2], 100); // RecordedPower
    assert_eq!(state[1], 200); // RecordedDrain
    assert_eq!(state[8], 12); // PowerBounce
    assert_eq!(state[7], 12); // DrainBounce
    assert_eq!(state[10], 1); // PowerDir
    assert_eq!(state[9], 1); // DrainDir
    assert_eq!(state[6], 1); // PowerHeight advanced
    assert_eq!(state[5], 1); // DrainHeight advanced
    let r = record();
    // The moved heights flag one redraw (`POWER.CPP:329-332`) and the base
    // AI records.
    assert_eq!(r.RedrawCalls, 1);
    assert_eq!(r.RedrawComplete[0], 0); // Flag_To_Redraw(false)
    assert_eq!(r.BaseCalls, 2); // One_Time's base + AI's base
    assert_eq!(r.BaseKind[1], 4); // RadarClass::AI
}

#[test]
fn ai_walks_to_the_desired_heights_then_decrements_the_bounce() {
    let _g = serial();
    reset((320, 200), 1, (100, 200), 1);
    bar_320();
    unsafe {
        cnc_power_td_one_time();
        // 21 passes: the decrement branch only fires on a pass that STARTS at
        // the desired height, so PowerHeight (reached at pass 11) decrements
        // 10 times (12 -> 2) and DrainHeight (reached at pass 20) once
        // (12 -> 11).
        for _ in 0..21 {
            cnc_power_td_ai(0, 0, 0);
        }
    }
    let state = power().state();
    assert_eq!(state[6], 11); // PowerHeight converged
    assert_eq!(state[5], 20); // DrainHeight converged
    assert_eq!(state[8], 2); // PowerBounce: 10 decrements after pass 11
    assert_eq!(state[7], 11); // DrainBounce: 1 decrement after pass 20
}

#[test]
fn ai_without_sidebar_records_only_the_base() {
    let _g = serial();
    reset((320, 200), 0, (100, 200), 1);
    unsafe {
        cnc_power_td_ai(0, 7, 9);
    }
    let r = record();
    assert_eq!(r.BaseCalls, 1);
    assert_eq!(r.BaseKind[0], 4);
    assert_eq!(r.BaseB[0], 7);
    assert_eq!(r.BaseC[0], 9);
    assert_eq!(r.RedrawCalls, 0);
}

// ---------------------------------------------------------------------
// `Refresh_Cells` (`POWER.CPP:356-364`): the sidebar intercept.
// ---------------------------------------------------------------------

#[test]
fn refresh_cells_intercepts_the_sidebar_magic() {
    let _g = serial();
    reset((320, 200), 1, (0, 0), 1);
    unsafe {
        let list: [i16; 2] = [REFRESH_SIDEBAR, 0];
        cnc_power_td_refresh_cells(5, list.as_ptr());
    }
    let r = record();
    assert_eq!(r.RedrawCalls, 1);
    assert_eq!(r.RedrawComplete[0], 0);
    assert_eq!(r.BaseCalls, 1);
    assert_eq!(r.BaseKind[0], 5); // RadarClass::Refresh_Cells
    assert_eq!(r.BaseCell[0], 5);
    assert_eq!(power().state()[0], 1); // IsToRedraw
}

#[test]
fn refresh_cells_ignores_other_lists() {
    let _g = serial();
    reset((320, 200), 1, (0, 0), 1);
    unsafe {
        let list: [i16; 2] = [7, 0];
        cnc_power_td_refresh_cells(5, list.as_ptr());
    }
    let r = record();
    assert_eq!(r.RedrawCalls, 0);
    assert_eq!(r.BaseCalls, 1);
    assert_eq!(power().state()[0], 0); // IsToRedraw stays clear
}

// ---------------------------------------------------------------------
// `Power_Height` (`POWER.CPP:373-403`): the diminishing-steps curve.
// ---------------------------------------------------------------------

#[test]
fn power_height_curve_matches_the_shipped_steps() {
    let _g = serial();
    reset((320, 200), 1, (0, 0), 1);
    bar_320();
    unsafe {
        cnc_power_td_one_time();
    }
    // PowHeight 71; the curve steps by (PowHeight - 2 - retval) / 6 per
    // full POWER_STEP_LEVEL (100) and prorates the remainder.
    assert_eq!(power().geometry()[3], 71); // PowHeight
    let ph = |value: i32| unsafe { cnc_power_td_power_height(value) };
    assert_eq!(ph(100), 11); // (69 - 0) / 6
    assert_eq!(ph(200), 20); // 11 + (69 - 11) / 6 = 11 + 9
    assert_eq!(ph(300), 28); // 20 + (69 - 20) / 6 = 20 + 8
                             // The remainder prorates: one full step's 11 units, scaled by
                             // 50/100 = 5; a remainder alone is `(69 / 6) * 50 / 100`.
    assert_eq!(ph(50), 5);
    assert_eq!(ph(0), 0);
}

// read off the shipped function, not guessed
//
// `REDALERT/POWER.CPP` and `POWER.H`, with the closure arithmetic read off
// `GADGET.CPP`, `HOUSE.CPP`, `DISPLAY.H`, `DEFINES.H` and `CONQUER.H`. Every
// pinned value below is shipped: the initialiser-list constructor
// (`POWER.CPP:70-85`), `Init_Clear` (`:92-106`), the fixed `One_Time`
// geometry (`:135-145`), the `Draw_It` gate, flash remap, fills and shape
// draws (`:163-245`), the `AI` bounce animation (`:265-355`), the
// `Refresh_Cells` intercept (`:375-384`), `Power_Height`'s diminishing-steps
// curve (`:392-415`), the button's help text (`:434-453`) and `Flash_Power`
// (`:466-472`).

use cnc_power::{
    cnc_power_ai, cnc_power_draw_it, cnc_power_flash_power,
    cnc_power_init_clear, cnc_power_one_time, cnc_power_power_button_action,
    cnc_power_power_height, cnc_power_record, cnc_power_record_reset,
    cnc_power_refresh_cells, cnc_power_set_flash_timer, cnc_power_set_house,
    cnc_power_set_lock, cnc_power_set_sidebar,
};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn record() -> &'static cnc_power::CNC_Power_Record {
    unsafe { &*cnc_power_record() }
}

fn power() -> &'static cnc_power::PowerClass {
    unsafe { &*std::ptr::addr_of!(cnc_power::POWER) }
}

/// Reset + seed the closure state. The caller holds the serial guard.
fn reset(sidebar: i32, house: (i32, i32), lock: i32) {
    unsafe {
        cnc_power_record_reset();
        cnc_power_set_sidebar(sidebar);
        cnc_power_set_house(house.0, house.1);
        cnc_power_set_lock(lock);
    }
}

const POWER_X: i32 = 240;      // 10 * ICON_PIXEL_W, DISPLAY.H:42
const POWER_Y: i32 = 97;       // 88 + 9, POWER.H
const POWER_HEIGHT: i32 = 80;  // POWER.H
const REFRESH_SIDEBAR: i16 = 32766; // DEFINES.H:280

// ---------------------------------------------------------------------
// The initialiser-list constructor (`POWER.CPP:70-85`).
// ---------------------------------------------------------------------

#[test]
fn constructor_sets_the_shipped_null_state() {
    let _g = serial();
    unsafe { cnc_power_record_reset() };
    let s = power().state();
    assert_eq!(s[0], 0);  // IsToRedraw = false
    assert_eq!(s[1], 0);  // IsActive = false
    assert_eq!(s[2], 0);  // FlashTimer(0)
    assert_eq!(s[3], -1); // RecordedDrain
    assert_eq!(s[4], -1); // RecordedPower
    assert_eq!(s[5], 0);  // DesiredDrainHeight
    assert_eq!(s[6], 0);  // DesiredPowerHeight
    assert_eq!(s[7], 0);  // DrainHeight
    assert_eq!(s[8], 0);  // PowerHeight
    assert_eq!(s[9], 0);  // DrainBounce
    assert_eq!(s[10], 0); // PowerBounce
    assert_eq!(s[11], 0); // PowerDir
    assert_eq!(s[12], 0); // DrainDir
}

// ---------------------------------------------------------------------
// `Init_Clear` (`POWER.CPP:92-106`) resets and calls the base.
// ---------------------------------------------------------------------

#[test]
fn init_clear_resets_flash_and_records_the_base() {
    let _g = serial();
    reset(1, (100, 50), 1);
    unsafe {
        cnc_power_set_flash_timer(7);
        cnc_power_init_clear();
    }
    let r = record();
    assert_eq!(r.BaseCalls, 1);
    assert_eq!(r.BaseKind[0], 2); // RadarClass::Init_Clear
    let s = power().state();
    assert_eq!(s[2], 0); // FlashTimer = 0
    assert_eq!(s[3], -1); // RecordedDrain
    assert_eq!(s[10], 0); // PowerBounce
}

// ---------------------------------------------------------------------
// `One_Time`'s fixed geometry (`POWER.CPP:135-145`).
// ---------------------------------------------------------------------

#[test]
fn one_time_pins_the_fixed_geometry_and_shapes() {
    let _g = serial();
    reset(1, (0, 0), 1);
    unsafe { cnc_power_one_time() };
    // RESFACTOR 1: X = 240, Y = 97, Width = 8-1, Height = 80.
    let g = cnc_power::PowerClass::button_geometry();
    assert_eq!(g[0], POWER_X);
    assert_eq!(g[1], POWER_Y);
    assert_eq!(g[2], 7);
    assert_eq!(g[3], POWER_HEIGHT);
    let r = record();
    assert_eq!(r.BaseCalls, 1);
    assert_eq!(r.BaseKind[0], 1); // RadarClass::One_Time
    assert_eq!(r.RetrieveCalls, 2);
    assert_eq!(r.RetrieveWhich[0], 0);
    assert_eq!(r.RetrieveName[0], 0); // POWER.SHP
    assert_eq!(r.RetrieveName[1], 1); // POWERBAR.SHP
    let shapes = cnc_power::PowerClass::shapes();
    assert!(!shapes[0].is_null());
    assert!(!shapes[1].is_null());
    assert_ne!(shapes[0], shapes[1]);
}

// ---------------------------------------------------------------------
// `Draw_It` (`POWER.CPP:163-245`).
// ---------------------------------------------------------------------

#[test]
fn draw_it_skips_without_the_flag_or_complete() {
    let _g = serial();
    reset(1, (0, 0), 1);
    unsafe {
        cnc_power_one_time();
        cnc_power_record_reset();
        cnc_power_one_time();
        cnc_power_draw_it(0);
    }
    // `complete || IsToRedraw` is false after One_Time, so only the base
    // Draw_It records.
    let r = record();
    assert_eq!(r.LockCalls, 0);
    assert_eq!(r.DrawCalls, 0);
    assert_eq!(r.BaseCalls, 2);
    assert_eq!(r.BaseKind[1], 3); // RadarClass::Draw_It
    assert_eq!(r.BaseA[1], 0);    // complete = false
}

#[test]
fn draw_it_complete_pins_shapes_and_marker() {
    let _g = serial();
    reset(1, (0, 0), 1);
    unsafe {
        cnc_power_one_time();
        cnc_power_draw_it(1);
    }
    // One lock, one unlock, then the base Draw_It.
    let r = record();
    assert_eq!(r.LockCalls, 1);
    assert_eq!(r.LockResult[0], 1);
    assert_eq!(r.UnlockCalls, 1);
    assert_eq!(r.BaseCalls, 2);
    assert_eq!(r.BaseKind[1], 3);
    assert_eq!(r.BaseA[1], 1);
    // The bar frame 0 at 240/88 with SHAPE_WIN_REL 16, then the marker frame
    // 0 at (240+1, 176-(0+2)) with SHAPE_NORMAL. The filled section is
    // skipped because the animated PowerHeight is still 0.
    assert_eq!(r.DrawCalls, 2);
    assert_eq!(r.FillCalls, 0);
    assert_eq!(r.DrawWhich[0], 1); // POWERBAR.SHP
    assert_eq!(r.DrawShapeNum[0], 0);
    assert_eq!(r.DrawX[0], 240);
    assert_eq!(r.DrawY[0], 88);
    assert_eq!(r.DrawWindow[0], 0); // WINDOW_MAIN
    assert_eq!(r.DrawFlags[0], 0x10); // SHAPE_WIN_REL
    assert_eq!(r.DrawFading[0], 0);   // FlashTimer is 0
    assert_eq!(r.DrawWhich[1], 2); // POWER.SHP
    assert_eq!(r.DrawShapeNum[1], 0);
    assert_eq!(r.DrawX[1], 241);
    assert_eq!(r.DrawY[1], 174); // bottom 176 - (0 + 2)
    assert_eq!(r.DrawWindow[1], 0);
    assert_eq!(r.DrawFlags[1], 0);
}

#[test]
fn draw_it_flash_sets_the_remap_and_flags() {
    let _g = serial();
    reset(1, (0, 0), 1);
    unsafe {
        cnc_power_one_time();
        // `POWER.CPP:173`: `FlashTimer > 1 && ((FlashTimer % 3) & 1) != 0`
        // sets SHAPE_FADING and `Map.FadingRed`.
        cnc_power_set_flash_timer(7);
        cnc_power_draw_it(1);
    }
    let r = record();
    assert_eq!(r.DrawCalls, 2);
    assert_eq!(r.DrawFlags[0], 256 | 16);
    assert_eq!(r.DrawFading[0], 1);
    assert_eq!(r.DrawFlags[1], 256);
    assert_eq!(r.DrawFading[1], 1);
}

#[test]
fn draw_it_fills_the_output_region_with_the_shipped_colours() {
    let _g = serial();
    reset(1, (100, 200), 1);
    unsafe {
        cnc_power_one_time();
        // One AI seeds the animation; the filled section then draws because
        // the animated height is non-zero (`POWER.CPP:292`).
        cnc_power_ai(0, 0, 0);
        cnc_power_draw_it(1);
    }
    let r = record();
    // Drain 200 > Power 100 -> colors 214/211, and 200 > 2*100 is false.
    assert_eq!(r.FillCalls, 2);
    assert_eq!(r.FillX1[0], 245);
    assert_eq!(r.FillY1[0], 175); // 176 - 1
    assert_eq!(r.FillX2[0], 246);
    assert_eq!(r.FillY2[0], 176);
    assert_eq!(r.FillColor[0], 211);
    assert_eq!(r.FillX1[1], 246);
    assert_eq!(r.FillColor[1], 214);
    assert_eq!(r.DrawCalls, 2);
    assert_eq!(r.DrawY[1], 173); // 176 - (1 + 2)
}

#[test]
fn draw_it_without_sidebar_draws_nothing_inside() {
    let _g = serial();
    reset(0, (100, 200), 1);
    unsafe {
        cnc_power_one_time();
        cnc_power_draw_it(1);
    }
    // `if (Map.IsSidebarActive)` gates the drawing; the lock and unlock still
    // run, and both base calls record.
    let r = record();
    assert_eq!(r.LockCalls, 1);
    assert_eq!(r.UnlockCalls, 1);
    assert_eq!(r.FillCalls, 0);
    assert_eq!(r.DrawCalls, 0);
    assert_eq!(r.BaseCalls, 2);
}

#[test]
fn draw_it_skips_everything_when_the_lock_fails() {
    let _g = serial();
    reset(1, (0, 0), 0);
    unsafe {
        cnc_power_one_time();
        cnc_power_draw_it(1);
    }
    // `if (LogicPage->Lock())` gates the body; Unlock is not reached.
    let r = record();
    assert_eq!(r.LockCalls, 1);
    assert_eq!(r.LockResult[0], 0);
    assert_eq!(r.UnlockCalls, 0);
    assert_eq!(r.DrawCalls, 0);
    assert_eq!(r.BaseCalls, 2);
}

// ---------------------------------------------------------------------
// `AI` (`POWER.CPP:265-355`): the bounce animation.
// ---------------------------------------------------------------------

#[test]
fn ai_seeds_the_bounce_toward_the_desired_heights() {
    let _g = serial();
    reset(1, (100, 200), 1);
    unsafe {
        cnc_power_one_time();
        cnc_power_ai(0, 0, 0);
    }
    let s = power().state();
    // POWER_HEIGHT 80, FACTOR 5: 100 -> 15, 200 -> 27.
    assert_eq!(s[6], 15); // DesiredPowerHeight
    assert_eq!(s[5], 27); // DesiredDrainHeight
    assert_eq!(s[4], 100); // RecordedPower
    assert_eq!(s[3], 200); // RecordedDrain
    assert_eq!(s[10], 12); // PowerBounce
    assert_eq!(s[9], 12); // DrainBounce
    assert_eq!(s[11], 1); // PowerDir
    assert_eq!(s[12], 1); // DrainDir
    assert_eq!(s[8], 1); // PowerHeight advanced
    assert_eq!(s[7], 1); // DrainHeight advanced
    let r = record();
    assert_eq!(r.RedrawCalls, 1);
    assert_eq!(r.RedrawComplete[0], 0);
    assert_eq!(r.BaseCalls, 2);
    assert_eq!(r.BaseKind[1], 4); // RadarClass::AI
}

#[test]
fn ai_walks_to_the_desired_heights_then_decrements_the_bounce() {
    let _g = serial();
    reset(1, (100, 200), 1);
    unsafe {
        cnc_power_one_time();
        // 20 passes: PowerHeight reaches 15 at pass 15, so passes 16-20
        // decrement PowerBounce five times (12 -> 7); DrainHeight is 20 and
        // DrainBounce still 12.
        for _ in 0..20 {
            cnc_power_ai(0, 0, 0);
        }
    }
    let s = power().state();
    assert_eq!(s[8], 15); // PowerHeight converged
    assert_eq!(s[7], 20); // DrainHeight
    assert_eq!(s[10], 7); // PowerBounce: 12 - 5
    assert_eq!(s[9], 12); // DrainBounce
}

#[test]
fn ai_without_sidebar_records_only_the_base() {
    let _g = serial();
    reset(0, (100, 200), 1);
    unsafe { cnc_power_ai(0, 7, 9) };
    let r = record();
    assert_eq!(r.BaseCalls, 1);
    assert_eq!(r.BaseKind[0], 4);
    assert_eq!(r.BaseB[0], 7);
    assert_eq!(r.BaseC[0], 9);
    assert_eq!(r.RedrawCalls, 0);
}

// ---------------------------------------------------------------------
// `Refresh_Cells` (`POWER.CPP:375-384`): the sidebar intercept.
// ---------------------------------------------------------------------

#[test]
fn refresh_cells_intercepts_the_sidebar_magic() {
    let _g = serial();
    reset(1, (0, 0), 1);
    unsafe {
        let list: [i16; 2] = [REFRESH_SIDEBAR, 0];
        cnc_power_refresh_cells(5, list.as_ptr());
    }
    let r = record();
    assert_eq!(r.RedrawCalls, 1);
    assert_eq!(r.BaseCalls, 1);
    assert_eq!(r.BaseKind[0], 5); // RadarClass::Refresh_Cells
    assert_eq!(r.BaseCell[0], 5);
    assert_eq!(power().state()[0], 1); // IsToRedraw
}

#[test]
fn refresh_cells_ignores_other_lists() {
    let _g = serial();
    reset(1, (0, 0), 1);
    unsafe {
        let list: [i16; 2] = [7, 0];
        cnc_power_refresh_cells(5, list.as_ptr());
    }
    let r = record();
    assert_eq!(r.RedrawCalls, 0);
    assert_eq!(r.BaseCalls, 1);
    assert_eq!(power().state()[0], 0);
}

// ---------------------------------------------------------------------
// `Power_Height` (`POWER.CPP:392-415`): the diminishing-steps curve.
// ---------------------------------------------------------------------

#[test]
fn power_height_curve_matches_the_shipped_steps() {
    let _g = serial();
    reset(1, (0, 0), 1);
    let ph = |value: i32| unsafe { cnc_power_power_height(value) };
    // POWER_HEIGHT 80: each full 100 unit step takes (78 - r) / 5.
    assert_eq!(ph(100), 15);
    assert_eq!(ph(200), 27);
    assert_eq!(ph(300), 37);
    assert_eq!(ph(50), 7);  // (78 / 5) * 50 / 100
    assert_eq!(ph(0), 0);
    assert_eq!(ph(1000), 68);
}

// ---------------------------------------------------------------------
// `PowerButtonClass::Action` (`POWER.CPP:434-453`).
// ---------------------------------------------------------------------

#[test]
fn button_action_without_sidebar_returns_false() {
    let _g = serial();
    reset(0, (100, 200), 1);
    let ret = unsafe { cnc_power_power_button_action(1, 7) };
    assert_eq!(ret, 0);
    let r = record();
    assert_eq!(r.MouseShapeCalls, 0);
    assert_eq!(r.HelpCalls, 0);
    assert_eq!(r.ActionCalls, 0);
}

#[test]
fn button_action_shows_the_normal_help_and_passes_the_flags() {
    let _g = serial();
    reset(1, (100, 10), 1);
    let ret = unsafe { cnc_power_power_button_action(1, 7) };
    // (100 << 8) / 10 = 2560, not < 1 -> TXT_POWER_OUTPUT 682; the grey
    // scheme's Color is 0 (`GADGET.CPP:83-84`).
    assert_eq!(ret, 1);
    let r = record();
    assert_eq!(r.MouseShapeCalls, 1);
    assert_eq!(r.MouseShape[0], 0); // MOUSE_NORMAL
    assert_eq!(r.HelpCalls, 1);
    assert_eq!(r.HelpText[0], 682);
    assert_eq!(r.HelpX[0], -1);
    assert_eq!(r.HelpY[0], -1);
    assert_eq!(r.HelpColor[0], 0);
    assert_eq!(r.ActionCalls, 1);
    assert_eq!(r.ActionFlags[0], 1);
    assert_eq!(r.ActionKey[0], 7);
    assert_eq!(r.ActionRet[0], 1);
}

#[test]
fn button_action_shows_the_low_help_below_fixed_one() {
    let _g = serial();
    reset(1, (1, 512), 1);
    let ret = unsafe { cnc_power_power_button_action(1, 0) };
    // (1 << 8) / 512 = 0 < 1 and Power > 0 -> TXT_POWER_OUTPUT_LOW 683.
    assert_eq!(ret, 1);
    let r = record();
    assert_eq!(r.HelpCalls, 1);
    assert_eq!(r.HelpText[0], 683);
    assert_eq!(r.HelpColor[0], 0);
    assert_eq!(r.ActionCalls, 1);
}

// ---------------------------------------------------------------------
// `Flash_Power` (`POWER.CPP:466-472`).
// ---------------------------------------------------------------------

#[test]
fn flash_power_sets_the_duration_and_redraw() {
    let _g = serial();
    reset(1, (0, 0), 1);
    unsafe { cnc_power_flash_power() };
    let s = power().state();
    assert_eq!(s[2], 15); // TICKS_PER_SECOND
    assert_eq!(s[0], 1);  // IsToRedraw
    let r = record();
    assert_eq!(r.RedrawCalls, 1);
    assert_eq!(r.RedrawComplete[0], 0);
}

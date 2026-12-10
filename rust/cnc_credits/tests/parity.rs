// read off the shipped function, not guessed
//
// `REDALERT/CREDITS.CPP:53-255` and `CREDITS.H:40-72`, with `HouseClass`
// read off `HOUSE.CPP:1758-1762`, the mission timer off `FTIMER.H:460-637`
// (with the `Frame` regulator inlined, `JSHELL.H:342-347`), `Bound` off
// `JSHELL.H:173-178`, the samples off `DEFINES.H:3240-3241`, and the display
// constants off `DEFINES.H:2860-2874` and `WIN32LIB/WWSTD.H:318-340`. The
// display, sound and map recorders stand in for the screen and the mixer.

use cnc_credits::{
    draw_record, reset_draw_record, reset_frame_guard, set_frame, set_seen_width, set_timer,
    Credit, House, ADDER_MAX, ADDER_MIN, BLACK, BLUE, FIXED_1_2, PCOLOR_GREY, PRINT_FLAGS,
    RESFACTOR, TBLACK, TICKS_PER_SECOND, VOC_MONEY_DOWN, VOC_MONEY_UP,
};

/// The recorders and the seen width are process-global (the differential
/// needs that), so every test that draws holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn printed_text(record: &cnc_credits::DrawRecord, i: usize) -> &[u8] {
    let bytes = &record.PrintText[i];
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    &bytes[..end]
}

#[test]
fn the_shipped_constructor_is_null() {
    let _serial = serial();
    let credit = Credit::new();
    assert_eq!(credit.credits(), 0, "CREDITS.CPP:56-63");
    assert_eq!(credit.current(), 0);
    assert!(!credit.is_to_redraw());
    assert!(!credit.is_up());
    assert!(!credit.is_audible());
    assert_eq!(credit.countdown(), 0);
}

#[test]
fn the_closure_values_are_the_shipped_values() {
    let _serial = serial();
    assert_eq!(TBLACK, 0, "WWSTD.H:322, first ColorType");
    assert_eq!(BLUE, 11);
    assert_eq!(BLACK, 12);
    assert_eq!(
        VOC_MONEY_UP, 82,
        "DEFINES.H:3240, sequential from VOC_NONE=-1"
    );
    assert_eq!(VOC_MONEY_DOWN, 83, "DEFINES.H:3241");
    assert_eq!(PCOLOR_GREY, 6, "DEFINES.H:1234");
    assert_eq!(RESFACTOR, 2, "DEFINES.H:222 under the shipped WIN32");
    assert_eq!(ADDER_MIN, 1);
    assert_eq!(ADDER_MAX, 143, "71+72 from CREDITS.CPP:180");
    assert_eq!(PRINT_FLAGS, 0x2116, "NOSHADOW|6PT_GRAD|CENTER|BRIGHT_COLOR");
    assert_eq!(TICKS_PER_SECOND, 15, "DEFINES.H:3123");
    assert_eq!(FIXED_1_2, 0x8000, "fixed(1, 2)'s raw PRECISION bits");
    assert_eq!(cnc_credits::VocType_VOC_MONEY_UP as i32, VOC_MONEY_UP);
    assert_eq!(cnc_credits::VocType_VOC_MONEY_DOWN as i32, VOC_MONEY_DOWN);
}

#[test]
fn the_shipped_bound_clamps_without_ordering() {
    let _serial = serial();
    assert_eq!(cnc_credits::bound(0, 1, 143), 1, "JSHELL.H:173-178");
    assert_eq!(cnc_credits::bound(10000, 1, 143), 143);
    assert_eq!(cnc_credits::bound(77, 1, 143), 77);
}

#[test]
fn the_forced_read_snaps_and_flags_a_redraw() {
    let _serial = serial();
    reset_frame_guard();
    reset_draw_record();
    set_timer(0xFFFFFFFF, 0, false);
    set_frame(0);
    let mut credit = Credit::new();
    let mut house = House::new(1000, 0);
    credit.ai(true, Some(&mut house), false);

    assert_eq!(credit.credits(), 1000, "CREDITS.CPP:177-179");
    assert_eq!(credit.current(), 1000, "CREDITS.CPP:195-196");
    assert!(credit.is_to_redraw(), "CREDITS.CPP:203");
    assert!(!credit.is_audible(), "a forced snap is silent");
    assert!(credit.is_up() == false, "the direction is not rewritten");
    assert_eq!(credit.countdown(), 0, "a forced snap skips the delay");

    let record = draw_record();
    assert_eq!(record.MapCalls, 1, "CREDITS.CPP:205-208");
    assert_eq!(record.MapComplete[0], 0, "Flag_To_Redraw(false)");
    assert_eq!(record.SoundCalls, 0);
    assert_eq!(record.PrintCalls, 0);
}

#[test]
fn logic_only_skips_the_map_flag() {
    let _serial = serial();
    reset_frame_guard();
    reset_draw_record();
    set_timer(0xFFFFFFFF, 0, false);
    set_frame(0);
    let mut credit = Credit::new();
    let mut house = House::new(1000, 0);
    credit.ai(true, Some(&mut house), true);

    assert_eq!(credit.credits(), 1000);
    assert_eq!(credit.current(), 1000);
    assert!(credit.is_to_redraw(), "the redraw flag is still raised");
    let record = draw_record();
    assert_eq!(
        record.MapCalls, 0,
        "CREDITS.CPP:204-208 guards on logic_only"
    );
    assert_eq!(record.SoundCalls, 0);
}

#[test]
fn the_frame_guard_skips_unchanged_frames() {
    let _serial = serial();
    reset_frame_guard();
    reset_draw_record();
    set_timer(0xFFFFFFFF, 0, false);
    let mut credit = Credit::new();
    let mut house = House::new(1000, 0);
    // A fresh frame runs the read and arms `_last` (`CREDITS.CPP:169-172`).
    set_frame(42);
    credit.ai(false, Some(&mut house), false);
    assert_eq!(credit.credits(), 1000, "CREDITS.CPP:177");
    assert_eq!(credit.countdown(), 1, "CREDITS.CPP:183-191: a rising step");
    assert!(credit.is_to_redraw());

    // The same frame again: `CREDITS.CPP:168-173` returns early.
    reset_draw_record();
    credit.ai(false, Some(&mut house), false);
    assert_eq!(credit.credits(), 1000);
    assert_eq!(credit.current(), 125, "the display did not move");
    let record = draw_record();
    assert_eq!(record.MapCalls, 0, "nothing happened this frame");
}

#[test]
fn a_null_player_is_a_noop() {
    let _serial = serial();
    reset_frame_guard();
    reset_draw_record();
    set_timer(0xFFFFFFFF, 0, false);
    set_frame(42);
    let mut credit = Credit::new();
    credit.ai(false, None, false);
    assert_eq!(credit.credits(), 0, "CREDITS.CPP:175-178 returns on NULL");
    assert_eq!(draw_record().MapCalls, 0);
}

#[test]
fn the_countdown_steps_the_display_toward_the_money() {
    let _serial = serial();
    reset_frame_guard();
    reset_draw_record();
    set_timer(0xFFFFFFFF, 0, false);
    set_frame(42);
    let mut credit = Credit::new();
    credit.set_current(0);
    let mut house = House::new(0, 0);
    house.set_money(0, 1000);
    set_frame(42);
    credit.ai(false, Some(&mut house), false);
    // `CREDITS.CPP:183-201`: the first call arms the countdown AND takes the
    // first step; a rising step arms one tick, so the next call consumes it
    // and steps again.
    assert_eq!(credit.countdown(), 1, "a rising step arms one tick");
    assert_eq!(credit.current(), 125, "1000 >> 3, under the 143 clamp");
    set_frame(43);
    credit.ai(false, Some(&mut house), false);
    assert_eq!(credit.current(), 234, "125 + (875 >> 3)");
    assert_eq!(credit.countdown(), 1, "the step re-arms the tick");
}

#[test]
fn a_falling_step_uses_the_three_tick_delay_and_flags_audible() {
    let _serial = serial();
    reset_frame_guard();
    reset_draw_record();
    set_timer(0xFFFFFFFF, 0, false);
    set_frame(42);
    let mut credit = Credit::new();
    credit.set_current(1000);
    let mut house = House::new(0, 0);
    house.set_money(0, 0);
    set_frame(42);
    credit.ai(false, Some(&mut house), false);
    assert_eq!(credit.countdown(), 3, "CREDITS.CPP:189-191: a falling step");
    assert_eq!(credit.current(), 875, "1000 >> 3 steps down at once");
    assert!(credit.is_audible(), "CREDITS.CPP:198-200");
    assert!(!credit.is_up(), "the direction is down");
    set_frame(43);
    credit.ai(false, Some(&mut house), false);
    assert_eq!(credit.countdown(), 2, "CREDITS.CPP:185-186");
    assert_eq!(credit.current(), 875, "the armed delay holds");
    set_frame(44);
    credit.ai(false, Some(&mut house), false);
    assert_eq!(credit.countdown(), 1);
    assert_eq!(credit.current(), 875);
    set_frame(45);
    credit.ai(false, Some(&mut house), false);
    assert_eq!(
        credit.current(),
        766,
        "the delay expires and the step moves"
    );
}

#[test]
fn the_step_is_the_shifted_difference_clamped_to_71_plus_72() {
    let _serial = serial();
    reset_frame_guard();
    reset_draw_record();
    set_timer(0xFFFFFFFF, 0, false);
    set_frame(42);
    // 2000 apart, >> 3 = 250, clamped to 143: the first step covers 143.
    let mut credit = Credit::new();
    credit.set_current(0);
    let mut house = House::new(0, 0);
    house.set_money(0, 2000);
    set_frame(42);
    credit.ai(false, Some(&mut house), false);
    assert_eq!(credit.countdown(), 1);
    assert_eq!(credit.current(), 143, "CREDITS.CPP:180 clamps the step");

    // 4 apart, >> 3 = 0, clamped to 1: the smallest step.
    let mut credit = Credit::new();
    credit.set_current(0);
    let mut house = House::new(0, 0);
    house.set_money(0, 4);
    set_frame(43);
    credit.ai(false, Some(&mut house), false);
    assert_eq!(credit.current(), 1, "CREDITS.CPP:180 floors the step at 1");
}

#[test]
fn the_win32_build_prints_nothing_but_sounds_the_money() {
    // The shipped WIN32 build takes the `#ifdef WIN32` arm of the display
    // block (`CREDITS.CPP:113-119`): the `"%ld"` printer sits in the `#else`
    // arm, so the closure reaches only the sample and the flag clears.
    let _serial = serial();
    reset_draw_record();
    set_seen_width(640);
    set_timer(0xFFFFFFFF, 0, false);
    let mut credit = Credit::new();
    credit.set_current(777);
    credit.set_to_redraw(true);
    credit.set_audible(true);
    credit.set_up(true);
    credit.graphic_logic(false);

    let record = draw_record();
    assert_eq!(record.PrintCalls, 0, "the WIN32 arm has no print call");
    assert_eq!(record.SoundCalls, 1, "CREDITS.CPP:96-103");
    assert_eq!(record.SoundVoc[0], VOC_MONEY_UP);
    assert_eq!(record.SoundVolume[0], FIXED_1_2, "fixed(1, 2)");
    assert!(!credit.is_to_redraw(), "CREDITS.CPP:143-144");
    assert!(!credit.is_audible());
}

#[test]
fn graphic_logic_sounds_money_down_when_not_up() {
    let _serial = serial();
    reset_draw_record();
    set_seen_width(320);
    let mut credit = Credit::new();
    credit.set_to_redraw(true);
    credit.set_audible(true);
    credit.set_up(false);
    credit.graphic_logic(false);

    let record = draw_record();
    assert_eq!(record.SoundVoc[0], VOC_MONEY_DOWN, "CREDITS.CPP:99-102");
    assert_eq!(record.SoundVolume[0], FIXED_1_2);
    assert_eq!(record.PrintCalls, 0);
}

#[test]
fn a_forced_graphic_logic_redraws_without_flags() {
    let _serial = serial();
    reset_draw_record();
    set_seen_width(640);
    let mut credit = Credit::new();
    credit.graphic_logic(true);

    let record = draw_record();
    assert_eq!(record.PrintCalls, 0);
    assert!(!credit.is_to_redraw(), "forced clears both flags");
    assert!(!credit.is_audible());
    assert_eq!(record.SoundCalls, 0, "no sample without IsAudible");
}

#[test]
fn the_timer_value_is_the_inlined_countdown() {
    let _serial = serial();
    set_timer(50, 900, false);
    set_frame(400);
    assert!(cnc_credits::timer_is_active());
    assert_eq!(cnc_credits::timer_value(), 500, "FTIMER.H:556-567");

    set_frame(1000);
    assert_eq!(cnc_credits::timer_value(), 0, "expired clamps at zero");

    set_timer(0xFFFFFFFF, 900, true);
    assert!(!cnc_credits::timer_is_active(), "FTIMER.H:634-637");
    assert_eq!(cnc_credits::timer_value(), 900, "stopped returns the delay");
    set_timer(0xFFFFFFFF, 0, false);
}

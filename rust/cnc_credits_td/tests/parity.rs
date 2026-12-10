// read off the shipped function, not guessed
//
// `TIBERIANDAWN/CREDITS.CPP:54-170` and `CREDITS.H:40-72`, with
// `Get_Resolution_Factor` read off `CONQUER.CPP:4205-4208` and the closure
// values off `DEFINES.H` and `WWSTD.H`. The display, sound and map recorders
// stand in for the screen and the sound card.

use cnc_credits_td::{
    draw_record, reset_draw_record, set_seen_width, Credit, House, ADDER_MAX, ADDER_MIN, BLACK,
    BLUE, PRINT_FLAGS, TBLACK, VOC_DOWN, VOC_UP, VOL_1,
};

/// The recorders and the seen width are process-global (the differential
/// needs that), so every test that draws holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn printed_text(record: &cnc_credits_td::DrawRecord, i: usize) -> &[u8] {
    let bytes = &record.PrintText[i];
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    &bytes[..end]
}

#[test]
fn the_shipped_constructor_is_null() {
    let _serial = serial();
    let credit = Credit::new();
    assert_eq!(credit.credits(), 0);
    assert_eq!(credit.current(), 0);
    assert!(!credit.is_to_redraw());
    assert!(!credit.is_up());
    assert!(!credit.is_audible());
    assert_eq!(credit.countdown(), 0);
}

#[test]
fn the_closure_values_are_the_shipped_values() {
    let _serial = serial();
    assert_eq!(TBLACK, 0);
    assert_eq!(BLUE, 11);
    assert_eq!(BLACK, 12);
    assert_eq!(VOL_1, 25);
    assert_eq!(VOC_UP, 69);
    assert_eq!(VOC_DOWN, 70);
    assert_eq!(ADDER_MIN, 1);
    assert_eq!(ADDER_MAX, 143, "71+72 from CREDITS.CPP:162");
    assert_eq!(PRINT_FLAGS, 0x4109, "GREEN12_GRAD|CENTER|USE_GRAD_PAL");
    assert_eq!(cnc_credits_td::VocType_VOC_UP as i32, VOC_UP);
    assert_eq!(cnc_credits_td::VocType_VOC_DOWN as i32, VOC_DOWN);
    assert_eq!(cnc_credits_td::VolType_VOL_1 as u32, VOL_1);
}

#[test]
fn the_forced_read_snaps_and_flags_a_redraw() {
    let _serial = serial();
    reset_draw_record();
    let mut credit = Credit::new();
    let mut house = House::new(1000, 0);
    credit.ai(true, Some(&mut house), false);

    assert_eq!(credit.credits(), 1000);
    assert_eq!(credit.current(), 1000);
    assert!(credit.is_to_redraw());
    assert!(!credit.is_audible(), "a forced snap is silent");
    assert!(credit.is_up() == false, "the direction is not rewritten");
    assert_eq!(credit.countdown(), 0, "a forced snap skips the delay");

    let record = draw_record();
    assert_eq!(record.MapCalls, 1);
    assert_eq!(record.MapComplete[0], 0, "Flag_To_Redraw(false)");
    assert_eq!(record.SoundCalls, 0);
    assert_eq!(record.TabCalls, 0);
    assert_eq!(record.PrintCalls, 0);
}

#[test]
fn logic_only_skips_the_map_flag() {
    let _serial = serial();
    reset_draw_record();
    let mut credit = Credit::new();
    let mut house = House::new(1000, 0);
    credit.ai(true, Some(&mut house), true);

    assert_eq!(credit.credits(), 1000);
    assert_eq!(credit.current(), 1000);
    assert!(credit.is_to_redraw());
    assert_eq!(draw_record().MapCalls, 0);
}

#[test]
fn the_unforced_step_is_the_shipped_shift() {
    let _serial = serial();
    reset_draw_record();
    let mut credit = Credit::new();
    let mut house = House::new(3200, 0);
    credit.ai(false, Some(&mut house), false);

    assert_eq!(credit.credits(), 3200);
    assert_eq!(credit.current(), 100, "3200 >> 5");
    assert_eq!(credit.countdown(), 1, "one-tick delay");
    assert!(credit.is_audible());
    assert!(credit.is_up(), "the balance rose");
    assert!(credit.is_to_redraw());
    assert_eq!(draw_record().MapCalls, 1);
}

#[test]
fn the_step_is_clamped_to_one_and_71_plus_72() {
    let _serial = serial();
    reset_draw_record();
    let mut high = Credit::new();
    let mut rich = House::new(10000, 0);
    high.ai(false, Some(&mut rich), false);
    assert_eq!(high.current(), ADDER_MAX as i64, "10000 >> 5 clamps to 143");

    reset_draw_record();
    let mut low = Credit::new();
    let mut poor = House::new(1, 0);
    low.ai(false, Some(&mut poor), false);
    assert_eq!(low.current(), ADDER_MIN as i64, "1 >> 5 clamps up to 1");
    assert!(low.is_up());
}

#[test]
fn a_falling_balance_steps_down_with_the_down_sample() {
    let _serial = serial();
    reset_draw_record();
    let mut credit = Credit::new();
    credit.set_current(1000);
    let mut house = House::new(0, 0);
    credit.ai(false, Some(&mut house), false);

    assert_eq!(credit.credits(), 0);
    assert_eq!(credit.current(), 969, "1000 - (1000 >> 5)");
    assert!(credit.is_audible());
    assert!(!credit.is_up(), "the balance fell");
    assert_eq!(draw_record().SoundCalls, 0, "the sound plays on the redraw");
}

#[test]
fn the_countdown_delays_one_tick_then_steps() {
    let _serial = serial();
    reset_draw_record();
    let mut credit = Credit::new();
    credit.set_countdown(2);
    let mut house = House::new(3200, 0);

    credit.ai(false, Some(&mut house), false);
    assert_eq!(credit.countdown(), 1);
    assert_eq!(credit.current(), 0, "the tick was consumed, not stepped");
    assert!(
        !credit.is_to_redraw(),
        "an early return leaves the flag alone"
    );
    assert_eq!(draw_record().MapCalls, 0);

    credit.ai(false, Some(&mut house), false);
    assert_eq!(credit.countdown(), 1, "the step resets the delay");
    assert_eq!(credit.current(), 100);
    assert!(credit.is_to_redraw());
    assert_eq!(draw_record().MapCalls, 1);
}

#[test]
fn equal_values_return_without_a_redraw() {
    let _serial = serial();
    reset_draw_record();
    let mut credit = Credit::new();
    credit.set_current(500);
    let mut house = House::new(500, 0);
    credit.ai(true, Some(&mut house), false);

    assert_eq!(credit.credits(), 500);
    assert_eq!(credit.current(), 500);
    assert!(!credit.is_to_redraw(), "Current == Credits returns first");
    assert_eq!(draw_record().MapCalls, 0);
}

#[test]
fn a_null_player_returns_before_reading() {
    let _serial = serial();
    reset_draw_record();
    let mut credit = Credit::new();
    credit.set_current(7);
    credit.set_credits(9);
    credit.ai(true, None, false);

    assert_eq!(credit.credits(), 9);
    assert_eq!(credit.current(), 7);
    assert!(!credit.is_to_redraw());
    assert_eq!(draw_record().MapCalls, 0);
}

#[test]
fn the_money_is_floored_at_zero() {
    let _serial = serial();
    reset_draw_record();
    let mut credit = Credit::new();
    credit.set_current(100);
    let mut house = House::new(-50, 0);
    assert_eq!(house.available_money(), -50);
    credit.ai(false, Some(&mut house), false);

    assert_eq!(credit.credits(), 0, "MAX(Credits, 0L)");
    assert_eq!(credit.current(), 97, "100 - (100 >> 5)");
    assert!(!credit.is_up());
}

#[test]
fn graphic_logic_at_320_prints_at_200() {
    let _serial = serial();
    set_seen_width(320);
    reset_draw_record();
    let mut credit = Credit::new();
    credit.set_current(1234);
    credit.graphic_logic(true);

    let record = draw_record();
    assert_eq!(record.ResolutionCalls, 1);
    assert_eq!(record.TabCalls, 1);
    assert_eq!(record.PrintCalls, 1);
    assert_eq!(printed_text(&record, 0), b"%ld");
    assert_eq!(record.PrintX[0], 200, "320 - (120 << 0)");
    assert_eq!(record.PrintY[0], 0);
    assert_eq!(record.PrintFore[0], BLUE as i32, "fore 11 is BLUE");
    assert_eq!(record.PrintBack[0], TBLACK as i32);
    assert_eq!(record.PrintFlag[0], PRINT_FLAGS as i32);
    assert_eq!(record.PrintData[0], 1234, "the current value is printed");
    assert!(!credit.is_to_redraw());
    assert!(!credit.is_audible());
}

#[test]
fn graphic_logic_at_640_prints_at_400() {
    let _serial = serial();
    set_seen_width(640);
    reset_draw_record();
    let mut credit = Credit::new();
    credit.set_current(77);
    credit.graphic_logic(true);

    let record = draw_record();
    assert_eq!(record.ResolutionCalls, 1);
    assert_eq!(record.PrintX[0], 400, "640 - (120 << 1)");
    assert_eq!(record.PrintData[0], 77);
}

#[test]
fn graphic_logic_is_gated_by_forced_or_the_redraw_flag() {
    let _serial = serial();
    set_seen_width(640);
    reset_draw_record();
    let mut credit = Credit::new();
    credit.set_current(5);
    credit.graphic_logic(false);

    let record = draw_record();
    assert_eq!(
        record.ResolutionCalls, 1,
        "the factor is computed before the gate"
    );
    assert_eq!(record.TabCalls, 0);
    assert_eq!(record.PrintCalls, 0);
    assert_eq!(record.SoundCalls, 0);

    credit.set_to_redraw(true);
    credit.graphic_logic(false);
    let record = draw_record();
    assert_eq!(record.TabCalls, 1, "the flag forces one draw");
    assert_eq!(record.PrintCalls, 1);
    assert!(!credit.is_to_redraw(), "the flag is consumed");
}

#[test]
fn the_audible_flag_sounds_up_and_down_at_vol_1() {
    let _serial = serial();
    set_seen_width(640);
    reset_draw_record();
    let mut credit = Credit::new();
    credit.set_audible(true);
    credit.set_up(true);
    credit.graphic_logic(true);

    let record = draw_record();
    assert_eq!(record.SoundCalls, 1);
    assert_eq!(record.SoundVoc[0], VOC_UP);
    assert_eq!(record.SoundVolume[0], VOL_1 as i32);
    assert_eq!(record.SoundVariation[0], 1);
    assert!(!credit.is_audible(), "the redraw clears the sample flag");

    reset_draw_record();
    credit.set_audible(true);
    credit.set_up(false);
    credit.graphic_logic(true);
    let record = draw_record();
    assert_eq!(record.SoundCalls, 1);
    assert_eq!(record.SoundVoc[0], VOC_DOWN);
    assert_eq!(record.SoundVolume[0], VOL_1 as i32);
}

#[test]
fn the_printed_string_is_the_shipped_format() {
    let _serial = serial();
    set_seen_width(640);
    reset_draw_record();
    let mut credit = Credit::new();
    credit.set_current(-42);
    credit.graphic_logic(true);

    let record = draw_record();
    assert_eq!(printed_text(&record, 0), b"%ld");
    assert_eq!(record.PrintData[0], -42, "long data travels intact");
}

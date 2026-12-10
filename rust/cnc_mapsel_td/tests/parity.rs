// Parity pins read off the shipped `TIBERIANDAWN/MAPSEL.CPP` and the TD
// headers (`DEFINES.H`, `CONQUER.H`, `SCORE.H`, `WIN32LIB/KEYBOARD.H`,
// `WIN32LIB/WWSTD.H`), not guessed:
//
//   `LowMedHiStr` thresholds at 30/70 (`MAPSEL.CPP:1166`);
//   `Cycle_Call_Back_Delay` rotates palette entries 249..254 left by one
//   every fourth tick (`:1137`);
//   `Bit_It_In_Scale` copies the whole source block row by row, with a
//   `Call_Back_Delay` pair on odd rows when delay=1 and the dagger wedge
//   when dagger=1 (`:1205`);
//   `Print_Statistics` prints the GDI card (16 score objects) and the
//   Nod card (20), with the Egypt index hacks (`:817`);
//   `Map_Selection` early-returns when `Choices` is 0 and otherwise
//   leaves the clicked column's `ScenVar`/`ScenDir` (`:210`).

use cnc_mapsel_td::{
    arm_click_after_clears, bit_it_in_scale, buffer_get_pixel, buffer_set_pixel,
    cycle_call_back_delay, free_buffer, low_med_hi_str, map_selection, new_buffer,
    print_statistics, record, reset, scen_dir, scen_var, set_click_pixel,
    set_control_q, set_countdown, set_house, set_mouse, set_mouse_state,
    set_scenario, set_scen_dir, BLACK, HOUSE_BAD, HOUSE_GOOD, KN_LMOUSE,
    SCEN_DIR_EAST, SCEN_VAR_A, SCEN_VAR_B, TBLACK, THEME_MAP1,
};

/// The recorder and the scripted devices are process-global, and the
/// unit's function statics persist, so every test holds this lock.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// Event codes from `mapsel_tdstub.h`.
const EV_ALLOC_SCORE: i32 = 24;
const EV_QUEUE_SONG: i32 = 21;
const EV_SET_PALETTE: i32 = 10;

fn events_with(code: i32) -> Vec<cnc_mapsel_td::CNC_MapselTD_Event> {
    let r = record();
    r.Events[..r.EventsCount as usize]
        .iter()
        .filter(|e| e.Code == code)
        .copied()
        .collect()
}

#[test]
fn the_shipped_constants_are_pinned() {
    assert_eq!(TBLACK, 0);
    assert_eq!(BLACK, 12);
    assert_eq!(HOUSE_GOOD, 0);
    assert_eq!(HOUSE_BAD, 1);
    assert_eq!(SCEN_DIR_EAST, 0);
    assert_eq!(SCEN_VAR_A, 0);
    assert_eq!(SCEN_VAR_B, 1);
    assert_eq!(THEME_MAP1, 36);
    assert_eq!(KN_LMOUSE, 0x1001);
}

#[test]
fn low_med_hi_thresholds() {
    let _serial = serial();
    // TXT_MAP_LMH0/1/2 are 577/578/579 (CONQUER.H).
    assert_eq!(low_med_hi_str(-5), 577);
    assert_eq!(low_med_hi_str(29), 577);
    assert_eq!(low_med_hi_str(30), 578);
    assert_eq!(low_med_hi_str(69), 578);
    assert_eq!(low_med_hi_str(70), 579);
    assert_eq!(low_med_hi_str(100), 579);
}

#[test]
fn cycle_rotates_palette_every_fourth_tick() {
    let _serial = serial();
    reset();
    let mut pal = [0u8; 768];
    for (i, b) in pal.iter_mut().enumerate() {
        *b = (i * 7 + 3) as u8;
    }
    let orig = pal;
    // Any four consecutive ticks rotate exactly once, whatever the
    // persisted counter phase is.
    cycle_call_back_delay(4, pal.as_mut_ptr());
    assert_eq!(pal[249 * 3], orig[250 * 3]);
    assert_eq!(pal[254 * 3], orig[249 * 3]);
    assert_eq!(pal[248 * 3], orig[248 * 3]);
    assert_eq!(pal[255 * 3], orig[255 * 3]);
    cycle_call_back_delay(4, pal.as_mut_ptr());
    assert_eq!(pal[249 * 3], orig[251 * 3]);
    assert_eq!(pal[254 * 3], orig[250 * 3]);
    let r = record();
    assert_eq!(r.DelayCalls, 8);
    assert_eq!(r.DelayTotal, 8);
    assert_eq!(events_with(EV_SET_PALETTE).len(), 2);
}

#[test]
fn bit_it_in_scale_copies_the_block() {
    let _serial = serial();
    reset();
    let src = new_buffer(16, 8);
    let dest = new_buffer(16, 8);
    for y in 0..8 {
        for x in 0..16 {
            buffer_set_pixel(src, x, y, (x * 3 + y * 5) & 0xFF);
        }
    }
    reset();
    cnc_mapsel_td::reset_rng(42);
    bit_it_in_scale(0, 0, 16, 8, src, dest, 1, 0);
    for y in 0..8 {
        for x in 0..16 {
            assert_eq!(
                buffer_get_pixel(dest, x, y),
                buffer_get_pixel(src, x, y)
            );
        }
    }
    let r = record();
    // Odd rows (1,3,5,7) each delay twice with delay=1: (1, then 0).
    assert_eq!(r.DelayCalls, 8);
    assert_eq!(r.DelayTotal, 4);
    // Even rows call back instead.
    assert_eq!(r.CallbackCalls, 4);
    unsafe {
        free_buffer(src);
        free_buffer(dest);
    }
}

#[test]
fn bit_it_in_scale_dagger_copies_the_block() {
    let _serial = serial();
    reset();
    let src = new_buffer(320, 20);
    let dest = new_buffer(320, 20);
    for y in 0..20 {
        for x in 0..320 {
            buffer_set_pixel(src, x, y, (x + y * 7) & 0xFF);
        }
    }
    reset();
    cnc_mapsel_td::reset_rng(7);
    bit_it_in_scale(0, 0, 320, 20, src, dest, 0, 1);
    for y in 0..20 {
        for x in 0..320 {
            assert_eq!(
                buffer_get_pixel(dest, x, y),
                buffer_get_pixel(src, x, y)
            );
        }
    }
    let r = record();
    // delay=0: one zero delay per odd row (10 odd rows).
    assert_eq!(r.DelayCalls, 10);
    assert_eq!(r.DelayTotal, 0);
    unsafe {
        free_buffer(src);
        free_buffer(dest);
    }
}

#[test]
fn print_statistics_gdi_card() {
    let _serial = serial();
    reset();
    set_house(HOUSE_GOOD);
    set_control_q(1);
    print_statistics(1, 200, 50);
    let allocs = events_with(EV_ALLOC_SCORE);
    // Country name + 7 stat rows x2 + the click prompt.
    assert_eq!(allocs.len(), 16);
    // xpos 200 > 128 folds to 8; ypos 50 -> 104-6 = 98. GDIStats[1]
    // nameindex 1 -> TXT_MAP_COUNTRYNAME1 (519).
    assert_eq!((allocs[0].A, allocs[0].B, allocs[0].C, allocs[0].D), (0, 519, 8, 98));
}

#[test]
fn print_statistics_nod_card_and_egypt_hack() {
    let _serial = serial();
    reset();
    set_house(HOUSE_BAD);
    set_control_q(1);
    print_statistics(5, 10, 150);
    let allocs = events_with(EV_ALLOC_SCORE);
    // Country name + 9 stat rows x2 + the click prompt.
    assert_eq!(allocs.len(), 20);
    // country 5 -> ++ -> NodStats[6], nameindex 19 ->
    // TXT_MAP_COUNTRYNAME19 (537); ypos 150 > 100 folds to 8.
    assert_eq!(allocs[0].B, 537);
    assert_eq!(allocs[0].D, 8);

    reset();
    set_house(HOUSE_BAD);
    set_control_q(1);
    // country > 30 folds to 15, then ++ -> NodStats[16], nameindex 17
    // -> TXT_MAP_COUNTRYNAME17 (535).
    print_statistics(31, 10, 150);
    let allocs = events_with(EV_ALLOC_SCORE);
    assert_eq!(allocs[0].B, 535);
}

fn setup_selection(house: i32, scenario: i32, click_color: i32) {
    reset();
    set_house(house);
    set_scenario(scenario);
    set_scen_dir(SCEN_DIR_EAST);
    set_mouse(20, 20);
    set_click_pixel(10, 10, click_color);
    arm_click_after_clears(3, KN_LMOUSE);
    set_control_q(1);
    set_countdown(2);
    set_mouse_state(0);
}

#[test]
fn map_selection_gdi_picks_first_choice() {
    let _serial = serial();
    // CountryArray[1] east: color 0x95, variant A, dir east.
    setup_selection(HOUSE_GOOD, 1, 0x95);
    map_selection();
    assert_eq!(scen_var(), SCEN_VAR_A);
    assert_eq!(scen_dir(), SCEN_DIR_EAST);
    let songs = events_with(EV_QUEUE_SONG);
    assert_eq!(songs.len(), 2);
    assert_eq!(songs[0].A, THEME_MAP1);
    assert_eq!(songs[1].A, -1);
}

#[test]
fn map_selection_nod_picks_second_choice() {
    let _serial = serial();
    // CountryArray[15] east: colors {0x80, 0x81}; click 0x81 picks
    // variant B, dir east.
    setup_selection(HOUSE_BAD, 1, 0x81);
    map_selection();
    assert_eq!(scen_var(), SCEN_VAR_B);
    assert_eq!(scen_dir(), SCEN_DIR_EAST);
}

#[test]
fn map_selection_no_choices_returns_early() {
    let _serial = serial();
    // CountryArray[0] has Choices 0: return before the theme queues.
    setup_selection(HOUSE_GOOD, 0, 0x95);
    map_selection();
    assert_eq!(events_with(EV_QUEUE_SONG).len(), 0);
}

// read off the shipped function, not guessed
//
// `REDALERT/CRATE.CPP` (four out-of-line members) and `CRATE.H` (the inline
// predicates), with the closure supplied by `cratestub.h`. The expectations are
// the shipped ones: the overlay numbering (`DEFINES.H:1523-1550`), the
// locomotion numbering (`DEFINES.H:3137-3144`), `TICKS_PER_MINUTE` 900
// (`DEFINES.H:3123-3124`), the 128 by 128 map, the crate interval
// `Random_Pick(CrateTime * 450, CrateTime * 1800)`, and the countdown's
// `Is_Valid() && Timer == 0` expiry rule.

use cnc_crate::*;

/// The world is process-global (the differential needs that), so every test
/// that drives it holds this for its whole body.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn xy(x: i32, y: i32) -> i16 {
    (x & 0x7F) as i16 | (((y & 0x7F) as i16) << 7)
}

const CELL_A: i16 = 645; // XY_Cell(5, 5)
const CELL_B: i16 = 1290; // XY_Cell(10, 10)
const CELL_C: i16 = 2580; // XY_Cell(20, 20)
const CELL_FAR: i16 = 12900; // XY_Cell(100, 100)

/// The shipped defaults for a fresh world: 128 by 128, every cell empty and
/// clear, `Rule.CrateTime` 10, `WaterCrateChance` one fifth, frame zero.
fn fresh_world(seed: u32) {
    set_random_seed(seed);
    set_scenario_init(0);
    set_frame(0);
    set_rule(10, 1, 5);
    map_reset();
    map_configure(0, 0, MAP_CELL_W, MAP_CELL_H);
}

#[test]
fn the_shipped_constants_are_the_shipped_values() {
    let _serial = serial();
    assert_eq!(OVERLAY_NONE, -1);
    assert_eq!(OVERLAY_WOOD_CRATE, 21);
    assert_eq!(OVERLAY_STEEL_CRATE, 22);
    assert_eq!(OVERLAY_WATER_CRATE, 24);
    assert_eq!(SPEED_TRACK, 1);
    assert_eq!(SPEED_FLOAT, 4);
    assert_eq!(SPEED_FOOT, 0);
    assert_eq!(TICKS_PER_SECOND, 15);
    assert_eq!(TICKS_PER_MINUTE, 900);
    assert_eq!(MAP_CELL_W, 128);
    assert_eq!(MAP_CELL_H, 128);
    assert_eq!(MAP_CELL_TOTAL, 16384);
    assert_eq!(xy_cell(5, 5), CELL_A);
    assert_eq!(xy(5, 5), CELL_A);
    assert_eq!(xy_cell(100, 100), CELL_FAR);
}

#[test]
fn a_fresh_crate_tracks_nothing_and_its_timer_is_stopped() {
    let _serial = serial();
    fresh_world(12345);
    let crate_ = Crate::new();
    assert!(!crate_.is_valid());
    assert_eq!(crate_.cell(), -1);
    assert!(!crate_.timer_started());
    assert_eq!(crate_.timer_delay(), 0);
    assert!(!crate_.is_expired());
}

#[test]
fn init_clears_the_record_and_stops_the_timer() {
    let _serial = serial();
    fresh_world(12345);
    let mut crate_ = Crate::new();
    crate_.init();
    assert!(!crate_.is_valid());
    assert!(!crate_.timer_started());
    assert!(!crate_.is_expired());
}

#[test]
fn a_wood_crate_arms_the_seeded_interval_and_marks_the_cell() {
    let _serial = serial();
    fresh_world(12345);
    map_set_cell(CELL_A, OVERLAY_NONE, 0, true, false);
    let mut crate_ = Crate::new();

    assert!(crate_.create_crate(CELL_A));
    assert!(crate_.is_valid());
    assert_eq!(crate_.cell(), CELL_A);
    assert!(crate_.is_here(CELL_A));
    assert!(!crate_.is_here(CELL_B));
    assert!(!crate_.is_expired());

    // Read off the shipped generator with seed 12345 and the shipped interval:
    // Random_Pick(10 * 450, 10 * 1800) answers 9275 ticks.
    assert_eq!(crate_.timer_delay(), 9275);
    assert!(crate_.timer_started());

    let cell = map_cell(CELL_A);
    assert_eq!(cell.overlay, OVERLAY_WOOD_CRATE);
    assert_eq!(cell.overlay_data, 0);
    assert_eq!(cell.redraw_count, 1);
    assert_eq!(map_pick_calls(), 0);
    assert_eq!(map_nearby_calls(), 0);
}

#[test]
fn a_float_clear_cell_takes_a_water_crate() {
    let _serial = serial();
    fresh_world(12345);
    map_set_cell(CELL_A, OVERLAY_NONE, 0, false, true);
    let mut crate_ = Crate::new();
    assert!(crate_.create_crate(CELL_A));
    assert_eq!(map_cell(CELL_A).overlay, OVERLAY_WATER_CRATE);
}

#[test]
fn remove_clears_the_overlay_and_invalidates_the_record() {
    let _serial = serial();
    fresh_world(12345);
    map_set_cell(CELL_A, OVERLAY_NONE, 0, true, false);
    let mut crate_ = Crate::new();
    assert!(crate_.create_crate(CELL_A));

    assert!(crate_.remove_it());
    assert!(!crate_.is_valid());
    assert_eq!(crate_.cell(), -1);
    assert!(!crate_.timer_started());

    let cell = map_cell(CELL_A);
    assert_eq!(cell.overlay, OVERLAY_NONE);
    assert_eq!(cell.overlay_data, 0);
    assert_eq!(cell.redraw_count, 2, "the mark-down and the clear");
}

#[test]
fn removing_nothing_answers_false() {
    let _serial = serial();
    fresh_world(12345);
    let mut crate_ = Crate::new();
    assert!(!crate_.remove_it());
    assert_eq!(map_cell(CELL_A).overlay, OVERLAY_NONE);
}

#[test]
fn the_steel_crate_overlay_is_also_cleared() {
    let _serial = serial();
    fresh_world(12345);
    map_set_cell(CELL_A, OVERLAY_NONE, 0, true, false);
    let mut crate_ = Crate::new();
    assert!(crate_.create_crate(CELL_A));
    map_set_cell(CELL_A, OVERLAY_STEEL_CRATE, 7, true, false);

    assert!(crate_.remove_it());
    assert_eq!(map_cell(CELL_A).overlay, OVERLAY_NONE);
    assert_eq!(map_cell(CELL_A).overlay_data, 0);
}

#[test]
fn a_blocked_cell_relocates_through_pick_and_nearby() {
    let _serial = serial();
    fresh_world(12345);
    map_set_cell(CELL_A, OVERLAY_SANDBAG_WALL, 0, false, false);
    let mut crate_ = Crate::new();

    assert!(crate_.create_crate(CELL_A));
    assert!(crate_.is_valid());
    assert_ne!(crate_.cell(), CELL_A);
    assert_eq!(map_pick_calls(), 1, "one shipped relocation");
    assert_eq!(map_nearby_calls(), 1, "each relocation searches nearby");

    // The relocated cell is clear for both, so the float branch places water.
    assert_eq!(map_cell(crate_.cell()).overlay, OVERLAY_WATER_CRATE);
    // The blocked cell keeps its wall and is not redrawn.
    assert_eq!(map_cell(CELL_A).overlay, OVERLAY_SANDBAG_WALL);
    assert_eq!(map_cell(CELL_A).redraw_count, 0);
}

#[test]
fn the_water_chance_selects_the_float_or_track_search() {
    let _serial = serial();

    // Every cell blocked, one float-clear and one track-clear.
    let setup = || {
        set_all_cells_blocked();
        map_set_cell(CELL_A, OVERLAY_SANDBAG_WALL, 0, false, false);
        map_set_cell(CELL_B, OVERLAY_NONE, 0, false, true);
        map_set_cell(CELL_C, OVERLAY_NONE, 0, true, false);
    };

    // 100%: Percent_Chance(100 * 1) is always true, so Nearby searches FLOAT
    // and lands the only float-clear cell.
    fresh_world(12345);
    set_rule(10, 1, 1);
    setup();
    let mut crate_ = Crate::new();
    assert!(crate_.create_crate(CELL_A));
    assert_eq!(crate_.cell(), CELL_B);
    assert_eq!(map_cell(CELL_B).overlay, OVERLAY_WATER_CRATE);

    // 0%: the TRACK search lands the only track-clear cell, and the crate is
    // wood because that cell is not float-clear.
    fresh_world(12345);
    set_rule(10, 0, 1);
    setup();
    let mut crate_ = Crate::new();
    assert!(crate_.create_crate(CELL_A));
    assert_eq!(crate_.cell(), CELL_C);
    assert_eq!(map_cell(CELL_C).overlay, OVERLAY_WOOD_CRATE);
}

fn set_all_cells_blocked() {
    for i in 0..MAP_CELL_TOTAL {
        map_set_cell(i as i16, OVERLAY_NONE, 0, false, false);
    }
}

#[test]
fn the_countdown_expires_exactly_on_its_zero_tick() {
    let _serial = serial();
    fresh_world(12345);
    map_set_cell(CELL_A, OVERLAY_NONE, 0, true, false);
    let mut crate_ = Crate::new();
    assert!(crate_.create_crate(CELL_A));

    let delay = crate_.timer_delay();
    assert_eq!(delay, 9275);

    for frame_value in [0i32, 1, (delay - 1) as i32, delay as i32, delay as i32 + 1] {
        set_frame(frame_value);
        let want_value = if (frame_value as u32) < delay {
            delay - frame_value as u32
        } else {
            0
        };
        assert_eq!(crate_.timer_value(), want_value, "frame {}", frame_value);
        assert_eq!(
            crate_.is_expired(),
            frame_value as u32 >= delay,
            "expiry at frame {}",
            frame_value
        );
    }
}

#[test]
fn a_cell_outside_the_radar_window_is_refused() {
    let _serial = serial();
    fresh_world(12345);
    map_configure(0, 0, 10, 10);
    let mut crate_ = Crate::new();
    assert!(!crate_.create_crate(CELL_FAR));
    assert!(!crate_.is_valid());
    assert!(!crate_.timer_started());
    assert_eq!(map_cell(CELL_FAR).overlay, OVERLAY_NONE);
}

#[test]
fn the_scenario_init_flag_is_cleared_for_the_placement_and_restored() {
    let _serial = serial();
    fresh_world(12345);
    set_scenario_init(1);
    map_set_cell(CELL_A, OVERLAY_NONE, 0, true, false);
    let mut crate_ = Crate::new();
    assert!(crate_.create_crate(CELL_A));
    assert_eq!(scenario_init(), 1, "Put_Crate restored the saved flag");
}

#[test]
fn creating_again_removes_the_old_crate_first() {
    let _serial = serial();
    fresh_world(12345);
    map_set_cell(CELL_B, OVERLAY_NONE, 0, true, false);
    map_set_cell(CELL_C, OVERLAY_NONE, 0, true, false);
    let mut crate_ = Crate::new();
    assert!(crate_.create_crate(CELL_B));
    assert!(crate_.create_crate(CELL_C));

    assert_eq!(crate_.cell(), CELL_C);
    let old = map_cell(CELL_B);
    assert_eq!(old.overlay, OVERLAY_NONE);
    assert_eq!(old.redraw_count, 2, "the old crate drew down and cleared");
    assert_eq!(map_cell(CELL_C).overlay, OVERLAY_WOOD_CRATE);
}

#[test]
fn the_rule_fields_are_the_shipped_defaults() {
    let _serial = serial();
    fresh_world(12345);
    set_rule(10, 1, 5);
    assert_eq!(crate_time(), 10);
    // `WaterCrateChance` is the shipped 16.16 fraction; one fifth converts to
    // whole zero, and the unit's `100 *` product is what `Percent_Chance`
    // receives in `Put_Crate`.
    assert_eq!(water_crate_chance(), 0, "one fifth converts to whole zero");
    set_rule(10, 1, 1);
    assert_eq!(water_crate_chance(), 1);
}

//! Parity tests for `cnc_map_td` against the shipped
//! `TIBERIANDAWN/MAP.CPP` expectations (the differential harness in
//! `cpp/harness/map_td_diff.cpp` compares the same behaviours against
//! the C++ original).
//!
//! The module operates on the global `Map`, so every test serialises
//! on `LOCK` and resets through `cnc_map_td_reset_global`.

use cnc_map_td::*;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

unsafe fn reset() {
    cnc_map_td_reset_global();
}

unsafe fn dims(x: i32, y: i32, w: i32, h: i32) {
    cnc_map_td_one_time();
    cnc_map_td_set_map_dimensions(x, y, w, h);
    cnc_map_td_stub_reset();
}

fn xy(x: i32, y: i32) -> i16 {
    ((x & 0x3F) | ((y & 0x3F) << 6)) as i16
}

#[test]
fn one_time_and_init_clear() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        cnc_map_td_one_time();
        let mut snap = [0i64; 16];
        cnc_map_td_snapshot(snap.as_mut_ptr(), 16);
        assert_eq!(snap[4], 64);
        assert_eq!(snap[5], 64);
        assert_eq!(snap[6], 4096);
        cnc_map_td_init_clear();
        let mut stub = [0i64; 32];
        cnc_map_td_stub_snapshot(stub.as_mut_ptr(), 32);
        assert_eq!(stub[0], 1); // GScreenClass::One_Time
        assert_eq!(stub[1], 1); // GScreenClass::Init_Clear
        let mut cell = [0i64; 42];
        cnc_map_td_cell_snapshot(0, cell.as_mut_ptr(), 42);
        assert_eq!(cell[1], TEMPLATE_NONE as i64);
        assert_eq!(cell[21], 1); // ClearToMove default
    }
}

#[test]
fn one_time_editor_skips_gscreen() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        cnc_map_td_one_time_editor();
        let mut snap = [0i64; 16];
        cnc_map_td_snapshot(snap.as_mut_ptr(), 16);
        assert_eq!(snap[6], 4096);
        let mut stub = [0i64; 32];
        cnc_map_td_stub_snapshot(stub.as_mut_ptr(), 32);
        assert_eq!(stub[0], 0); // GScreenClass::One_Time not called
    }
}

#[test]
fn in_radar_and_region() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(10, 10, 20, 20);
        assert_eq!(cnc_map_td_in_radar(xy(10, 10)), 1);
        assert_eq!(cnc_map_td_in_radar(xy(29, 29)), 1);
        assert_eq!(cnc_map_td_in_radar(xy(9, 10)), 0);
        assert_eq!(cnc_map_td_in_radar(xy(10, 30)), 0);
        // REGION_WIDTH=4, MAP_REGION_WIDTH=18: (15/4+1) + ((15/4+1)*18)
        assert_eq!(cnc_map_td_cell_region(xy(15, 15)), 4 + 4 * 18);
        assert_eq!(cnc_map_td_cell_region(xy(0, 0)), 1 + 18);
        // Cell_Distance dragon-strike: dx=3, dy=4 -> 4 + 1
        assert_eq!(cnc_map_td_cell_distance(xy(10, 10), xy(13, 14)), 5);
    }
}

#[test]
fn sight_from_counts_and_gate() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(0, 0, 64, 64);
        let house = cnc_map_td_house(2);
        cnc_map_td_set_house(house, 0, 1, 0, 1, 2, 1, 0);
        cnc_map_td_sight_from(house, xy(32, 32), 1, false);
        let mut stub = [0i64; 32];
        cnc_map_td_stub_snapshot(stub.as_mut_ptr(), 32);
        // Range 1: all 9 offsets pass (cell Distance of corners is 1).
        assert_eq!(stub[4], 9);
        cnc_map_td_sight_from(house, xy(32, 32), 2, true);
        cnc_map_td_stub_snapshot(stub.as_mut_ptr(), 32);
        // Incremental range 2: offsets[1..21]; ring1 (8) + ring2 (12)
        // all pass -> +20, cumulative 29.
        assert_eq!(stub[4], 29);

        // TD gate: non-human house without ShareAllyVisibility sights nothing.
        let bot = cnc_map_td_house(3);
        cnc_map_td_set_house(bot, 0, 1, 0, 1, 3, 0, 0);
        cnc_map_td_sight_from(bot, xy(32, 32), 1, false);
        cnc_map_td_stub_snapshot(stub.as_mut_ptr(), 32);
        assert_eq!(stub[4], 29);
        cnc_map_td_set_share_ally_visibility(1);
        cnc_map_td_sight_from(bot, xy(32, 32), 1, false);
        cnc_map_td_stub_snapshot(stub.as_mut_ptr(), 32);
        assert_eq!(stub[4], 38);
    }
}

#[test]
fn place_pickup_overlap() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(0, 0, 64, 64);
        let obj = cnc_map_td_new_object();
        cnc_map_td_object_set(obj, 5, 42);
        cnc_map_td_object_set(obj, 13, 1);
        cnc_map_td_object_set(obj, 9, LAYER_GROUND as i64);
        cnc_map_td_object_set_list(obj, 0, 0, 0);
        cnc_map_td_object_set_list(obj, 0, 1, 1);
        cnc_map_td_object_set_list(obj, 0, 2, REFRESH_EOL);
        cnc_map_td_object_set_list(obj, 1, 0, 0);
        cnc_map_td_object_set_list(obj, 1, 1, REFRESH_EOL);
        let center = xy(20, 20);
        cnc_map_td_place_down(center, obj);
        let mut snap = [0i64; 42];
        cnc_map_td_cell_snapshot(center, snap.as_mut_ptr(), 42);
        assert_eq!(snap[12], 42);
        assert_eq!(snap[13], 42);
        assert_eq!(snap[29], 1); // OccupyDownCount
        cnc_map_td_pick_up(center, obj);
        cnc_map_td_cell_snapshot(center, snap.as_mut_ptr(), 42);
        assert_eq!(snap[12], -1);
        assert_eq!(snap[30], 1);
        cnc_map_td_overlap_down(center, obj);
        cnc_map_td_cell_snapshot(center, snap.as_mut_ptr(), 42);
        assert_eq!(snap[31], 2); // Place_Down already overlapped the center
        assert_eq!(snap[13], 42);
        cnc_map_td_overlap_up(center, obj);
        cnc_map_td_cell_snapshot(center, snap.as_mut_ptr(), 42);
        assert_eq!(snap[13], -1);
    }
}

#[test]
fn overpass_and_binary_roundtrip() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(10, 10, 4, 3);
        let mut expected = 0i64;
        for y in 10..12 {
            for x in 10..14 {
                let v = x * 100 + y;
                expected += v as i64;
                cnc_map_td_cell_set(xy(x, y), 15, v as i64);
            }
        }
        assert_eq!(cnc_map_td_overpass(), expected);

        // Binary roundtrip over the whole cell array (file store).
        reset();
        dims(0, 0, 64, 64);
        cnc_map_td_set_template(2, 2, 2, 0);
        for i in 0..MAP_CELL_TOTAL {
            cnc_map_td_cell_set(i as i16, 1, (i % 7) as i64);
            cnc_map_td_cell_set(i as i16, 2, (i % 251) as i64);
        }
        // Cell 254: TType 2 (2x2 template), icon 3 -> survives validation.
        // Cell 101: TType 3 (0x0 template), icon 101 -> reset to NONE/0.
        assert_eq!(cnc_map_td_write_binary(c"test".as_ptr()), 1);
        assert_eq!(cnc_map_td_file_exists(c"test.BIN".as_ptr()), 1);
        for i in 0..MAP_CELL_TOTAL {
            cnc_map_td_cell_set(i as i16, 1, TEMPLATE_NONE as i64);
            cnc_map_td_cell_set(i as i16, 2, 0);
        }
        let mut crc: u64 = 0;
        assert_eq!(cnc_map_td_read_binary(c"test".as_ptr(), &mut crc), 1);
        let mut snap = [0i64; 42];
        cnc_map_td_cell_snapshot(254, snap.as_mut_ptr(), 42);
        assert_eq!(snap[1], 2);
        assert_eq!(snap[2], 3);
        assert_eq!(snap[25], 1); // Recalc_Attributes ran on read
        cnc_map_td_cell_snapshot(101, snap.as_mut_ptr(), 42);
        assert_eq!(snap[1], TEMPLATE_NONE as i64);
        assert_eq!(snap[2], 0);
        // CRC recomputed from the final cell contents must match.
        let mut want: u64 = 0;
        for i in 0..MAP_CELL_TOTAL {
            cnc_map_td_cell_snapshot(i as i16, snap.as_mut_ptr(), 42);
            want = want
                .wrapping_mul(31)
                .wrapping_add(snap[1] as u64)
                .wrapping_add(1);
            want = want
                .wrapping_mul(31)
                .wrapping_add(snap[2] as u64)
                .wrapping_add(1);
        }
        assert_eq!(crc, want);

        // Missing file: both readers fail cleanly.
        let mut crc2: u64 = 7;
        assert_eq!(cnc_map_td_read_binary(c"absent".as_ptr(), &mut crc2), 0);
        assert_eq!(
            cnc_map_td_read_binary_file(c"absent.bin".as_ptr(), &mut crc2),
            0
        );
        assert_eq!(crc2, 7);
    }
}

#[test]
fn nearby_location() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(10, 10, 20, 20);
        cnc_map_td_set_frame(0);
        let center = xy(15, 15);
        assert_eq!(cnc_map_td_nearby_location(center), center as i32);
        cnc_map_td_cell_set(center, 12, 0);
        let found = cnc_map_td_nearby_location(center);
        assert_ne!(found, center as i32);
        assert_eq!(cnc_map_td_in_radar(found as i16), 1);
    }
}

#[test]
fn logic_scan() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(0, 0, 64, 64);
        cnc_map_td_init_clear();
        cnc_map_td_set_special(0, 1, 1, 0);
        for i in 0..40 {
            cnc_map_td_cell_set(i, 9, LandType_LAND_TIBERIUM as i64);
        }
        // TD Logic scans a fixed subcount of 30 cells per call.
        cnc_map_td_logic();
        let mut snap = [0i64; 16];
        cnc_map_td_snapshot(snap.as_mut_ptr(), 16);
        assert_eq!(snap[8], 29); // TiberiumScan stops at the 30th cell
        assert_eq!(snap[9], 30); // all 30 scanned cells recorded for growth
    }
}

#[test]
fn validate_and_clean() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(0, 0, 64, 64);
        assert_eq!(cnc_map_td_validate(), 1);
        // TD Validate has no icon-range check (compiled out with #if 0);
        // an out-of-range template type still fails.
        cnc_map_td_cell_set(100, 1, TEMPLATE_COUNT as i64);
        assert_eq!(cnc_map_td_validate(), 0);
        cnc_map_td_cell_set(100, 1, TEMPLATE_NONE as i64);
        assert_eq!(cnc_map_td_validate(), 1);

        // Clean drops an inactive overlapper and reports it.
        let obj = cnc_map_td_new_object();
        cnc_map_td_object_set(obj, 5, 9);
        cnc_map_td_object_set(obj, 11, 0); // IsActive = false
        cnc_map_td_cell_set_overlapper(200, 1, obj);
        cnc_map_td_clean();
        let mut snap = [0i64; 42];
        cnc_map_td_cell_snapshot(200, snap.as_mut_ptr(), 42);
        assert_eq!(snap[14], -1); // Overlapper[1] cleared
        let mut stub = [0i64; 32];
        cnc_map_td_stub_snapshot(stub.as_mut_ptr(), 32);
        assert_eq!(stub[30], 1); // one GlyphX_Debug_Print
    }
}

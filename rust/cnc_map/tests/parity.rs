//! Parity tests for `cnc_map` against the shipped `REDALERT/MAP.CPP`
//! expectations (the differential harness in `cpp/harness/map_diff.cpp`
//! compares the same behaviours against the C++ original).
//!
//! The module operates on the global `Map`, so every test serialises on
//! `LOCK` and resets through `cnc_map_reset_global`.

use cnc_map::*;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

unsafe fn reset() {
    cnc_map_reset_global();
}

unsafe fn dims(x: i32, y: i32, w: i32, h: i32) {
    cnc_map_one_time();
    cnc_map_set_map_dimensions(x, y, w, h);
    cnc_map_stub_reset();
}

fn xy(x: i32, y: i32) -> i16 {
    ((x & 0x7F) | ((y & 0x7F) << 7)) as i16
}

#[test]
fn one_time_and_init_clear() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        cnc_map_one_time();
        let mut snap = [0i64; 16];
        cnc_map_snapshot(snap.as_mut_ptr(), 16);
        assert_eq!(snap[4], 128);
        assert_eq!(snap[5], 128);
        assert_eq!(snap[6], 16384);
        cnc_map_init_clear();
        let mut stub = [0i64; 32];
        cnc_map_stub_snapshot(stub.as_mut_ptr(), 32);
        assert_eq!(stub[0], 1); // GScreenClass::One_Time
        assert_eq!(stub[1], 1); // GScreenClass::Init_Clear
        let mut cell = [0i64; 40];
        cnc_map_cell_snapshot(0, cell.as_mut_ptr(), 40);
        assert_eq!(cell[1], TEMPLATE_NONE as i64);
        assert_eq!(cell[21], 1); // ClearToMove default
    }
}

#[test]
fn in_radar_and_region() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(10, 10, 20, 20);
        assert_eq!(cnc_map_in_radar(xy(10, 10)), 1);
        assert_eq!(cnc_map_in_radar(xy(29, 29)), 1);
        assert_eq!(cnc_map_in_radar(xy(9, 10)), 0);
        assert_eq!(cnc_map_in_radar(xy(10, 30)), 0);
        // REGION_WIDTH=4, MAP_REGION_WIDTH=34: (15/4+1) + ((15/4+1)*34)
        assert_eq!(cnc_map_cell_region(xy(15, 15)), 4 + 4 * 34);
        assert_eq!(cnc_map_cell_region(xy(0, 0)), 1 + 34);
    }
}

#[test]
fn sight_shroud_jam_counts() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(0, 0, 128, 128);
        let house = cnc_map_house(2);
        cnc_map_set_house(house, 0, 1, 0, 1, 2, 0, 0);
        cnc_map_sight_from(xy(64, 64), 1, house, false);
        let mut stub = [0i64; 32];
        cnc_map_stub_snapshot(stub.as_mut_ptr(), 32);
        // Range 1: RadiusCount[1]=9 offsets, but the four corners fail the
        // Distance <= 1*CELL_LEPTON_W check (384 > 256), leaving 5.
        assert_eq!(stub[4], 5);
        cnc_map_sight_from(xy(64, 64), 2, house, true);
        cnc_map_stub_snapshot(stub.as_mut_ptr(), 32);
        // Range 2 incremental scans all 21 (the >2 gate); 8 more pass the
        // distance check (13 total), for a cumulative 18.
        assert_eq!(stub[4], 18);
        cnc_map_set_rule(3, 0, 0, 1);
        cnc_map_shroud_from(xy(64, 64), 2, house);
        cnc_map_stub_snapshot(stub.as_mut_ptr(), 32);
        assert_eq!(stub[6], 13);
        cnc_map_shroud_from(xy(64, 64), 4, house);
        cnc_map_stub_snapshot(stub.as_mut_ptr(), 32);
        assert_eq!(stub[6], 13); // range > GapShroudRadius: no-op
        cnc_map_jam_from(xy(64, 64), 2, house);
        cnc_map_stub_snapshot(stub.as_mut_ptr(), 32);
        assert_eq!(stub[8], 13);
        cnc_map_unjam_from(xy(64, 64), 2, house);
        cnc_map_stub_snapshot(stub.as_mut_ptr(), 32);
        assert_eq!(stub[10], 13);
    }
}

#[test]
fn place_pickup_overlap() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(0, 0, 128, 128);
        let obj = cnc_map_new_object();
        cnc_map_object_set(obj, 5, 42);
        cnc_map_object_set(obj, 13, 1);
        cnc_map_object_set(obj, 9, LAYER_GROUND as i64);
        cnc_map_object_set_list(obj, 0, 0, 0);
        cnc_map_object_set_list(obj, 0, 1, 1);
        cnc_map_object_set_list(obj, 0, 2, REFRESH_EOL as i32);
        cnc_map_object_set_list(obj, 1, 0, 0);
        cnc_map_object_set_list(obj, 1, 1, REFRESH_EOL as i32);
        let center = xy(20, 20);
        cnc_map_place_down(center, obj);
        let mut snap = [0i64; 40];
        cnc_map_cell_snapshot(center, snap.as_mut_ptr(), 40);
        assert_eq!(snap[12], 42);
        assert_eq!(snap[13], 42);
        assert_eq!(snap[29], 1); // OccupyDownCount
        cnc_map_pick_up(center, obj);
        cnc_map_cell_snapshot(center, snap.as_mut_ptr(), 40);
        assert_eq!(snap[12], -1);
        assert_eq!(snap[30], 1);
        cnc_map_overlap_down(center, obj);
        cnc_map_cell_snapshot(center, snap.as_mut_ptr(), 40);
        assert_eq!(snap[31], 2); // Place_Down already overlapped the center
        assert_eq!(snap[13], 42);
        cnc_map_overlap_up(center, obj);
        cnc_map_cell_snapshot(center, snap.as_mut_ptr(), 40);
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
        for y in 10..13 {
            for x in 10..14 {
                let v = x * 100 + y;
                expected += v as i64;
                cnc_map_cell_set(xy(x, y), 15, v as i64);
            }
        }
        assert_eq!(cnc_map_overpass(), expected);

        // Binary roundtrip over the whole cell array.
        reset();
        dims(0, 0, 128, 128);
        for i in 0..MAP_CELL_TOTAL {
            cnc_map_cell_set(i as i16, 1, (i % 7) as i64);
            cnc_map_cell_set(i as i16, 2, (i % 251) as i64);
        }
        let pipe = cnc_map_new_pipe();
        let total = cnc_map_write_binary(pipe);
        assert_eq!(total, cnc_map_pipe_len(pipe));
        let mut bytes = vec![0u8; total as usize];
        cnc_map_pipe_bytes(pipe, bytes.as_mut_ptr(), total);
        for i in 0..MAP_CELL_TOTAL {
            cnc_map_cell_set(i as i16, 1, TEMPLATE_NONE as i64);
            cnc_map_cell_set(i as i16, 2, 0);
        }
        let straw = cnc_map_new_straw();
        cnc_map_straw_load(straw, bytes.as_ptr(), total);
        assert_eq!(cnc_map_read_binary(straw), 1);
        let mut snap = [0i64; 40];
        cnc_map_cell_snapshot(100, snap.as_mut_ptr(), 40);
        assert_eq!(snap[1], 100 % 7);
        assert_eq!(snap[2], 100 % 251);
        assert_eq!(snap[25], 1); // Recalc_Attributes ran on read
    }
}

#[test]
fn zones_and_nearby() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(10, 10, 5, 5);
        assert_eq!(cnc_map_zone_reset(MZONEF_NORMAL), 0);
        let mut snap = [0i64; 40];
        cnc_map_cell_snapshot(xy(12, 12), snap.as_mut_ptr(), 40);
        assert_eq!(snap[34], 1);
        cnc_map_cell_snapshot(xy(9, 10), snap.as_mut_ptr(), 40);
        assert_eq!(snap[34], 0);
        assert_eq!(cnc_map_zone_span(xy(11, 11), 7, MZONE_NORMAL), 0); // already zoned

        reset();
        dims(10, 10, 20, 20);
        cnc_map_set_frame(0);
        let center = xy(15, 15);
        assert_eq!(
            cnc_map_nearby_location(center, SPEED_TRACK, -1, MZONE_NORMAL, false, 0),
            center as i32
        );
        cnc_map_cell_set(center, 12, 0);
        let found = cnc_map_nearby_location(center, SPEED_TRACK, -1, MZONE_NORMAL, false, 0);
        assert_ne!(found, center as i32);
        assert_eq!(cnc_map_in_radar(found as i16), 1);
    }
}

#[test]
fn logic_scan_and_crates() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(0, 0, 128, 128);
        cnc_map_set_rule(0, 1, 1, 1);
        for i in 0..40 {
            cnc_map_cell_set(i, 13, 1);
        }
        let seq: Vec<i32> = (0..64).map(|i| (i * 7) % 11).collect();
        cnc_map_stub_set_random(seq.as_ptr(), seq.len() as i32);
        // subcount = 16384 / (1*900) = 18 cells per Logic call.
        cnc_map_logic();
        let mut snap = [0i64; 16];
        cnc_map_snapshot(snap.as_mut_ptr(), 16);
        assert_eq!(snap[8], 17); // TiberiumScan stops at the 18th cell
        assert!(snap[11] > 0); // growth excess recorded
    }
}

#[test]
fn validate_and_bridges() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(0, 0, 128, 128);
        assert_eq!(cnc_map_validate(), 1);
        cnc_map_set_template(5, 2, 2, 0);
        cnc_map_cell_set(100, 1, 5);
        cnc_map_cell_set(100, 2, 4);
        assert_eq!(cnc_map_validate(), 0);

        reset();
        dims(0, 0, 128, 128);
        cnc_map_cell_set(10, 1, TEMPLATE_BRIDGE1 as i64);
        cnc_map_cell_set(10, 2, 6);
        cnc_map_cell_set(11, 1, TEMPLATE_BRIDGE1H as i64);
        cnc_map_cell_set(11, 2, 6);
        cnc_map_cell_set(12, 1, TEMPLATE_BRIDGE_1A as i64);
        cnc_map_cell_set(12, 2, 5);
        assert_eq!(cnc_map_intact_bridge_count(), 2);

        // Destroy a half bridge.
        cnc_map_set_template(TEMPLATE_BRIDGE1H as i32, 2, 1, 0);
        cnc_map_set_template(TEMPLATE_BRIDGE1D as i32, 2, 1, 0);
        let cell = xy(20, 20);
        cnc_map_cell_set(cell, 1, TEMPLATE_BRIDGE1H as i64);
        cnc_map_cell_set(cell, 2, 0);
        cnc_map_cell_set(cell + 1, 1, TEMPLATE_BRIDGE1H as i64);
        cnc_map_cell_set(cell + 1, 2, 1);
        cnc_map_cell_set_template_name(cell, b"bridge1d\0".as_ptr() as *const i8, 0);
        cnc_map_cell_set_template_name(cell + 1, b"bridge1d\0".as_ptr() as *const i8, 0);
        cnc_map_set_scen(0, 3, 0);
        assert_eq!(cnc_map_destroy_bridge_at(cell), 1);
        let mut stub = [0i64; 32];
        cnc_map_stub_snapshot(stub.as_mut_ptr(), 32);
        assert_eq!(stub[14], 1); // one AnimClass (napalm)
        assert_eq!(stub[17], 1); // one TemplateClass update
        assert_eq!(stub[21], 1); // Shake_The_Screen
        assert_eq!(stub[23], 2); // On_Update_Map_Cell for both cells
    }
}

#[test]
fn detach_trigger_and_random_location() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        dims(0, 0, 128, 128);
        cnc_map_trigger_set_id(7, 7);
        cnc_map_trigger_add(cnc_map_trigger_ptr(7));
        cnc_map_cell_set_trigger(100, cnc_map_trigger_ptr(7));
        cnc_map_cell_set_trigger(300, cnc_map_trigger_ptr(7));
        cnc_map_stub_set_target_trigger(1);
        cnc_map_detach(7, true);
        assert_eq!(cnc_map_trigger_count(), 0);
        let mut snap = [0i64; 40];
        cnc_map_cell_snapshot(100, snap.as_mut_ptr(), 40);
        assert_eq!(snap[38], -1);

        reset();
        dims(4, 6, 10, 10);
        let seq = [3i32, 4];
        cnc_map_stub_set_random(seq.as_ptr(), 2);
        assert_eq!(cnc_map_pick_random_location(), xy(7, 10) as i32);
    }
}

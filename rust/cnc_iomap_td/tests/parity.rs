//! Parity tests for `cnc_iomap_td` against the shipped
//! `TIBERIANDAWN/IOMAP.CPP` expectations (the differential harness in
//! `cpp/harness/iomap_td_diff.cpp` compares the same behaviours
//! against the C++ original).
//!
//! The module operates on the global `Map`, so every test serialises
//! on `LOCK` and resets through `cnc_iomap_td_reset_global`.

use cnc_iomap_td::*;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

unsafe fn reset() {
    cnc_iomap_td_reset_global();
}

unsafe fn setup_alloc() {
    cnc_iomap_td_alloc_cells();
    cnc_iomap_td_init_cells();
    cnc_iomap_td_stub_reset();
}

unsafe fn new_obj(target: i64, active: bool, id: i32) -> *mut ObjectClass {
    let o = cnc_iomap_td_new_object();
    cnc_iomap_td_object_set(o, 1, target);
    cnc_iomap_td_object_set(o, 0, active as i64);
    cnc_iomap_td_object_set(o, 2, id as i64);
    o
}

#[test]
fn sizes_match_shipped_layout() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        assert_eq!(cnc_iomap_td_mouse_size(), 560);
        assert_eq!(cnc_iomap_td_cell_size(), 88);
    }
}

#[test]
fn cell_should_save_and_roundtrip() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        setup_alloc();
        assert_eq!(cnc_iomap_td_cell_should_save(0), 0);
        cnc_iomap_td_cell_set(5, 0, 1); // Smudge
        assert_eq!(cnc_iomap_td_cell_should_save(5), 1);
        let file = cnc_iomap_td_new_file();
        assert_eq!(cnc_iomap_td_cell_save(5, file), 1);
        assert_eq!(cnc_iomap_td_file_len(file), 88);
        let mut bytes = vec![0u8; 88];
        cnc_iomap_td_file_bytes(file, bytes.as_mut_ptr(), 88);
        let load = cnc_iomap_td_new_file();
        cnc_iomap_td_file_load(load, bytes.as_ptr(), 88);
        assert_eq!(cnc_iomap_td_cell_load(9, load), 1);
        let mut snap = [0i64; 16];
        cnc_iomap_td_cell_snapshot(9, snap.as_mut_ptr(), 16);
        assert_eq!(snap[0], 1); // Smudge survives the roundtrip
    }
}

#[test]
fn cell_code_decode_pointers() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        setup_alloc();
        let occ = new_obj(1001, true, 901);
        let ov0 = new_obj(1002, true, 902);
        let ov1 = new_obj(1003, false, 903);
        let trig = cnc_iomap_td_new_trigger();
        cnc_iomap_td_trigger_set(trig, 7777);
        cnc_iomap_td_cell_set(20, 9, occ as i64);
        cnc_iomap_td_cell_set_overlapper(20, 0, ov0);
        cnc_iomap_td_cell_set_overlapper(20, 1, ov1);
        cnc_iomap_td_cell_set(20, 10, 0x1234); // CTFFlag sentinel
        cnc_iomap_td_cell_set(20, 5, 1); // IsTrigger
        cnc_iomap_td_set_cell_trigger(20, trig);
        cnc_iomap_td_cell_code_pointers(20);
        let mut snap = [0i64; 16];
        cnc_iomap_td_cell_snapshot(20, snap.as_mut_ptr(), 16);
        assert_eq!(snap[9], 1001);
        assert_eq!(snap[10], 1002);
        assert_eq!(snap[11], 1003); // TD codes inactive overlappers too
        assert_eq!(snap[13], 1); // CTFFlag untouched by Code
        assert_eq!(snap[15], 7777); // trigger coded numeric
                                    // Seed decode tables.
        for (target, id) in [(1001i64, 951i64), (1002, 952)] {
            let o = cnc_iomap_td_object(target as i32);
            cnc_iomap_td_object_set(o, 1, target);
            cnc_iomap_td_object_set(o, 0, 1); // active: TD Decode nulls inactive
            cnc_iomap_td_object_set(o, 2, id);
        }
        let t = cnc_iomap_td_trigger(7777);
        cnc_iomap_td_trigger_set(t, 7777);
        cnc_iomap_td_cell_decode_pointers(20);
        cnc_iomap_td_cell_snapshot(20, snap.as_mut_ptr(), 16);
        assert_eq!(snap[9], 1001);
        assert_eq!(snap[10], 1002);
        assert_eq!(snap[11], -1); // inactive table slot 43 nulled by Decode
        assert_eq!(snap[13], -1); // CTFFlag cleared by Decode
        assert_eq!(snap[15], 7777);
        let mut stub = [0i64; 33];
        cnc_iomap_td_stub_snapshot(stub.as_mut_ptr(), 33);
        assert_eq!(stub[6], 3); // As_Object calls: occupier + 2 overlappers
        assert_eq!(stub[8], 1); // one As_Trigger call
    }
}

#[test]
fn mouse_save_load_roundtrip() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        setup_alloc();
        cnc_iomap_td_set_theater(THEATER_WINTER as i32);
        cnc_iomap_td_cell_set(10, 0, 1);
        cnc_iomap_td_cell_set(100, 0, 2);
        cnc_iomap_td_cell_set(4000, 3, 1);
        let file = cnc_iomap_td_new_file();
        assert_eq!(cnc_iomap_td_mouse_save(file), 1);
        let len = cnc_iomap_td_file_len(file);
        // theater(1) + MouseClass(560) + count(4) + 3 cells * (2 + 88)
        assert_eq!(len, 1 + 560 + 4 + 3 * 90);
        let mut bytes = vec![0u8; len as usize];
        cnc_iomap_td_file_bytes(file, bytes.as_mut_ptr(), len);
        assert_eq!(bytes[0], THEATER_WINTER as u8);

        cnc_iomap_td_stub_reset();
        let load = cnc_iomap_td_new_file();
        cnc_iomap_td_file_load(load, bytes.as_ptr(), len);
        assert_eq!(cnc_iomap_td_mouse_load(load), 1);
        assert_eq!(cnc_iomap_td_file_pos(load), len);
        let mut stub = [0i64; 33];
        cnc_iomap_td_stub_snapshot(stub.as_mut_ptr(), 33);
        assert_eq!(stub[0], 1); // Free_Cells
        assert_eq!(stub[1], 1); // Alloc_Cells
        assert_eq!(stub[2], 1); // Init_Cells
        assert_eq!(stub[3], 1); // Init_Theater
        assert_eq!(stub[5], 1); // Reset_Theater_Shapes (theater changed)
        assert_eq!(stub[12], THEATER_WINTER as i64); // LastTheater
        for i in 0..10 {
            assert_eq!(stub[13 + i], 1, "type init {i}");
        }
        let mut snap = [0i64; 16];
        cnc_iomap_td_cell_snapshot(10, snap.as_mut_ptr(), 16);
        assert_eq!(snap[0], 1);
        cnc_iomap_td_cell_snapshot(100, snap.as_mut_ptr(), 16);
        assert_eq!(snap[0], 2);
        cnc_iomap_td_cell_snapshot(4000, snap.as_mut_ptr(), 16);
        assert_eq!(snap[3], 1);
        cnc_iomap_td_cell_snapshot(11, snap.as_mut_ptr(), 16);
        assert_eq!(snap[0], -1); // SMUDGE_NONE default
        let mut map = [0i64; 8];
        cnc_iomap_td_map_snapshot(map.as_mut_ptr(), 8);
        assert_eq!(map[0], THEATER_WINTER as i64);
    }
}

#[test]
fn mouse_load_truncated() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        setup_alloc();
        let empty = cnc_iomap_td_new_file();
        assert_eq!(cnc_iomap_td_mouse_load(empty), 0);
        let one = [THEATER_TEMPERATE as u8];
        let one_file = cnc_iomap_td_new_file();
        cnc_iomap_td_file_load(one_file, one.as_ptr(), 1);
        assert_eq!(cnc_iomap_td_mouse_load(one_file), 0);
    }
}

#[test]
fn display_code_decode_cursor() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        setup_alloc();
        let pend = new_obj(2001, true, 961);
        cnc_iomap_td_set_map_field(0, pend as i64);
        let cursor = [5i16, 6, 7, REFRESH_EOL as i16, 9];
        cnc_iomap_td_set_cursor_size(cursor.as_ptr(), 5);
        cnc_iomap_td_display_code_pointers();
        let mut map = [0i64; 8];
        cnc_iomap_td_map_snapshot(map.as_mut_ptr(), 8);
        assert_eq!(map[1], 2001);
        assert_eq!(map[3], 5);
        assert_eq!(map[4], 6);
        assert_eq!(map[5], 7);
        assert_eq!(map[6], REFRESH_EOL as i64);
        assert_eq!(map[7], 0);
        // Map chain flagged every cell.
        let mut snap = [0i64; 16];
        cnc_iomap_td_cell_snapshot(0, snap.as_mut_ptr(), 16);
        assert_eq!(snap[14], 1);
        // Decode.
        let o = cnc_iomap_td_object(2001);
        cnc_iomap_td_object_set(o, 1, 2001);
        cnc_iomap_td_object_set(o, 2, 971);
        cnc_iomap_td_display_decode_pointers();
        cnc_iomap_td_map_snapshot(map.as_mut_ptr(), 8);
        assert_eq!(map[1], 2001);
        let mut vals = [0i16; 5];
        assert_eq!(cnc_iomap_td_cursor_values(vals.as_mut_ptr(), 5), 5);
        assert_eq!(vals, [5, 6, 7, REFRESH_EOL as i16, 0]);
    }
}

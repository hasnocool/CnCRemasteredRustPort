//! Parity tests for `cnc_iomap` against the shipped `REDALERT/IOMAP.CPP`
//! expectations (the differential harness in `cpp/harness/iomap_diff.cpp`
//! compares the same behaviours against the C++ original).
//!
//! The module operates on the global `Map`, so every test serialises on
//! `LOCK` and resets through `cnc_iomap_reset_global`.

use cnc_iomap::*;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

unsafe fn reset() {
    cnc_iomap_reset_global();
}

unsafe fn setup_alloc() {
    cnc_iomap_set_map_field(7, MAP_CELL_TOTAL as i64);
    cnc_iomap_alloc_cells();
    cnc_iomap_init_cells();
    cnc_iomap_stub_reset();
}

unsafe fn new_obj(target: i64, active: bool, id: i32) -> *mut ObjectClass {
    let o = cnc_iomap_new_object();
    cnc_iomap_object_set(o, 1, target);
    cnc_iomap_object_set(o, 0, active as i64);
    cnc_iomap_object_set(o, 2, id as i64);
    o
}

#[test]
fn sizes_match_shipped_layout() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        assert_eq!(cnc_iomap_mouse_size(), 1608);
        assert_eq!(cnc_iomap_cell_size(), 80);
    }
}

#[test]
fn cell_should_save_and_roundtrip() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        setup_alloc();
        assert_eq!(cnc_iomap_cell_should_save(0), 0);
        cnc_iomap_cell_set(5, 0, 7);
        assert_eq!(cnc_iomap_cell_should_save(5), 1);
        let pipe = cnc_iomap_new_pipe();
        assert_eq!(cnc_iomap_cell_save(5, pipe), 1);
        assert_eq!(cnc_iomap_pipe_len(pipe), 80);
        let mut bytes = vec![0u8; 80];
        cnc_iomap_pipe_bytes(pipe, bytes.as_mut_ptr(), 80);
        let straw = cnc_iomap_new_straw();
        cnc_iomap_straw_load(straw, bytes.as_ptr(), 80);
        assert_eq!(cnc_iomap_cell_load(9, straw), 1);
        let mut snap = [0i64; 16];
        cnc_iomap_cell_snapshot(9, snap.as_mut_ptr(), 16);
        assert_eq!(snap[0], 7);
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
        cnc_iomap_cell_set(20, 1, occ as i64);
        cnc_iomap_cell_set_overlapper(20, 0, ov0);
        cnc_iomap_cell_set_overlapper(20, 1, ov1);
        cnc_iomap_cell_set(20, 2, 0x1234);
        cnc_iomap_cell_code_pointers(20);
        let mut snap = [0i64; 16];
        cnc_iomap_cell_snapshot(20, snap.as_mut_ptr(), 16);
        assert_eq!(snap[1], 1001);
        assert_eq!(snap[2], 1002);
        assert_eq!(snap[3], -1); // inactive overlapper cleared
        assert_eq!(snap[8], 0x1234); // CTFFlag untouched by Code
                                     // Seed decode table.
        for (target, id) in [(1001i64, 951i64), (1002, 952)] {
            let o = cnc_iomap_object(target as i32);
            cnc_iomap_object_set(o, 1, target);
            cnc_iomap_object_set(o, 2, id);
        }
        cnc_iomap_cell_decode_pointers(20);
        cnc_iomap_cell_snapshot(20, snap.as_mut_ptr(), 16);
        assert_eq!(snap[1], 1001);
        assert_eq!(snap[2], 1002);
        assert_eq!(snap[8], 0); // CTFFlag cleared by Decode
        let mut stub = [0i64; 32];
        cnc_iomap_stub_snapshot(stub.as_mut_ptr(), 32);
        assert_eq!(stub[6], 2); // two As_Object calls
    }
}

#[test]
fn mouse_save_load_roundtrip() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        setup_alloc();
        cnc_iomap_set_map_field(0, 3);
        cnc_iomap_set_map_field(1, 4);
        cnc_iomap_set_map_field(2, 90);
        cnc_iomap_set_map_field(3, 80);
        cnc_iomap_set_map_field(5, 128);
        cnc_iomap_set_map_field(6, 128);
        cnc_iomap_set_map_field(7, MAP_CELL_TOTAL as i64);
        cnc_iomap_set_map_field(4, 555);
        cnc_iomap_set_scen_theater(THEATER_SNOW as i32);
        cnc_iomap_cell_set(10, 0, 11);
        cnc_iomap_cell_set(16000, 0, 12);
        let pipe = cnc_iomap_new_pipe();
        assert_eq!(cnc_iomap_mouse_save(pipe), 1);
        let len = cnc_iomap_pipe_len(pipe);
        // theater(1) + MouseClass(1608) + count(4) + 2 cells * (2 + 80)
        assert_eq!(len, 1 + 1608 + 4 + 2 * 82);
        let mut bytes = vec![0u8; len as usize];
        cnc_iomap_pipe_bytes(pipe, bytes.as_mut_ptr(), len);
        assert_eq!(bytes[0], THEATER_SNOW as u8);

        // Load back (Load frees/reallocs the cell array itself).
        cnc_iomap_stub_reset();
        let straw = cnc_iomap_new_straw();
        cnc_iomap_straw_load(straw, bytes.as_ptr(), len);
        assert_eq!(cnc_iomap_mouse_load(straw), 1);
        assert_eq!(cnc_iomap_straw_pos(straw), len);
        let mut stub = [0i64; 32];
        cnc_iomap_stub_snapshot(stub.as_mut_ptr(), 32);
        assert_eq!(stub[0], 1); // Free_Cells
        assert_eq!(stub[1], 1); // Alloc_Cells
        assert_eq!(stub[2], 1); // Init_Cells
        assert_eq!(stub[3], 1); // Init_Theater
        assert_eq!(stub[5], 1); // Reset_Theater_Shapes (WIN32)
        assert_eq!(stub[8], THEATER_SNOW as i64); // LastTheater
        for i in 0..11 {
            assert_eq!(stub[10 + i], 1, "type init {i}");
        }
        let mut snap = [0i64; 16];
        cnc_iomap_cell_snapshot(10, snap.as_mut_ptr(), 16);
        assert_eq!(snap[0], 11);
        cnc_iomap_cell_snapshot(16000, snap.as_mut_ptr(), 16);
        assert_eq!(snap[0], 12);
        cnc_iomap_cell_snapshot(11, snap.as_mut_ptr(), 16);
        assert_eq!(snap[0], 0);
        // Init_Cells zeroes TotalValue during Load.
        let mut map = [0i64; 16];
        cnc_iomap_map_snapshot(map.as_mut_ptr(), 16);
        assert_eq!(map[0], 3);
        assert_eq!(map[4], 0);
    }
}

#[test]
fn mouse_load_truncated() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        setup_alloc();
        let straw = cnc_iomap_new_straw();
        assert_eq!(cnc_iomap_mouse_load(straw), 0);
        let one = [THEATER_TEMPERATE as u8];
        let straw2 = cnc_iomap_new_straw();
        cnc_iomap_straw_load(straw2, one.as_ptr(), 1);
        assert_eq!(cnc_iomap_mouse_load(straw2), 0);
    }
}

#[test]
fn display_code_decode_cursor() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        setup_alloc();
        let pend = new_obj(2001, true, 961);
        cnc_iomap_set_map_field(8, pend as i64);
        let cursor = [5i16, 6, 7, REFRESH_EOL as i16, 9];
        cnc_iomap_set_cursor_size(cursor.as_ptr(), 5);
        cnc_iomap_display_code_pointers();
        let mut map = [0i64; 16];
        cnc_iomap_map_snapshot(map.as_mut_ptr(), 16);
        assert_eq!(map[8], 2001);
        assert_eq!(map[10], 5);
        assert_eq!(map[11], 6);
        assert_eq!(map[12], 7);
        assert_eq!(map[13], REFRESH_EOL as i64);
        assert_eq!(map[14], 0);
        // Map chain flagged every cell.
        let mut snap = [0i64; 16];
        cnc_iomap_cell_snapshot(0, snap.as_mut_ptr(), 16);
        assert_eq!(snap[9], 1);
        // Decode.
        let o = cnc_iomap_object(2001);
        cnc_iomap_object_set(o, 1, 2001);
        cnc_iomap_object_set(o, 2, 971);
        cnc_iomap_display_decode_pointers();
        cnc_iomap_map_snapshot(map.as_mut_ptr(), 16);
        assert_eq!(map[8], 2001);
        let mut vals = [0i16; 5];
        assert_eq!(cnc_iomap_cursor_values(vals.as_mut_ptr(), 5), 5);
        assert_eq!(vals, [5, 6, 7, REFRESH_EOL as i16, 0]);
    }
}

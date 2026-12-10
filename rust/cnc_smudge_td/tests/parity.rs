//! Parity tests for the Tiberian Dawn `SmudgeClass` translation.
//!
//! Every expectation is read off the shipped unit and its closure:
//! `SMUDGE.CPP:104-405`, `SDATA.CPP:49-197`, `DEFINES.H:193-220,2041-2050,
//! 1385-1403,655-670`, and `CELL.CPP:1606-1628`.

use std::ffi::CStr;
use std::sync::{Mutex, MutexGuard};

use cnc_smudge_td::*;

static LOCK: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    LOCK.lock().unwrap()
}

fn run<F: FnOnce() + Send + 'static>(f: F) {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

fn reset() {
    pool_init(256);
    world_reset(true, 0);
}

fn cell(index: i32) -> CellSnapshot {
    cnc_smudge_td::cell_snapshot(index)
}

fn set_cell(index: i32) {
    cnc_smudge_td::cell_set(
        index,
        255,
        0,
        OVERLAY_NONE,
        0,
        SMUDGE_NONE,
        0,
        HOUSE_NONE,
        0,
    );
}

#[test]
fn constants_are_shipped() {
    run(|| {
        let _guard = serial();
        assert_eq!(RTTI_SMUDGE, 17);
        assert_eq!(MARK_UP, 0);
        assert_eq!(MARK_DOWN, 1);
        assert_eq!(SMUDGE_NONE, -1);
        assert_eq!(SMUDGE_CRATER1, 0);
        assert_eq!(SMUDGE_BIB1, 12);
        assert_eq!(SMUDGE_COUNT, 15);
        assert_eq!(HOUSE_NONE, -1);
        assert_eq!(OVERLAY_NONE, -1);
        assert_eq!(MAP_CELL_W, 128);
        assert_eq!(MAP_CELL_H, 128);
        assert_eq!(MAP_CELL_TOTAL, 16384);
    });
}

#[test]
fn type_records_are_shipped() {
    run(|| {
        let _guard = serial();
        reset();
        let types = unsafe { smudge_types_mut() };
        assert_eq!(types[0].Width, 1);
        assert_eq!(types[0].Height, 1);
        assert_eq!(types[0].IsCrater, 1);
        assert_eq!(types[0].IsBib, 0);
        assert_eq!(
            unsafe { CStr::from_ptr(types[0].IniName.as_ptr()) }.to_bytes(),
            b"CR1"
        );
        assert_eq!(types[6].IsCrater, 0);
        assert_eq!(types[12].Width, 4);
        assert_eq!(types[12].Height, 2);
        assert_eq!(types[12].IsBib, 1);
        assert_eq!(types[14].Width, 2);
        assert_eq!(types[14].Height, 2);
    });
}

#[test]
fn pool_allocation_and_init() {
    run(|| {
        let _guard = serial();
        reset();
        assert_eq!(unsafe { cnc_smudge_pool_active() }, 0);
        let a = unsafe { cnc_smudge_pool_alloc() };
        let b = unsafe { cnc_smudge_pool_alloc() };
        assert!(!a.is_null());
        assert!(!b.is_null());
        assert_eq!(unsafe { cnc_smudge_pool_id(a) }, 0);
        assert_eq!(unsafe { cnc_smudge_pool_id(b) }, 1);
        assert_eq!(unsafe { cnc_smudge_pool_active() }, 2);
        init();
        assert_eq!(unsafe { cnc_smudge_pool_active() }, 0);
    });
}

#[test]
fn crater_marks_its_cell_and_deletes_itself() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        set_cell(index);
        let object = make(SMUDGE_CRATER1, cell_coord(index), HOUSE_NONE);
        assert!(!object.is_null());
        let c = cell(index);
        assert_eq!(c.Smudge, SMUDGE_CRATER1);
        assert_eq!(c.SmudgeData, 0);
        assert_eq!(c.Owner, HOUSE_NONE);
        assert_eq!(c.RedrawCount, 1);
        assert_eq!(unsafe { cnc_smudge_pool_active() }, 0);
    });
}

#[test]
fn crater_deepens_an_existing_crater() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        cell_set(
            index,
            255,
            0,
            OVERLAY_NONE,
            0,
            SMUDGE_CRATER1,
            0,
            HOUSE_NONE,
            0,
        );
        make(SMUDGE_CRATER1, cell_coord(index), HOUSE_NONE);
        let c = cell(index);
        assert_eq!(c.Smudge, SMUDGE_CRATER1);
        assert_eq!(c.SmudgeData, 1);
    });
}

#[test]
fn bib_marks_its_four_by_two_cells() {
    run(|| {
        let _guard = serial();
        reset();
        let base = 20 + 6 * MAP_CELL_W;
        for h in 0..2 {
            for w in 0..4 {
                set_cell(base + w + h * MAP_CELL_W);
            }
        }
        make(SMUDGE_BIB1, cell_coord(base), 0);
        for h in 0..2 {
            for w in 0..4 {
                let c = cell(base + w + h * MAP_CELL_W);
                assert_eq!(c.Smudge, SMUDGE_BIB1);
                assert_eq!(c.SmudgeData, (w + h * 4) as u8);
                assert_eq!(c.Owner, 0);
                assert_eq!(c.RedrawCount, 1);
            }
        }
    });
}

#[test]
fn disown_clears_the_bib_cells() {
    run(|| {
        let _guard = serial();
        reset();
        let base = 20 + 6 * MAP_CELL_W;
        for h in 0..2 {
            for w in 0..4 {
                set_cell(base + w + h * MAP_CELL_W);
            }
        }
        make(SMUDGE_BIB1, cell_coord(base), 0);
        let bib = make(SMUDGE_BIB1, -1i32 as u32, HOUSE_NONE);
        unsafe { cnc_smudge_disown(bib, base as i16) };
        for h in 0..2 {
            for w in 0..4 {
                let c = cell(base + w + h * MAP_CELL_W);
                assert_eq!(c.Smudge, SMUDGE_NONE);
                assert_eq!(c.SmudgeData, 0);
                assert_eq!(c.Owner, HOUSE_NONE);
            }
        }
    });
}

#[test]
fn read_ini_places_a_crater() {
    run(|| {
        let _guard = serial();
        reset();
        let mut buffer = vec![0u8; 70000];
        buffer[..25].copy_from_slice(b"[SMUDGE]\r\n010=CR1,266,0\r\n");
        unsafe { cnc_smudge_read_ini(buffer.as_mut_ptr() as *mut std::ffi::c_char) };
        let c = cell(266);
        assert_eq!(c.Smudge, SMUDGE_CRATER1);
        assert_eq!(c.SmudgeData, 0);
    });
}

#[test]
fn write_ini_round_trips_non_bib_cells() {
    run(|| {
        let _guard = serial();
        reset();
        cell_set(
            100,
            255,
            0,
            OVERLAY_NONE,
            0,
            SMUDGE_CRATER1,
            0,
            HOUSE_NONE,
            0,
        );
        cell_set(
            101,
            255,
            0,
            OVERLAY_NONE,
            0,
            SMUDGE_SCORCH1,
            0,
            HOUSE_NONE,
            0,
        );
        cell_set(102, 255, 0, OVERLAY_NONE, 0, SMUDGE_BIB1, 3, 0, 0);
        let mut buffer = vec![0u8; 70000];
        unsafe { cnc_smudge_write_ini(buffer.as_mut_ptr() as *mut std::ffi::c_char) };
        let text = String::from_utf8_lossy(&buffer);
        assert!(text.contains("[SMUDGE]\r\n"));
        assert!(text.contains("100=CR1,100,0\r\n"));
        assert!(text.contains("101=SC1,101,0\r\n"));
        assert!(!text.contains("102="));
    });
}

#[test]
fn mark_up_on_a_limbo_object_is_false() {
    run(|| {
        let _guard = serial();
        reset();
        let object = make(SMUDGE_SCORCH1, -1i32 as u32, HOUSE_NONE);
        assert!(!object.is_null());
        assert!(!unsafe { cnc_smudge_mark(object, MARK_UP) });
    });
}

#[test]
fn out_of_radar_cells_are_skipped() {
    run(|| {
        let _guard = serial();
        reset();
        unsafe { cnc_smudge_map_dims(0, 0, 10, 10) };
        let index = 50;
        set_cell(index);
        make(SMUDGE_CRATER1, cell_coord(index), HOUSE_NONE);
        let c = cell(index);
        assert_eq!(c.Smudge, SMUDGE_NONE);
    });
}

#[test]
fn inactive_game_does_not_place_the_smudge() {
    run(|| {
        let _guard = serial();
        reset();
        world_reset(false, 0);
        let index = 10 + 5 * MAP_CELL_W;
        set_cell(index);
        let object = make(SMUDGE_CRATER1, cell_coord(index), HOUSE_NONE);
        assert!(!object.is_null());
        let c = cell(index);
        assert_eq!(c.Smudge, SMUDGE_NONE);
        assert_eq!(unsafe { cnc_smudge_pool_active() }, 0);
    });
}

fn cell_coord(index: i32) -> u32 {
    let x = (index % MAP_CELL_W) as u32;
    let y = (index / MAP_CELL_W) as u32;
    (128u32) | (x << 8) | (128u32 << 16) | (y << 24)
}

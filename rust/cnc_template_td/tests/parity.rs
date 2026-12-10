//! Parity tests for the Tiberian Dawn `TemplateClass` translation.
//!
//! Every expectation is read off the shipped unit and its closure:
//! `TEMPLATE.CPP:86-407`, `DEFINES.H` (the `RTTIType`, `MarkType`,
//! `TemplateType` and `KindType` enumerations), `CELL.CPP` and the
//! `templatestub.h` reductions.

use std::ffi::CStr;
use std::sync::{Mutex, MutexGuard};

use cnc_template_td::*;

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
    cell_snapshot(index)
}

fn set_cell(index: i32) {
    cell_set(index, TEMPLATE_NONE, 0, OVERLAY_NONE, 0, -1, 0, 0, 0, 0);
}

fn cell_coord(index: i32) -> u32 {
    let x = (index % MAP_CELL_W) as u32;
    let y = (index / MAP_CELL_W) as u32;
    (128u32) | (x << 8) | (128u32 << 16) | (y << 24)
}

#[test]
fn constants_are_shipped() {
    run(|| {
        let _guard = serial();
        assert_eq!(RTTI_TEMPLATE, 20);
        assert_eq!(MARK_UP, 0);
        assert_eq!(MARK_DOWN, 1);
        assert_eq!(TEMPLATE_CLEAR1, 0);
        assert_eq!(TEMPLATE_WATER, 1);
        assert_eq!(TEMPLATE_NONE, 255);
        assert_eq!(KIND_TEMPLATE, 7);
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
        let types = unsafe { template_types_mut() };
        assert_eq!(
            unsafe { CStr::from_ptr(types[0].IniName.as_ptr()) }.to_bytes(),
            b"CLEAR1"
        );
        assert_eq!(
            unsafe { CStr::from_ptr(types[1].IniName.as_ptr()) }.to_bytes(),
            b"WATER"
        );
        assert_eq!(
            unsafe { CStr::from_ptr(types[2].IniName.as_ptr()) }.to_bytes(),
            b"WATER2"
        );
        for ty in types.iter().take(3) {
            assert_eq!(ty.Width, 1);
            assert_eq!(ty.Height, 1);
        }
        assert_eq!(types[0].Land, 0);
        assert_eq!(types[1].Land, 2);
        assert_eq!(types[2].Land, 2);
        assert_eq!(types[3].Width, 0);
        assert!(!types[1].ImageData.is_null());
    });
}

#[test]
fn pool_allocation_and_init() {
    run(|| {
        let _guard = serial();
        reset();
        assert_eq!(unsafe { cnc_template_pool_active() }, 0);
        let a = unsafe { cnc_template_pool_alloc() };
        let b = unsafe { cnc_template_pool_alloc() };
        assert!(!a.is_null());
        assert!(!b.is_null());
        assert_eq!(unsafe { cnc_template_pool_id(a) }, 0);
        assert_eq!(unsafe { cnc_template_pool_id(b) }, 1);
        assert_eq!(unsafe { cnc_template_pool_active() }, 2);
        init();
        assert_eq!(unsafe { cnc_template_pool_active() }, 0);
    });
}

#[test]
fn water_marks_its_cell_and_deletes_itself() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        set_cell(index);
        let object = make(TEMPLATE_WATER, index as i16);
        assert!(!object.is_null());
        let c = cell(index);
        assert_eq!(c.TType, TEMPLATE_WATER);
        assert_eq!(c.TIcon, 0);
        assert_eq!(c.Land, 3);
        assert_eq!(c.RedrawCount, 5);
        assert_eq!(c.RecalcCount, 5);
        assert_eq!(unsafe { cnc_template_pool_active() }, 0);
    });
}

#[test]
fn clear1_clears_the_cell() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        cell_set(index, TEMPLATE_WATER, 0, OVERLAY_NONE, 0, -1, 0, 3, 0, 0);
        make(TEMPLATE_CLEAR1, index as i16);
        let c = cell(index);
        assert_eq!(c.TType, TEMPLATE_NONE);
        assert_eq!(c.TIcon, 0);
        assert_eq!(c.Land, 0);
    });
}

#[test]
fn a_forced_lift_clears_a_matching_cell() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        cell_set(index, TEMPLATE_WATER, 0, OVERLAY_NONE, 0, -1, 0, 3, 0, 0);
        let object = make(TEMPLATE_WATER, -1);
        unsafe { force_down(object, cell_coord(index)) };
        assert!(unsafe { mark(object, MARK_UP) });
        let c = cell(index);
        assert_eq!(c.TType, TEMPLATE_NONE);
        assert_eq!(c.TIcon, 0);
        assert_eq!(c.RedrawCount, 1);
        assert_eq!(c.RecalcCount, 1);
        unsafe { cnc_template_pool_free(object) };
    });
}

#[test]
fn a_lift_leaves_a_non_matching_cell_alone() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        cell_set(index, TEMPLATE_WATER, 3, OVERLAY_NONE, 0, -1, 0, 3, 0, 0);
        let object = make(TEMPLATE_WATER, -1);
        unsafe { force_down(object, cell_coord(index)) };
        assert!(unsafe { mark(object, MARK_UP) });
        let c = cell(index);
        assert_eq!(c.TType, TEMPLATE_WATER);
        assert_eq!(c.TIcon, 3);
        unsafe { cnc_template_pool_free(object) };
    });
}

#[test]
fn as_target_encodes_the_kind_and_pool_index() {
    run(|| {
        let _guard = serial();
        reset();
        let object = make(TEMPLATE_WATER, -1);
        assert_eq!(unsafe { cnc_template_pool_id(object) }, 0);
        assert_eq!(unsafe { as_target(object) }, 28672);
        unsafe { cnc_template_pool_free(object) };
    });
}

#[test]
fn a_two_by_one_type_marks_both_cells() {
    run(|| {
        let _guard = serial();
        reset();
        type_set(3, 2, 1, 0, c"TEST");
        set_cell(300);
        set_cell(301);
        make(3, 300);
        let first = cell(300);
        let second = cell(301);
        assert_eq!(first.TType, 3);
        assert_eq!(first.TIcon, 0);
        assert_eq!(first.Land, 3);
        assert_eq!(second.TType, 3);
        assert_eq!(second.TIcon, 1);
        assert_eq!(second.Land, 3);
        assert_eq!(cell(302).TType, TEMPLATE_NONE);
    });
}

#[test]
fn read_ini_places_a_water_template() {
    run(|| {
        let _guard = serial();
        reset();
        let mut buffer = vec![0u8; 70000];
        let ini = b"[TEMPLATE]\r\n266=WATER,266,0\r\n";
        buffer[..ini.len()].copy_from_slice(ini);
        read_ini(&mut buffer);
        let c = cell(266);
        assert_eq!(c.TType, TEMPLATE_WATER);
        assert_eq!(c.TIcon, 0);
        assert_eq!(c.Land, 3);
        assert_eq!(unsafe { cnc_template_pool_active() }, 0);
    });
}

#[test]
fn write_ini_writes_first_icons_only() {
    run(|| {
        let _guard = serial();
        reset();
        cell_set(100, TEMPLATE_WATER, 0, OVERLAY_NONE, 0, -1, 0, 3, 0, 0);
        cell_set(101, TEMPLATE_WATER, 1, OVERLAY_NONE, 0, -1, 0, 3, 0, 0);
        set_cell(102);
        let mut buffer = vec![0u8; 70000];
        write_ini(&mut buffer);
        let text = String::from_utf8_lossy(&buffer);
        assert!(text.contains("[TEMPLATE]\r\n"));
        assert!(text.contains("100=WATER\r\n"));
        assert!(!text.contains("101="));
        assert!(!text.contains("102="));
    });
}

#[test]
fn mark_up_on_a_limbo_object_is_false() {
    run(|| {
        let _guard = serial();
        reset();
        let object = make(TEMPLATE_WATER, -1);
        assert!(!unsafe { mark(object, MARK_UP) });
        unsafe { cnc_template_pool_free(object) };
    });
}

#[test]
fn out_of_radar_cells_are_skipped() {
    run(|| {
        let _guard = serial();
        reset();
        unsafe { cnc_template_map_dims(0, 0, 10, 10) };
        set_cell(50);
        make(TEMPLATE_WATER, 50);
        assert_eq!(cell(50).TType, TEMPLATE_NONE);
        assert_eq!(unsafe { cnc_template_pool_active() }, 0);
    });
}

#[test]
fn inactive_game_does_not_place_the_template() {
    run(|| {
        let _guard = serial();
        reset();
        world_reset(false, 0);
        let index = 10 + 5 * MAP_CELL_W;
        set_cell(index);
        let object = make(TEMPLATE_WATER, index as i16);
        assert!(!object.is_null());
        assert_eq!(cell(index).TType, TEMPLATE_NONE);
        assert_eq!(unsafe { cnc_template_pool_active() }, 1);
        unsafe { cnc_template_pool_free(object) };
    });
}

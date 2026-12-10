//! Parity tests for the Tiberian Dawn `OverlayClass` translation.
//!
//! Every expectation is read off the shipped unit and its closure:
//! `OVERLAY.CPP:86-428`, `ODATA.CPP:51-595` (the type records), `DEFINES.H`
//! (`RTTIType`, `MarkType`, `OverlayType`, `LandType`, `GameType`),
//! `CELL.CPP:430-470` and the `overlaystub.h` reductions.

use std::ffi::CStr;
use std::sync::{Mutex, MutexGuard};

use cnc_overlay_td::*;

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
    pool_init(OVERLAY_MAX);
    world_reset(true, 0);
    game_type(GAME_NORMAL);
    special_gross(false);
}

fn cell(index: i32) -> CellSnapshot {
    cell_snapshot(index)
}

fn set_cell(index: i32) {
    cell_set(index, OVERLAY_NONE, 0, HOUSE_NONE, -1, 0, 0);
}

#[test]
fn constants_are_shipped() {
    run(|| {
        let _guard = serial();
        assert_eq!(RTTI_OVERLAY, 15);
        assert_eq!(MARK_UP, 0);
        assert_eq!(MARK_DOWN, 1);
        assert_eq!(OVERLAY_NONE, -1);
        assert_eq!(OVERLAY_CONCRETE, 0);
        assert_eq!(OVERLAY_SANDBAG_WALL, 1);
        assert_eq!(OVERLAY_ROAD, 18);
        assert_eq!(OVERLAY_SQUISH, 19);
        assert_eq!(OVERLAY_FLAG_SPOT, 27);
        assert_eq!(OVERLAY_WOOD_CRATE, 28);
        assert_eq!(OVERLAY_STEEL_CRATE, 29);
        assert_eq!(OVERLAY_COUNT, 30);
        assert_eq!(HOUSE_NONE, -1);
        assert_eq!(GAME_NORMAL, 0);
        assert_eq!(OVERLAY_MAX, 1);
        assert_eq!(MAP_CELL_W, 128);
        assert_eq!(MAP_CELL_TOTAL, 16384);
    });
}

#[test]
fn type_records_are_shipped() {
    run(|| {
        let _guard = serial();
        reset();
        let types = unsafe { overlay_types_mut() };
        assert_eq!(
            unsafe { CStr::from_ptr(types[0].IniName.as_ptr()) }.to_bytes(),
            b"CONC"
        );
        assert_eq!(types[0].Land, 1);
        assert_eq!(types[0].IsWall, false);
        assert_eq!(
            unsafe { CStr::from_ptr(types[1].IniName.as_ptr()) }.to_bytes(),
            b"SBAG"
        );
        assert_eq!(types[1].Land, 4);
        assert_eq!(types[1].IsWall, true);
        assert_eq!(
            unsafe { CStr::from_ptr(types[6].IniName.as_ptr()) }.to_bytes(),
            b"TI1"
        );
        assert_eq!(types[6].Land, 5);
        assert_eq!(
            unsafe { CStr::from_ptr(types[18].IniName.as_ptr()) }.to_bytes(),
            b"ROAD"
        );
        assert_eq!(types[18].Land, 1);
        assert_eq!(
            unsafe { CStr::from_ptr(types[19].IniName.as_ptr()) }.to_bytes(),
            b"SQUISH"
        );
        assert_eq!(types[19].Land, 0);
        assert_eq!(
            unsafe { CStr::from_ptr(types[28].IniName.as_ptr()) }.to_bytes(),
            b"WCRATE"
        );
        assert_eq!(types[28].IsCrate, true);
        assert_eq!(
            unsafe { CStr::from_ptr(types[29].IniName.as_ptr()) }.to_bytes(),
            b"SCRATE"
        );
        assert_eq!(types[29].IsCrate, true);
        assert_eq!(types[2].IsCrushable, true);
        assert_eq!(types[20].IsCrushable, true);
    });
}

#[test]
fn the_pool_is_transitory() {
    run(|| {
        let _guard = serial();
        reset();
        assert_eq!(unsafe { cnc_overlay_pool_active() }, 0);
        let a = unsafe { cnc_overlay_pool_alloc() };
        let b = unsafe { cnc_overlay_pool_alloc() };
        assert!(!a.is_null());
        assert!(b.is_null());
        assert_eq!(unsafe { cnc_overlay_pool_active() }, 1);
        unsafe { cnc_overlay_pool_free(a) };
        assert_eq!(unsafe { cnc_overlay_pool_active() }, 0);
    });
}

#[test]
fn init_clears_the_pool() {
    run(|| {
        let _guard = serial();
        reset();
        let a = unsafe { cnc_overlay_pool_alloc() };
        assert!(!a.is_null());
        init();
        assert_eq!(unsafe { cnc_overlay_pool_active() }, 0);
    });
}

#[test]
fn road_marks_its_cell() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        set_cell(index);
        make(OVERLAY_ROAD, index as i16, HOUSE_NONE);
        let c = cell(index);
        assert_eq!(c.Overlay, OVERLAY_ROAD);
        assert_eq!(c.OverlayData, 0);
        assert_eq!(c.Land, 0);
        assert_eq!(c.RedrawCount, 1);
        assert_eq!(c.RecalcCount, 0);
        assert_eq!(unsafe { cnc_overlay_pool_active() }, 0);
    });
}

#[test]
fn road_upgrades_a_half_built_road() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        cell_set(index, OVERLAY_ROAD, 0, HOUSE_NONE, -1, 0, 1);
        make(OVERLAY_ROAD, index as i16, HOUSE_NONE);
        let c = cell(index);
        assert_eq!(c.Overlay, OVERLAY_ROAD);
        assert_eq!(c.OverlayData, 1);
    });
}

#[test]
fn wall_marks_its_cell_and_owns_it() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        set_cell(index);
        make(OVERLAY_SANDBAG_WALL, index as i16, 0);
        let c = cell(index);
        assert_eq!(c.Overlay, OVERLAY_SANDBAG_WALL);
        assert_eq!(c.OverlayData, 0);
        assert_eq!(c.Owner, 0);
        assert_eq!(c.Land, 4);
        assert_eq!(c.RedrawCount, 1);
        assert_eq!(c.RecalcCount, 1);
        assert_eq!(c.WallUpdateCount, 1);
        assert_eq!(unsafe { cnc_overlay_pool_active() }, 0);
    });
}

#[test]
fn a_wall_on_rock_is_refused() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        cell_set(index, OVERLAY_NONE, 0, HOUSE_NONE, -1, 0, 3);
        make(OVERLAY_SANDBAG_WALL, index as i16, HOUSE_NONE);
        let c = cell(index);
        assert_eq!(c.Overlay, OVERLAY_NONE);
        assert_eq!(c.Land, 3);
        assert_eq!(c.RedrawCount, 0);
        assert_eq!(unsafe { cnc_overlay_pool_active() }, 0);
    });
}

#[test]
fn a_wall_on_a_flag_spot_is_refused() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        cell_set(index, OVERLAY_FLAG_SPOT, 0, HOUSE_NONE, -1, 0, 0);
        make(OVERLAY_SANDBAG_WALL, index as i16, HOUSE_NONE);
        let c = cell(index);
        assert_eq!(c.Overlay, OVERLAY_FLAG_SPOT);
        assert_eq!(c.RedrawCount, 0);
    });
}

#[test]
fn a_crate_counts_itself() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        set_cell(index);
        make(OVERLAY_WOOD_CRATE, index as i16, HOUSE_NONE);
        let c = cell(index);
        assert_eq!(c.Overlay, OVERLAY_WOOD_CRATE);
        assert_eq!(c.OverlayData, 0);
        assert_eq!(crate_count(), 1);
        assert_eq!(c.RecalcCount, 1);
    });
}

#[test]
fn a_squish_is_hidden_unless_gross() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        set_cell(index);
        make(OVERLAY_SQUISH, index as i16, HOUSE_NONE);
        let c = cell(index);
        assert_eq!(c.Overlay, OVERLAY_NONE);
        assert_eq!(c.RedrawCount, 1);
        assert_eq!(c.RecalcCount, 1);
    });
}

#[test]
fn tiberium_sets_the_overlay_data() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        set_cell(index);
        make(6, index as i16, HOUSE_NONE);
        let c = cell(index);
        assert_eq!(c.Overlay, 6);
        assert_eq!(c.OverlayData, 0);
        assert_eq!(c.Land, 5);
        assert_eq!(c.TiberiumAdjustCount, 1);

        set_cell(index);
        set_cell(index + 1);
        cell_set(index + 1, 6, 0, HOUSE_NONE, -1, 0, 5);
        make(6, index as i16, HOUSE_NONE);
        let c = cell(index);
        assert_eq!(c.Overlay, 6);
        assert_eq!(c.OverlayData, 1);
    });
}

#[test]
fn concrete_marks_its_cell_and_the_neighbours() {
    run(|| {
        let _guard = serial();
        reset();
        let index = 10 + 5 * MAP_CELL_W;
        set_cell(index);
        set_cell(index + 1);
        make(OVERLAY_CONCRETE, index as i16, HOUSE_NONE);
        let c = cell(index);
        assert_eq!(c.Overlay, OVERLAY_CONCRETE);
        assert_eq!(c.OverlayData, 0);
        assert_eq!(c.Land, 1);
        assert_eq!(c.RedrawCount, 1);
        assert_eq!(c.RecalcCount, 1);
        assert_eq!(c.ConcreteCalcCount, 1);
        assert_eq!(cell(index + 1).Overlay, OVERLAY_NONE);
        assert_eq!(cell(index + 1).ConcreteCalcCount, 1);
        assert_eq!(unsafe { cnc_overlay_pool_active() }, 0);
    });
}

#[test]
fn read_ini_places_an_overlay() {
    run(|| {
        let _guard = serial();
        reset();
        let mut buffer = vec![0u8; 70000];
        let ini = b"[OVERLAY]\r\n266=CONC\r\n";
        buffer[..ini.len()].copy_from_slice(ini);
        read_ini(&mut buffer);
        let c = cell(266);
        assert_eq!(c.Overlay, OVERLAY_CONCRETE);
        assert_eq!(c.Land, 1);
        assert_eq!(unsafe { cnc_overlay_pool_active() }, 0);
    });
}

#[test]
fn read_ini_skips_crates_in_multiplayer() {
    run(|| {
        let _guard = serial();
        reset();
        game_type(1);
        let mut buffer = vec![0u8; 70000];
        let ini = b"[OVERLAY]\r\n266=WCRATE\r\n";
        buffer[..ini.len()].copy_from_slice(ini);
        read_ini(&mut buffer);
        assert_eq!(cell(266).Overlay, OVERLAY_NONE);
        game_type(GAME_NORMAL);
    });
}

#[test]
fn read_ini_skips_the_map_edges() {
    run(|| {
        let _guard = serial();
        reset();
        let mut buffer = vec![0u8; 70000];
        let ini = b"[OVERLAY]\r\n10=CONC\r\n";
        buffer[..ini.len()].copy_from_slice(ini);
        read_ini(&mut buffer);
        assert_eq!(cell(10).Overlay, OVERLAY_NONE);
    });
}

#[test]
fn write_ini_writes_every_non_none_cell() {
    run(|| {
        let _guard = serial();
        reset();
        cell_set(100, OVERLAY_CONCRETE, 0, HOUSE_NONE, -1, 0, 1);
        cell_set(101, OVERLAY_ROAD, 0, HOUSE_NONE, -1, 0, 1);
        set_cell(102);
        let mut buffer = vec![0u8; 70000];
        write_ini(&mut buffer);
        let text = String::from_utf8_lossy(&buffer);
        assert!(text.contains("[OVERLAY]\r\n"));
        assert!(text.contains("100=CONC\r\n"));
        assert!(text.contains("101=ROAD\r\n"));
        assert!(!text.contains("102="));
    });
}

#[test]
fn mark_up_on_a_limbo_object_is_false() {
    run(|| {
        let _guard = serial();
        reset();
        let object = make(OVERLAY_CONCRETE, -1, HOUSE_NONE);
        assert!(!mark(object, MARK_UP));
        unsafe { cnc_overlay_pool_free(object) };
    });
}

#[test]
fn an_inactive_game_leaves_the_overlay_in_limbo() {
    run(|| {
        let _guard = serial();
        reset();
        world_reset(false, 0);
        let index = 10 + 5 * MAP_CELL_W;
        set_cell(index);
        let object = make(OVERLAY_CONCRETE, index as i16, HOUSE_NONE);
        assert!(!object.is_null());
        assert_eq!(cell(index).Overlay, OVERLAY_NONE);
        assert_eq!(unsafe { cnc_overlay_pool_active() }, 1);
        let snapshot = object_snapshot(object);
        assert_eq!(snapshot.IsInLimbo, 1);
        assert_eq!(snapshot.ClassType, OVERLAY_CONCRETE as i32);
        unsafe { cnc_overlay_pool_free(object) };
    });
}

// read off the shipped function, not guessed
//
// `REDALERT/OVERLAY.CPP` (seven out-of-line members) and `OVERLAY.H` (the
// inline constructor, destructor and predicates), with the closure supplied by
// `cpp/extracted/overlay/overlaystub.h`. The expectations are the shipped
// ones: `RTTI_OVERLAY` 15, the overlay numbering (`OVERLAY_NONE` -1,
// `OVERLAY_WOOD_CRATE` 21, `OVERLAY_STEEL_CRATE` 22, `OVERLAY_WATER_CRATE` 24),
// the locomotion numbering (`SPEED_TRACK` 1, `SPEED_FLOAT` 4), `LAND_TIBERIUM`
// 5, the 128 by 128 map, the pool's first-false-flag arithmetic, and the
// `Mark(MARK_DOWN)` sequence: clarity check, cell write, redraw, wall update or
// tiberium step, recalculation, overlap hook, self-delete.

use cnc_overlay::*;

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn xy(x: i32, y: i32) -> i32 {
    (x & 0x7F) | ((y & 0x7F) << 7)
}

fn cell_coord(cell: i32) -> u32 {
    let x = (cell & 0x7F) as u32;
    let y = ((cell >> 7) & 0x7F) as u32;
    128 | (x << 8) | (128 << 16) | (y << 24)
}

const CELL_A: i32 = 1290; // XY_Cell(10, 10)
const CELL_B: i32 = 645; // XY_Cell(5, 5)

/// A fresh world: empty pool of 512 slots, no scenario-init, normal game,
/// 128 by 128 map, every cell clear and `OVERLAY_NONE`.
unsafe fn fresh(ini_format: i32, session: i32, scenario_init: i32) {
    cnc_overlay_pool_init(512);
    cnc_overlay_world_reset(1, scenario_init, ini_format, session);
}

fn snapshot(object: *const OverlayClass) -> (i32, i32, u32, i32, i32, i32, i32, i32) {
    unsafe {
        (
            cnc_overlay_rtti(object),
            cnc_overlay_id(object),
            cnc_overlay_coord(object),
            cnc_overlay_is_active(object),
            cnc_overlay_is_down(object),
            cnc_overlay_is_in_limbo(object),
            cnc_overlay_class_type(object),
            cnc_overlay_pool_active(),
        )
    }
}

#[test]
fn the_shipped_constants_are_the_shipped_values() {
    assert_eq!(RTTI_OVERLAY, 15);
    assert_eq!(RTTI_OVERLAYTYPE, 16);
    assert_eq!(OVERLAY_NONE, -1);
    assert_eq!(OVERLAY_WOOD_CRATE, 21);
    assert_eq!(OVERLAY_STEEL_CRATE, 22);
    assert_eq!(OVERLAY_WATER_CRATE, 24);
    assert_eq!(SPEED_TRACK, 1);
    assert_eq!(SPEED_FLOAT, 4);
    assert_eq!(LAND_TIBERIUM, 5);
    assert_eq!(HOUSE_NONE, -1);
    assert_eq!(MZONE_NORMAL, 0);
    assert_eq!(MZONE_CRUSHER, 1);
    assert_eq!(MAP_CELL_W, 128);
    assert_eq!(MAP_CELL_H, 128);
    assert_eq!(MAP_CELL_TOTAL, 16384);
    assert_eq!(xy(10, 10), CELL_A);
}

#[test]
fn a_fresh_overlay_is_a_pool_slot_with_the_chained_identity() {
    let _serial = serial();
    unsafe {
        fresh(0, GAME_NORMAL as i32, 0);
        cnc_overlay_type_set(7, 7, LAND_CLEAR as i32, 0, 0, 0);
        let object = cnc_overlay_new(7, -1, HOUSE_NONE as i32);
        assert!(!object.is_null());
        // RTTI_OVERLAY 15, the pool slot index, the sentinel coordinate,
        // active and in limbo, with the type read through Class.
        assert_eq!(snapshot(object), (15, 0, 0xFFFF_FFFF, 1, 0, 1, 7, 1));
        assert_eq!(cnc_overlay_is_to_display(object), 0);
        cnc_overlay_delete(object);
        assert_eq!(cnc_overlay_pool_active(), 0);
    }
}

#[test]
fn init_is_free_all() {
    let _serial = serial();
    unsafe {
        fresh(0, GAME_NORMAL as i32, 0);
        cnc_overlay_type_set(1, 1, LAND_CLEAR as i32, 0, 0, 0);
        let a = cnc_overlay_new(1, -1, HOUSE_NONE as i32);
        let b = cnc_overlay_new(1, -1, HOUSE_NONE as i32);
        assert!(!a.is_null() && !b.is_null());
        assert_eq!(cnc_overlay_pool_active(), 2);
        cnc_overlay_init();
        assert_eq!(cnc_overlay_pool_active(), 0);
    }
}

#[test]
fn the_pool_allocates_the_first_false_flag_and_exhausts() {
    let _serial = serial();
    unsafe {
        cnc_overlay_pool_init(2);
        cnc_overlay_world_reset(1, 0, 0, GAME_NORMAL as i32);
        cnc_overlay_type_set(1, 1, LAND_CLEAR as i32, 0, 0, 0);
        let a = cnc_overlay_new(1, -1, HOUSE_NONE as i32);
        let b = cnc_overlay_new(1, -1, HOUSE_NONE as i32);
        let c = cnc_overlay_new(1, -1, HOUSE_NONE as i32);
        assert!(!a.is_null() && !b.is_null());
        assert!(c.is_null());
        assert_eq!(cnc_overlay_id(a), 0);
        assert_eq!(cnc_overlay_id(b), 1);
        assert_eq!(cnc_overlay_pool_active(), 2);
        // Freeing the first slot makes it the next allocation, not slot 2.
        cnc_overlay_delete(a);
        let d = cnc_overlay_new(1, -1, HOUSE_NONE as i32);
        assert_eq!(cnc_overlay_pool_id(d), 0);
        cnc_overlay_delete(b);
        cnc_overlay_delete(d);
        assert_eq!(cnc_overlay_pool_active(), 0);
    }
}

#[test]
fn a_wall_constructor_places_writes_redraws_and_deletes_itself() {
    let _serial = serial();
    unsafe {
        fresh(0, GAME_NORMAL as i32, 1);
        cnc_overlay_type_set(4, 4, LAND_CLEAR as i32, 1, 0, 1);
        cnc_overlay_map_cell_set(
            CELL_A,
            OVERLAY_NONE as i32,
            0,
            HOUSE_NONE as i32,
            LAND_CLEAR as i32,
            1,
            1,
        );
        let object = cnc_overlay_new(4, CELL_A, 2); // HOUSE_USSR
        assert!(!object.is_null());
        assert_eq!(cnc_overlay_pool_active(), 0, "mark-down deleted the object");
        assert_eq!(cnc_overlay_cell_overlay(CELL_A), 4);
        assert_eq!(cnc_overlay_cell_overlay_data(CELL_A), 0);
        assert_eq!(cnc_overlay_cell_redraw(CELL_A), 1);
        assert_eq!(cnc_overlay_cell_recalc(CELL_A), 1);
        assert_eq!(cnc_overlay_cell_wall_updates(CELL_A), 1);
        assert_eq!(
            cnc_overlay_cell_owner(CELL_A),
            2,
            "ToOwn is the constructor's house"
        );
        assert_eq!(cnc_overlay_map_zone_resets(), 1);
        assert_eq!(
            cnc_overlay_map_zone_method(),
            MZONE_NORMAL as i32,
            "a crushable wall resets the normal zone"
        );
        assert_eq!(cnc_overlay_map_overlap_up(), 1);
        assert_eq!(cnc_overlay_map_flag_to_redraw(), 1);
    }
}

#[test]
fn an_uncrushable_wall_resets_both_zones() {
    let _serial = serial();
    unsafe {
        fresh(0, GAME_NORMAL as i32, 1);
        cnc_overlay_type_set(4, 4, LAND_CLEAR as i32, 1, 0, 0);
        cnc_overlay_map_cell_set(
            CELL_A,
            OVERLAY_NONE as i32,
            0,
            HOUSE_NONE as i32,
            LAND_CLEAR as i32,
            1,
            1,
        );
        cnc_overlay_new(4, CELL_A, HOUSE_NONE as i32);
        assert_eq!(
            cnc_overlay_map_zone_method(),
            (MZONE_NORMAL | MZONE_CRUSHER) as i32
        );
    }
}

#[test]
fn a_clear_non_wall_cell_takes_the_overlay_and_tiberium_steps() {
    let _serial = serial();
    unsafe {
        fresh(0, GAME_NORMAL as i32, 0);
        cnc_overlay_type_set(5, OVERLAY_WOOD_CRATE as i32, LAND_TIBERIUM as i32, 0, 1, 0);
        cnc_overlay_map_cell_set(
            CELL_A,
            OVERLAY_NONE as i32,
            0,
            HOUSE_NONE as i32,
            LAND_CLEAR as i32,
            1,
            1,
        );
        cnc_overlay_new(5, CELL_A, HOUSE_NONE as i32);
        assert_eq!(cnc_overlay_cell_overlay(CELL_A), OVERLAY_WOOD_CRATE as i32);
        assert_eq!(cnc_overlay_cell_overlay_data(CELL_A), 1);
        assert_eq!(cnc_overlay_cell_tiberium_adjusts(CELL_A), 1);
        assert_eq!(cnc_overlay_cell_redraw(CELL_A), 1);
        assert_eq!(cnc_overlay_cell_recalc(CELL_A), 1);
        assert_eq!(cnc_overlay_cell_wall_updates(CELL_A), 0);
        assert_eq!(cnc_overlay_cell_owner(CELL_A), HOUSE_NONE as i32);
    }
}

#[test]
fn an_occupied_cell_is_not_overwritten_but_the_object_still_deletes() {
    let _serial = serial();
    unsafe {
        fresh(0, GAME_NORMAL as i32, 0);
        cnc_overlay_type_set(5, 5, LAND_CLEAR as i32, 0, 0, 0);
        cnc_overlay_map_cell_set(CELL_A, 3, 7, 1, LAND_CLEAR as i32, 1, 1);
        cnc_overlay_new(5, CELL_A, HOUSE_NONE as i32);
        assert_eq!(cnc_overlay_cell_overlay(CELL_A), 3);
        assert_eq!(cnc_overlay_cell_overlay_data(CELL_A), 7);
        assert_eq!(cnc_overlay_cell_redraw(CELL_A), 0);
        assert_eq!(cnc_overlay_cell_recalc(CELL_A), 1, "recalc runs regardless");
        assert_eq!(cnc_overlay_map_overlap_up(), 1);
        assert_eq!(cnc_overlay_pool_active(), 0);
    }
}

#[test]
fn scenario_init_overwrites_and_ignores_the_clearance_flag() {
    let _serial = serial();
    unsafe {
        fresh(0, GAME_NORMAL as i32, 1);
        cnc_overlay_type_set(5, 5, LAND_CLEAR as i32, 0, 0, 0);
        cnc_overlay_map_cell_set(CELL_A, 3, 7, 1, LAND_CLEAR as i32, 0, 0);
        cnc_overlay_new(5, CELL_A, HOUSE_NONE as i32);
        assert_eq!(cnc_overlay_cell_overlay(CELL_A), 5);
        assert_eq!(cnc_overlay_cell_overlay_data(CELL_A), 0);
        assert_eq!(cnc_overlay_cell_redraw(CELL_A), 1);
    }
}

#[test]
fn a_blocked_wall_deletes_without_writing() {
    let _serial = serial();
    unsafe {
        fresh(0, GAME_NORMAL as i32, 0);
        cnc_overlay_type_set(4, 4, LAND_CLEAR as i32, 1, 0, 1);
        cnc_overlay_map_cell_set(CELL_A, 3, 7, 1, LAND_CLEAR as i32, 1, 1);
        cnc_overlay_new(4, CELL_A, HOUSE_NONE as i32);
        assert_eq!(cnc_overlay_cell_overlay(CELL_A), 3);
        assert_eq!(cnc_overlay_cell_redraw(CELL_A), 0);
        assert_eq!(cnc_overlay_map_zone_resets(), 0);
        assert_eq!(cnc_overlay_pool_active(), 0);
    }
}

#[test]
fn mark_down_on_a_prepared_object_places_and_deletes() {
    let _serial = serial();
    unsafe {
        fresh(0, GAME_NORMAL as i32, 1);
        cnc_overlay_type_set(6, 6, LAND_CLEAR as i32, 0, 0, 0);
        cnc_overlay_map_cell_set(
            CELL_A,
            OVERLAY_NONE as i32,
            0,
            HOUSE_NONE as i32,
            LAND_CLEAR as i32,
            1,
            1,
        );
        let object = cnc_overlay_new(6, -1, HOUSE_NONE as i32);
        cnc_overlay_prepare_placed(object, cell_coord(CELL_A), 0);
        assert_eq!(
            cnc_overlay_mark(object, MARK_CHANGE),
            0,
            "change before down is refused"
        );
        assert_eq!(cnc_overlay_pool_active(), 1);
        assert_eq!(cnc_overlay_mark(object, MARK_DOWN), 1);
        assert_eq!(cnc_overlay_cell_overlay(CELL_A), 6);
        assert_eq!(cnc_overlay_pool_active(), 0);
        assert_eq!(cnc_overlay_is_in_limbo(object), 1);
        assert_eq!(cnc_overlay_is_down(object), 0);
        assert_eq!(cnc_overlay_is_active(object), 0);
    }
}

#[test]
fn mark_up_clears_down_but_the_overlay_answers_false() {
    let _serial = serial();
    unsafe {
        fresh(0, GAME_NORMAL as i32, 0);
        cnc_overlay_type_set(6, 6, LAND_CLEAR as i32, 0, 0, 0);
        cnc_overlay_map_cell_set(
            CELL_A,
            OVERLAY_NONE as i32,
            0,
            HOUSE_NONE as i32,
            LAND_CLEAR as i32,
            1,
            1,
        );
        let object = cnc_overlay_new(6, -1, HOUSE_NONE as i32);
        cnc_overlay_prepare_placed(object, cell_coord(CELL_A), 1);
        assert_eq!(cnc_overlay_mark(object, MARK_UP), 0);
        assert_eq!(
            cnc_overlay_is_down(object),
            0,
            "the base mark cleared IsDown"
        );
        assert_eq!(cnc_overlay_is_active(object), 1);
        assert_eq!(cnc_overlay_pool_active(), 1, "the overlay object survives");
        assert_eq!(cnc_overlay_cell_overlay(CELL_A), OVERLAY_NONE as i32);
        cnc_overlay_delete(object);
    }
}

#[test]
fn read_ini_decompresses_the_overlay_pack_into_cells() {
    let _serial = serial();
    unsafe {
        fresh(2, GAME_NORMAL as i32, 0);
        cnc_overlay_type_set(7, 7, LAND_CLEAR as i32, 0, 0, 0);
        cnc_overlay_ini_reset();
        let mut pack = [0xFFu8; 16384];
        pack[CELL_A as usize] = 7;
        cnc_overlay_ini_set_pack(pack.as_ptr() as *const std::ffi::c_void, pack.len() as i32);
        cnc_overlay_read_ini();
        assert_eq!(cnc_overlay_cell_overlay(CELL_A), 7);
        assert_eq!(cnc_overlay_cell_redraw(CELL_A), 1);
        assert_eq!(cnc_overlay_cell_recalc(CELL_A), 1);
        assert_eq!(
            cnc_overlay_cell_overlay(5),
            OVERLAY_NONE as i32,
            "the top row is skipped"
        );
        assert_eq!(
            cnc_overlay_pool_active(),
            0,
            "each constructed overlay deletes"
        );
    }
}

#[test]
fn read_ini_skips_crates_in_multiplayer() {
    let _serial = serial();
    unsafe {
        fresh(2, 1, 1);
        cnc_overlay_type_set(
            OVERLAY_STEEL_CRATE as i32,
            OVERLAY_STEEL_CRATE as i32,
            LAND_CLEAR as i32,
            0,
            1,
            0,
        );
        cnc_overlay_ini_reset();
        let mut pack = [0xFFu8; 16384];
        pack[CELL_A as usize] = OVERLAY_STEEL_CRATE as u8;
        cnc_overlay_ini_set_pack(pack.as_ptr() as *const std::ffi::c_void, pack.len() as i32);
        cnc_overlay_read_ini();
        assert_eq!(cnc_overlay_cell_overlay(CELL_A), OVERLAY_NONE as i32);
    }
}

#[test]
fn read_ini_walks_the_legacy_entry_list() {
    let _serial = serial();
    unsafe {
        fresh(0, GAME_NORMAL as i32, 0);
        cnc_overlay_type_set(6, 6, LAND_CLEAR as i32, 1, 0, 1);
        cnc_overlay_ini_reset();
        cnc_overlay_ini_add_entry(c"1290".as_ptr(), 6);
        cnc_overlay_read_ini();
        assert_eq!(cnc_overlay_cell_overlay(CELL_A), 6);
        assert_eq!(cnc_overlay_cell_wall_updates(CELL_A), 1);
    }
}

#[test]
fn a_wall_takes_the_owner_of_the_nearest_building() {
    let _serial = serial();
    unsafe {
        fresh(2, GAME_NORMAL as i32, 0);
        cnc_overlay_type_set(4, 4, LAND_CLEAR as i32, 1, 0, 1);
        cnc_overlay_buildings_reset();
        cnc_overlay_building_set(0, cell_coord(xy(10, 10)), 1); // HOUSE_GREECE
        cnc_overlay_building_set(1, cell_coord(xy(100, 100)), 2); // HOUSE_USSR
        cnc_overlay_buildings_count_set(2);
        cnc_overlay_ini_reset();
        let mut pack = [0xFFu8; 16384];
        pack[CELL_A as usize] = 4;
        cnc_overlay_ini_set_pack(pack.as_ptr() as *const std::ffi::c_void, pack.len() as i32);
        cnc_overlay_read_ini();
        assert_eq!(cnc_overlay_cell_owner(CELL_A), 1);
    }
}

#[test]
fn write_ini_round_trips_every_cell_overlay_byte() {
    let _serial = serial();
    unsafe {
        fresh(2, GAME_NORMAL as i32, 0);
        cnc_overlay_map_cell_set(CELL_A, 7, 0, HOUSE_NONE as i32, LAND_CLEAR as i32, 1, 1);
        cnc_overlay_map_cell_set(CELL_B, 3, 0, HOUSE_NONE as i32, LAND_CLEAR as i32, 1, 1);
        cnc_overlay_ini_reset();
        cnc_overlay_write_ini();
        let mut pack = [0u8; 16384];
        let len = cnc_overlay_ini_pack(
            pack.as_mut_ptr() as *mut std::ffi::c_void,
            pack.len() as i32,
        );
        assert_eq!(len, 16384);
        assert_eq!(pack[CELL_A as usize], 7);
        assert_eq!(pack[CELL_B as usize], 3);
        assert_eq!(pack[0], 0xFF);

        // And the same bytes read back into a reset map restore the cells.
        cnc_overlay_map_cell_set(
            CELL_A,
            OVERLAY_NONE as i32,
            0,
            HOUSE_NONE as i32,
            LAND_CLEAR as i32,
            1,
            1,
        );
        cnc_overlay_map_cell_set(
            CELL_B,
            OVERLAY_NONE as i32,
            0,
            HOUSE_NONE as i32,
            LAND_CLEAR as i32,
            1,
            1,
        );
        cnc_overlay_type_set(7, 7, LAND_CLEAR as i32, 0, 0, 0);
        cnc_overlay_type_set(3, 3, LAND_CLEAR as i32, 0, 0, 0);
        cnc_overlay_read_ini();
        assert_eq!(cnc_overlay_cell_overlay(CELL_A), 7);
        assert_eq!(cnc_overlay_cell_overlay(CELL_B), 3);
    }
}

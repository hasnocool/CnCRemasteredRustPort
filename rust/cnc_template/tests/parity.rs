//! Parity tests for the Red Alert `TemplateClass` migration.
//!
//! Every pinned value is read off the shipped function, not guessed:
//!
//! * `TemplateClass::TemplateClass` chains `ObjectClass(RTTI_TEMPLATE,
//!   Templates.ID(this))`, so a fresh slot is `RTTI_TEMPLATE` **22**
//!   (`DEFINES.H:444`) with its ID equal to the pool slot index and
//!   `Coord` **0xFFFFFFFF** (`ABSTRACT.H:89`).
//! * `TemplateClass::Mark` walks `y*MAP_CELL_W + x` over `Class->Width` by
//!   `Class->Height`, and the map is 128 wide (`DEFINES.H:514-516`), so the
//!   cell number is `Coord_Cell(Coord) + y*128 + x`.
//! * A real icon is a map byte that is not `-1`; a `TEMPLATE_CLEAR1` mark-down
//!   writes `TEMPLATE_NONE`/`0`, not the clear type, and every real mark-down
//!   clears `Smudge` to **-1** and `Overlay` to **-1**
//!   (`DEFINES.H:1523,2217`).
//! * `MARK_UP` clears a cell only when `TType == Class->Type` and
//!   `TIcon == number`; `MARK_DOWN` ends with `delete this`, which frees the
//!   pool slot (`operator delete` clears `IsActive`).
//!
//! The suite serialises on one lock because the crate exposes the shipped
//! globals the same way the game does.

use std::ffi::c_void;
use std::sync::Mutex;

use cnc_template::*;

static LOCK: Mutex<()> = Mutex::new(());

#[repr(C)]
struct IconSet {
    map: i32,
    data: [i8; 16],
}

fn iconset(map_offset: i32, icons: &[i8]) -> IconSet {
    let mut set = IconSet {
        map: map_offset,
        data: [-1; 16],
    };
    for (index, icon) in icons.iter().enumerate() {
        set.data[index] = *icon;
    }
    set
}

fn icon_ptr(set: &IconSet) -> *const c_void {
    set as *const IconSet as *const c_void
}

fn xy_cell(x: i32, y: i32) -> u32 {
    ((x & 0x7F) | ((y & 0x7F) << 7)) as u32
}

fn cell_coord(cell: u32) -> u32 {
    let x = cell & 0x7F;
    let y = (cell >> 7) & 0x7F;
    128 | (x << 8) | (128 << 16) | (y << 24)
}

unsafe fn world_reset(game_active: bool, scenario_init: bool, theater: i32) {
    cnc_template_pool_init(256);
    cnc_template_world_reset(game_active as i32, scenario_init as i32, theater);
    cnc_template_map_set_dims(0, 0, 128, 128);
}

fn setup() -> std::sync::MutexGuard<'static, ()> {
    let guard = LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    unsafe { world_reset(true, false, 0) };
    guard
}

#[test]
fn constants_are_the_shipped_values() {
    assert_eq!(RTTI_TEMPLATE, 22);
    assert_eq!(TEMPLATE_CLEAR1, 0);
    assert_eq!(TEMPLATE_NONE, 65535);
    assert_eq!(MARK_UP, 0);
    assert_eq!(MARK_DOWN, 1);
    assert_eq!(MARK_CHANGE, 2);
    assert_eq!(LAYER_GROUND, 1);
    assert_eq!(MAP_CELL_W, 128);
    assert_eq!(MAP_CELL_H, 128);
    assert_eq!(CELL_LEPTON_W, 256);
    assert_eq!(OVERLAY_NONE, -1);
    assert_eq!(SMUDGE_NONE, -1);
    assert_eq!(LAND_CLEAR, 0);
    assert_eq!(LAND_ROCK, 3);
    assert_eq!(LAND_WALL, 4);
    assert_eq!(LAND_ROUGH, 7);
}

#[test]
fn pool_allocate_sets_active_and_id_is_the_slot() {
    let _guard = setup();
    let set = iconset(4, &[0, 1, 2, 3]);
    unsafe {
        cnc_template_type_set(7, 7, 2, 2, icon_ptr(&set));
        assert_eq!(cnc_template_pool_active(), 0);

        let first = cnc_template_new(7, -1);
        assert!(!first.is_null());
        assert_eq!(cnc_template_pool_id(first), 0, "first slot is ID 0");
        assert_eq!(cnc_template_rtti(first), 22, "RTTI_TEMPLATE from the chain");
        assert_eq!(cnc_template_id(first), 0, "Templates.ID(this)");
        assert_eq!(
            cnc_template_coord(first),
            0xFFFF_FFFF,
            "AbstractClass Coord"
        );
        assert_eq!(
            cnc_template_is_active(first),
            1,
            "operator new sets IsActive"
        );
        assert_eq!(
            cnc_template_is_in_limbo(first),
            1,
            "a fresh object is in limbo"
        );
        assert_eq!(cnc_template_is_down(first), 0);
        assert_eq!(cnc_template_class_type(first), 7);
        assert_eq!(cnc_template_class_width(first), 2);
        assert_eq!(cnc_template_class_height(first), 2);
        assert_eq!(cnc_template_pool_active(), 1);

        cnc_template_delete(first);
        assert_eq!(
            cnc_template_pool_active(),
            0,
            "operator delete frees the slot"
        );
    }
}

#[test]
fn init_frees_every_slot() {
    let _guard = setup();
    unsafe {
        let a = cnc_template_new(1, -1);
        let b = cnc_template_new(1, -1);
        assert!(!a.is_null() && !b.is_null());
        assert_eq!(cnc_template_pool_active(), 2);
        cnc_template_init();
        assert_eq!(cnc_template_pool_active(), 0, "Init is Templates.Free_All");
    }
}

#[test]
fn pool_exhaustion_returns_null() {
    let _guard = setup();
    unsafe {
        cnc_template_pool_init(2);
        let a = cnc_template_new(1, -1);
        let b = cnc_template_new(1, -1);
        let c = cnc_template_new(1, -1);
        assert!(!a.is_null() && !b.is_null());
        assert!(c.is_null(), "the third allocation past two slots is null");
        assert_eq!(cnc_template_pool_active(), 2);
        cnc_template_delete(a);
        cnc_template_delete(b);
    }
}

#[test]
fn clear_template_mark_down_writes_none() {
    let _guard = setup();
    let set = iconset(4, &[9]);
    unsafe {
        cnc_template_type_set(
            TEMPLATE_CLEAR1 as i32,
            TEMPLATE_CLEAR1,
            1,
            1,
            icon_ptr(&set),
        );
        cnc_template_map_cell_set(0, 0, 0, 0, 0, 0, 0);

        let object = cnc_template_new(TEMPLATE_CLEAR1, xy_cell(0, 0) as i32);
        assert!(!object.is_null());
        assert_eq!(
            cnc_template_pool_active(),
            0,
            "mark-down deleted the object"
        );

        assert_eq!(cnc_template_cell_ttype(0), TEMPLATE_NONE);
        assert_eq!(cnc_template_cell_ticon(0), 0);
        assert_eq!(cnc_template_cell_overlay(0), -1);
        assert_eq!(cnc_template_cell_overlay_data(0), 0);
        assert_eq!(cnc_template_cell_smudge(0), -1);
        assert_eq!(cnc_template_cell_smudge_data(0), 0);
        assert_eq!(cnc_template_cell_land(0), LAND_CLEAR as i32);
        // The mark-down loop runs, then the self-delete's Limbo runs Mark(UP),
        // which runs the same real-icon loop again with `noup` set.
        assert_eq!(cnc_template_cell_redraw_count(0), 2);
        assert_eq!(cnc_template_cell_recalc_count(0), 2);
        assert_eq!(
            cnc_template_map_flag_to_redraw(),
            1,
            "Unlimbo Mark_For_Redraw"
        );
        assert_eq!(
            cnc_template_map_submit_count(),
            0,
            "the delete clears IsActive first"
        );
    }
}

#[test]
fn mark_down_writes_each_real_icon_and_clears_overlays() {
    let _guard = setup();
    let set = iconset(4, &[0, 1, 2, 3]);
    unsafe {
        cnc_template_type_set(3, 3, 2, 2, icon_ptr(&set));

        // The grid starts at cell 5 in a 128-wide map: 5 + y*128 + x.
        for index in 0..4u32 {
            let cell = 5 + (index / 2) * 128 + (index % 2);
            cnc_template_map_cell_set(cell as i32, 77, 66, 5, 7, 9, 11);
        }

        let object = cnc_template_new(3, xy_cell(5, 0) as i32);
        assert!(!object.is_null());
        assert_eq!(cnc_template_pool_active(), 0);

        for index in 0..4u32 {
            let cell = 5 + (index / 2) * 128 + (index % 2);
            assert_eq!(cnc_template_cell_ttype(cell as i32), 3);
            assert_eq!(cnc_template_cell_ticon(cell as i32), index as i32);
            assert_eq!(cnc_template_cell_overlay(cell as i32), -1);
            assert_eq!(cnc_template_cell_overlay_data(cell as i32), 0);
            assert_eq!(cnc_template_cell_smudge(cell as i32), -1);
            assert_eq!(cnc_template_cell_smudge_data(cell as i32), 0);
            assert_eq!(cnc_template_cell_redraw_count(cell as i32), 2);
            assert_eq!(cnc_template_cell_recalc_count(cell as i32), 2);
            assert_eq!(cnc_template_cell_land(cell as i32), LAND_ROUGH as i32);
        }
    }
}

#[test]
fn mark_up_clears_only_matching_cells() {
    let _guard = setup();
    let set = iconset(4, &[0, 1, 2, 3]);
    unsafe {
        cnc_template_type_set(2, 2, 2, 2, icon_ptr(&set));
        let object = cnc_template_new(2, -1);
        assert!(!object.is_null());
        cnc_template_prepare_placed(object, cell_coord(xy_cell(5, 0)));

        for index in 0..4u32 {
            let cell = 5 + (index / 2) * 128 + (index % 2);
            cnc_template_map_cell_set(cell as i32, 2, index as i32, 5, 7, 9, 11);
        }
        // A different template type at the last cell must survive.
        cnc_template_map_cell_set(5 + 128 + 1, 9, 3, 5, 7, 9, 11);

        assert_eq!(cnc_template_mark(object, MARK_UP), 1);
        for index in 0..3u32 {
            let cell = 5 + (index / 2) * 128 + (index % 2);
            assert_eq!(cnc_template_cell_ttype(cell as i32), TEMPLATE_NONE);
            assert_eq!(cnc_template_cell_ticon(cell as i32), 0);
        }
        assert_eq!(
            cnc_template_cell_ttype(5 + 128 + 1),
            9,
            "different type survives"
        );
        assert_eq!(cnc_template_cell_ticon(5 + 128 + 1), 3);
        assert_eq!(cnc_template_pool_active(), 1);
        cnc_template_delete(object);
    }
}

#[test]
fn non_real_icons_are_skipped() {
    let _guard = setup();
    let set = iconset(4, &[0, -1, -1, 3]);
    unsafe {
        cnc_template_type_set(4, 4, 2, 2, icon_ptr(&set));
        for index in 0..4u32 {
            let cell = 10 + (index / 2) * 128 + (index % 2);
            cnc_template_map_cell_set(cell as i32, 55, 44, 1, 2, 3, 4);
        }

        let object = cnc_template_new(4, xy_cell(10, 0) as i32);
        assert!(!object.is_null());

        assert_eq!(cnc_template_cell_ttype(10), 4, "real icon 0");
        assert_eq!(cnc_template_cell_ttype(10 + 1), 55, "-1 icon is skipped");
        assert_eq!(cnc_template_cell_ttype(10 + 128), 55, "-1 icon is skipped");
        assert_eq!(cnc_template_cell_ttype(10 + 128 + 1), 4, "real icon 3");
        assert_eq!(cnc_template_cell_redraw_count(10 + 1), 0);
        assert_eq!(cnc_template_cell_recalc_count(10 + 128), 0);
    }
}

#[test]
fn out_of_radar_cells_are_skipped() {
    let _guard = setup();
    let set = iconset(4, &[0, 1, 2, 3]);
    unsafe {
        cnc_template_type_set(5, 5, 2, 2, icon_ptr(&set));
        cnc_template_map_set_dims(0, 0, 2, 2);
        cnc_template_map_cell_set(10, 55, 44, 1, 2, 3, 4);
        let object = cnc_template_new(5, xy_cell(10, 0) as i32);
        assert!(!object.is_null());
        assert_eq!(cnc_template_cell_ttype(10), 55, "In_Radar refused the cell");
        assert_eq!(cnc_template_cell_redraw_count(10), 0);
    }
}

#[test]
fn icon_map_offset_is_the_shipped_first_dword() {
    let _guard = setup();
    let set = iconset(4, &[6, 7, 8, 9]);
    unsafe {
        cnc_template_type_set(6, 6, 1, 1, icon_ptr(&set));
        let object = cnc_template_new(6, xy_cell(20, 3) as i32);
        assert!(!object.is_null());
        assert_eq!(cnc_template_cell_ttype(20 + 3 * 128), 6);
        assert_eq!(cnc_template_cell_ticon(20 + 3 * 128), 0);
    }
}

#[test]
fn destructor_limbo_marks_the_object_up() {
    let _guard = setup();
    let set = iconset(4, &[0]);
    unsafe {
        cnc_template_type_set(8, 8, 1, 1, icon_ptr(&set));
        let object = cnc_template_new(8, -1);
        assert!(!object.is_null());
        cnc_template_prepare_placed(object, cell_coord(xy_cell(30, 4)));
        cnc_template_map_cell_set(30 + 4 * 128, 8, 0, 2, 3, 4, 5);

        cnc_template_delete(object);
        assert_eq!(cnc_template_pool_active(), 0);
        assert_eq!(
            cnc_template_cell_ttype(30 + 4 * 128),
            TEMPLATE_NONE,
            "~TemplateClass -> Limbo -> Mark(MARK_UP)"
        );
        assert_eq!(cnc_template_cell_ticon(30 + 4 * 128), 0);
    }
}

#[test]
fn interior_clear_cell_recalculates_to_rock() {
    let _guard = setup();
    let set = iconset(4, &[0]);
    unsafe {
        cnc_template_type_set(0, TEMPLATE_CLEAR1, 1, 1, icon_ptr(&set));
        cnc_template_world_reset(1, 0, 2); // THEATER_INTERIOR
        let object = cnc_template_new(0, xy_cell(0, 0) as i32);
        assert!(!object.is_null());
        // The cell was clear before the mark; the interior override sees the
        // clear template now written there.
        assert_eq!(cnc_template_cell_land(0), LAND_ROCK as i32);
    }
}

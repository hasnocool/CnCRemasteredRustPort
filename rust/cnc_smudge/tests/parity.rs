//! The smudge unit from `REDALERT/SMUDGE.CPP`, checked against the shipped
//! source.
//!
//! Every expectation here was **read off the shipped function, not guessed** --
//! from the shipped bodies or from `cpp/harness/smudge_diff.cpp`, which runs
//! the original C++ and the translation over the same world. Where a first
//! guess disagreed with the shipped code, the measured answer is what is
//! pinned; two of these are worth naming:
//!
//! * `BIB1` is **4** cells wide, not 3: `SDATA.CPP` constructs the three bibs
//!   at 4x2, 3x2 and 2x2. The first version of this module said 3x2 for BIB1
//!   and the harness failed on it.
//! * `Read_INI` applies the `DATA` field only when the *cell's* smudge equals
//!   the *requested* type. A crater is placed as `CRATER1 + Spot_Index(coord)`,
//!   so an entry naming `CRATER2` at a centred cell is placed as `CRATER1` and
//!   its data field is **not** applied. The differential harness found this;
//!   the first version of this test asserted the data landed.
//!
//! The shipped globals are process state (`Map`, `Smudges`, `SmudgeTypes`,
//! `GameActive`), so every test holds one lock.

use std::ffi::{CStr, CString};

use cnc_smudge::*;

static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn cell_at(x: i32, y: i32) -> i32 {
    (x & 0x7F) | ((y & 0x7F) << 7)
}

fn cell_coord(cell: i32) -> u32 {
    let x = (cell & 0x7F) as u32;
    let y = ((cell >> 7) & 0x7F) as u32;
    (CELL_LEPTON_W as u32 / 2) | (x << 8) | ((CELL_LEPTON_W as u32 / 2) << 16) | (y << 24)
}

/// A coordinate with a chosen lepton pair inside a chosen cell.
fn coord_in_cell(x: i32, y: i32, lx: u32, ly: u32) -> u32 {
    (cell_coord(cell_at(x, y)) & 0xFF00FF00) | (lx & 0xFF) | ((ly & 0xFF) << 16)
}

fn reset() -> std::sync::MutexGuard<'static, ()> {
    let guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        cnc_smudge_pool_init(POOL_CAP as i32);
        cnc_smudge_world_reset(1);
        cnc_smudge_map_clear();
        cnc_smudge_ini_reset();
    }
    guard
}

unsafe fn cell_smudge(cell: i32) -> i32 {
    cnc_smudge_cell_smudge(cell)
}

unsafe fn cell_data(cell: i32) -> i32 {
    cnc_smudge_cell_data(cell)
}

unsafe fn cell_owner(cell: i32) -> i32 {
    cnc_smudge_cell_owner(cell)
}

unsafe fn type_name(slot: i32) -> String {
    CStr::from_ptr(cnc_smudge_type_name(slot))
        .to_string_lossy()
        .into_owned()
}

#[test]
fn the_shipped_constants_are_pinned() {
    assert_eq!(RTTI_SMUDGE, 17, "DEFINES.H:439");
    assert_eq!(MARK_UP, 0, "DEFINES.H:3001");
    assert_eq!(MARK_DOWN, 1, "DEFINES.H:3002");
    assert_eq!(SPEED_TRACK, 1, "DEFINES.H:3139");
    assert_eq!(SMUDGE_NONE, -1, "DEFINES.H:2217");
    assert_eq!(SMUDGE_CRATER1, 0, "DEFINES.H:2218");
    assert_eq!(SMUDGE_BIB1, 12, "DEFINES.H:2231");
    assert_eq!(SMUDGE_COUNT, 15, "fifteen smudge types");
    assert_eq!(HOUSE_NONE, -1, "DEFINES.H:1172");
    assert_eq!(OVERLAY_NONE, -1, "DEFINES.H:1523");
    assert_eq!(MAP_CELL_W, 128);
    assert_eq!(MAP_CELL_H, 128);
    assert_eq!(MAP_CELL_TOTAL, 16384);
    assert_eq!(CELL_LEPTON_W, 256, "DISPLAY.H:44-52");
}

#[test]
fn the_type_table_is_the_shipped_sdata_record() {
    let _guard = reset();
    let expected = [
        ("CR1", 1, 1, false, true),
        ("CR2", 1, 1, false, true),
        ("CR3", 1, 1, false, true),
        ("CR4", 1, 1, false, true),
        ("CR5", 1, 1, false, true),
        ("CR6", 1, 1, false, true),
        ("SC1", 1, 1, false, false),
        ("SC2", 1, 1, false, false),
        ("SC3", 1, 1, false, false),
        ("SC4", 1, 1, false, false),
        ("SC5", 1, 1, false, false),
        ("SC6", 1, 1, false, false),
        ("BIB1", 4, 2, true, false),
        ("BIB2", 3, 2, true, false),
        ("BIB3", 2, 2, true, false),
    ];
    for (slot, (name, width, height, is_bib, is_crater)) in expected.iter().enumerate() {
        unsafe {
            assert_eq!(type_name(slot as i32), *name, "SDATA.CPP type {slot}");
            assert_eq!(cnc_smudge_type_width(slot as i32), *width);
            assert_eq!(cnc_smudge_type_height(slot as i32), *height);
            assert_eq!(cnc_smudge_type_isbib(slot as i32), i32::from(*is_bib));
            assert_eq!(cnc_smudge_type_iscrater(slot as i32), i32::from(*is_crater));
        }
    }
}

#[test]
fn a_placed_smudge_writes_its_cell_and_deletes_itself() {
    let _guard = reset();
    let cell = cell_at(5, 7);
    let pos = cell_coord(cell);
    unsafe {
        let object = cnc_smudge_new(SMUDGE_CRATER1 as i32, pos as i32, HOUSE_NONE as i32);
        assert!(!object.is_null(), "the pool had a slot");
        // The constructor's `delete this` already ran: the pointer is a freed
        // slot, `Class` is null and `IsActive` false. The observable is the map.
        assert_eq!(cnc_smudge_pool_active(), 0, "the slot is free again");
        assert_eq!(cnc_smudge_is_active(object), 0);
        assert_eq!(cnc_smudge_is_in_limbo(object), 1, "the Mark path set it");
        assert_eq!(cnc_smudge_is_down(object), 0);
        assert_eq!(cnc_smudge_rtti(object), RTTI_SMUDGE as i32);
        assert_eq!(cnc_smudge_id(object), 0, "slot zero");

        // A centred CRATER1 takes sub-index 0, so the written type is CRATER1.
        assert_eq!(cell_smudge(cell), SMUDGE_CRATER1 as i32);
        assert_eq!(cell_data(cell), 0);
        assert_eq!(cell_owner(cell), HOUSE_NONE as i32);
        assert_eq!(cnc_smudge_cell_redraw(cell), 1, "Redraw_Objects ran");
        assert_eq!(cnc_smudge_cell_flagged(cell), 1, "and flagged the cell");
        // The map's own counters: `Mark_For_Redraw` during the mark-down, plus
        // the closure's `Overlap_Up` observation -- two redraw flags.
        assert_eq!(cnc_smudge_map_flag_to_redraw(), 2);
    }
}

#[test]
fn a_crater_picks_its_art_from_the_cell_quarter() {
    let _guard = reset();
    // Read off `CellClass::Spot_Index`: the centre (within 60 leptons of
    // 0x00800080) answers 0; otherwise the quadrant bits plus one.
    let probes: [(u32, u32, i8); 10] = [
        (128, 128, 0),
        (0, 0, 1),
        (64, 64, 1),
        (128, 0, 1),
        (0, 128, 1),
        (255, 0, 2),
        (0, 255, 3),
        (255, 255, 4),
        (192, 192, 4),
        (200, 200, 4),
    ];
    for (lx, ly, expected_index) in probes {
        let cell = cell_at(8, 9);
        unsafe {
            cnc_smudge_map_clear();
        }
        let pos = coord_in_cell(8, 9, lx, ly);
        unsafe {
            cnc_smudge_new(SMUDGE_CRATER1 as i32, pos as i32, HOUSE_NONE as i32);
            assert_eq!(
                cell_smudge(cell),
                SMUDGE_CRATER1 as i32 + expected_index as i32,
                "lepton pair ({lx},{ly})"
            );
        }
    }
}

#[test]
fn a_crater_deepens_an_existing_crater_and_clamps_at_four() {
    let _guard = reset();
    let cell = cell_at(6, 6);
    for (before, after) in [(0, 1), (1, 2), (2, 3), (3, 4), (4, 4), (7, 4)] {
        unsafe {
            cnc_smudge_map_clear();
            cnc_smudge_map_cell_set(
                cell,
                SMUDGE_CRATER2 as i32,
                before,
                HOUSE_GREECE as i32,
                OVERLAY_NONE as i32,
                0,
            );
            cnc_smudge_new(
                SMUDGE_CRATER1 as i32,
                coord_in_cell(6, 6, 128, 128) as i32,
                HOUSE_GOOD as i32,
            );
            assert_eq!(
                cell_smudge(cell),
                SMUDGE_CRATER2 as i32,
                "an existing crater is never replaced"
            );
            assert_eq!(cell_data(cell), after, "the depth increments and clamps");
            assert_eq!(
                cell_owner(cell),
                HOUSE_GREECE as i32,
                "the crater path leaves the owner alone"
            );
        }
    }
}

#[test]
fn a_wall_blocks_the_placement_and_a_flat_overlay_does_not() {
    let _guard = reset();
    let cell = cell_at(4, 4);
    let cases = [
        (OVERLAY_NONE as i32, true),
        (OVERLAY_NONE as i32 + 1, false), // OVERLAY_SANDBAG_WALL
        (2, false),                       // OVERLAY_BRICK_WALL
        (23, false),                      // OVERLAY_FENCE
        (5, true),                        // OVERLAY_GOLD1
    ];
    for (overlay, placed) in cases {
        unsafe {
            cnc_smudge_map_clear();
            cnc_smudge_map_cell_set(cell, SMUDGE_NONE as i32, 0, HOUSE_NONE as i32, overlay, 0);
            cnc_smudge_new(
                SMUDGE_SCORCH1 as i32,
                cell_coord(cell) as i32,
                HOUSE_GOOD as i32,
            );
            assert_eq!(
                cell_smudge(cell),
                if placed { 6 } else { SMUDGE_NONE as i32 },
                "overlay {overlay}: the wall gate decides"
            );
            assert_eq!(
                cnc_smudge_cell_redraw(cell),
                1,
                "the cell is flagged for redraw either way"
            );
        }
    }
}

#[test]
fn a_non_crater_leaves_an_occupied_cell_alone() {
    let _guard = reset();
    let cell = cell_at(3, 3);
    unsafe {
        cnc_smudge_map_cell_set(
            cell,
            SMUDGE_CRATER2 as i32,
            2,
            HOUSE_FRANCE as i32,
            OVERLAY_NONE as i32,
            0,
        );
        cnc_smudge_new(
            SMUDGE_SCORCH2 as i32,
            cell_coord(cell) as i32,
            HOUSE_GOOD as i32,
        );
        assert_eq!(cell_smudge(cell), SMUDGE_CRATER2 as i32);
        assert_eq!(cell_data(cell), 2);
        assert_eq!(cell_owner(cell), HOUSE_FRANCE as i32);
    }
}

#[test]
fn a_bib_writes_its_grid_and_disown_clears_it() {
    let _guard = reset();
    let cell = cell_at(10, 10);
    unsafe {
        cnc_smudge_new(
            SMUDGE_BIB1 as i32,
            cell_coord(cell) as i32,
            HOUSE_USSR as i32,
        );
        // BIB1 is 4x2, so cell numbers 0..7 over the two rows.
        for h in 0..2 {
            for w in 0..4 {
                let probe = cell + w + h * MAP_CELL_W;
                assert_eq!(cell_smudge(probe), SMUDGE_BIB1 as i32);
                assert_eq!(cell_data(probe), w + h * 4, "the cell number");
                assert_eq!(cell_owner(probe), HOUSE_USSR as i32);
            }
        }

        // A wall cell keeps its smudge; a flagged cell keeps its owner.
        let walled = cell + 1;
        let flagged = cell + MAP_CELL_W;
        cnc_smudge_map_cell_set(walled, SMUDGE_BIB1 as i32, 1, HOUSE_USSR as i32, 2, 0);
        cnc_smudge_map_cell_set(
            flagged,
            SMUDGE_BIB1 as i32,
            4,
            HOUSE_USSR as i32,
            OVERLAY_NONE as i32,
            1,
        );
        let temp = cnc_smudge_prepare(SMUDGE_BIB1 as i32, 0);
        assert!(!temp.is_null());
        cnc_smudge_disown(temp, cell);
        for h in 0..2 {
            for w in 0..4 {
                let probe = cell + w + h * MAP_CELL_W;
                if probe == walled {
                    assert_eq!(cell_smudge(probe), SMUDGE_BIB1 as i32, "a wall keeps it");
                } else {
                    assert_eq!(cell_smudge(probe), SMUDGE_NONE as i32, "cleared");
                    assert_eq!(cell_data(probe), 0);
                    if probe == flagged {
                        assert_eq!(cell_owner(probe), HOUSE_USSR as i32, "flagged owner");
                    } else {
                        assert_eq!(cell_owner(probe), HOUSE_NONE as i32, "owner cleared");
                    }
                }
            }
        }
    }
}

#[test]
fn init_frees_the_pool_and_the_next_slot_is_zero() {
    let _guard = reset();
    unsafe {
        let a = cnc_smudge_prepare(SMUDGE_CRATER1 as i32, 0);
        let b = cnc_smudge_prepare(SMUDGE_SCORCH1 as i32, 0);
        assert!(!a.is_null() && !b.is_null());
        assert_eq!(cnc_smudge_id(a), 0);
        assert_eq!(cnc_smudge_id(b), 1);
        assert_eq!(cnc_smudge_pool_active(), 2);
        cnc_smudge_init();
        assert_eq!(cnc_smudge_pool_active(), 0);
        let next = cnc_smudge_prepare(SMUDGE_BIB1 as i32, 0);
        assert_eq!(cnc_smudge_id(next), 0, "the first slot again");
    }
}

#[test]
fn mark_up_touches_no_cell_and_clears_the_down_flag() {
    let _guard = reset();
    let cell = cell_at(7, 8);
    unsafe {
        cnc_smudge_map_cell_set(
            cell,
            SMUDGE_CRATER3 as i32,
            1,
            HOUSE_UKRAINE as i32,
            OVERLAY_NONE as i32,
            0,
        );
        let object = cnc_smudge_prepare(SMUDGE_CRATER3 as i32, cell_coord(cell));
        assert_eq!(
            cnc_smudge_mark(object, MARK_UP as i32),
            0,
            "only MARK_DOWN places"
        );
        assert_eq!(cnc_smudge_is_down(object), 0);
        assert_eq!(cell_smudge(cell), SMUDGE_CRATER3 as i32);
        assert_eq!(cell_data(cell), 1);
        assert_eq!(cnc_smudge_cell_redraw(cell), 0, "no cell was visited");
    }
}

#[test]
fn read_ini_parses_and_places_one_object_per_entry() {
    let _guard = reset();
    let section = CString::new("SMUDGE").unwrap();
    let entries = [
        ("1", "CR1,129,7"),
        ("2", "BIB1,258,0"),
        ("3", "bogus,300,0"),
        ("4", "CR1"),
        ("5", "CR2,301,9"),
        ("6", "CR1,302,0"),
        ("7", "CR1,303,9"),
    ];
    unsafe {
        cnc_smudge_ini_reset();
        for (key, value) in entries {
            cnc_smudge_ini_add(
                section.as_ptr(),
                CString::new(key).unwrap().as_ptr(),
                CString::new(value).unwrap().as_ptr(),
            );
        }
        cnc_smudge_read_ini();

        assert_eq!(cell_smudge(129), SMUDGE_CRATER1 as i32);
        assert_eq!(cell_data(129), 7, "the third field overrides the data");
        // BIB1 is 4x2 at cell 258: cells 258..261 and 386..389.
        for probe in [258, 259, 260, 261, 386, 387, 388, 389] {
            assert_eq!(cell_smudge(probe), SMUDGE_BIB1 as i32);
        }
        assert_eq!(
            cell_smudge(300),
            SMUDGE_NONE as i32,
            "an unknown type places nothing"
        );
        assert_eq!(cell_smudge(301), SMUDGE_CRATER1 as i32);
        assert_eq!(
            cell_data(301),
            0,
            "a differing requested type (CR2) does not apply the data"
        );
        assert_eq!(cell_data(302), 0, "a zero data value changes nothing");
        assert_eq!(cell_smudge(303), SMUDGE_CRATER1 as i32);
        assert_eq!(cell_data(303), 9, "a matching CRATER1 applies its data");
        assert_eq!(
            cnc_smudge_pool_active(),
            0,
            "every placed object deleted itself"
        );
    }
}

#[test]
fn write_ini_emits_the_non_bib_cells_in_order() {
    let _guard = reset();
    let section = CString::new("SMUDGE").unwrap();
    unsafe {
        cnc_smudge_ini_reset();
        cnc_smudge_ini_add(
            section.as_ptr(),
            CString::new("999").unwrap().as_ptr(),
            CString::new("stale,999,0").unwrap().as_ptr(),
        );
        cnc_smudge_map_cell_set(
            129,
            SMUDGE_CRATER1 as i32,
            2,
            HOUSE_NONE as i32,
            OVERLAY_NONE as i32,
            0,
        );
        cnc_smudge_map_cell_set(
            300,
            SMUDGE_SCORCH2 as i32,
            9,
            HOUSE_NONE as i32,
            OVERLAY_NONE as i32,
            0,
        );
        cnc_smudge_map_cell_set(
            500,
            SMUDGE_BIB1 as i32,
            0,
            HOUSE_USSR as i32,
            OVERLAY_NONE as i32,
            0,
        );
        cnc_smudge_write_ini();

        assert_eq!(
            cnc_smudge_ini_count(section.as_ptr()),
            2,
            "the bib is skipped"
        );
        let key0 = CStr::from_ptr(cnc_smudge_ini_entry(section.as_ptr(), 0))
            .to_string_lossy()
            .into_owned();
        let key1 = CStr::from_ptr(cnc_smudge_ini_entry(section.as_ptr(), 1))
            .to_string_lossy()
            .into_owned();
        assert_eq!(key0, "129");
        assert_eq!(key1, "300");
        let value = |key: &str| -> String {
            CStr::from_ptr(cnc_smudge_ini_value(
                section.as_ptr(),
                CString::new(key).unwrap().as_ptr(),
            ))
            .to_string_lossy()
            .into_owned()
        };
        assert_eq!(value("129"), "CR1,129,2", "the type name, cell and data");
        assert_eq!(value("300"), "SC2,300,9");
        assert_eq!(value("999"), "", "the stale key was cleared");
    }
}

#[test]
fn the_pool_refuses_an_exhausted_heap() {
    let _guard = reset();
    unsafe {
        let mut live = Vec::new();
        for index in 0..POOL_CAP {
            let object = cnc_smudge_prepare(SMUDGE_CRATER1 as i32, 0);
            assert!(!object.is_null(), "slot {index} is available");
            assert_eq!(cnc_smudge_id(object), index as i32);
            live.push(object);
        }
        assert_eq!(cnc_smudge_pool_active(), POOL_CAP as i32);
        let overflow = cnc_smudge_new(SMUDGE_CRATER1 as i32, -1, HOUSE_NONE as i32);
        assert!(overflow.is_null(), "an exhausted pool answers null");
        cnc_smudge_init();
        assert_eq!(cnc_smudge_pool_active(), 0);
    }
}

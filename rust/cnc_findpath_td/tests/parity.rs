//! Parity checks for the findpath_td translation against hand-computed
//! shipped values. The differential harness
//! (`cpp/harness/findpath_td_diff.cpp`) sweeps both sides against each
//! other; these pin the values a reader can verify from
//! `TIBERIANDAWN/FINDPATH.CPP` and its headers directly (64x64 map).

use cnc_findpath_td::*;
use std::sync::Mutex;

// The translation's recorder state and Find_Path statics are process-wide
// (as the shipped globals are), so the stateful tests serialise.
static LOCK: Mutex<()> = Mutex::new(());

fn xy(x: i32, y: i32) -> i16 {
    (x + y * 64) as i16
}

#[test]
fn cell_and_coord_helpers() {
    unsafe {
        assert_eq!(Cell_X_23(xy(10, 10)), 10);
        assert_eq!(Cell_Y_24(xy(10, 10)), 10);
        assert_eq!(Coord_Cell_26(Cell_Coord_25(xy(10, 10))), xy(10, 10));
        // East of (10,10) is +1; south-east is +65 (AdjacentCell table).
        assert_eq!(Adjacent_Cell_33(xy(10, 10), 2), xy(11, 10));
        assert_eq!(Adjacent_Cell_33(xy(10, 10), 3), xy(11, 11));
        assert_eq!(Adjacent_Cell_33(xy(10, 10), 0), xy(10, 9));
        // Direction due east is DIR_E (2<<5); Dir_Facing maps it to FACING_E.
        assert_eq!(Direction_31(xy(10, 10), xy(20, 10)), DirType_DIR_E);
        assert_eq!(Dir_Facing_32(DirType_DIR_E), FacingType_FACING_E);
        assert_eq!(Dir_Facing_32(DirType_DIR_N), FacingType_FACING_N);
    }
}

#[test]
fn point_relative_to_line_signs() {
    unsafe {
        assert_eq!(Point_Relative_To_Line_70(1, 2, 1, 2, 6, 5), 0);
        assert_eq!(Point_Relative_To_Line_70(6, 5, 1, 2, 6, 5), 0);
        let v = Point_Relative_To_Line_70(0, 0, 1, 2, 6, 5);
        assert!(v < 0, "expected negative side, got {v}");
        let v = Point_Relative_To_Line_70(6, 10, 1, 2, 6, 5);
        assert!(v > 0, "expected positive side, got {v}");
    }
}

#[test]
fn find_path_straight_east() {
    let _guard = LOCK.lock().unwrap();
    reset_world();
    let foot = new_foot();
    foot_set_coord(foot, unsafe { Cell_Coord_25(xy(10, 10)) });
    let mut moves = vec![0i8; 64];
    let result =
        unsafe { FootClass::Find_Path(foot, xy(15, 10), moves.as_mut_ptr(), 64, MoveType_MOVE_OK) };
    assert!(!result.is_null());
    unsafe {
        assert_eq!((*result).Start, xy(10, 10));
        assert_eq!((*result).Length, 6); // five FACING_E moves + END
        assert_eq!((*result).Cost, 5); // MOVE_OK cost 1 per cell
        assert_eq!(&moves[..6], &[2, 2, 2, 2, 2, -1]);
    }
    destroy_foot(foot);
}

#[test]
fn find_path_same_cell() {
    let _guard = LOCK.lock().unwrap();
    reset_world();
    let foot = new_foot();
    foot_set_coord(foot, unsafe { Cell_Coord_25(xy(10, 10)) });
    let mut moves = vec![0i8; 64];
    let result =
        unsafe { FootClass::Find_Path(foot, xy(10, 10), moves.as_mut_ptr(), 64, MoveType_MOVE_OK) };
    assert!(!result.is_null());
    unsafe {
        assert_eq!((*result).Length, 1);
        assert_eq!((*result).Cost, 0);
        assert_eq!(moves[0], -1); // END only
    }
    destroy_foot(foot);
}

#[test]
fn find_path_null_moves() {
    let _guard = LOCK.lock().unwrap();
    reset_world();
    let foot = new_foot();
    let result = unsafe { FootClass::Find_Path(foot, xy(15, 10), std::ptr::null_mut(), 64, 0) };
    assert!(result.is_null());
    destroy_foot(foot);
}

#[test]
fn passable_cost_table() {
    let _guard = LOCK.lock().unwrap();
    // FINDPATH.CPP:1460-1467 static _value table, threshold MOVE_NO.
    let expected = [1, 1, 3, 8, 10, 0];
    for (mv, want) in expected.iter().enumerate() {
        reset_world();
        set_default_move(mv as u8);
        let foot = new_foot();
        foot_set_coord(foot, unsafe { Cell_Coord_25(xy(10, 10)) });
        let got = unsafe {
            FootClass::Passable_Cell(foot, xy(11, 10), FacingType_FACING_E, -1, MoveType_MOVE_NO)
        };
        assert_eq!(got, *want, "MOVE_* = {mv}");
        destroy_foot(foot);
    }
}

#[test]
fn safety_point_first_enterable_ring_cell() {
    let _guard = LOCK.lock().unwrap();
    reset_world();
    let foot = new_foot();
    let got = unsafe { FootClass::Safety_Point(foot, xy(20, 20), xy(30, 20), 1, 6) };
    assert_eq!(got, xy(29, 20));
    destroy_foot(foot);
}

#[test]
fn optimize_backtrack_pair_packs_to_end() {
    let _guard = LOCK.lock().unwrap();
    reset_world();
    let foot = new_foot();
    let path = new_path_type();
    let mut cmd = vec![
        FacingType_FACING_E,
        FacingType_FACING_W,
        FacingType_FACING_NONE,
    ];
    unsafe {
        (*path).Start = xy(20, 20);
        (*path).Command = cmd.as_mut_ptr();
        (*path).Length = 2;
        (*path).Overlap = new_overlap_buffer();
        let n = FootClass::Optimize_Moves(foot, path, MoveType_MOVE_OK);
        assert_eq!(n, 1);
        assert_eq!((*path).Length, 1);
        assert_eq!(cmd[0], FacingType_FACING_NONE);
    }
    destroy_foot(foot);
}

#[test]
fn debug_draw_map_counts_and_restores_page() {
    let _guard = LOCK.lock().unwrap();
    reset_world();
    // Find_Path with Debug_Find_Path on and the unit selected sets the
    // file-static DrawPath, so its "Initial Draw" Debug_Draw_Map runs:
    // one Clear, one Fancy title, 64*64 fat pixels, logic page restored.
    set_debug_find_path(true);
    set_selected_value(1);
    let foot = new_foot();
    foot_set_coord(foot, unsafe { Cell_Coord_25(xy(10, 10)) });
    let mut moves = vec![0i8; 64];
    let result =
        unsafe { FootClass::Find_Path(foot, xy(15, 10), moves.as_mut_ptr(), 64, MoveType_MOVE_OK) };
    assert!(!result.is_null());
    assert!(clear_calls() >= 1, "clear calls {}", clear_calls());
    assert!(fancy_calls() >= 1, "fancy calls {}", fancy_calls());
    assert_eq!(fat_put_pixel_calls() % 4096, 0);
    assert!(fat_put_pixel_calls() >= 4096);
    assert!(set_logic_page_calls() >= 2);
    assert!(
        get_key_num_calls() >= 1,
        "pause draws {}",
        get_key_num_calls()
    );
    assert!(logic_page_is_visible());
    assert!(!logic_page_is_seen());
    destroy_foot(foot);
}

#[test]
fn debug_draw_path_put_pixels() {
    let _guard = LOCK.lock().unwrap();
    reset_world();
    set_debug_find_path(true);
    set_selected_value(1);
    let foot = new_foot();
    foot_set_coord(foot, unsafe { Cell_Coord_25(xy(10, 10)) });
    let mut moves = vec![0i8; 64];
    let result =
        unsafe { FootClass::Find_Path(foot, xy(15, 10), moves.as_mut_ptr(), 64, MoveType_MOVE_OK) };
    assert!(!result.is_null());
    // A fresh path walked by Debug_Draw_Path: three steps, three pixels.
    let path = new_path_type();
    let mut cmd = vec![
        FacingType_FACING_E,
        FacingType_FACING_E,
        FacingType_FACING_NONE,
    ];
    unsafe {
        (*path).Start = xy(10, 10);
        (*path).Command = cmd.as_mut_ptr();
        // Length counts the two real moves; the shipped loop would also
        // walk the END (-1) entry through AdjacentCell[-1], which neither
        // side defines, so the test stops before it.
        (*path).Length = 2;
        let before = put_pixel_calls();
        FootClass::Debug_Draw_Path(foot, path);
        assert_eq!(put_pixel_calls() - before, 2);
    }
    destroy_foot(foot);
}

#[test]
fn debug_draw_map_gated_off() {
    let _guard = LOCK.lock().unwrap();
    reset_world();
    let foot = new_foot();
    let txt = std::ffi::CString::new("x").unwrap();
    unsafe {
        FootClass::Debug_Draw_Map(foot, txt.as_ptr().cast_mut(), xy(10, 10), xy(15, 10), true);
    }
    assert_eq!(clear_calls(), 0);
    assert_eq!(fancy_calls(), 0);
    assert_eq!(fat_put_pixel_calls(), 0);
    assert_eq!(get_key_num_calls(), 0);
    destroy_foot(foot);
}

//! Parity checks for the findpath translation against hand-computed
//! shipped values. The differential harness (`cpp/harness/findpath_diff.cpp`)
//! sweeps both sides against each other; these pin the values a reader can
//! verify from `REDALERT/FINDPATH.CPP` and its headers directly.

use cnc_findpath::*;
use std::sync::Mutex;

// The translation's recorder state and Find_Path statics are process-wide
// (as the shipped globals are), so the stateful tests serialise.
static LOCK: Mutex<()> = Mutex::new(());

fn xy(x: i32, y: i32) -> i16 {
    (x + y * 128) as i16
}

#[test]
fn cell_and_coord_helpers() {
    unsafe {
        assert_eq!(Cell_X_22(xy(10, 10)), 10);
        assert_eq!(Cell_Y_23(xy(10, 10)), 10);
        assert_eq!(Coord_Cell_25(Cell_Coord_24(xy(10, 10))), xy(10, 10));
        // East of (10,10) is +1; south-east is +129 (AdjacentCell table).
        assert_eq!(Adjacent_Cell_32(xy(10, 10), 2), xy(11, 10));
        assert_eq!(Adjacent_Cell_32(xy(10, 10), 3), xy(11, 11));
        assert_eq!(Adjacent_Cell_32(xy(10, 10), 0), xy(10, 9));
        // Direction due east is DIR_E (2<<5); Dir_Facing maps it to FACING_E.
        assert_eq!(Direction_30(xy(10, 10), xy(20, 10)), DirType_DIR_E);
        assert_eq!(Dir_Facing_31(DirType_DIR_E), FacingType_FACING_E);
        assert_eq!(Dir_Facing_31(DirType_DIR_N), FacingType_FACING_N);
    }
}

#[test]
fn point_relative_to_line_signs() {
    unsafe {
        // Line (1,2)->(6,5): a point north-west of it is on the negative
        // side per the shipped cross product, on-line points give 0.
        assert_eq!(Point_Relative_To_Line_42(1, 2, 1, 2, 6, 5), 0);
        assert_eq!(Point_Relative_To_Line_42(6, 5, 1, 2, 6, 5), 0);
        let v = Point_Relative_To_Line_42(0, 0, 1, 2, 6, 5);
        assert!(v < 0, "expected negative side, got {v}");
        let v = Point_Relative_To_Line_42(6, 10, 1, 2, 6, 5);
        assert!(v > 0, "expected positive side, got {v}");
    }
}

#[test]
fn find_path_straight_east() {
    let _guard = LOCK.lock().unwrap();
    reset_world();
    let foot = new_foot();
    foot_set_coord(foot, unsafe { Cell_Coord_24(xy(10, 10)) });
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
    assert_eq!(path_count(), 1);
    assert_eq!(bench_begins(), 1);
    assert_eq!(bench_ends(), 1);
    destroy_foot(foot);
}

#[test]
fn find_path_same_cell() {
    let _guard = LOCK.lock().unwrap();
    reset_world();
    let foot = new_foot();
    foot_set_coord(foot, unsafe { Cell_Coord_24(xy(10, 10)) });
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
    // FINDPATH.CPP:1297-1304 static _value table, threshold MOVE_NO.
    let expected = [1, 1, 3, 8, 10, 0];
    for (mv, want) in expected.iter().enumerate() {
        reset_world();
        set_default_move(mv as u8);
        let foot = new_foot();
        foot_set_coord(foot, unsafe { Cell_Coord_24(xy(10, 10)) });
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
    // Shipped FINDPATH.CPP:1249: the ring scan returns the first cell whose
    // Can_Enter_Cell is MOVE_OK (0) -- here the first north step from the
    // distance-1 south-west ring cell, (29,20).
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

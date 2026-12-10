//! Parity pins for `REDALERT/MAPEDTM.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/mapedtm_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted recorder.
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR` (never
//! defined by a shipped build); the stub header defines it, per the
//! assignment, so the shipped body is what runs here. Type-table
//! global indices: infantry 0-2, aircraft 3-4, unit 5-8, vessel
//! 9-10 (stub table order).

use cnc_mapedtm::*;

const K_TEAM_LIST: i32 = 100 | 0x8000;
const K_EDIT: i32 = 101 | 0x8000;
const K_NEW: i32 = 102 | 0x8000;
const K_DELETE: i32 = 103 | 0x8000;
const K_OK: i32 = 104 | 0x8000;
const K_TM_OK: i32 = 100 | 0x8000;
const K_TM_CANCEL: i32 = 101 | 0x8000;
const KN_ESC: i32 = 0x1B;
const KN_LMOUSE: i32 = 0x0201;
const KN_RLSE_BIT: i32 = 0x4000;

fn hash_str(s: &str) -> i64 {
    let mut h: u64 = 5381;
    for &b in s.as_bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn script_teams3() {
    team_name_set(0, c"Bravo".as_ptr());
    team_name_set(1, c"Alpha".as_ptr());
    team_name_set(2, c"Charlie".as_ptr());
}

fn suite_body() {
    unsafe {
        // Select_Team OK: sorted-first team (Alpha, idx1) becomes CurTeam.
        record_reset();
        script_teams3();
        let mut m = MapEditTm::new();
        input_set(0, K_OK);
        assert_eq!(m.select_team(c"Teams".as_ptr()), 0);
        assert_eq!(m.cur_team_idx(), 1);
        let s = snapshot_values(m.raw());
        assert_eq!(s[42], 3); // AddItemCalls
        assert_eq!(s[48], 1); // SortCalls
        assert_eq!(s[43], 1); // SetTabsCalls
        assert_eq!((s[44], s[45], s[46], s[47]), (35, 60, 80, 100));
        assert_eq!(s[40], 1); // ListCtorCalls
        assert_eq!(s[39], 4); // TextButtonCtorCalls
        assert_eq!(s[41], 4); // AddTailCalls
        assert_eq!(s[22], 1); // DialogBoxCalls
        assert_eq!((s[23], s[24], s[25], s[26]), (0, 0, 400, 250));
        assert_eq!(s[28], 200); // TXT_TEAM_EDIT
        assert_eq!(s[49], 1); // DrawAllCalls
        assert_eq!(s[36], 2); // MFCDCalls
        assert_eq!(s[37], hash_str("EBTN-DN.SHP"));
        drop(m);

        // Select_Team Edit with preset CurTeam (Bravo idx0): returns 1.
        record_reset();
        script_teams3();
        let mut m = MapEditTm::new();
        m.set_cur_team(0);
        input_set(0, K_EDIT);
        assert_eq!(m.select_team(c"Teams".as_ptr()), 1);
        assert_eq!(m.cur_team_idx(), 0);
        drop(m);

        // Select_Team with no teams: Edit no-op, OK exits, CurTeam null.
        record_reset();
        let mut m = MapEditTm::new();
        input_set(0, K_EDIT);
        input_set(1, K_OK);
        assert_eq!(m.select_team(c"Teams".as_ptr()), 0);
        assert_eq!(m.cur_team_idx(), -1);
        assert_eq!(snapshot_values(m.raw())[14], 2); // InputCalls
        drop(m);

        // Handle_Teams Edit success -> Changed=1.
        record_reset();
        script_teams3();
        edit_set(1);
        let mut m = MapEditTm::new();
        m.set_cur_team(1);
        input_set(0, K_EDIT);
        input_set(1, K_OK);
        m.handle_teams(c"Teams".as_ptr());
        let s = snapshot_values(m.raw());
        assert_eq!(s[2], 1); // Changed
        assert_eq!(s[5], 1); // EditCalls
        assert_eq!(s[6], 1); // LastEditIdx (Alpha)
        drop(m);

        // Handle_Teams Edit failure -> Changed stays 0.
        record_reset();
        script_teams3();
        edit_set(0);
        let mut m = MapEditTm::new();
        m.set_cur_team(1);
        input_set(0, K_EDIT);
        input_set(1, K_OK);
        m.handle_teams(c"Teams".as_ptr());
        assert_eq!(snapshot_values(m.raw())[2], 0);
        drop(m);

        // Handle_Teams New + Edit success: Changed=1, one allocation.
        record_reset();
        script_teams3();
        edit_set(1);
        let mut m = MapEditTm::new();
        input_set(0, K_NEW);
        input_set(1, K_OK);
        m.handle_teams(c"Teams".as_ptr());
        let s = snapshot_values(m.raw());
        assert_eq!(s[2], 1);
        assert_eq!(s[7], 1); // NewCalls
        assert_eq!(s[8], 0); // DeleteCalls
        drop(m);

        // Handle_Teams New + Edit cancel: fresh team deleted.
        record_reset();
        script_teams3();
        edit_set(0);
        let mut m = MapEditTm::new();
        input_set(0, K_NEW);
        input_set(1, K_OK);
        m.handle_teams(c"Teams".as_ptr());
        let s = snapshot_values(m.raw());
        assert_eq!(s[2], 0);
        assert_eq!(s[7], 1);
        assert_eq!(s[8], 1); // DeleteCalls
        drop(m);

        // Handle_Teams New allocation failure: message box, no edit.
        record_reset();
        script_teams3();
        edit_set(1);
        new_fails_set(1);
        let mut m = MapEditTm::new();
        input_set(0, K_NEW);
        input_set(1, K_OK);
        m.handle_teams(c"Teams".as_ptr());
        let s = snapshot_values(m.raw());
        assert_eq!(s[11], 1); // MessageBoxCalls
        assert_eq!(s[12], hash_str("No more teams available."));
        assert_eq!(s[5], 0); // EditCalls (never reached)
        drop(m);

        // Handle_Teams New (edit ok) then Delete with an empty list.
        record_reset();
        edit_set(1);
        let mut m = MapEditTm::new();
        input_set(0, K_NEW);
        input_set(1, K_DELETE);
        input_set(2, K_OK);
        m.handle_teams(c"Teams".as_ptr());
        let s = snapshot_values(m.raw());
        // Select_Team #2 reassigns CurTeam from the empty list (NULL),
        // so the Delete branch finds no current team: no detach/delete.
        assert_eq!(s[9], 0); // DetachAllCalls
        assert_eq!(s[10], 0);
        assert_eq!(s[8], 0); // DeleteCalls
        assert_eq!(m.cur_team_idx(), -1);
        drop(m);

        // Team_Members OK: counts rewritten in type-table order.
        record_reset();
        type_name_set(0, c"InfZero".as_ptr());
        type_name_set(5, c"UnitZero".as_ptr());
        team_set(0, 1, 2); // ClassCount
        team_set(0, 2, 5);
        team_set(0, 3, 3); // member0: Unit0 x3
        team_set(0, 4, 0);
        team_set(0, 5, 2); // member1: Inf0 x2
        let mut m = MapEditTm::new();
        m.set_cur_team(0);
        input_set(0, K_TM_OK);
        assert_eq!(m.team_members(1), 0); // HOUSE_GREECE
        assert_eq!(team_get(0, 1), 2);
        assert_eq!((team_get(0, 2), team_get(0, 3)), (0, 2));
        assert_eq!((team_get(0, 4), team_get(0, 5)), (5, 3));
        let s = snapshot_values(m.raw());
        assert_eq!(s[50], 11); // DisplayCalls (11 type rows)
        assert_eq!(s[56], 11); // DrawBoxCalls
        assert_eq!((s[23], s[24], s[25], s[26]), (0, 0, 640, 400));
        assert_eq!(s[28], 201); // TXT_TEAM_MEMBERS
        drop(m);

        // Team_Members mouse-hold increment: Unit0 quantity 3 -> 4.
        record_reset();
        type_name_set(5, c"UnitZero".as_ptr());
        team_set(0, 1, 2);
        team_set(0, 2, 5);
        team_set(0, 3, 3);
        team_set(0, 4, 0);
        team_set(0, 5, 2);
        tick_set(1000);
        mouse_set(362, 29); // curclass 5: (362-32)/64=5, row 0
        let mut m = MapEditTm::new();
        m.set_cur_team(0);
        input_set(0, 0); // default: compute curclass
        input_set(1, KN_LMOUSE); // press -> held increment
        input_set(2, KN_LMOUSE | KN_RLSE_BIT);
        input_set(3, K_TM_OK);
        assert_eq!(m.team_members(1), 0);
        assert_eq!(team_get(0, 5), 4);
        let s = snapshot_values(m.raw());
        assert_eq!(s[64], 1); // FillRectCalls (label clear on curclass change)
        assert_eq!((s[65], s[66], s[67], s[68]), (32, 359, 576, 366));
        drop(m);

        // Team_Members cancel: members untouched, returns -1.
        record_reset();
        team_set(0, 1, 2);
        team_set(0, 2, 5);
        team_set(0, 3, 3);
        team_set(0, 4, 0);
        team_set(0, 5, 2);
        let mut m = MapEditTm::new();
        m.set_cur_team(0);
        input_set(0, K_TM_CANCEL);
        assert_eq!(m.team_members(1), -1);
        assert_eq!((team_get(0, 2), team_get(0, 3)), (5, 3));
        assert_eq!((team_get(0, 4), team_get(0, 5)), (0, 2));
        drop(m);

        // Draw_Member direct: index 7 -> col 7 row 0 at (480,21).
        record_reset();
        win_set(640, 400);
        let mut m = MapEditTm::new();
        m.draw_member(type_ptr(5), 7, 4, 2); // HOUSE_USSR
        let s = snapshot_values(m.raw());
        assert_eq!(s[62], 1); // ChangeWindowCalls
        assert_eq!(s[63], 7); // WINDOW_EDITOR
        assert_eq!((s[57], s[58], s[59], s[60]), (480, 21, 64, 48));
        assert_eq!(s[61], 1); // BOXSTYLE_DOWN
        assert_eq!(s[51], 5); // LastDisplayIdx
        assert_eq!((s[52], s[53]), (320, 200)); // WinW/2, WinH>>1
        assert_eq!(s[54], 7); // WINDOW_EDITOR
        assert_eq!(s[55], 2); // HOUSE_USSR
        assert_eq!(s[30], hash_str("%d"));
        assert_eq!(s[35], 4); // quant
        drop(m);
        let _ = KN_ESC;
    }
}

#[test]
fn mapedtm_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}

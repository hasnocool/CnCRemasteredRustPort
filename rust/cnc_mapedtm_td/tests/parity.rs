//! Parity pins for `TIBERIANDAWN/MAPEDTM.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/mapedtm_td_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted recorder.
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR` (never
//! defined by a shipped build); the stub header defines it, per the
//! `cnc_mapedtm` (RA) precedent, so the shipped body is what runs
//! here. Shipped TD values pinned below: `TMISSION_MOVE = 5`
//! (`TEAMTYPE.H`), type-table global indices infantry 0-19,
//! aircraft 20-24, unit 25-46 (stub table order over the shipped
//! `INFANTRY_COUNT`/`AIRCRAFT_COUNT`/`UNIT_COUNT`), team ctor
//! defaults `RecruitPriority = 7`, `IsPrebuilt/IsReinforcable`
//! true (`TEAMTYPE.CPP`), and the button ids local to each dialog
//! in the shipped source.

use cnc_mapedtm_td::*;

const HOUSE_GOOD: HousesType = HousesType_HOUSE_GOOD;
const HOUSE_BAD: HousesType = HousesType_HOUSE_BAD;

const K_TEAM_LIST: i32 = 100 | 0x8000;
const K_EDIT: i32 = 101 | 0x8000;
const K_NEW: i32 = 102 | 0x8000;
const K_DELETE: i32 = 103 | 0x8000;
const K_OK: i32 = 104 | 0x8000;
const K_TM_OK: i32 = 100 | 0x8000;
const K_TM_CANCEL: i32 = 101 | 0x8000;
const K_ET_OK: i32 = 129 | 0x8000;
const K_ET_CANCEL: i32 = 130 | 0x8000;
const K_ET_ROUNDABOUT: i32 = 115 | 0x8000;
const K_ET_LEARNING: i32 = 116 | 0x8000;
const K_ET_GDI: i32 = 105 | 0x8000;
const K_ET_ADD: i32 = 124 | 0x8000;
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
        // Select_Team: immediate OK defaults CurTeam to the first team.
        record_reset();
        script_teams3();
        let mut m = MapEditTmTd::new();
        input_set(0, K_OK);
        assert_eq!(m.select_team(c"Teams".as_ptr()), 0);
        assert_eq!(m.cur_team_idx(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[12], 3); // TeamTypes.Count_
        assert_eq!(s[102], hash_str("Bravo"));
        drop(m);

        // Select_Team: list click via scripted index selects team 2.
        record_reset();
        script_teams3();
        list_index_set(0, 2);
        let mut m = MapEditTmTd::new();
        input_set(0, K_TEAM_LIST);
        input_set(1, K_OK);
        assert_eq!(m.select_team(c"Teams".as_ptr()), 0);
        assert_eq!(m.cur_team_idx(), 2);
        drop(m);

        // Select_Team: no teams, Edit no-op, OK leaves CurTeam null.
        record_reset();
        let mut m = MapEditTmTd::new();
        input_set(0, K_EDIT);
        input_set(1, K_OK);
        assert_eq!(m.select_team(c"Teams".as_ptr()), 0);
        assert_eq!(m.cur_team_idx(), -1);
        drop(m);

        // Handle_Teams: Edit OK sets Changed and saves team fields.
        record_reset();
        script_teams3();
        team_set(1, 12, 9); // RecruitPriority
        team_set(1, 17, 1); // MissionCount
        team_set(1, 25, 5); // MissionList[0] = TMISSION_MOVE
        team_set(1, 26, 2);
        let mut m = MapEditTmTd::new();
        m.set_cur_team(1);
        input_set(0, K_EDIT);
        input_set(1, K_ET_OK);
        input_set(2, K_OK);
        m.handle_teams(c"Teams".as_ptr());
        let s = snapshot_values(m.raw());
        assert_eq!(s[2], 1); // Changed
        assert_eq!(s[87], 9); // RecruitPriority round-trips
        assert_eq!(s[109], 5); // MissionList[0].Mission
        assert_eq!(s[110], 2); // MissionList[0].Argument
        assert_eq!(s[8], 1); // SetNameCalls
        drop(m);

        // Handle_Teams: New + Edit OK creates a heap team with ctor defaults.
        record_reset();
        script_teams3();
        let mut m = MapEditTmTd::new();
        input_set(0, K_NEW);
        input_set(1, K_ET_OK);
        input_set(2, K_OK);
        m.handle_teams(c"Teams".as_ptr());
        let s = snapshot_values(m.raw());
        assert_eq!(s[2], 1);
        assert_eq!(s[4], 1); // NewCalls
        assert_eq!(s[1], -2); // heap team (not in table)
        assert_eq!(s[87], 7); // shipped ctor RecruitPriority
        assert_eq!(s[99], 1); // IsPrebuilt
        assert_eq!(s[100], 1); // IsReinforcable
        drop(m);

        // Handle_Teams: New allocation failure shows the shipped message.
        record_reset();
        script_teams3();
        new_fails_set(1);
        let mut m = MapEditTmTd::new();
        input_set(0, K_NEW);
        input_set(1, K_OK);
        m.handle_teams(c"Teams".as_ptr());
        let s = snapshot_values(m.raw());
        assert_eq!(s[10], 1); // MessageBoxCalls
        assert_eq!(s[11], hash_str("No more teams available."));
        assert_eq!(s[2], 0);
        drop(m);

        // Handle_Teams: Delete removes the team; reselect picks first remaining.
        record_reset();
        script_teams3();
        let mut m = MapEditTmTd::new();
        m.set_cur_team(1);
        input_set(0, K_DELETE);
        input_set(1, K_OK);
        m.handle_teams(c"Teams".as_ptr());
        let s = snapshot_values(m.raw());
        assert_eq!(s[6], 1); // RemoveCalls
        assert_eq!(s[12], 2); // TeamTypes.Count_
        assert_eq!(m.cur_team_idx(), 0);
        drop(m);

        // Edit_Team: toggles and house button are saved on OK.
        record_reset();
        team_name_set(0, c"Bravo".as_ptr());
        team_set(0, 16, 1); // HOUSE_BAD
        team_set(0, 18, 1); // IsRoundAbout
        let mut m = MapEditTmTd::new();
        m.set_cur_team(0);
        input_set(0, K_ET_ROUNDABOUT);
        input_set(1, K_ET_LEARNING);
        input_set(2, K_ET_GDI);
        input_set(3, K_ET_OK);
        assert_eq!(m.edit_team(), 0);
        assert_eq!(team_get(0, 16), 0); // HOUSE_GOOD
        assert_eq!(team_get(0, 18), 0);
        assert_eq!(team_get(0, 19), 1); // IsLearning
        assert_eq!(team_get(0, 12), 7); // RecruitPriority untouched (ctor default after reset)
        drop(m);

        // Edit_Team: Add copies left-list mission 5 (MOVE) with arg toupper(0)-'A' = -65.
        record_reset();
        team_name_set(0, c"Bravo".as_ptr());
        list_index_set(1, 5);
        let mut m = MapEditTmTd::new();
        m.set_cur_team(0);
        input_set(0, K_ET_ADD);
        input_set(1, K_ET_OK);
        assert_eq!(m.edit_team(), 0);
        assert_eq!(team_get(0, 17), 1); // MissionCount
        assert_eq!(team_get(0, 25), 5); // TMISSION_MOVE
        assert_eq!(team_get(0, 26), -65);
        drop(m);

        // Team_Members: OK rewrites members in type order.
        record_reset();
        team_set(0, 1, 2);
        team_set(0, 2, 25); team_set(0, 3, 3);
        team_set(0, 4, 0); team_set(0, 5, 2);
        let mut m = MapEditTmTd::new();
        m.set_cur_team(0);
        input_set(0, K_TM_OK);
        assert_eq!(m.team_members(HOUSE_GOOD), 0);
        assert_eq!(team_get(0, 1), 2);
        assert_eq!(team_get(0, 2), 0);
        assert_eq!(team_get(0, 3), 2);
        assert_eq!(team_get(0, 4), 25);
        assert_eq!(team_get(0, 5), 3);
        drop(m);

        // Team_Members: mouse-hold increments the hovered class (unit0 = global 25).
        record_reset();
        team_set(0, 1, 2);
        team_set(0, 2, 25); team_set(0, 3, 3);
        team_set(0, 4, 0); team_set(0, 5, 2);
        tick_set(1000);
        mouse_set(480, 150);
        let mut m = MapEditTmTd::new();
        m.set_cur_team(0);
        input_set(0, 0);
        input_set(1, KN_LMOUSE);
        input_set(2, KN_LMOUSE | KN_RLSE_BIT);
        input_set(3, K_TM_OK);
        assert_eq!(m.team_members(HOUSE_GOOD), 0);
        assert_eq!(team_get(0, 5), 4);
        drop(m);

        // Team_Members: cancel leaves members untouched.
        record_reset();
        team_set(0, 1, 2);
        team_set(0, 2, 25); team_set(0, 3, 3);
        team_set(0, 4, 0); team_set(0, 5, 2);
        let mut m = MapEditTmTd::new();
        m.set_cur_team(0);
        input_set(0, K_TM_CANCEL);
        assert_eq!(m.team_members(HOUSE_GOOD), -1);
        assert_eq!(team_get(0, 2), 25);
        assert_eq!(team_get(0, 3), 3);
        drop(m);

        // Draw_Member: display record for unit0 at index 7.
        record_reset();
        win_set(640, 400);
        let mut m = MapEditTmTd::new();
        m.draw_member(type_ptr(25), 7, 4, HOUSE_BAD, 16, 42);
        let s = snapshot_values(m.raw());
        assert_eq!(s[54], 25); // LastDisplayIdx
        assert_eq!(s[55], 496); // 16 + 7*64 + 32
        assert_eq!(s[56], 66); // 42 + 24
        assert_eq!(s[57], 7); // WINDOW_EDITOR
        assert_eq!(s[58], 1); // HOUSE_BAD
        assert_eq!(s[34], 4); // LastFancyQuant
        drop(m);
    }
}

#[test]
fn mapedtm_td_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}

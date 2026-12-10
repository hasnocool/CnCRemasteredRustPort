//! Parity pins for `REDALERT/MAPEDDLG.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/mapeddlg_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted recorder.
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR` (never
//! defined by a shipped build); the stub header defines it, per the
//! `cnc_mapedtm` precedent, so the shipped body is what runs here.
//! Shipped RA values pinned below: house order SPAIN=0, GREECE=1,
//! USSR=2, GOOD=8, MULTI1=12 (DEFINES.H); scenario players
//! SPAIN=0..MPLAYER=5; `WAYPT_HOME=98`, `WAYPT_REINF=99`;
//! `DESCRIP_MAX=44`; centered 30x30 map at (49,49) from the shipped
//! Size_Map geometry (border 45,25, MAP_CELL_W/H=128).

use cnc_mapeddlg::*;

const KN_BUTTON: i32 = 0x8000;
const PK_OK: i32 = 106 | KN_BUTTON;
const PK_CANCEL: i32 = 107 | KN_BUTTON;
const PK_VARC: i32 = 111 | KN_BUTTON;
const PK_EAST: i32 = 104 | KN_BUTTON;
const PK_MPLAYER: i32 = 103 | KN_BUTTON;
const SZ_OK: i32 = 100 | KN_BUTTON;
const SZ_CANCEL: i32 = 101 | KN_BUTTON;
const SD_OK: i32 = 128 | KN_BUTTON;
const SD_CANCEL: i32 = 129 | KN_BUTTON;
const TG_EDIT: i32 = 101 | KN_BUTTON;
const TG_NEW: i32 = 102 | KN_BUTTON;
const TG_DELETE: i32 = 103 | KN_BUTTON;
const TG_OK: i32 = 104 | KN_BUTTON;

const HOUSE_SPAIN: HousesType = 0;
const HOUSE_USSR: HousesType = 2;
const HOUSE_GOOD: HousesType = 8;
const HOUSE_MULTI1: HousesType = 12;

fn hash_str(s: &str) -> i64 {
    let mut h: u64 = 5381;
    for &b in s.as_bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn suite_body() {
    unsafe {
        // Pick_Scenario: OK keeps incoming values; toggles then OK; cancel -1.
        record_reset();
        let mut m = MapEditDlg::new();
        let (mut sn, mut pl, mut dr, mut vr) = (5, 2 as ScenarioPlayerType, 1 as ScenarioDirType, 0 as ScenarioVarType);
        input_set(0, PK_OK);
        assert_eq!(m.pick_scenario(c"New Scenario".as_ptr(), &mut sn, &mut pl, &mut dr, &mut vr), 0);
        assert_eq!((sn, pl, dr, vr), (5, 2, 1, 0));
        drop(m);

        record_reset();
        let mut m = MapEditDlg::new();
        let (mut sn, mut pl, mut dr, mut vr) = (5, 2 as ScenarioPlayerType, 1 as ScenarioDirType, 0 as ScenarioVarType);
        input_set(0, PK_VARC);
        input_set(1, PK_EAST);
        input_set(2, PK_MPLAYER);
        input_set(3, PK_OK);
        assert_eq!(m.pick_scenario(c"Pick".as_ptr(), &mut sn, &mut pl, &mut dr, &mut vr), 0);
        assert_eq!((pl, dr, vr), (5, 0, 2)); // MPLAYER, EAST, VAR_C
        drop(m);

        record_reset();
        let mut m = MapEditDlg::new();
        let (mut sn, mut pl, mut dr, mut vr) = (5, 2 as ScenarioPlayerType, 1 as ScenarioDirType, 0 as ScenarioVarType);
        input_set(0, PK_CANCEL);
        assert_eq!(m.pick_scenario(c"Pick".as_ptr(), &mut sn, &mut pl, &mut dr, &mut vr), -1);
        drop(m);

        // New_Scenario: 14 houses created, centered 30x30 map, GOOD last house.
        record_reset();
        house_set(3, 0, 2);
        house_set(3, 1, 1);
        set_player_ptr(3);
        scen_name_set(c"SCU05AW.INI".as_ptr());
        let mut m = MapEditDlg::new();
        input_set(0, PK_OK);
        input_set(1, SZ_OK);
        assert_eq!(m.new_scenario(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[111], 14); // HouseCtorCalls = HOUSE_FIRST..HOUSE_COUNT
        assert_eq!(s[112], 13); // last created = HOUSE_MULTI2
        assert_eq!((s[40], s[41], s[42], s[43]), (49, 49, 30, 30));
        assert_eq!(s[3], HOUSE_GOOD as i64);
        assert_eq!(s[37], HOUSE_SPAIN as i64); // Base.House for USSR player
        assert_eq!(s[29], 16448); // Waypoint[HOME] = XY_Cell(64,64)
        assert_eq!(s[32], hash_str("SCU05AW.INI"));
        drop(m);

        // Load_Scenario multiplayer: session player registered, INI read.
        record_reset();
        scen_name_set(c"SCM01AW.INI".as_ptr());
        session_handle_set(c"Player1".as_ptr());
        session_set(1, 8);
        session_set(2, 3);
        read_scenario_set(1);
        let mut m = MapEditDlg::new();
        input_set(0, PK_MPLAYER);
        input_set(1, PK_OK);
        assert_eq!(m.load_scenario(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[60], 1); // NumPlayers
        assert_eq!(s[61], 1); // Players.Count_
        assert_eq!(s[65], hash_str("Player1"));
        assert_eq!(s[3], HOUSE_MULTI1 as i64);
        assert_eq!(s[123], 1); // GamePaletteSetCalls
        drop(m);

        // Load_Scenario read failure: CD1 prompt for Greece scen<20.
        record_reset();
        scen_name_set(c"SCG05AW.INI".as_ptr());
        read_scenario_set(0);
        let mut m = MapEditDlg::new();
        input_set(0, PK_OK);
        assert_eq!(m.load_scenario(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[109], 1); // MessageBoxCalls
        assert_eq!(s[110], hash_str("Please insert Red Alert CD1"));
        drop(m);

        // Save_Scenario composes the shipped name format.
        record_reset();
        house_set(3, 0, 2);
        house_set(3, 1, 1);
        scen_name_set(c"SCU07BW.INI".as_ptr());
        let mut m = MapEditDlg::new();
        input_set(0, PK_OK);
        assert_eq!(m.save_scenario(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[32], hash_str("SCU07BW.INI"));
        assert_eq!(s[120], 1); // WriteScenarioINICalls
        drop(m);

        // Size_Map centered OK + cancel.
        record_reset();
        scen_set(8, 0);
        let mut m = MapEditDlg::new();
        input_set(0, SZ_OK);
        assert_eq!(m.size_map(-1, -1, 30, 30), 0);
        let s = snapshot_values(m.raw());
        assert_eq!((s[40], s[41], s[42], s[43]), (49, 49, 30, 30));
        assert_eq!(s[29], 12593); // waypoint clamped to XY_Cell(49,49)
        drop(m);

        record_reset();
        let mut m = MapEditDlg::new();
        input_set(0, SZ_CANCEL);
        assert_eq!(m.size_map(-1, -1, 30, 30), -1);
        let s = snapshot_values(m.raw());
        assert_eq!((s[40], s[41], s[42], s[43]), (0, 0, 32, 32));
        drop(m);

        // Scenario_Dialog OK writes back control data; cancel does not.
        record_reset();
        for hi in 1..=14 {
            house_set(hi, 0, (hi - 1) as i64);
        }
        house_set(2, 2, 1);
        house_control_set(1, 0, 5000);
        house_control_set(1, 1, 3);
        house_control_set(1, 2, 2);
        house_control_set(1, 3, 10);
        house_control_set(1, 4, 4);
        house_control_set(1, 5, 2);
        house_control_set(1, 6, 2);
        set_player_ptr(1);
        scen_description_set(c"Test Scen".as_ptr());
        scen_set(10, 1);
        scen_set(15, 1);
        let mut m = MapEditDlg::new();
        input_set(0, SD_OK);
        assert_eq!(m.scenario_dialog(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[37], HOUSE_SPAIN as i64); // Base.House from base list index 0
        assert_eq!(s[54], 5000); // InitialCredits round-trip (HouseTable[1] = SPAIN)
        assert_eq!(s[55], 3); // TechLevel
        assert_eq!(s[56], 2); // Edge
        assert_eq!(s[36], 1); // PlayerPtr IsPlayerControl
        assert_eq!(s[31], hash_str("Test Scen"));
        drop(m);

        record_reset();
        for hi in 1..=14 {
            house_set(hi, 0, (hi - 1) as i64);
        }
        set_player_ptr(1);
        let mut m = MapEditDlg::new();
        input_set(0, SD_CANCEL);
        assert_eq!(m.scenario_dialog(), -1);
        drop(m);

        // Handle_Triggers: edit sets Changed; new+cancel deletes; delete detaches.
        record_reset();
        trigger_name_set(0, c"Bravo".as_ptr());
        trigger_name_set(1, c"Alpha".as_ptr());
        edit_trigger_set(1);
        let mut m = MapEditDlg::new();
        m.set_cur_trigger(0);
        input_set(0, TG_EDIT);
        input_set(1, TG_OK);
        m.handle_triggers();
        let s = snapshot_values(m.raw());
        assert_eq!(s[0], 1); // Changed
        assert_eq!(s[2], 0); // CurTrigger still Bravo
        drop(m);

        record_reset();
        trigger_name_set(0, c"Bravo".as_ptr());
        trigger_name_set(1, c"Alpha".as_ptr());
        edit_trigger_set(0);
        let mut m = MapEditDlg::new();
        input_set(0, TG_NEW);
        input_set(1, TG_OK);
        m.handle_triggers();
        let s = snapshot_values(m.raw());
        assert_eq!(s[101], 1); // NewCalls
        assert_eq!(s[102], 1); // DeleteCalls
        assert_eq!(s[2], 1); // reselect picks Alpha (sorted first)
        drop(m);

        record_reset();
        trigger_name_set(0, c"Bravo".as_ptr());
        trigger_name_set(1, c"Alpha".as_ptr());
        let mut m = MapEditDlg::new();
        m.set_cur_trigger(1);
        input_set(0, TG_DELETE);
        input_set(1, TG_OK);
        m.handle_triggers();
        let s = snapshot_values(m.raw());
        assert_eq!(s[107], 1); // DetachAllCalls
        assert_eq!(s[108], 2001); // LastDetachTarget = 2000 + Idx(1)
        assert_eq!(s[0], 1);
        drop(m);

        // Handle_Triggers: allocation failure message.
        record_reset();
        trigger_name_set(0, c"Bravo".as_ptr());
        trigger_name_set(1, c"Alpha".as_ptr());
        new_trigger_fails_set(1);
        let mut m = MapEditDlg::new();
        input_set(0, TG_NEW);
        input_set(1, TG_OK);
        m.handle_triggers();
        let s = snapshot_values(m.raw());
        assert_eq!(s[110], hash_str("No more triggers available."));
        drop(m);

        // Select_Trigger sorts by name: Alpha (idx1) is current with no preset.
        record_reset();
        trigger_name_set(0, c"Bravo".as_ptr());
        trigger_name_set(1, c"Alpha".as_ptr());
        let mut m = MapEditDlg::new();
        input_set(0, TG_OK);
        assert_eq!(m.select_trigger(), 0);
        assert_eq!(m.cur_trigger_idx(), 1);
        drop(m);
    }
}

#[test]
fn mapeddlg_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}

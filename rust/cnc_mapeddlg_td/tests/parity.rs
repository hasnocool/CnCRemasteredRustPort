//! Parity pins for `TIBERIANDAWN/MAPEDDLG.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/mapeddlg_td_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted recorder.
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR` (never
//! defined by a shipped build); the stub header defines it, per the
//! `cnc_mapedtm` precedent, so the shipped body is what runs here.
//! Shipped TD values pinned below: houses GOOD=0, BAD=1, NEUTRAL=2,
//! MULTI1=4 (DEFINES.H); players GDI=0, NOD=1, MPLAYER=4;
//! `WAYPT_HOME=26`, `WAYPT_REINF=27`; centered 20x20 map at (38,38)
//! from the shipped Size_Map geometry (border 152,70, MAP_CELL_W/H
//! stubbed at 96); composed name format `SC<letter>%02d<var><dir>.INI`.

use cnc_mapeddlg_td::*;

const KN_BUTTON: i32 = 0x8000;
const PK_OK: i32 = 106 | KN_BUTTON;
const PK_CANCEL: i32 = 107 | KN_BUTTON;
const PK_VARL: i32 = 113 | KN_BUTTON;
const PK_EAST: i32 = 104 | KN_BUTTON;
const PK_NOD: i32 = 101 | KN_BUTTON;
const SZ_OK: i32 = 100 | KN_BUTTON;
const SZ_CANCEL: i32 = 101 | KN_BUTTON;
const SD_GDI_E: i32 = 106 | KN_BUTTON;
const SD_OK: i32 = 113 | KN_BUTTON;
const SD_CANCEL: i32 = 114 | KN_BUTTON;
const TG_LIST: i32 = 100 | KN_BUTTON;
const TG_EDIT: i32 = 101 | KN_BUTTON;
const TG_NEW: i32 = 102 | KN_BUTTON;
const TG_DELETE: i32 = 103 | KN_BUTTON;
const TG_OK: i32 = 104 | KN_BUTTON;
const ET_NOD: i32 = 106 | KN_BUTTON;
const ET_PERSIST: i32 = 116 | KN_BUTTON;
const ET_OK: i32 = 118 | KN_BUTTON;
const ET_CANCEL: i32 = 119 | KN_BUTTON;
const IM_OK: i32 = 101 | KN_BUTTON;
const IM_CANCEL: i32 = 102 | KN_BUTTON;

const HOUSE_GOOD: i64 = 0;
const HOUSE_BAD: i64 = 1;

fn hash_str(s: &str) -> i64 {
    let mut h: u64 = 5381;
    for &b in s.as_bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn suite_body() {
    unsafe {
        // Pick_Scenario: OK keeps values; toggles (LOSE/EAST/NOD); cancel -1.
        record_reset();
        let mut m = MapEditDlgTd::new();
        let (mut sn, mut pl, mut dr, mut vr) =
            (5, 0 as ScenarioPlayerType, 1 as ScenarioDirType, 0 as ScenarioVarType);
        input_set(0, PK_OK);
        assert_eq!(m.pick_scenario(c"New Scenario".as_ptr(), &mut sn, &mut pl, &mut dr, &mut vr, 1), 0);
        assert_eq!((sn, pl, dr, vr), (5, 0, 1, 0));
        drop(m);

        record_reset();
        let mut m = MapEditDlgTd::new();
        let (mut sn, mut pl, mut dr, mut vr) =
            (5, 0 as ScenarioPlayerType, 1 as ScenarioDirType, 0 as ScenarioVarType);
        input_set(0, PK_VARL);
        input_set(1, PK_EAST);
        input_set(2, PK_NOD);
        input_set(3, PK_OK);
        assert_eq!(m.pick_scenario(c"Pick".as_ptr(), &mut sn, &mut pl, &mut dr, &mut vr, 0), 0);
        assert_eq!((pl, dr, vr), (1, 0, 5)); // NOD, EAST, LOSE
        drop(m);

        record_reset();
        let mut m = MapEditDlgTd::new();
        let (mut sn, mut pl, mut dr, mut vr) =
            (5, 0 as ScenarioPlayerType, 1 as ScenarioDirType, 0 as ScenarioVarType);
        input_set(0, PK_CANCEL);
        assert_eq!(m.pick_scenario(c"Pick".as_ptr(), &mut sn, &mut pl, &mut dr, &mut vr, 1), -1);
        drop(m);

        // New_Scenario: 10 houses (GOOD..MULTI6), centered 20x20, GOOD last house.
        record_reset();
        let mut m = MapEditDlgTd::new();
        m.set_scen(0, 5);
        m.set_scen(1, 0);
        m.set_scen(2, 1);
        m.set_scen(3, 0);
        input_set(0, PK_OK);
        input_set(1, SZ_OK);
        assert_eq!(m.new_scenario(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[122], 10); // HouseCtorCalls
        assert_eq!(s[123], 9); // last created = HOUSE_MULTI6
        assert_eq!((s[25], s[26], s[27], s[28]), (38, 38, 20, 20));
        assert_eq!(s[11], 12336); // Waypoint[HOME] = XY_Cell(48,48)
        assert_eq!(s[3], HOUSE_GOOD);
        assert_eq!(s[32], HOUSE_BAD);
        assert_eq!(s[10], hash_str("SCG05AW.INI"));
        drop(m);

        // Load_Scenario multiplayer: scripted MPlayerID, INI read ok.
        record_reset();
        build_mplayer_id_set(77);
        read_ini_set(1);
        let mut m = MapEditDlgTd::new();
        m.set_scen(0, 1);
        m.set_scen(1, 4);
        m.set_scen(2, 1);
        m.set_scen(3, 0);
        input_set(0, PK_OK);
        assert_eq!(m.load_scenario(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[22], 77); // MPlayerLocalID
        assert_eq!(s[23], 1); // MPlayerCount
        assert_eq!(s[227], 1); // BuildMPlayerIDCalls
        assert_eq!(s[3], 4); // HOUSE_MULTI1
        drop(m);

        // Load_Scenario read failure message.
        record_reset();
        read_ini_set(0);
        let mut m = MapEditDlgTd::new();
        m.set_scen(1, 0);
        input_set(0, PK_OK);
        assert_eq!(m.load_scenario(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[119], 1);
        assert_eq!(s[121], hash_str("Unable to read scenario!"));
        drop(m);

        // Save_Scenario: existing file + NO aborts; no file writes.
        record_reset();
        fopen_set(1);
        message_box_set(1);
        let mut m = MapEditDlgTd::new();
        m.set_scen(0, 5);
        m.set_scen(1, 0);
        m.set_scen(2, 1);
        m.set_scen(3, 0);
        input_set(0, PK_OK);
        assert_eq!(m.save_scenario(), -1);
        let s = snapshot_values(m.raw());
        assert_eq!(s[226], 1); // FcloseCalls
        drop(m);

        record_reset();
        house_set(1, 0, 0);
        let mut m = MapEditDlgTd::new();
        m.set_scen(0, 5);
        m.set_scen(1, 0);
        m.set_scen(2, 1);
        m.set_scen(3, 0);
        input_set(0, PK_OK);
        assert_eq!(m.save_scenario(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[10], hash_str("SCG05AW.INI"));
        assert_eq!(s[132], 1); // WriteIniCalls
        drop(m);

        // Size_Map centered + cancel.
        record_reset();
        let mut m = MapEditDlgTd::new();
        m.set_scen(4, 0);
        input_set(0, SZ_OK);
        assert_eq!(m.size_map(-1, -1, 20, 20), 0);
        let s = snapshot_values(m.raw());
        assert_eq!((s[25], s[26], s[27], s[28]), (38, 38, 20, 20));
        assert_eq!(s[11], 9766); // XY_Cell(38,38) clamp
        drop(m);

        record_reset();
        let mut m = MapEditDlgTd::new();
        input_set(0, SZ_CANCEL);
        assert_eq!(m.size_map(-1, -1, 20, 20), -1);
        let s = snapshot_values(m.raw());
        assert_eq!((s[25], s[26], s[27], s[28]), (0, 0, 32, 32));
        drop(m);

        // Scenario_Dialog: GDI edge toggle + OK credits round-trip.
        record_reset();
        house_set(1, 2, 5000);
        house_set(1, 3, 0);
        house_set(2, 2, 3000);
        house_set(2, 3, 1);
        house_set(3, 2, 1000);
        let mut m = MapEditDlgTd::new();
        m.set_scen(1, 0);
        input_set(0, SD_GDI_E);
        input_set(1, SD_OK);
        assert_eq!(m.scenario_dialog(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[37], 5000); // GOOD Credits
        assert_eq!(s[38], 1); // GOOD Edge = EAST
        drop(m);

        record_reset();
        house_set(1, 2, 5000);
        house_set(1, 3, 0);
        house_set(2, 2, 3000);
        house_set(3, 2, 1000);
        let mut m = MapEditDlgTd::new();
        m.set_scen(1, 0);
        input_set(0, SD_CANCEL);
        assert_eq!(m.scenario_dialog(), -1);
        let s = snapshot_values(m.raw());
        assert_eq!(s[38], 0); // Edge unchanged (NORTH)
        drop(m);

        // Scenario_Dialog theater change clears incompatible cell/terrain.
        record_reset();
        house_set(1, 2, 5000);
        house_set(2, 2, 3000);
        house_set(3, 2, 1000);
        cell_set(0, 0, 6);
        cell_set(0, 1, 7);
        cell_set(0, 5, 0);
        terrain_set(0, 0, 0);
        terrain_set(0, 1, 1);
        template_set(6, 1);
        list_index_set(2);
        let mut m = MapEditDlgTd::new();
        m.set_scen(1, 0);
        input_set(0, SD_OK);
        assert_eq!(m.scenario_dialog(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[50], -1); // Cell0 TType cleared
        assert_eq!(s[51], 0); // Cell0 TIcon cleared
        assert_eq!(s[142], 1); // TerrainDeleteCalls
        assert_eq!(s[139], 1); // InitTheaterCalls
        assert_eq!(s[140], 2); // THEATER_DESERT
        assert_eq!(s[141], 10); // TypeInitCalls
        drop(m);

        // Select_Trigger + list click.
        record_reset();
        trigger_name_set(0, c"Bravo".as_ptr());
        trigger_name_set(1, c"Alpha".as_ptr());
        trigger_set(0, 0, 1);
        trigger_set(0, 1, 1);
        trigger_set(0, 3, 0);
        trigger_set(0, 4, -1);
        trigger_set(1, 0, 2);
        trigger_set(1, 1, 0);
        trigger_set(1, 3, -1);
        trigger_set(1, 4, -1);
        need_mask_set(1, 2);
        need_mask_set(3, 2);
        let mut m = MapEditDlgTd::new();
        m.set_cur_trigger(0);
        input_set(0, TG_OK);
        assert_eq!(m.select_trigger(), 0);
        assert_eq!(m.cur_trigger_idx(), 0);
        drop(m);

        record_reset();
        trigger_name_set(0, c"Bravo".as_ptr());
        trigger_name_set(1, c"Alpha".as_ptr());
        trigger_set(0, 0, 1);
        trigger_set(0, 1, 1);
        trigger_set(0, 3, 0);
        trigger_set(0, 4, -1);
        trigger_set(1, 0, 2);
        trigger_set(1, 1, 0);
        trigger_set(1, 3, -1);
        trigger_set(1, 4, -1);
        need_mask_set(1, 2);
        need_mask_set(3, 2);
        list_index_set(1);
        let mut m = MapEditDlgTd::new();
        m.set_cur_trigger(0);
        input_set(0, TG_LIST);
        input_set(1, TG_OK);
        assert_eq!(m.select_trigger(), 0);
        assert_eq!(m.cur_trigger_idx(), 1);
        drop(m);

        // Edit_Trigger: house+persist saved on OK; cancel discards.
        record_reset();
        trigger_name_set(0, c"AB12".as_ptr());
        trigger_set(0, 0, 1);
        trigger_set(0, 1, 1);
        trigger_set(0, 2, 500);
        trigger_set(0, 3, 0);
        trigger_set(0, 4, -1);
        trigger_set(0, 5, 0);
        need_mask_set(0, 2);
        need_mask_set(1, 2);
        need_mask_set(3, 2);
        let mut m = MapEditDlgTd::new();
        m.set_cur_trigger(0);
        input_set(0, ET_NOD);
        input_set(1, ET_PERSIST);
        input_set(2, ET_OK);
        assert_eq!(m.edit_trigger(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[46], 1); // House = BAD
        assert_eq!(s[48], 2); // PERSISTANT
        assert_eq!(s[45], 500); // Data
        assert_eq!(s[49], hash_str("AB12"));
        drop(m);

        record_reset();
        trigger_name_set(0, c"AB12".as_ptr());
        trigger_set(0, 0, 1);
        trigger_set(0, 1, 1);
        trigger_set(0, 2, 500);
        trigger_set(0, 3, 0);
        trigger_set(0, 4, -1);
        trigger_set(0, 5, 0);
        need_mask_set(0, 2);
        need_mask_set(1, 2);
        need_mask_set(3, 2);
        let mut m = MapEditDlgTd::new();
        m.set_cur_trigger(0);
        input_set(0, ET_NOD);
        input_set(1, ET_CANCEL);
        assert_eq!(m.edit_trigger(), -1);
        let s = snapshot_values(m.raw());
        assert_eq!(s[46], 0); // House unchanged GOOD
        drop(m);

        // Handle_Triggers: edit sets Changed; new+cancel deletes; delete removes.
        record_reset();
        trigger_name_set(0, c"AB12".as_ptr());
        trigger_set(0, 0, 1);
        trigger_set(0, 1, 1);
        trigger_set(0, 2, 500);
        trigger_set(0, 3, 0);
        trigger_set(0, 4, -1);
        trigger_set(0, 5, 0);
        trigger_name_set(1, c"Alpha".as_ptr());
        trigger_set(1, 0, 2);
        trigger_set(1, 1, 0);
        trigger_set(1, 3, -1);
        trigger_set(1, 4, -1);
        need_mask_set(0, 2);
        need_mask_set(1, 2);
        need_mask_set(3, 2);
        let mut m = MapEditDlgTd::new();
        m.set_cur_trigger(0);
        input_set(0, TG_EDIT);
        input_set(1, ET_OK);
        input_set(2, TG_OK);
        m.handle_triggers();
        let s = snapshot_values(m.raw());
        assert_eq!(s[0], 1); // Changed
        drop(m);

        record_reset();
        trigger_name_set(0, c"Bravo".as_ptr());
        trigger_name_set(1, c"Alpha".as_ptr());
        trigger_set(0, 0, 1);
        trigger_set(1, 0, 2);
        let mut m = MapEditDlgTd::new();
        input_set(0, TG_NEW);
        input_set(1, ET_CANCEL);
        input_set(2, TG_OK);
        m.handle_triggers();
        let s = snapshot_values(m.raw());
        assert_eq!(s[102], 1); // DeleteCalls
        assert_eq!(s[2], 0); // reselect picks first trigger
        drop(m);

        record_reset();
        trigger_name_set(0, c"Bravo".as_ptr());
        trigger_name_set(1, c"Alpha".as_ptr());
        trigger_set(0, 0, 1);
        trigger_set(1, 0, 2);
        let mut m = MapEditDlgTd::new();
        m.set_cur_trigger(0);
        input_set(0, TG_DELETE);
        input_set(1, TG_OK);
        m.handle_triggers();
        let s = snapshot_values(m.raw());
        assert_eq!(s[103], 1); // RemoveTriggerCalls
        assert_eq!(s[0], 1); // Changed
        assert_eq!(s[2], 1); // reselect picks remaining trigger
        drop(m);

        // Import_Triggers: checked item creates a house trigger.
        record_reset();
        ini_set(c"[Triggers]\nT1=Credits,Action1,x,GDI,100\nT2=Time,Action2,x,zzz,0\n".as_ptr());
        house_name_set(1, c"GDI".as_ptr());
        need_mask_set(1, 2);
        fill_in_set(0, 1, 1);
        checked_mask_set(1);
        let mut m = MapEditDlgTd::new();
        input_set(0, IM_OK);
        assert_eq!(m.import_triggers(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[104], 1); // FillInCalls
        assert_eq!(s[105], hash_str("T1"));
        assert_eq!(s[40], 1); // HouseTriggers[GOOD].Count_
        drop(m);

        // Import_Triggers cancel + missing file.
        record_reset();
        ini_set(c"[Triggers]\nT1=Credits,Action1,x,GDI,100\n".as_ptr());
        house_name_set(1, c"GDI".as_ptr());
        checked_mask_set(1);
        let mut m = MapEditDlgTd::new();
        input_set(0, IM_CANCEL);
        assert_eq!(m.import_triggers(), -1);
        let s = snapshot_values(m.raw());
        assert_eq!(s[104], 0);
        drop(m);

        record_reset();
        file_available_set(0);
        let mut m = MapEditDlgTd::new();
        assert_eq!(m.import_triggers(), -1);
        let s = snapshot_values(m.raw());
        assert_eq!(s[221], 1); // FileCloseCalls
        drop(m);

        // Import_Teams: checked item fills in a team.
        record_reset();
        ini_set(c"[TeamTypes]\nTM1=GDI,0,0,0,0,0,0,0,0,0,2,E1,E2\n".as_ptr());
        house_name_set(1, c"GDI".as_ptr());
        checked_mask_set(1);
        let mut m = MapEditDlgTd::new();
        input_set(0, IM_OK);
        assert_eq!(m.import_teams(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[104], 1);
        assert_eq!(s[105], hash_str("TM1"));
        drop(m);
    }
}

#[test]
fn mapeddlg_td_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}

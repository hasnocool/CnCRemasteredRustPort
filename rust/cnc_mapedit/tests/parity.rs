//! Parity pins for `REDALERT/MAPEDIT.CPP` (+ included
//! `MAPEDSEL.CPP`), read off the shipped source. The differential
//! harness (`cpp/harness/mapedit_diff.cpp`) compares the same
//! behaviours against the C++ original over the scripted recorder.
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR` (never
//! defined by a shipped build); the stub header defines it, so the
//! shipped body is what runs here. Key codes, RTTI ids, popup ids
//! and window ids are stub-local values shared with the harness
//! (see `mapeditstub.h`); house/mission enum values follow the
//! shipped RA `DEFINES.H` order.

use cnc_mapedit::*;
use std::ffi::c_char;

fn hash_str(s: &str) -> i64 {
    let mut h: u64 = 5381;
    for &b in s.as_bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn snap(m: &MapEdit) -> [i64; SNAPSHOT_LEN] {
    snapshot_values(m.raw())
}

fn xy(x: i64, y: i64) -> i64 {
    ((y as u16 as i64) << 16) | (x as u16 as i64)
}

const KN_F2: i32 = 0x0108;
const KN_INSERT: i32 = 0x010A;
const KN_ESC: i32 = 0x0102;
const KN_DELETE: i32 = 0x0109;
const KN_TAB: i32 = 0x0112;
const KN_BUTTON: i32 = 0x1000;
const MAP_AREA: i32 = 516;
const POPUP_SELLABLE: i32 = 510;

#[allow(unused_unsafe)]
fn suite_body() {
    unsafe {
        // --- Constructor (shipped MapEditClass::MapEditClass) ---
        record_reset();
        let m = MapEdit::new();
        let s = snap(&m);
        assert_eq!(s[2], 8); // LastHouse = HOUSE_GOOD (RA enum)
        assert_eq!(s[195], 0); // Scen.Waypoint[WAYPT_HOME] = 0
        assert_eq!(s[196], -1); // Scen.Waypoint[WAYPT_REINF] = -1 (ScenarioClass ctor)
        assert_eq!(s[170], 0); // Changed
        assert_eq!(s[171], 0); // LMouseDown
        drop(m);

        // --- Mouse_Moved (function statics; run before AI cases) ---
        record_reset();
        object_set(0, 0, 61); // RTTI_INFANTRYTYPE (stub id)
        type_count_set(5, 1);
        let mut m = MapEdit::new();
        m.clear_list();
        prep_for_add(5);
        pooled_set(2, 15, 51); // pooled[2] type RTTI_UNITTYPE (stub id)
        mouse_set(0, 0);
        assert!(!m.mouse_moved());
        mouse_set(10, 10);
        assert!(!m.mouse_moved()); // no pending/grabbed: motion consumed
        set_field(m.raw(), 11, 0); // PendingObject = infantry type
        mouse_set(11, 10);
        assert!(m.mouse_moved()); // infantry: any motion counts
        set_field(m.raw(), 11, -1);
        current_add(2);
        grabbed_set_pooled(m.raw(), 2);
        mouse_set(20, 20);
        assert!(!m.mouse_moved()); // unit: cell unchanged
        set_field(m.raw(), 4, 7); // ZoneCell
        mouse_set(21, 20);
        assert!(m.mouse_moved()); // cell changed
        mouse_set(21, 20);
        assert!(!m.mouse_moved()); // no motion
        drop(m);

        // --- Clear_List / Add_To_List / Verify_House / Cycle_House ---
        record_reset();
        object_set(0, 0, 11); // RTTI_TEMPLATETYPE (stub id)
        object_set(0, 6, (1 << 1) | (1 << 2)); // ownable: GREECE|USSR
        type_count_set(0, 1);
        let mut m = MapEdit::new();
        m.clear_list();
        prep_for_add(0);
        let s = snap(&m);
        assert_eq!(s[0], 1); // ObjCount after Prep
        assert_eq!(s[49], 0); // unit Clear_List has no recorder increment
        assert!(add_to_list_idx(m.raw(), 0));
        let s = snap(&m);
        assert_eq!(s[0], 2);
        assert_eq!(s[21], 2); // NumType[0] Template
        assert!(verify_house_idx(m.raw(), 1, 0)); // HOUSE_GREECE
        assert!(!verify_house_idx(m.raw(), 0, 0)); // HOUSE_SPAIN not ownable
        assert_eq!(cycle_house_idx(m.raw(), 0, 0), 1); // next house (shipped unconditional break)
        assert_eq!(cycle_house_idx(m.raw(), 19, 0), 0); // HOUSE_MULTI8 wraps to HOUSE_FIRST
        assert!(!m.add_to_list(std::ptr::null()));
        drop(m);

        // --- One_Time / Init_IO / Read_INI / Write_INI ---
        record_reset();
        let mut m = MapEdit::new();
        m.one_time();
        let s = snap(&m);
        assert_eq!(s[240], 1); // MouseClass::One_TimeCalls
        assert_eq!(s[180], 256); // HealthGauge Maximum 0x100
        assert_eq!(s[183], 100); // BaseGauge Maximum
        assert_eq!(s[182], 100); // BaseGauge Value = Scen.Percent
        assert_eq!(s[186], 0); // MapArea allocated
        assert_eq!(s[263], 9); // Mission_Name calls (9 edit missions)
        m.init_io();
        assert_eq!(snap(&m)[241], 1); // MouseClass::Init_IOCalls (Debug_Map=0)
        debug_map_set(1);
        m.init_io();
        let s = snap(&m);
        assert_eq!(s[250], 3); // Add_A_Button: BaseGauge, BaseLabel, MapArea
        m.read_ini();
        m.write_ini();
        let s = snap(&m);
        assert_eq!(s[244], 1); // MouseReadINICalls
        assert_eq!(s[245], 1); // MouseWriteINICalls
        assert_eq!(s[234], 2); // Mono_PrintfCalls in Read_INI
        drop(m);

        // --- Draw_It ---
        record_reset();
        let mut m = MapEdit::new();
        m.draw_it(true);
        let s = snap(&m);
        assert_eq!(s[243], 1); // MouseDrawItCalls
        assert_eq!(s[121], 0); // no Fancy_Text_Print when !Debug_Map
        m.one_time();
        debug_map_set(1);
        m.draw_it(true);
        let s = snap(&m);
        assert_eq!(s[130], hash_str("Tiberium=%ld   "));
        buttons_set_basegauge(m.raw());
        current_add(2);
        pooled_name_set(2, "UnitA");
        pooled_set(2, 8, 77); // TargetVal
        m.draw_it(true);
        let s = snap(&m);
        assert_eq!(s[130], hash_str("UnitA (77)"));
        drop(m);

        // --- Main_Menu / AI_Menu ---
        record_reset();
        do_menu_set(2, 0); // Save Scenario
        save_scenario_result_set(0);
        let mut m = MapEdit::new();
        set_field(m.raw(), 14, 1); // Changed
        m.main_menu();
        let s = snap(&m);
        assert_eq!(s[220], 1); // SaveScenarioCalls
        assert_eq!(s[170], 0); // Changed cleared on save success
        drop(m);

        record_reset();
        do_menu_set(0, KN_ESC);
        let mut m = MapEdit::new();
        m.main_menu();
        assert_eq!(snap(&m)[228], 1); // DoMenuCalls, ESC break
        drop(m);

        record_reset();
        do_menu_set(2, 0); // Edit Teams
        let mut m = MapEdit::new();
        m.ai_menu();
        assert_eq!(snap(&m)[225], 1); // Handle_TeamsCalls
        drop(m);

        // --- AI: passthrough when !Debug_Map ---
        record_reset();
        let mut m = MapEdit::new();
        let mut input = 12345;
        m.ai(&mut input, 0, 0);
        let s = snap(&m);
        assert_eq!(s[242], 1); // MouseAICalls
        assert_eq!(s[194], 0); // Frame not incremented (early return)
        drop(m);

        // --- AI: F2 toggles editor (Go_Editor) ---
        record_reset();
        let mut m = MapEdit::new();
        m.one_time();
        debug_map_set(1);
        debug_flag_set(1);
        mouse_set(0, 0);
        click_cell_set(-1);
        let mut input = KN_F2;
        m.ai(&mut input, 0, 0);
        let s = snap(&m);
        assert_eq!(s[231], 1); // GoEditorCalls
        assert_eq!(s[232], 0); // Go_Editor(!Debug_Map) = false
        drop(m);

        // --- AI: INSERT enters placement ---
        record_reset();
        let mut m = MapEdit::new();
        debug_map_set(1);
        mouse_set(0, 0);
        click_cell_set(-1);
        let mut input = KN_INSERT;
        m.ai(&mut input, 0, 0);
        let s = snap(&m);
        assert_eq!(s[201], 1); // StubStartPlacementCalls
        assert_eq!(input, 0); // KN_NONE after handling
        drop(m);

        // --- AI: LMOUSE down, select miss -> CurrentCell ---
        record_reset();
        let mut m = MapEdit::new();
        debug_map_set(1);
        mouse_set(50, 60);
        click_cell_set(300);
        cell_object_set(-1);
        down_set(1);
        tick_count_set(1234);
        let mut input = MAP_AREA | KN_BUTTON;
        m.ai(&mut input, 0, 0);
        let s = snap(&m);
        assert_eq!(s[171], 1); // LMouseDown
        assert_eq!(s[175], 1234); // LastClickTime = TickCount()
                                  // CurrentCell is MouseClass field (slot via set_field roundtrip):
        assert_eq!(s[13], 0); // ZoneCell untouched by select-miss path
        drop(m);

        // --- AI: DELETE removes trigger from current object ---
        record_reset();
        let mut m = MapEdit::new();
        debug_map_set(1);
        mouse_set(0, 0);
        click_cell_set(-1);
        current_add(2);
        pooled_set(2, 17, 3); // Trigger idx 3
        trigger_set(3, 1); // ATTACH_OBJECT
        let mut input = KN_DELETE;
        m.ai(&mut input, 0, 0);
        let s = snap(&m);
        assert_eq!(s[170], 1); // Changed
        assert_eq!(s[128], 0); // object not deleted (trigger branch)
        drop(m);

        // --- AI: TAB Select_Next ---
        record_reset();
        let mut m = MapEdit::new();
        m.one_time();
        debug_map_set(1);
        mouse_set(0, 0);
        click_cell_set(-1);
        pooled_set(2, 1, xy(10 * 256 + 128, 20 * 256 + 128));
        pooled_set(4, 1, xy(100 * 256, 5 * 256));
        pooled_set(4, 0, 0);
        pooled_set(2, 0, 1);
        pooled_set(2, 11, 51); // TypeRTTI UNITTYPE (stub id)
        set_field(m.raw(), 21, 24 * 256);
        set_field(m.raw(), 22, 18 * 256);
        set_field(m.raw(), 8, 0);
        current_add(2);
        next_object_set(4);
        let mut input = KN_TAB;
        m.ai(&mut input, 0, 0);
        let s = snap(&m);
        assert_eq!(s[190], 4); // CurrentObject[0] is next object
        assert_eq!(s[249], xy(77 << 8, 0)); // LastTacticalCoord (scroll)
        drop(m);

        // --- AI: POPUP_SELLABLE toggles building flag ---
        record_reset();
        let mut m = MapEdit::new();
        m.one_time();
        debug_map_set(1);
        mouse_set(0, 0);
        click_cell_set(-1);
        current_add(3);
        pooled_set(3, 5, 50); // RTTI_BUILDING (stub id)
        pooled_set(3, 18, 1); // Class Level != -1
        pooled_set(3, 13, 0); // IsAllowedToSell = false
        let mut input = POPUP_SELLABLE | KN_BUTTON;
        m.ai(&mut input, 0, 0);
        let s = snap(&m);
        assert_eq!(s[184], 1); // Sellable OnOff after toggle on
        assert_eq!(s[65], 3); // LastMark = MARK_CHANGE
        drop(m);

        // --- AI: ESC stay (message box rc=1) ---
        record_reset();
        let mut m = MapEdit::new();
        debug_map_set(1);
        mouse_set(0, 0);
        click_cell_set(-1);
        wwmessagebox_result_set(1);
        let mut input = KN_ESC;
        m.ai(&mut input, 0, 0);
        let s = snap(&m);
        assert_eq!(s[126], 1); // WWMessageBoxCalls
        assert_eq!(s[233], 0); // EmergencyExitCalls: stayed in editor
        assert_eq!(input, 0);
        drop(m);

        // --- Scroll_Map ---
        record_reset();
        let mut m = MapEdit::new();
        scroll_map_result_set(1);
        debug_map_set(1);
        let mut dist = 5;
        assert!(m.scroll_map(0, &mut dist, true));
        let s = snap(&m);
        assert_eq!(s[246], 1); // MouseScrollMapCalls
        assert_eq!(s[86], 1); // FlagRedrawCalls (Debug_Map redraw)
        drop(m);

        // --- Detach ---
        record_reset();
        let mut m = MapEdit::new();
        current_add(4);
        grabbed_set_pooled(m.raw(), 4);
        assert_eq!(snap(&m)[173], 4); // GrabbedObject idx
        m.detach(current_obj0(m.raw()));
        assert_eq!(snap(&m)[173], -1);
        drop(m);

        // --- Get_Waypoint_Name ---
        record_reset();
        input_set(0, 0x0101); // KN_RETURN
        let mut m = MapEdit::new();
        let mut buf = [0 as c_char; 4];
        assert!(m.get_waypoint_name(buf.as_mut_ptr()));
        let s = snap(&m);
        assert_eq!(s[239], 1); // PaletteSetCalls
        assert_eq!(s[257], 1); // EditCtorCalls
        drop(m);

        // --- Update_Waypoint ---
        record_reset();
        let mut m = MapEdit::new();
        scen_waypoint_set(0, 100); // WAYPT_HOME preset
        set_field(m.raw(), 18, 200); // CurrentCell
        m.update_waypoint(0);
        let s = snap(&m);
        assert_eq!(s[195], 200); // Waypoint[HOME] updated
        assert_eq!(s[236], 2); // FlagCellCalls (old + new)
        assert_eq!(s[170], 1); // Changed
        drop(m);

        // --- Select_Object miss + Change_House (mapedsel TU) ---
        record_reset();
        let mut m = MapEdit::new();
        m.one_time();
        mouse_set(100, 100);
        click_cell_set(0x0203);
        cell_object_set(-1);
        current_add(2);
        assert_eq!(m.select_object(), -1);
        let s = snap(&m);
        assert_eq!(s[247], 1); // UnselectAllCalls
        assert_eq!(s[189], 0); // CurrentObject cleared
        pooled_set(3, 0, 1); // IsTechno
        pooled_set(3, 5, 10); // RTTI_UNIT (stub id)
        current_add(3);
        assert!(m.change_house(2)); // HOUSE_USSR
        let s = snap(&m);
        assert_eq!(s[10], -1); // PendingObjectPtr null (house set on CurrentObject[0])
        drop(m);
    }
}

#[test]
fn mapedit_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}

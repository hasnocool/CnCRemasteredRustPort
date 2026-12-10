//! Parity pins for `TIBERIANDAWN/MAPEDIT.CPP` + `MAPEDSEL.CPP`, read
//! off the shipped source. The differential harness
//! (`cpp/harness/mapedit_td_diff.cpp`) compares the same behaviours
//! against the C++ original over the scripted recorder.
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR` (never
//! defined by a shipped build); the stub header defines it, per the
//! `cnc_mapedit` (RA) precedent, so the shipped body is what runs
//! here. Shipped TD values pinned below: ctor `LastHouse =
//! HOUSE_GOOD`, `BasePercent = 100`, `ScenVar = SCEN_VAR_A`
//! (MAPEDIT.CPP ctor); the eight `MapEditMissions` in shipped order
//! (GUARD, STICKY, HARVEST, GUARD_AREA, RETURN, AMBUSH, HUNT,
//! SLEEP); popup button ids `POPUP_GDI = 500` .. `MAP_AREA = 514`
//! (MAPEDIT.H); `WAYPT_HOME = 26`, `WAYPT_REINF = 27` (DEFINES.H).

use cnc_mapedit_td::*;

const KN_INSERT: i32 = 0x52;
const KN_DELETE: i32 = 0x53;
const KN_TAB: i32 = 0x0F;
const KN_BUTTON: i32 = 0x8000;
const KN_HOME: i32 = 0x47;
const KN_SHIFT_BIT: i32 = 0x4000;
const KN_ESC: i32 = 0x1B;
const POPUP_BASEPERCENT: i32 = 513;
const MAP_AREA: i32 = 514;
const WAYPT_HOME: usize = 26;

fn hash_str(s: &str) -> i64 {
    let mut h: u64 = 5381;
    for &b in s.as_bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn suite_body() {
    unsafe {
        // Ctor defaults.
        record_reset();
        let m = MapEditTd::new();
        let s = snapshot_values(m.raw());
        assert_eq!(s[0], 0); // SCEN_VAR_A
        assert_eq!(s[3], 0); // HOUSE_GOOD
        assert_eq!(s[13], 100); // BasePercent
        assert_eq!(s[55], 0); // Waypoint[WAYPT_HOME]
        assert_eq!(s[51], -1); // HOUSE_NONE pending
        drop(m);

        // Add_To_List categorises by RTTI (template/unit/infantry/building).
        record_reset();
        type_set(0, 0, 70);
        type_set(1, 0, 11);
        type_set(2, 0, 21);
        type_set(3, 0, 51);
        let mut m = MapEditTd::new();
        assert!(m.add_to_list(type_ptr(0)));
        assert!(m.add_to_list(type_ptr(1)));
        assert!(m.add_to_list(type_ptr(2)));
        assert!(m.add_to_list(type_ptr(3)));
        assert!(!m.add_to_list(std::ptr::null()));
        let s = snapshot_values(m.raw());
        assert_eq!(s[1], 4);
        assert_eq!(s[14], 1); // NumType[0] template
        assert_eq!(s[18], 1); // NumType[4] unit
        assert_eq!(s[19], 1); // NumType[5] infantry
        assert_eq!(s[21], 1); // NumType[7] building
        m.clear_list();
        let s = snapshot_values(m.raw());
        assert_eq!(s[1], 0);
        assert_eq!(s[14], 0);
        drop(m);

        // One_Time: popup controls and the eight shipped missions.
        record_reset();
        let mut m = MapEditTd::new();
        m.one_time();
        let s = snapshot_values(m.raw());
        assert_eq!(s[100], 1); // MouseClass::One_Time
        assert_eq!(s[114], 1); // ControlClass (MapArea)
        assert_eq!(s[115], 7); // TextButtonClass house buttons
        assert_eq!(s[116], 1); // ListClass mission list
        assert_eq!(s[118], 1); // TriColorGaugeClass
        assert_eq!(s[120], 2); // TextLabelClass x2
        assert_eq!(s[128], 8); // AddItemCalls = NUM_EDIT_MISSIONS
        assert_eq!(s[129], hash_str("Sleep")); // last MapEditMissions entry
        assert_eq!(s[122], 100); // LastGaugeValue = BasePercent
        assert_eq!(s[34], 0); // GDIButton created
        drop(m);

        // Read_INI pulls Percent through the profile shim; Write_INI echoes it.
        record_reset();
        ww_get_profile_set(42);
        let mut m = MapEditTd::new();
        m.one_time();
        let mut buf = [0 as std::ffi::c_char; 64];
        m.read_ini(buf.as_mut_ptr());
        let s = snapshot_values(m.raw());
        assert_eq!(s[13], 42);
        assert_eq!(s[148], hash_str("Basic"));
        assert_eq!(s[149], hash_str("Percent"));
        m.write_ini(buf.as_mut_ptr());
        let s = snapshot_values(m.raw());
        assert_eq!(s[150], 1); // WWWriteProfileCalls
        assert_eq!(s[151], 42);
        drop(m);

        // Verify_House/Cycle_House over the ownable mask (GOOD|MULTI2).
        record_reset();
        type_set(0, 1, (1 << 0) | (1 << 5));
        type_set(1, 1, 0);
        let mut m = MapEditTd::new();
        assert!(m.verify_house(0, type_ptr(0)));
        assert!(!m.verify_house(1, type_ptr(0)));
        assert_eq!(m.cycle_house(0, type_ptr(0)), 5); // HOUSE_MULTI2
        assert_eq!(m.cycle_house(5, type_ptr(0)), 0); // wraps to HOUSE_GOOD
        assert_eq!(m.cycle_house(0, type_ptr(1)), -1); // HOUSE_NONE
        drop(m);

        // Select_Object hit selects and pops controls (unit mission list).
        record_reset();
        type_set(0, 0, 11); type_set(0, 1, 7); type_set(0, 2, 200);
        object_set(2, 0, 1); object_set(2, 2, 11); object_set(2, 3, 8390016);
        object_set(2, 4, 100); object_set(2, 5, 0); object_set(2, 6, 128);
        object_set(2, 7, 1); object_set(2, 8, 0); object_set(2, 10, 64);
        click_cell_set(5);
        cell_object_set(2);
        let mut m = MapEditTd::new();
        m.one_time();
        assert_eq!(m.select_object(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[62], 1); // CurrentObject.Count_
        assert_eq!(s[63], 2); // pooled idx
        assert_eq!(s[207], 1); // SelectCalls
        assert_eq!(s[121], 2); // GaugeSetValueCalls (One_Time base + popup health)
        assert_eq!(s[122], 128); // LastGaugeValue = Health_Ratio
        assert_eq!(s[84], hash_str("100")); // HealthBuf = Strength
        assert_eq!(s[131], 10); // AddButtonCalls: 3 house + 4 popup + 3 base
        drop(m);

        // Grab + move infantry to the scripted closest free spot.
        record_reset();
        object_set(3, 0, 1); object_set(3, 1, 1); object_set(3, 2, 20);
        object_set(3, 3, 8390016); object_set(3, 8, 0);
        pixel_coord_set(0x00110022);
        closest_spot_set(0x00220033);
        let mut m = MapEditTd::new();
        m.one_time();
        current_object_set(3, 1);
        m.set_field(12, 5);
        m.grab_object();
        assert_eq!(m.move_grabbed_object(), 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[65], 0x00220033); // object Coord
        assert_eq!(s[211], 2); // MarkCalls (up+down)
        assert_eq!(s[222], 2); // OccupyCalls (clear+set)
        drop(m);

        // Change_House transfers only to ownable houses.
        record_reset();
        type_set(0, 0, 11); type_set(0, 1, 3);
        object_set(2, 0, 1); object_set(2, 2, 11); object_set(2, 7, 0); object_set(2, 8, 0);
        let mut m = MapEditTd::new();
        current_object_set(2, 1);
        assert!(m.change_house(1)); // HOUSE_BAD
        assert!(!m.change_house(2)); // HOUSE_NEUTRAL not ownable
        let s = snapshot_values(m.raw());
        assert_eq!(s[72], 1); // House index
        drop(m);

        // AI INSERT starts placement; input consumed to KN_NONE.
        record_reset();
        debug_set(0, 1);
        click_cell_set(7);
        mouse_set(10, 10);
        let mut m = MapEditTd::new();
        m.one_time();
        m.set_field(9, 2560);
        m.set_field(10, 2560);
        let mut input = KN_INSERT;
        m.ai(&mut input, 0, 0);
        assert_eq!(input, 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[157], 1); // StubStartPlacementCalls
        assert_eq!(s[81], 1); // Frame incremented
        drop(m);

        // AI SHIFT-HOME records the home waypoint cell (3,2) = 515.
        record_reset();
        debug_set(0, 1);
        mouse_set(10, 10);
        let mut m = MapEditTd::new();
        m.one_time();
        m.set_field(11, 0x02000300);
        let mut input = KN_HOME | KN_SHIFT_BIT;
        m.ai(&mut input, 0, 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[55], 515);
        assert_eq!(s[10], 1); // Changed
        drop(m);

        // AI DELETE of a base-node building unlinks the node and deletes the object.
        record_reset();
        debug_set(0, 1);
        mouse_set(10, 10);
        object_set(1, 0, 1); object_set(1, 2, 50); object_set(1, 8, 0);
        type_set(0, 0, 51); type_set(0, 3, 0);
        base_node_set(0, 1, 12345);
        let mut m = MapEditTd::new();
        m.one_time();
        current_object_set(1, 1);
        let mut input = KN_DELETE;
        m.ai(&mut input, 0, 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[74], 0); // Base.Nodes.Count_
        assert_eq!(s[220], 1); // ObjectDeleteCalls
        assert_eq!(s[221], 1); // LastDeletedIdx
        drop(m);

        // AI TAB selects the next pooled object.
        record_reset();
        debug_set(0, 1);
        mouse_set(10, 10);
        object_set(1, 0, 1); object_set(1, 2, 11); object_set(1, 8, 0); object_set(1, 3, 8390016);
        object_set(2, 0, 1); object_set(2, 2, 11); object_set(2, 8, 0); object_set(2, 3, 8390016);
        type_set(0, 0, 11); type_set(0, 1, 7);
        let mut m = MapEditTd::new();
        m.one_time();
        current_object_set(1, 1);
        m.set_field(9, 2560);
        m.set_field(10, 2560);
        let mut input = KN_TAB;
        m.ai(&mut input, 0, 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[62], 1);
        assert_eq!(s[63], 2);
        drop(m);

        // AI BASEPERCENT button builds to the gauge value (100 from One_Time).
        record_reset();
        debug_set(0, 1);
        mouse_set(10, 10);
        let mut m = MapEditTd::new();
        m.one_time();
        m.set_field(3, 50);
        let mut input = POPUP_BASEPERCENT | KN_BUTTON;
        m.ai(&mut input, 0, 0);
        let s = snapshot_values(m.raw());
        assert_eq!(s[13], 100);
        assert_eq!(s[172], 1); // StubBuildBaseToCalls
        assert_eq!(s[173], 100);
        drop(m);

        // Main_Menu save clears Changed; ESC breaks out with no dispatch.
        record_reset();
        do_menu_set(0, 2);
        let mut m = MapEditTd::new();
        m.set_field(0, 1);
        m.main_menu();
        let s = snapshot_values(m.raw());
        assert_eq!(s[10], 0);
        assert_eq!(s[178], 1); // StubSaveScenarioCalls
        assert_eq!(s[137], hash_str("New Scenario"));
        drop(m);

        record_reset();
        do_menu_set(0, 0);
        unknown_key_set(KN_ESC);
        let mut m = MapEditTd::new();
        m.main_menu();
        let s = snapshot_values(m.raw());
        assert_eq!(s[174], 0); // StubNewScenarioCalls
        drop(m);

        // Draw_It in editor mode prints TotalValue as the fancy quant.
        record_reset();
        debug_set(0, 1);
        let mut m = MapEditTd::new();
        m.set_field(13, 12345);
        m.draw_it(true);
        let s = snapshot_values(m.raw());
        assert_eq!(s[247], 1); // FancyCalls
        assert_eq!(s[248], hash_str("Tiberium=%ld   "));
        assert_eq!(s[253], 12345);
        drop(m);

        // Scroll_Map flags redraw only in debug mode.
        record_reset();
        debug_set(0, 1);
        let mut m = MapEditTd::new();
        let mut dist = 5;
        assert!(m.scroll_map(0, &mut dist, true));
        let s = snapshot_values(m.raw());
        assert_eq!(s[237], 1); // FlagRedrawCalls
        assert_eq!(s[107], 1); // MouseScrollMapCalls
        drop(m);

        // Detach clears only a matching grabbed object.
        record_reset();
        let mut m = MapEditTd::new();
        m.set_grabbed_object(2);
        m.detach(pooled_ptr(3));
        let s = snapshot_values(m.raw());
        assert_eq!(s[4], 2);
        m.detach(pooled_ptr(2));
        let s = snapshot_values(m.raw());
        assert_eq!(s[4], -1);
        drop(m);
    }
}

#[test]
fn mapedit_td_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}

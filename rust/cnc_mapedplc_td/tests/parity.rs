//! Parity pins for `TIBERIANDAWN/MAPEDPLC.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/mapedplc_td_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted recorder.
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR` (never
//! defined by a shipped build); the stub header defines it, so the
//! shipped body is what runs here. Object categories are the
//! shipped order 0 Template, 1 Overlay, 2 Smudge, 3 Terrain,
//! 4 Unit, 5 Infantry, 6 Vessel, 7 Building, 8 Aircraft; button
//! ids start at BUTTON_TEMPLATE=106 with KN_BUTTON=0x1000 (stub
//! key values). RTTI ids are stub-local (see stub header).

use cnc_mapedplc_td::*;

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

fn setup_objects() {
    let counts = [2, 1, 0, 1, 2, 1, 0, 2, 1];
    for (i, c) in counts.iter().enumerate() {
        type_count_set(i as i32, *c);
    }
    // (rtti, type, width, tiberium, createfail)
    let objs: [(i32, i64, i64, i64, i64); 10] = [
        (11, 5, 2, 0, 0),
        (11, 6, 1, 0, 0),
        (21, 0, 0, 1, 0),
        (41, 0, 0, 0, 0),
        (51, 0, 0, 0, 0),
        (51, 0, 0, 0, 1),
        (61, 0, 0, 0, 0),
        (81, 3, 0, 0, 0),
        (81, 4, 0, 0, 0),
        (91, 0, 0, 0, 0),
    ];
    for (idx, (rtti, ty, w, tib, fail)) in objs.iter().enumerate() {
        object_set(idx as i32, 0, *rtti as i64);
        object_set(idx as i32, 1, *ty);
        object_set(idx as i32, 2, *w);
        object_set(idx as i32, 3, *tib);
        object_set(idx as i32, 4, *fail);
    }
    for (pos, v) in [(0, 0), (1, 1), (2, 64), (3, 65)] {
        object_occupy_set(0, pos, v);
    }
    object_occupy_set(1, 0, 0);
    let names = [
        "TemplateA",
        "TemplateB",
        "OverlayA",
        "TerrainA",
        "UnitA",
        "UnitB",
        "InfantryA",
        "BuildingA",
        "BuildingB",
        "AircraftA",
    ];
    for (idx, n) in names.iter().enumerate() {
        object_name_set(idx as i32, n);
    }
    pooled_set(4, 0, 1);
    pooled_set(4, 2, 2); // OwnerHouse HOUSE_USSR
    pooled_set(6, 0, 1);
    pooled_set(7, 0, 1);
}

fn fixture() -> MapEdit {
    record_reset();
    setup_objects();
    verify_house_set(1);
    MapEdit::new()
}

#[allow(unused_unsafe)]
fn suite_body() {
    unsafe {
        // --- Start_Placement (normal + base-building clamp + failure) ---
        let mut m = fixture();
        set_field(m.raw(), 0, 4); // LastChoice = UnitA
        set_field(m.raw(), 1, 1); // LastHouse = HOUSE_BAD (TD)
        m.start_placement();
        let s = snap(&m);
        assert_eq!(s[0], 9); // ObjCount TD prep: 2+1+0+1+2+1+0+2 (no Vessel/Aircraft)
        assert_eq!(s[5], 4); // PendingObject = UnitA (table idx 4)
        assert_eq!(s[3], 1); // PendingHouse
        assert_eq!(s[59], 1); // CreateOneOfCalls
        assert_eq!(s[60], 1); // LastCreateHouse = HOUSE_BAD idx
                              // TypeOffset cumulative: 0,2,3,3,4,6,7,7,9
        let offsets: [i64; 9] = [0, 2, 3, 3, 4, 6, 7, 7, 9];
        for i in 0..9 {
            assert_eq!(s[30 + i], offsets[i], "TypeOffset[{i}]");
        }
        drop(m);

        let mut m = fixture();
        base_house_set(0); // HOUSE_GOOD (TD)
        set_field(m.raw(), 3, 1); // BaseBuilding
        set_field(m.raw(), 0, 0);
        set_field(m.raw(), 1, 1);
        m.start_placement();
        let s = snap(&m);
        assert_eq!(s[1], 7); // LastChoice clamped to TypeOffset[7]
        assert_eq!(s[5], 7); // PendingObject = BuildingA
        assert_eq!(s[2], 0); // LastHouse = Base.House
        drop(m);

        let mut m = fixture();
        object_set(4, 4, 1); // UnitA Create_One_Of fails
        set_field(m.raw(), 0, 4);
        set_field(m.raw(), 1, 1);
        m.start_placement();
        let s = snap(&m);
        assert_eq!(s[126], 1); // WWMessageBoxCalls
        assert_eq!(s[131], hash_str("No more objects of this type available."));
        assert_eq!(s[6], 1); // PendingObjectPtr null
        assert_eq!(s[5], -1); // PendingObject cleared
        drop(m);

        // --- Placement_Dialog TD: house buttons, nav, ESC ---
        let mut m = fixture();
        for i in 0..10 {
            gadget_set(i, 100 + i);
        }
        scenplayer_set(0); // SCEN_PLAYER_GDI
        let keys = [
            0x0104,       // KN_RIGHT
            101 | 0x1000, // BUTTON_NOD | KN_BUTTON (TD id 101)
            0x0102,       // KN_ESC
        ];
        for (i, k) in keys.iter().enumerate() {
            input_set(i as i32, *k);
        }
        assert_eq!(m.placement_dialog(), -1); // cancel
        let s = snap(&m);
        assert_eq!(s[97], 3); // InputCalls
        assert_eq!(s[106], 1); // DialogBoxCalls (initial ALL only)
        assert_eq!(s[1], 1); // LastChoice after KN_RIGHT
        assert_eq!(s[2], 1); // LastHouse = HOUSE_BAD (NOD button)
        assert_eq!(s[112], 916); // DrawCaption id = TXT_NONE (stub)
        assert_eq!(s[130], hash_str("TemplateB")); // last Fancy_Text_Print
        assert_eq!(s[171], 1); // GadgetTable[1] (BAD id101) OnOff
        assert_eq!(s[170], 0); // GadgetTable[0] (GOOD id100) OnOff
        drop(m);

        let m = fixture();
        // No TypeCounts scripted beyond setup_objects in fixture():
        // use a bare fixture for the empty case.
        drop(m);
        record_reset();
        let mut m = MapEdit::new();
        assert_eq!(m.placement_dialog(), -1);
        let s = snap(&m);
        assert_eq!(s[0], 0); // ObjCount 0 -> early -1
        assert_eq!(s[49], 1); // ClearListCalls
        drop(m);

        // --- Place_Object: template with occupier ---
        let mut m = fixture();
        overpass_set(4242);
        set_field(m.raw(), 0, 4);
        set_field(m.raw(), 1, 1);
        m.start_placement();
        set_field(m.raw(), 11, 0); // PendingObject = TemplateA
        set_field(m.raw(), 12, 0); // PendingObjectPtr from TemplateA
        set_field(m.raw(), 4, 1000); // ZoneCell
        pooled_set(1, 1, 0x1234); // occupier coord
        cell_set(232, 0, 1); // CellTable[1000 & 0xFF] occupier = pooled 1
        can_enter_set(0);
        assert_eq!(m.place_object(), 0);
        let s = snap(&m);
        assert_eq!(s[64], 2); // Mark UP + DOWN for the occupier cell
        assert_eq!(s[67], 1); // CanEnterCalls
        assert_eq!(s[70], 6); // Recalc: save/restore (2) + clear loop (4 cells)
        assert_eq!(s[71], 4); // WallUpdateCalls (4 template cells)
        assert_eq!(s[18], 4242); // TotalValue = Overpass()
        assert_eq!(s[6], 1); // PendingObjectPtr cleared
        drop(m);

        let mut m = fixture();
        set_field(m.raw(), 0, 4);
        set_field(m.raw(), 1, 1);
        m.start_placement();
        set_field(m.raw(), 11, 0);
        set_field(m.raw(), 12, 0);
        set_field(m.raw(), 4, 1000);
        cell_set(232, 0, 1);
        can_enter_set(1); // MOVE_BLOCKED
        assert_eq!(m.place_object(), -1);
        let s = snap(&m);
        assert_eq!(s[61], 0); // UnlimboCalls: blocked before any Unlimbo
        drop(m);

        // --- Place_Object: infantry spot / no spot ---
        let mut m = fixture();
        mouse_set(50, 60);
        pixel_coord_set(0x0009_0009);
        closest_spot_set(0x000A_000A);
        spot_free_set(1);
        set_field(m.raw(), 0, 4);
        set_field(m.raw(), 1, 1);
        m.start_placement();
        set_field(m.raw(), 11, 6); // InfantryA
        set_field(m.raw(), 12, 6);
        assert_eq!(m.place_object(), 0);
        let s = snap(&m);
        assert_eq!(s[73], 1); // SetOccupyBitCalls
        assert_eq!(s[74], 0x000A_000A);
        drop(m);

        let mut m = fixture();
        mouse_set(50, 60);
        pixel_coord_set(0x0009_0009);
        spot_free_set(0);
        set_field(m.raw(), 0, 4);
        set_field(m.raw(), 1, 1);
        m.start_placement();
        set_field(m.raw(), 11, 6);
        set_field(m.raw(), 12, 6);
        assert_eq!(m.place_object(), -1);
        drop(m);

        // --- Place_Object: generic unit + tiberium overlay ---
        let mut m = fixture();
        overpass_set(777);
        set_field(m.raw(), 0, 4);
        set_field(m.raw(), 1, 1);
        m.start_placement();
        set_field(m.raw(), 4, 1000);
        assert_eq!(m.place_object(), 0); // UnitA generic path
        set_field(m.raw(), 11, 2); // OverlayA (IsTiberium)
        set_field(m.raw(), 12, 2);
        assert_eq!(m.place_object(), 0);
        let s = snap(&m);
        assert_eq!(s[89], 1); // OverpassCalls (overlay only)
        assert_eq!(s[18], 777);
        drop(m);

        // --- Cancel_Placement ---
        let mut m = fixture();
        set_field(m.raw(), 0, 4);
        set_field(m.raw(), 1, 1);
        m.start_placement();
        m.cancel_placement();
        let s = snap(&m);
        assert_eq!(s[128], 1); // ObjectDeleteCalls
        assert_eq!(s[129], 4); // LastDeletedTemplate = UnitA idx
        assert_eq!(s[6], 1); // PendingObjectPtr null
        drop(m);

        // --- Place_Next / Place_Prev skipping failures ---
        let mut m = fixture();
        set_field(m.raw(), 0, 4);
        set_field(m.raw(), 1, 1);
        m.start_placement();
        m.place_next();
        let s = snap(&m);
        assert_eq!(s[1], 6); // LastChoice: 5 fails creation, 6 succeeds
        assert_eq!(s[128], 1); // old pending deleted
        m.place_prev();
        let s = snap(&m);
        assert_eq!(s[1], 4);
        assert_eq!(s[128], 2);
        drop(m);

        // --- Place_Next/Prev_Category ---
        let mut m = fixture();
        set_field(m.raw(), 0, 4);
        set_field(m.raw(), 1, 1);
        m.start_placement();
        m.place_next_category();
        assert_eq!(snap(&m)[1], 6); // Unit -> Infantry category
        m.place_prev_category();
        assert_eq!(snap(&m)[1], 4); // back to first Unit
        set_field(m.raw(), 3, 1); // BaseBuilding guard
        let before = snap(&m);
        m.place_next_category();
        assert_eq!(snap(&m)[97], before[97]); // no input-side effects
        assert_eq!(snap(&m)[1], 4);
        drop(m);

        // --- Place_Home with house cycling ---
        let mut m = fixture();
        verify_house_set(0);
        cycle_house_set(1); // HOUSE_BAD (TD)
        set_field(m.raw(), 0, 4);
        set_field(m.raw(), 1, 0); // HOUSE_GOOD
        m.start_placement();
        m.place_home();
        let s = snap(&m);
        assert_eq!(s[1], 0); // LastChoice homed
        assert_eq!(s[2], 1); // LastHouse cycled to HOUSE_BAD
        assert_eq!(s[93], 1); // CycleHouseCalls
        drop(m);

        // --- Toggle_House ---
        let mut m = fixture();
        cycle_house_set(1);
        set_field(m.raw(), 0, 4);
        set_field(m.raw(), 1, 1);
        m.start_placement();
        pooled_set(4, 2, 0); // Owner = HOUSE_GOOD (TD)
                             // Pending ptr was created before the pooled script change;
                             // recreate it so Owner() reads the scripted house.
        set_field(m.raw(), 12, 4);
        m.toggle_house();
        let s = snap(&m);
        assert_eq!(s[3], 1); // PendingHouse = HOUSE_USSR
        assert_eq!(s[10], 1); // Techno House idx
        pooled_set(4, 0, 0); // non-techno
        set_field(m.raw(), 12, 4);
        let cycles = snap(&m)[93];
        m.toggle_house();
        assert_eq!(snap(&m)[93], cycles); // no cycle for non-techno
        drop(m);

        // --- Set_House_Buttons TD (Extract_Gadget by id) ---
        let mut m = fixture();
        for i in 0..10 {
            gadget_set(i, 100 + i);
        }
        m.set_house_buttons(1, 100); // HOUSE_BAD, base BUTTON_GDI=100
        let s = snap(&m);
        assert_eq!(s[171], 1); // GadgetTable[1] OnOff (BAD)
        assert_eq!(s[170], 0); // GadgetTable[0] OnOff (GOOD)
        drop(m);

        // --- Trigger placement ---
        let mut m = fixture();
        mouse_set(50, 60);
        click_cell_set(300);
        cell_object_set(2);
        trigger_set(3, 1001); // Event > EVENT_OBJECTFIRST (stub)
        set_field(m.raw(), 10, 3); // CurTrigger idx 3
        m.start_trigger_placement();
        let s = snap(&m);
        assert_eq!(s[82], 1); // LastDefaultMouse = MOUSE_CAN_MOVE (stub)
        m.place_trigger();
        let s = snap(&m);
        assert_eq!(s[140], 1); // Attaches_To calls
        assert_eq!(s[127], 0); // FindOrMakeCalls (TD does not call it)
        cell_object_set(-1);
        trigger_set(3, 5); // Event <= EVENT_OBJECTFIRST (stub)
        m.place_trigger();
        assert_eq!(snap(&m)[127], 0);
        m.stop_trigger_placement();
        let s = snap(&m);
        assert_eq!(s[11], 1); // CurTrigger null
        assert_eq!(s[82], 0); // LastDefaultMouse = MOUSE_NORMAL
        drop(m);

        // --- Build_Base_To ---
        let mut m = fixture();
        base_node_set(0, 3, 1000);
        base_node_set(1, 4, 1001);
        base_node_set(2, 5, 1002);
        base_built_set(0, 1);
        base_house_set(1);
        m.build_base_to(50);
        let s = snap(&m);
        assert_eq!(s[143], 3); // IsBuiltCalls (one per node)
        assert_eq!(s[144], 1); // GetBuildingCalls (only node 0 built)
        assert_eq!(s[128], 1); // built building deleted
        assert_eq!(s[61], 1); // UnlimboCalls (50% of 3 = 1 building)
        assert_eq!(s[63], 0); // TD Build_Base_To has no ScenarioInit inc
        assert_eq!(s[48], 0); // ...and restored
        pooled_set(3, 3, 0); // building type 3 unlimbo fails
        m.build_base_to(100);
        let s = snap(&m);
        assert_eq!(s[126], 1); // WWMessageBoxCalls
        assert_eq!(s[131], hash_str("Unable to build base!"));
        assert_eq!(s[48], 0);
        drop(m);

        // --- Start/Cancel_Base_Building ---
        let mut m = fixture();
        base_node_set(0, 3, 1000);
        base_house_set(1);
        set_field(m.raw(), 14, 40); // BasePercent (TD)
        set_field(m.raw(), 0, 0);
        set_field(m.raw(), 1, 1);
        m.start_base_building();
        let s = snap(&m);
        assert_eq!(s[4], 1); // BaseBuilding
        assert_eq!(s[5], 7); // PendingObject clamped to BuildingA
        m.cancel_base_building();
        let s = snap(&m);
        assert_eq!(s[4], 0); // BaseBuilding cleared
        assert_eq!(s[47], 100); // Scen.Percent untouched
        drop(m);

        let _ = xy(10 * 256, 20 * 256);
    }
}

#[test]
fn mapedplc_td_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}

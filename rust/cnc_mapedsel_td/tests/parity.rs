//! Parity pins for `TIBERIANDAWN/MAPEDSEL.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/mapedsel_td_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted recorder.
//!
//! The shipped body sits under `#ifdef SCENARIO_EDITOR` (never
//! defined by a shipped build); the stub header defines it, so the
//! shipped body is what runs here. Gadget ids are the test's own
//! 1..=14 assignments in TD `set_button` order (GDI1 NOD2 Neutral3
//! Multi1..4 4-7 Mission8 HealthGauge9 FacingDial10 MapArea11
//! HealthText12 BaseGauge13 BaseLabel14).
//!
//! TD differences from RA pinned here: `_Kbd`/`HiddenPage`, house
//! buttons (GDI/NOD/Neutral/Multi) instead of HouseList, active
//! `Verify_House` in `Change_House`, no `IsOwnedByPlayer` fixup,
//! `Health_Ratio()` used unscaled, base-node `Coord` (not cell).

use cnc_mapedsel_td::*;

fn xy(x: i64, y: i64) -> i64 {
    ((y as u16 as i64) << 16) | (x as u16 as i64)
}

fn hash_str(s: &str) -> i64 {
    let mut h: u64 = 5381;
    for &b in s.as_bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn hash_seq(seq: &[i64]) -> i64 {
    let mut h: u64 = 5381;
    for &v in seq {
        h = h.wrapping_mul(33).wrapping_add(v as u64);
    }
    h as i64
}

const REMOVE_ALL: [i64; 14] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 12, 10, 13, 14, 11];

struct Fixture {
    m: MapEdit,
    gadgets: Vec<*mut GadgetClass>,
}

fn fixture() -> Fixture {
    record_reset();
    let mut f = Fixture {
        m: MapEdit::new(),
        gadgets: Vec::new(),
    };
    for i in 0..14 {
        let g = new_gadget(i + 1);
        f.gadgets.push(g);
        set_button(f.m.raw(), i, g);
    }
    f
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for g in &self.gadgets {
            destroy_gadget(*g);
        }
    }
}

fn snap(f: &Fixture) -> [i64; SNAPSHOT_LEN] {
    snapshot_values(f.m.raw())
}

fn suite_body() {
    unsafe {
        // --- Select_Object paths ---
        let mut f = fixture();
        set_field(f.m.raw(), 2, 10); // TacPixelX
        set_field(f.m.raw(), 3, 20); // TacPixelY
        mouse_set(100, 100);
        click_cell_set(0x0203);
        cell_object_set(-1);
        assert_eq!(f.m.select_object(), -1);
        let s = snap(&f);
        assert_eq!(s[83], 1); // ClickCellCalcCalls
        assert_eq!(s[84], 100);
        assert_eq!(s[85], 100);
        assert_eq!(s[86], 1); // CellObjectCalls
        assert_eq!(s[80], 1); // HiddenPage ClearCalls
        assert_eq!(s[81], 1); // FlagRedrawCalls
        assert_eq!(s[72], 0); // UnselectCalls (nothing selected)
        assert_eq!(s[70], 0); // SelectCalls
        assert_eq!(s[69], hash_str("")); // HealthBuf untouched

        // Miss with a current object: unselect + popup (empty adds).
        current_add(2);
        assert_eq!(f.m.select_object(), -1);
        let s = snap(&f);
        assert_eq!(s[72], 1);
        assert_eq!(s[90], 14); // RemoveButtonCalls
        assert_eq!(s[91], hash_seq(&REMOVE_ALL));
        assert_eq!(s[88], 3); // AddButtonCalls
        assert_eq!(s[89], hash_seq(&[13, 14, 11])); // BaseGauge, BaseLabel, MapArea

        // Hit a techno unit: popup fills the unit control set.
        // ScenPlayer=GDI and VerifyHouseResult=0: no house buttons.
        object_set(3, 3, 1); // IsTechno
        object_set(3, 2, 10); // RTTI_UNIT (stub id)
        object_set(3, 11, 11); // TypeRTTI UNITTYPE
        object_set(3, 5, 14); // MISSION_HUNT
        object_set(3, 6, 128); // HealthRatio
        object_set(3, 1, 256); // Strength
        object_set(3, 8, 5); // PrimaryFacing
        object_set(3, 7, 0); // Owner HOUSE_GOOD
        current_add(2);
        cell_object_set(3);
        assert_eq!(f.m.select_object(), 0);
        let s = snap(&f);
        assert_eq!(s[70], 1); // SelectCalls
        assert_eq!(s[71], 3); // LastSelectedIdx
        assert_eq!(s[0], 1); // CurrentCount (Select re-adds)
        assert_eq!(s[1], 3);
        assert_eq!(s[19], 7); // MissionList SelectedIndex (gadget 7)
        assert_eq!(s[34], 128); // HealthGauge Value = Health_Ratio() unscaled
        assert_eq!(s[49], 5); // FacingDial Direction (gadget 9)
        assert_eq!(s[69], hash_str("256")); // HealthBuf
        assert_eq!(s[108], 3); // VerifyHouseCalls (NEUTRAL, BAD, GOOD)
        assert_eq!(s[109], 0); // LastVerifyHouse = HOUSE_GOOD
        assert_eq!(s[110], 0); // SetHouseButtonsCalls (Buttons null)
        assert_eq!(s[88], 3 + 7);
        assert_eq!(
            s[89],
            hash_seq(&[13, 14, 11, 8, 9, 12, 10, 13, 14, 11])
        );

        // Same object again: no reselect, no popup churn.
        let before = snap(&f);
        assert_eq!(f.m.select_object(), 0);
        let s = snap(&f);
        assert_eq!(s[70], before[70]);
        assert_eq!(s[72], before[72]);
        assert_eq!(s[88], before[88]);
        assert_eq!(s[90], before[90]);
        drop(f);

        // --- Select_Next scroll ---
        let mut f = fixture();
        object_set(2, 0, xy(10 * 256 + 128, 20 * 256 + 128));
        object_set(4, 0, xy(100 * 256, 5 * 256));
        set_field(f.m.raw(), 4, 24 * 256); // TacLeptonWidth -> 24 cells
        set_field(f.m.raw(), 5, 18 * 256); // TacLeptonHeight -> 18 cells
        current_add(2);
        next_object_set(4);
        f.m.select_next();
        let s = snap(&f);
        assert_eq!(s[1], 4); // CurrentObject[0] is the next object
        // cell_x=100 >= 0+24 -> tcell_x = 100-24+1 = 77; y stays 0.
        assert_eq!(s[74], xy(77 << 8, 0)); // LastTacticalCoord
        assert_eq!(s[75], 1); // ScenarioInit was 1 during Set_Tactical_Position
        assert_eq!(s[68], 0); // ...and restored after
        assert_eq!(s[5], xy(77 << 8, 0)); // TacticalCoord updated
        drop(f);

        // --- Popup_Controls building variants ---
        let mut f = fixture();
        object_set(5, 3, 1);
        object_set(5, 2, 50); // RTTI_BUILDING stub id
        object_set(5, 11, 51); // TypeRTTI BUILDINGTYPE
        object_set(5, 12, 1); // IsTurretEquipped
        object_set(5, 6, 64);
        object_set(5, 1, 100);
        object_set(5, 8, 3);
        object_set(5, 7, 1); // HOUSE_BAD
        current_add(5);
        f.m.popup_controls();
        let s = snap(&f);
        assert_eq!(s[34], 64); // HealthGauge = Health_Ratio() unscaled
        assert_eq!(s[69], hash_str("100"));
        assert_eq!(s[49], 3); // FacingDial Direction (turret equipped)
        assert_eq!(s[88], 6);
        assert_eq!(s[89], hash_seq(&[9, 12, 10, 13, 14, 11]));

        object_set(5, 12, 0); // no turret: no FacingDial add
        f.m.popup_controls();
        let s = snap(&f);
        assert_eq!(s[88], 6 + 5);
        assert_eq!(
            s[89],
            hash_seq(&[9, 12, 10, 13, 14, 11, 9, 12, 13, 14, 11])
        );
        drop(f);

        // --- Popup_Controls TD house buttons ---
        let mut f = fixture();
        object_set(6, 3, 1);
        object_set(6, 2, 10);
        object_set(6, 11, 11);
        object_set(6, 6, 10);
        object_set(6, 1, 50);
        object_set(6, 8, 2);
        object_set(6, 7, 0); // HOUSE_GOOD
        current_add(6);
        verify_house_set(1);
        scen_player_set(4); // SCEN_PLAYER_MPLAYER
        buttons_set(0);
        f.m.popup_controls();
        let s = snap(&f);
        assert_eq!(s[108], 5); // NEUTRAL, MULTI1..4
        assert_eq!(s[110], 1); // SetHouseButtonsCalls
        assert_eq!(s[111], 0); // house = HOUSE_GOOD
        assert_eq!(s[112], 500); // POPUP_GDI
        assert_eq!(s[113], 4); // ScenPlayer
        assert_eq!(s[114], 0); // Buttons non-null
        assert_eq!(s[88], 12);
        assert_eq!(
            s[89],
            hash_seq(&[3, 4, 5, 6, 7, 8, 9, 12, 10, 13, 14, 11])
        );
        scen_player_set(0); // SCEN_PLAYER_GDI
        f.m.popup_controls();
        let s = snap(&f);
        assert_eq!(s[110], 2);
        assert_eq!(s[88], 12 + 10);
        drop(f);

        // --- Grab + infantry move ---
        let mut f = fixture();
        object_set(2, 0, xy(10 * 256 + 128, 20 * 256 + 128));
        set_field(f.m.raw(), 0, 5125); // ZoneCell = XY_Cell(5,20)
        current_add(2);
        f.m.grab_object();
        let s = snap(&f);
        assert_eq!(s[2], 2); // GrabbedObject idx
        assert_eq!(s[3], 5); // GrabOffset = 5130 - 5125

        object_set(7, 4, 1); // IsInfantry
        object_set(7, 0, 0x0003_0004);
        set_field(f.m.raw(), 7, 7);
        current_add(7);
        mouse_set(50, 60);
        pixel_coord_set(0x0009_0009);
        spot_free_set(1);
        closest_spot_set(0x000A_000A);
        assert_eq!(f.m.move_grabbed_object(), 0);
        let s = snap(&f);
        assert_eq!(object_get(7, 0), 0x000A_000A);
        assert_eq!(s[92], 2); // MarkCalls (UP then DOWN)
        assert_eq!(s[93], 2); // LastMark = MARK_DOWN
        assert_eq!(s[94], 7);
        assert_eq!(s[99], 1); // ClearOccupyCalls
        assert_eq!(s[100], 0x0003_0004);
        assert_eq!(s[101], 1); // SetOccupyCalls
        assert_eq!(s[102], 0x000A_000A);

        spot_free_set(0);
        assert_eq!(f.m.move_grabbed_object(), -1);
        assert_eq!(object_get(7, 0), 0x000A_000A); // unchanged
        let s = snap(&f);
        assert_eq!(s[101], 2); // Set_Occupy_Bit still called (with 0)
        assert_eq!(s[102], 0);
        drop(f);

        // --- Building move: whole coord + base node fixup ---
        let mut f = fixture();
        object_set(8, 3, 1);
        object_set(8, 2, 50); // RTTI_BUILDING
        set_field(f.m.raw(), 0, 5125); // ZoneCell
        set_field(f.m.raw(), 6, 5); // GrabOffset
        set_field(f.m.raw(), 7, 8); // GrabbedObject
        current_add(8);
        base_add_node(8, 999);
        can_enter_set(0); // MOVE_OK
        assert_eq!(f.m.move_grabbed_object(), 0);
        // Cell_Coord(5130) then &= 0xFF00FF00 -> cell upper-left lepton.
        assert_eq!(object_get(8, 0), xy(10 * 256, 20 * 256));
        let s = snap(&f);
        assert_eq!(s[107], xy(10 * 256, 20 * 256)); // base node Coord updated
        assert_eq!(s[106], 2); // Get_Node called twice (test + assign)

        can_enter_set(1); // blocked
        assert_eq!(f.m.move_grabbed_object(), -1);
        assert_eq!(object_get(8, 0), xy(10 * 256, 20 * 256));
        drop(f);

        // --- Change_House guards + success ---
        let mut f = fixture();
        assert!(!f.m.change_house(1)); // HOUSE_BAD, no current
        object_set(9, 3, 0);
        current_add(9);
        assert!(!f.m.change_house(1)); // non-techno
        drop(f);

        let mut f = fixture();
        object_set(9, 3, 1);
        object_set(9, 2, 50);
        current_add(9);
        base_add_node(9, 42);
        assert!(!f.m.change_house(1)); // building in AI base
        let s = snap(&f);
        assert_eq!(s[105], 1); // BaseIsNodeCalls
        drop(f);

        let mut f = fixture();
        object_set(9, 3, 1);
        object_set(9, 2, 10); // RTTI_UNIT
        current_add(9);
        house_null_set(1);
        assert!(!f.m.change_house(1)); // house does not exist
        house_null_set(0);
        assert!(!f.m.change_house(1)); // Verify_House fails (result 0)
        verify_house_set(1);
        assert!(f.m.change_house(1)); // to HOUSE_BAD
        assert_eq!(object_get(9, 13), 1); // House idx
        assert_eq!(object_get(9, 14), 0); // IsOwnedByPlayer untouched in TD
        assert!(f.m.change_house(0)); // to HOUSE_GOOD
        assert_eq!(object_get(9, 13), 0);
        assert_eq!(object_get(9, 14), 0);
        drop(f);
    }
}

#[test]
fn mapedsel_td_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}

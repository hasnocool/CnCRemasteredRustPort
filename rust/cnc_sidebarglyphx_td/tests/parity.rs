// Parity tests for `SidebarGlyphxClass`, read off the shipped source
// (`TIBERIANDAWN/SIDEBARGlyphx.CPP`), not guessed:
//
// * StripClass ctor (`:296-312`): IsBuilding false, BuildableCount 0,
//   every slot ID 0 / RTTI_NONE / Factory -1 / via_capture false,
//   ParentSidebar null.
// * Which_Column (`:150-157`): BUILDINGTYPE/BUILDING -> column 0, else 1.
// * Add (`:202-220`, strip `:359-381`): Debug_Map gates; duplicates
//   rejected; VOX_NEW_CONSTRUCT (5) spoken unless ScenarioInit or
//   RTTI_SPECIAL.
// * Strip AI (`:403-457`): completed factory queues PLACE for
//   unit/aircraft/infantry pending objects, VOX_UNIT_READY (4)
//   unless blocked; buildings speak VOX_CONSTRUCTION (3).
// * Recalc: entries removed when no tech can build them and the TD
//   SPC switch (IonCannon/NukeStrike/AirStrike) is not present.
// * Code/Decode_Pointers (`:647-686`): player pointer <-> HousesType.
// * Save/Load: raw object round-trip through FileClass Read/Write_Object.

use std::sync::{Mutex, MutexGuard};

use cnc_sidebarglyphx_td::*;

static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    let g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    reset_recorders();
    g
}

fn house_with(class_house: i32) -> Box<HouseClass> {
    let mut h = new_house();
    set_house_class_house(&mut *h, class_house);
    h
}

#[test]
fn fresh_sidebar_is_shipped_ctor_state() {
    let _g = serial();
    let sb = new_sidebar();
    let snap = snapshot(&sb);
    assert_eq!(snap[0], -1); // player null
    for (col, column) in sb.Column.iter().enumerate() {
        let base = 1 + col * 122;
        assert_eq!(snap[base], 0, "IsBuilding col {col}");
        assert_eq!(snap[base + 1], 0, "BuildableCount col {col}");
        for i in 0..30 {
            let o = base + 2 + i * 4;
            assert_eq!(snap[o], 0);
            assert_eq!(snap[o + 1], RTTIType_RTTI_NONE as i64);
            assert_eq!(snap[o + 2], -1);
            assert_eq!(snap[o + 3], 0);
        }
        assert!(column.ParentSidebar.is_null());
    }
}

#[test]
fn init_clear_sets_player_and_parents() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(2);
    unsafe {
        SidebarGlyphxClass::Init_Clear(&mut *sb, &mut *h);
    }
    assert_eq!(player_tag(sb.SidebarPlayerPtr), 2);
    assert_eq!(sb.Column[0].ParentSidebar as *const _, &*sb as *const _);
    assert_eq!(sb.Column[1].ParentSidebar as *const _, &*sb as *const _);
    // Second Init_Clear(null) clears strips but keeps ParentSidebar wiring.
    unsafe {
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            7,
            false
        ));
        SidebarGlyphxClass::Init_Clear(&mut *sb, std::ptr::null_mut());
    }
    assert_eq!(player_tag(sb.SidebarPlayerPtr), -1);
    assert_eq!(sb.Column[1].BuildableCount, 0);
}

#[test]
fn add_routes_columns_dedupes_and_speaks() {
    let _g = serial();
    let mut sb = new_sidebar();
    unsafe {
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_BUILDINGTYPE,
            3,
            true
        ));
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_BUILDING,
            4,
            false
        ));
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            9,
            false
        ));
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_AIRCRAFT,
            1,
            false
        ));
        assert!(
            !SidebarGlyphxClass::Add(&mut *sb, RTTIType_RTTI_UNIT, 9, true),
            "dup"
        );
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_SPECIAL,
            2,
            false
        ));
    }
    assert_eq!(sb.Column[0].BuildableCount, 2);
    assert_eq!(sb.Column[1].BuildableCount, 3);
    assert!(sb.Column[0].Buildables[0].BuildableViaCapture);
    let stub = stub_snapshot();
    // 4 successful non-special adds spoke VOX_NEW_CONSTRUCT(5); the
    // duplicate and the special add did not.
    assert_eq!(stub[0], 4);
    assert_eq!(stub[1], 5);
    // ScenarioInit suppresses speech.
    set_scenario_init(true);
    unsafe {
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            10,
            false
        ));
    }
    assert_eq!(stub_snapshot()[0], 4);
    set_scenario_init(false);
    // Debug_Map rejects everything.
    set_debug_map(true);
    unsafe {
        assert!(!SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            11,
            false
        ));
    }
    assert_eq!(sb.Column[1].BuildableCount, 4);
    set_debug_map(false);
}

#[test]
fn factory_link_and_abandon() {
    let _g = serial();
    let mut sb = new_sidebar();
    unsafe {
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            5,
            false
        ));
        assert!(!SidebarGlyphxClass::Factory_Link(
            &mut *sb,
            3,
            RTTIType_RTTI_UNIT,
            6
        ));
        assert!(SidebarGlyphxClass::Factory_Link(
            &mut *sb,
            3,
            RTTIType_RTTI_UNIT,
            5
        ));
    }
    assert_eq!(sb.Column[1].Buildables[0].Factory, 3);
    assert_eq!(sb.Column[1].IsBuilding, 1);
    unsafe {
        assert!(SidebarGlyphxClass::Abandon_Production(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            3
        ));
        assert!(!SidebarGlyphxClass::Abandon_Production(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            3
        ));
    }
    assert_eq!(sb.Column[1].Buildables[0].Factory, -1);
    assert_eq!(sb.Column[1].IsBuilding, 0);
    // Pool factory 3 saw exactly one Abandon().
    let stub = stub_snapshot();
    assert_eq!(stub[11 + 3], 1);
}

#[test]
fn strip_ai_completed_factory_events() {
    let _g = serial();
    let mut sb = new_sidebar();
    set_factory_pool(2, true, false, true, true, RTTIType_RTTI_UNIT as i32, 0);
    unsafe {
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            5,
            false
        ));
        assert!(SidebarGlyphxClass::Factory_Link(
            &mut *sb,
            2,
            RTTIType_RTTI_UNIT,
            5
        ));
        let mut input: KeyNumType = 0;
        SidebarGlyphxClass::AI(&mut *sb, &mut input, 0, 0);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[2], 1, "one PLACE event");
    assert_eq!(stub[3], 10, "PLACE");
    assert_eq!(stub[4], RTTIType_RTTI_UNIT as i64);
    assert_eq!(stub[5], -1);
    // Speech: add spoke NEW_CONSTRUCT, completion spoke UNIT_READY(4) last.
    assert_eq!(stub[1], 4);
    // Building pending: VOX_CONSTRUCTION(3), no event.
    reset_recorders();
    set_factory_pool(2, true, false, true, true, RTTIType_RTTI_BUILDING as i32, 0);
    unsafe {
        let mut sb2 = new_sidebar();
        assert!(SidebarGlyphxClass::Add(
            &mut *sb2,
            RTTIType_RTTI_BUILDING,
            1,
            false
        ));
        assert!(SidebarGlyphxClass::Factory_Link(
            &mut *sb2,
            2,
            RTTIType_RTTI_BUILDING,
            1
        ));
        let mut input: KeyNumType = 0;
        SidebarGlyphxClass::AI(&mut *sb2, &mut input, 0, 0);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[2], 0);
    assert_eq!(stub[1], 3);
}

#[test]
fn recalc_removes_unbuildable_keeps_super() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(0);
    set_house_spc(&mut *h, 1, true, true, 0); // SPC_NUCLEAR_BOMB -> NukeStrike
    unsafe {
        SidebarGlyphxClass::Init_Clear(&mut *sb, &mut *h);
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            5,
            false
        ));
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_SPECIAL,
            2,
            false
        ));
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_SPECIAL,
            9,
            false
        ));
    }
    // Tech absent: unit removed, special 2 (SPC_NUCLEAR_BOMB) kept
    // (NukeStrike present), special 9 removed (TD switch default false).
    set_tech(false, false, 0, 0, 0);
    unsafe { SidebarGlyphxClass::Recalc(&mut *sb) };
    assert_eq!(sb.Column[1].BuildableCount, 1);
    assert_eq!(sb.Column[1].Buildables[0].BuildableID, 2);
    // Tech present but cannot build: every entry takes the tech path in
    // Recalc (the recorder's Fetch_Techno_Type answers for any type), so
    // all entries are removed.
    set_tech(true, false, 0, 0, 0);
    unsafe {
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            6,
            false
        ));
        SidebarGlyphxClass::Recalc(&mut *sb);
    }
    assert_eq!(sb.Column[1].BuildableCount, 0);
    // Tech can build: kept.
    set_tech(true, true, 0, 0, 0);
    unsafe {
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            6,
            false
        ));
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_SPECIAL,
            2,
            false
        ));
        SidebarGlyphxClass::Recalc(&mut *sb);
    }
    assert_eq!(sb.Column[1].BuildableCount, 2);
    // Debug_Map: Recalc is a no-op.
    set_debug_map(true);
    set_tech(false, false, 0, 0, 0);
    unsafe { SidebarGlyphxClass::Recalc(&mut *sb) };
    assert_eq!(sb.Column[1].BuildableCount, 2);
    set_debug_map(false);
}

#[test]
fn code_decode_pointers_round_trip() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(2);
    unsafe {
        SidebarGlyphxClass::Init_Clear(&mut *sb, &mut *h);
        SidebarGlyphxClass::Code_Pointers(&mut *sb);
        assert_eq!(player_tag(sb.SidebarPlayerPtr), 2);
        SidebarGlyphxClass::Decode_Pointers(&mut *sb);
        assert_eq!(player_tag(sb.SidebarPlayerPtr), 2);
        assert!(!sb.SidebarPlayerPtr.is_null());
        assert_eq!((*(*sb.SidebarPlayerPtr).Class).House as i32, 2);
    }
    // Null player: code -> HOUSE_NONE encoded (-2), decode -> null (-1).
    let mut sb2 = new_sidebar();
    unsafe {
        SidebarGlyphxClass::Code_Pointers(&mut *sb2);
        assert_eq!(player_tag(sb2.SidebarPlayerPtr), -2);
        SidebarGlyphxClass::Decode_Pointers(&mut *sb2);
        assert_eq!(player_tag(sb2.SidebarPlayerPtr), -1);
    }
}

#[test]
fn save_load_round_trip() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(1);
    unsafe {
        SidebarGlyphxClass::Init_Clear(&mut *sb, &mut *h);
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_BUILDINGTYPE,
            3,
            true
        ));
        assert!(SidebarGlyphxClass::Add(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            9,
            false
        ));
        assert!(SidebarGlyphxClass::Factory_Link(
            &mut *sb,
            4,
            RTTIType_RTTI_UNIT,
            9
        ));
    }
    let want = snapshot(&sb);
    let mut pipe = Box::new(FileClass {});
    let mut straw = Box::new(FileClass {});
    unsafe {
        assert!(SidebarGlyphxClass::Save(&mut *sb, &mut *pipe));
    }
    let stub = stub_snapshot();
    assert_eq!(stub[7], 1, "one Write_Object");
    assert!(stub[8] > 0, "bytes written");
    let mut sb2 = new_sidebar();
    unsafe {
        assert!(SidebarGlyphxClass::Load(&mut *sb2, &mut *straw));
    }
    assert_eq!(stub_snapshot()[9], 1, "one Read_Object");
    let got = snapshot(&sb2);
    assert_eq!(got[0], want[0], "player tag survives raw round-trip");
    assert_eq!(got, want);
    // Load re-parents the strips to the loaded object.
    assert_eq!(sb2.Column[0].ParentSidebar as *const _, &*sb2 as *const _);
    assert_eq!(sb2.Column[1].ParentSidebar as *const _, &*sb2 as *const _);
}

#[test]
fn free_functions_route_through_context() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(0);
    set_context_sidebar(&mut *sb);
    unsafe {
        // No context: free functions are no-ops returning false.
        set_context_sidebar(std::ptr::null_mut());
        assert!(!Sidebar_Glyphx_Add_57(
            RTTIType_RTTI_UNIT,
            5,
            &mut *h,
            false
        ));
        set_context_sidebar(&mut *sb);
        Sidebar_Glyphx_Init_Clear_54(&mut *h);
        assert!(Sidebar_Glyphx_Add_57(RTTIType_RTTI_UNIT, 5, &mut *h, false));
        assert!(Sidebar_Glyphx_Factory_Link_60(
            1,
            RTTIType_RTTI_UNIT,
            5,
            &mut *h
        ));
        assert!(Sidebar_Glyphx_Abandon_Production_56(
            RTTIType_RTTI_UNIT,
            1,
            &mut *h
        ));
        set_tech(true, true, 0, 0, 0);
        Sidebar_Glyphx_Recalc_58(&mut *h);
        let mut input: KeyNumType = 0;
        Sidebar_Glyphx_AI_59(&mut *h, &mut input);
        Sidebar_Glyphx_Init_IO_55(&mut *h);
    }
    assert_eq!(sb.Column[1].BuildableCount, 1);
    assert_eq!(sb.Column[1].Buildables[0].Factory, -1);
}

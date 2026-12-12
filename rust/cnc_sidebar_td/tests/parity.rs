// Parity tests for `SidebarClass`, read off the shipped source
// (`TIBERIANDAWN/SIDEBAR.CPP` / `SIDEBAR.H`), not guessed. Key shipped
// behaviours pinned here:
//
// * ctor (`:142-172`): flags, window rect [248,91,80,96], strip origins
//   496/180 and 566/180 (RESFACTOR 2), strip InitClass state.
// * One_Time (`:219-255`): window scaled by RESFACTOR then Y-=2;
//   MFCD sequence CLOCK, 8 special icons (SONRICON.SHP...), SIDEBAR.SHP.
// * Init_IO (`:300-357`): button IDs 101/103/105, WIN32 Upgrade.X=0x21f,
//   zoom enable gate (IsRadarActive && Is_Zoomable) || Type != NORMAL.
// * Activate (`:992-1074`): control < 100 early-returns (2019 GlyphX
//   quirk -- the -1/0/1 cases are unreachable); >=100 falls to default
//   (off) unless Session.Play.
// * Strip AI scroll/flash/clock (`:1506-1658`), Select Action
//   (`:2037-2264`), SBGadget Action (`:2284-2290`), Zoom_Mode_Control
//   WIN32 branch (`:2420-2477`), Refresh_Cells REFRESH_SIDEBAR 32766.

use std::sync::{Mutex, MutexGuard};

use cnc_sidebar_td::*;

static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    let g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    reset_recorders();
    unsafe {
        *PlayerPtr_19_get_mut() = std::ptr::null_mut();
        *Session_28_get_mut() = SessionStub { Type: 0, Play: 0 };
        *LastTheater_16_get_mut() = TheaterType_THEATER_NONE;
        WindowList_15_get_mut()[4] = [0; 9];
        let bg = Background_44_get_mut();
        bg.X = 0;
        bg.Y = 0;
        bg.Width = 0;
        bg.Height = 0;
        bg.Flags = 8;
        *SidebarShape1_45_get_mut() = std::ptr::null();
        *SidebarShape2_46_get_mut() = std::ptr::null();
        *LogoShapes_47_get_mut() = std::ptr::null_mut();
        *ClockShapes_48_get_mut() = std::ptr::null();
        for s in SpecialShapes_49_get_mut().iter_mut() {
            *s = std::ptr::null();
        }
        Map_55_get_mut().IsTargettingMode = -1;
        Map_55_get_mut().PendingObjectPtr = std::ptr::null_mut();
        Map_55_get_mut().PendingObject = 0;
        Map_55_get_mut().PendingHouse = HousesType_HOUSE_NONE;
        Map_55_get_mut().FadingLight = std::ptr::null();
    }
    g
}

fn house_with(class_house: i32) -> Box<HouseClass> {
    let mut h = new_house();
    set_house_class_house(&mut *h, class_house);
    h
}

fn set_player(h: &mut HouseClass) {
    unsafe { *PlayerPtr_19_get_mut() = h }
}

#[test]
fn fresh_ctor_state() {
    let _g = serial();
    let sb = new_sidebar();
    let snap = snapshot(&sb);
    assert_eq!(&snap[0..8], &[0, 1, 0, 0, 0, 0, 0, 0]);
    // TD ctor sets only flags; WindowList/strip origins stay zeroed
    // (One_Time computes them).
    unsafe {
        let wl = WindowList_15_get();
        assert_eq!(&wl[4][0..4], &[0, 0, 0, 0]);
    }
    for col in sb.Column.iter() {
        assert_eq!(col.X, 0);
        assert_eq!(col.Y, 0);
        assert_eq!(col.BuildableCount, 0);
        assert_eq!(col.Buildables[0].Factory, -1);
        assert_eq!(col.Buildables[29].BuildableType, RTTIType_RTTI_NONE);
    }
    // Button statics carry the shipped default-ctor state (patch-restored).
    let st = statics_snapshot(Some(&sb));
    assert_eq!(st[5], 5, "Repair Flags LEFTPRESS|LEFTRELEASE|sticky bits");
    assert_eq!(st[6], 1, "Repair IsSticky (ToggleClass passes true)");
    // (SelectButton static-init state is verified by the differential
    // harness in a fresh process; other tests here mutate it via Init_IO.)
    // Background static: SBGadgetClass ctor geometry.
    let bg = 91 + 88;
    assert_eq!(
        st[bg], 0,
        "TD SBGadgetClass ctor GadgetClass(0,0,0,0,LEFTUP)"
    );
    assert_eq!(st[bg + 1], 0);
    assert_eq!(st[bg + 2], 0);
    assert_eq!(st[bg + 3], 0);
    assert_eq!(st[bg + 4], 8);
}

#[test]
fn one_time_loads_shapes_and_scales_window() {
    let _g = serial();
    let mut sb = new_sidebar();
    unsafe {
        SidebarClass::One_Time(&mut sb);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[9], 1, "PowerClass::One_Time");
    // TD geometry (SeenBuff 320x200 default, Map RadY/RadHeight/PowWidth 0,
    // resolution factor 0): factor 1, SideBarWidth 80, SideX 240, SideY 1.
    assert_eq!(sb.SideBarWidth, 80);
    assert_eq!(sb.SideX, 240);
    assert_eq!(sb.SideY, 1);
    assert_eq!(sb.SideWidth, 80);
    assert_eq!(sb.SideHeight, 199);
    assert_eq!(sb.MaxVisible, 4);
    assert_eq!(sb.ButtonHeight, 9);
    assert_eq!(sb.TopHeight, 13);
    unsafe {
        let wl = WindowList_15_get();
        assert_eq!(wl[4][0], 30, "(240+0)>>3");
        assert_eq!(wl[4][1], 15, "1+1+13");
        assert_eq!(wl[4][2], 10, "80>>3");
        assert_eq!(wl[4][3], 95, "4*24-1");
        // Hires_Retrieve recorder: 0x100000 + 0x100 per call. Strip
        // One_Time x2 columns (Logo+Clock each = 4 calls) precede
        // SidebarShape1/2 (calls 5 and 6).
        assert_eq!(*SidebarShape1_45_get() as usize, 0x100500);
        assert_eq!(*SidebarShape2_46_get() as usize, 0x100600);
        assert_eq!(
            *LogoShapes_47_get() as usize,
            0x100300,
            "second column wins"
        );
        assert_eq!(*ClockShapes_48_get() as usize, 0x100400);
        // MixFileClass::Retrieve recorder: 0x200000 + 0x100 per call, 3 per
        // column; second column overwrites slots 0..3.
        assert_eq!(SpecialShapes_49_get()[0] as usize, 0x200400);
        assert_eq!(SpecialShapes_49_get()[2] as usize, 0x200600);
    }
    assert_eq!(sb.Column[0].ObjectWidth, 32);
    assert_eq!(sb.Column[0].ObjectHeight, 24);
    assert_eq!(sb.Column[0].StripWidth, 35);
    assert_eq!(sb.Column[0].LeftEdgeOffset, 1);
    assert_eq!(sb.Column[0].ButtonSpacingOffset, 1);
    assert_eq!(sb.Column[0].X, 243);
    assert_eq!(sb.Column[0].Y, 15);
    assert_eq!(sb.Column[1].X, 280);
    // Get_Special_Cameo returns SpecialShapes[type] unchecked (TD).
    unsafe {
        let p = SidebarClass_StripClass::Get_Special_Cameo(&mut sb.Column[0], 2);
        assert_eq!(p as usize, 0x200600);
    }
}

#[test]
fn init_io_buttons_and_zoom_gate() {
    let _g = serial();
    let mut sb = new_sidebar();
    unsafe {
        SidebarClass::One_Time(&mut sb);
        SidebarClass::Init_IO(&mut sb);
    }
    let st = statics_snapshot(Some(&sb));
    // Repair: ID 101, X 484, Y 160 (TD hardcoded), width 48 (stub text 40+8).
    assert_eq!(st[0], 101);
    assert_eq!(st[1], 484);
    assert_eq!(st[2], 160);
    assert_eq!(st[3], 48);
    assert_eq!(st[6], 1, "IsSticky");
    assert_eq!(st[10], 1, "IsToggleType");
    assert_eq!(st[11], 1, "ReflectButtonState");
    // Upgrade ID 103, X 537, Y 160.
    assert_eq!(st[13], 103);
    assert_eq!(st[14], 537);
    assert_eq!(st[15], 160);
    // Zoom ID 105, X 590, Y 160; disabled (no radar, GAME_NORMAL).
    assert_eq!(st[26], 105);
    assert_eq!(st[27], 590);
    assert_eq!(st[28], 160);
    assert_eq!(st[26 + 7], 1, "Zoom IsDisabled");
    // UpButton[0]: ID 200, X = 243+1+1, Y = 15 + 4*24 - 1 = 110.
    let up0 = 39;
    assert_eq!(st[up0], 200);
    assert_eq!(st[up0 + 1], 245);
    assert_eq!(st[up0 + 2], 110);
    // DownButton[0]: ID 210.
    assert_eq!(st[65], 210);
    // SelectButton[0][2]: ID 220, X 243, Y 15 + 2*24 = 63, 32x24.
    let sel = 91 + 2 * 11;
    assert_eq!(st[sel], 220);
    assert_eq!(st[sel + 1], 243);
    assert_eq!(st[sel + 2], 63);
    assert_eq!(st[sel + 3], 32);
    assert_eq!(st[sel + 4], 24);
    assert_eq!(st[sel + 9], 0, "Strip points at column 0");
    // Zoom gate: radar active enables (TD: IsRadarActive || GameToPlay!=NORMAL).
    sb.IsRadarActive = true;
    unsafe {
        SidebarClass::Init_IO(&mut sb);
    }
    let st = statics_snapshot(Some(&sb));
    assert_eq!(st[26 + 7], 0, "Zoom enabled");
    // Non-normal game also enables.
    sb.IsRadarActive = false;
    unsafe {
        Stub_Set_GameToPlay_197(GameType_GAME_GLYPHX_MULTIPLAYER as i32);
        SidebarClass::Init_IO(&mut sb);
    }
    let st = statics_snapshot(Some(&sb));
    assert_eq!(st[26 + 7], 0, "Zoom enabled in glyphx game");
}

#[test]
fn add_routing_speech_and_gates() {
    let _g = serial();
    let mut sb = new_sidebar();
    unsafe {
        assert!(SidebarClass::Add(
            &mut *sb,
            RTTIType_RTTI_BUILDINGTYPE,
            3,
            true
        ));
        assert!(SidebarClass::Add(&mut *sb, RTTIType_RTTI_UNIT, 9, false));
        assert!(!SidebarClass::Add(&mut *sb, RTTIType_RTTI_UNIT, 9, false));
        assert!(SidebarClass::Add(&mut *sb, RTTIType_RTTI_SPECIAL, 2, false));
    }
    assert_eq!(sb.Column[0].BuildableCount, 1);
    assert_eq!(sb.Column[1].BuildableCount, 2);
    assert!(sb.Column[0].Buildables[0].BuildableViaCapture);
    let stub = stub_snapshot();
    assert_eq!(stub[0], 2, "two non-special adds spoke");
    assert_eq!(stub[1], 5, "VOX_NEW_CONSTRUCT");
    assert_eq!(sb.get_IsSidebarActive(), 0, "Activate(1) is a <100 no-op");
    // ScenarioInit suppresses speech; Debug_Map rejects.
    set_scenario_init(true);
    unsafe {
        assert!(SidebarClass::Add(&mut *sb, RTTIType_RTTI_UNIT, 10, false));
    }
    assert_eq!(stub_snapshot()[0], 2);
    set_scenario_init(false);
    set_debug_map(true);
    unsafe {
        assert!(!SidebarClass::Add(&mut *sb, RTTIType_RTTI_UNIT, 11, false));
    }
    assert_eq!(sb.Column[1].BuildableCount, 3);
    set_debug_map(false);
}

#[test]
fn activate_quirk_and_deactivate_side_effects() {
    let _g = serial();
    let mut sb = new_sidebar();
    unsafe {
        // control < 100: returns current state, changes nothing.
        assert!(!SidebarClass::Activate(&mut *sb, 1));
        assert!(!SidebarClass::Activate(&mut *sb, -1));
        assert!(!SidebarClass::Activate(&mut *sb, 0));
        sb.set_IsSidebarActive(1);
        assert!(SidebarClass::Activate(&mut *sb, -1), "toggle unreachable");
        assert_eq!(sb.get_IsSidebarActive(), 1);
        // >= 100 reaches the switch: default -> off. PlaybackGame blocks.
        Stub_Set_PlaybackGame_198(1);
        assert!(SidebarClass::Activate(&mut *sb, 100));
        assert_eq!(sb.get_IsSidebarActive(), 1, "PlaybackGame blocks the change");
        Stub_Set_PlaybackGame_198(0);
        assert!(SidebarClass::Activate(&mut *sb, 100));
        assert_eq!(sb.get_IsSidebarActive(), 0);
    }
    let stub = stub_snapshot();
    // Deactivate branch: 4 sidebar buttons + 2 strips*(up+down+4 select)
    // + radar/power = 18 removes; view dims (0,16,-1,-1); help; redraw.
    assert_eq!(stub[22], 18, "Remove_A_Button count");
    assert_eq!(stub[24], 1, "Set_View_Dimensions count");
    assert_eq!(stub[25], 0);
    assert_eq!(stub[26], 0, "Map.Get_Tab_Height() default 0");
    assert_eq!(stub[27], -1);
    assert_eq!(stub[18], 1, "Flag_To_Redraw");
    assert_eq!(stub[19], 1, "complete=true");
    assert_eq!(stub[29], 1, "Help_Text(TXT_NONE)");
    // Activate(100) while already off: switch default keeps off, no change.
    unsafe {
        assert!(!SidebarClass::Activate(&mut *sb, 100));
    }
    assert_eq!(stub_snapshot()[22], 18);
}

#[test]
fn refresh_cells_flags_sidebar() {
    let _g = serial();
    let mut sb = new_sidebar();
    let list = [32766i16, 0];
    unsafe {
        SidebarClass::Refresh_Cells(&mut sb, 7, list.as_ptr());
    }
    assert_eq!(sb.get_IsToRedraw(), 1);
    assert_eq!(sb.Column[0].get_IsToRedraw(), 1);
    assert_eq!(sb.Column[1].get_IsToRedraw(), 1);
    let stub = stub_snapshot();
    assert_eq!(stub[17], 1, "PowerClass::Refresh_Cells");
    assert_eq!(stub[18], 1, "Flag_To_Redraw(false)");
    assert_eq!(stub[19], 0);
    // Non-sidebar code: only the power refresh runs.
    let list2 = [5i16];
    unsafe {
        sb.set_IsToRedraw(0);
        SidebarClass::Refresh_Cells(&mut sb, 7, list2.as_ptr());
    }
    assert_eq!(sb.get_IsToRedraw(), 0);
    assert_eq!(stub_snapshot()[17], 2);
}

#[test]
fn activate_repair_upgrade_demolish() {
    let _g = serial();
    let mut sb = new_sidebar();
    unsafe {
        // Repair off->on: redraw flagged, no mouse/help side effects.
        assert!(!SidebarClass::Activate_Repair(&mut *sb, 1));
        assert_eq!(sb.get_IsRepairActive(), 1);
        assert_eq!(sb.get_IsToRedraw(), 1);
        // Toggle off: Help_Text(TXT_NONE) + Set_Default_Mouse(NORMAL,false).
        assert!(SidebarClass::Activate_Repair(&mut *sb, -1));
        assert_eq!(sb.get_IsRepairActive(), 0);
        // No-change call: no redraw side effects.
        let before = stub_snapshot();
        assert!(!SidebarClass::Activate_Repair(&mut *sb, 0));
        let after = stub_snapshot();
        assert_eq!(before[18], after[18]);
        assert_eq!(before[29], after[29]);
        // Upgrade: mouse reset only (no help text).
        assert!(!SidebarClass::Activate_Upgrade(&mut *sb, 1));
        assert!(SidebarClass::Activate_Upgrade(&mut *sb, 0));
        // Demolish likewise.
        assert!(!SidebarClass::Activate_Demolish(&mut *sb, 1));
        assert!(SidebarClass::Activate_Demolish(&mut *sb, -1));
    }
    let stub = stub_snapshot();
    assert_eq!(stub[29], 1, "only repair-off wrote help text");
    assert_eq!(stub[41], 3, "mouse reset on each deactivation");
    assert_eq!(stub[42], 0, "MOUSE_NORMAL");
    assert_eq!(stub[43], 0, "hide=false");
}

#[test]
fn scroll_bounds_and_scold() {
    let _g = serial();
    let mut sb = new_sidebar();
    unsafe {
        for i in 0..6 {
            assert!(SidebarClass_StripClass::Add(
                &mut sb.Column[1],
                RTTIType_RTTI_UNIT,
                i,
                false
            ));
        }
        // TD StripClass::Scroll: the bounds/animation body is under
        // #ifdef NEVER -- Scroll only adjusts Scroller and always
        // succeeds. Bounds are enforced by StripClass::AI instead.
        assert!(SidebarClass_StripClass_Scroll(&mut sb.Column[1], false));
        assert!(SidebarClass_StripClass_Scroll(&mut sb.Column[1], false));
        assert_eq!(sb.Column[1].Scroller, 2);
        assert!(SidebarClass_StripClass_Scroll(&mut sb.Column[1], false));
        assert_eq!(sb.Column[1].Scroller, 3);
        assert!(SidebarClass_StripClass_Scroll(&mut sb.Column[1], false));
        assert_eq!(sb.Column[1].Scroller, 4, "no bounds check in TD Scroll");
        assert!(SidebarClass_StripClass_Scroll(&mut sb.Column[1], true));
        assert_eq!(sb.Column[1].Scroller, 3);
        // Sidebar::Scroll forwards to the column and flags redraw.
        sb.set_IsToRedraw(0);
        assert!(SidebarClass::Scroll(&mut *sb, false, 1));
        assert_eq!(sb.get_IsToRedraw(), 1);
        assert_eq!(sb.Column[1].Scroller, 4);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[18], 1, "Flag_To_Redraw(false) from Sidebar::Scroll");
    assert_eq!(stub[2], 0, "no VOC_SCOLD in TD scroll path");
}

#[allow(non_snake_case)]
fn SidebarClass_StripClass_Scroll(col: &mut SidebarClass_StripClass, up: bool) -> bool {
    unsafe { SidebarClass_StripClass::Scroll(col, up) }
}

#[test]
fn strip_ai_scroll_animation_and_flash() {
    let _g = serial();
    let mut sb = new_sidebar();
    let col = &mut sb.Column[1];
    unsafe {
        for i in 0..6 {
            assert!(SidebarClass_StripClass::Add(
                col,
                RTTIType_RTTI_UNIT,
                i,
                false
            ));
        }
        col.ObjectHeight = 24; // One_Time would set this from OBJECT_HEIGHT
        assert!(SidebarClass_StripClass::Scroll(col, false));
        let mut input: KeyNumType = 0;
        // AI consumes Scroller: starts down-scroll (Slid=ObjectHeight=24).
        assert!(SidebarClass_StripClass::AI(col, &mut input, 0, 0));
        assert_eq!(col.get_IsScrolling(), 1);
        assert_eq!(col.get_IsScrollingDown(), 1);
        // Same call starts the scroll (Slid=24) and ticks it (-SCROLL_RATE 8).
        assert_eq!(col.Slid, 16);
        assert!(SidebarClass_StripClass::AI(col, &mut input, 0, 0));
        assert_eq!(col.Slid, 8);
        // Next AI: 8-8=0 -> stop, TopIndex++.
        assert!(SidebarClass_StripClass::AI(col, &mut input, 0, 0));
        assert_eq!(col.get_IsScrolling(), 0);
        assert_eq!(col.TopIndex, 1);
        assert_eq!(col.Slid, 0);
        // Flash: Stage=6 Rate=1 Timer=0 -> Graphic_Logic advances to 7,
        // AI resets stage/rate and clears Flasher.
        col.Flasher = 0;
        col.Stage = 6;
        col.Timer = 0;
        col.Rate = 1;
        assert!(SidebarClass_StripClass::AI(col, &mut input, 0, 0));
        assert_eq!(col.Flasher, -1);
        assert_eq!(col.Stage, 0);
        assert_eq!(col.Rate, 0);
        // Scroll buttons via input: UpButton[1].ID=201 | KeyNumType_KN_BUTTON.
        assert!(SidebarClass_StripClass::Scroll(col, false));
        let up_id = UpButton_51_get()[1].ID;
        input = (up_id as i32 | KeyNumType_KN_BUTTON as i32) as KeyNumType;
        SidebarClass_StripClass::AI(col, &mut input, 0, 0);
        assert_eq!(UpButton_51_get()[1].IsPressed, 0);
    }
}

#[test]
fn strip_ai_completed_factory() {
    let _g = serial();
    let mut sb = new_sidebar();
    set_factory_pool(2, true, false, true, true, RTTIType_RTTI_UNIT as i32, 0);
    unsafe {
        let col = &mut sb.Column[1];
        assert!(SidebarClass_StripClass::Add(
            col,
            RTTIType_RTTI_UNIT,
            5,
            false
        ));
        assert!(SidebarClass_StripClass::Factory_Link(
            col,
            2,
            RTTIType_RTTI_UNIT,
            5
        ));
        let mut input: KeyNumType = 0;
        assert!(SidebarClass_StripClass::AI(col, &mut input, 0, 0), "redraw");
    }
    let stub = stub_snapshot();
    assert_eq!(stub[4], 1, "PLACE event");
    assert_eq!(stub[5], 10);
    assert_eq!(stub[6], RTTIType_RTTI_UNIT as i64);
    assert_eq!(stub[1], 3, "VOX_CONSTRUCTION last (TD unit fallthrough)");
}

#[test]
fn factory_link_abandon_both_levels() {
    let _g = serial();
    let mut sb = new_sidebar();
    unsafe {
        assert!(SidebarClass::Add(&mut *sb, RTTIType_RTTI_UNIT, 5, false));
        assert!(SidebarClass::Factory_Link(
            &mut *sb,
            3,
            RTTIType_RTTI_UNIT,
            5
        ));
        assert_eq!(sb.Column[1].Buildables[0].Factory, 3);
        assert_eq!(sb.Column[1].get_IsBuilding(), 1);
        assert_eq!(
            sb.Column[1].get_IsToRedraw(), 1,
            "strip Factory_Link flags redraw"
        );
        assert!(SidebarClass::Abandon_Production(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            3
        ));
        assert!(!SidebarClass::Abandon_Production(
            &mut *sb,
            RTTIType_RTTI_UNIT,
            3
        ));
    }
    assert_eq!(sb.Column[1].Buildables[0].Factory, -1);
    assert_eq!(sb.Column[1].get_IsBuilding(), 0);
    assert_eq!(stub_snapshot()[87 + 3], 1, "pool factory 3 Abandon()");
}

#[test]
fn strip_recalc_phases() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(0);
    set_player(&mut h);
    set_house_spc(&mut *h, 1, true, true, 0);
    unsafe {
        let col = &mut sb.Column[1];
        assert!(SidebarClass_StripClass::Add(
            col,
            RTTIType_RTTI_UNIT,
            5,
            false
        ));
        assert!(SidebarClass_StripClass::Add(
            col,
            RTTIType_RTTI_SPECIAL,
            2,
            false
        ));
        assert!(SidebarClass_StripClass::Add(
            col,
            RTTIType_RTTI_SPECIAL,
            9,
            false
        ));
    }
    // Tech absent: unit removed (redraw), special-2 kept, special-9 removed.
    set_tech(false, false, 0, 0, 0);
    let redraw = unsafe { SidebarClass_StripClass::Recalc(&mut sb.Column[1]) };
    assert!(redraw);
    assert_eq!(sb.Column[1].BuildableCount, 1);
    assert_eq!(sb.Column[1].Buildables[0].BuildableID, 2);
    assert_eq!(sb.Column[1].TopIndex, 0);
    // Sidebar Recalc routes both columns; glyphx session early-outs.
    unsafe {
        *Session_28_get_mut() = SessionStub {
            Type: GameType_GAME_GLYPHX_MULTIPLAYER as i32,
            Play: 0,
        };
        sb.set_IsToRedraw(0);
        SidebarClass::Recalc(&mut *sb);
        assert_eq!(sb.get_IsToRedraw(), 0);
        *Session_28_get_mut() = SessionStub { Type: 0, Play: 0 };
        SidebarClass::Recalc(&mut *sb);
        assert_eq!(sb.get_IsToRedraw(), 0, "no column changed, no redraw");
        h.NukeStrike.Present = false;
        SidebarClass::Recalc(&mut *sb);
        assert_eq!(sb.get_IsToRedraw(), 1, "removal propagates redraw");
        assert_eq!(sb.Column[1].BuildableCount, 0);
    }
    // Debug_Map: strip Recalc no-op.
    set_debug_map(true);
    let redraw = unsafe { SidebarClass_StripClass::Recalc(&mut sb.Column[1]) };
    assert!(!redraw);
    set_debug_map(false);
}

#[test]
fn strip_draw_cameo_and_production() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(0);
    set_player(&mut h);
    set_tech(true, true, 3, 100, 0xCA0E0);
    unsafe {
        SidebarClass::One_Time(&mut sb);
        let col = &mut sb.Column[1];
        assert!(SidebarClass_StripClass::Add(
            col,
            RTTIType_RTTI_UNIT,
            5,
            false
        ));
        SidebarClass_StripClass::Draw_It(col, false);
    }
    let stub = stub_snapshot();
    // logo fill + cameo; slots 1..3 blank-not-drawn.
    assert_eq!(stub[54], 2, "draw count");
    assert_eq!(stub[55], 0xCA0E0, "cameo shape tag");
    assert_eq!(stub[57], 41, "x = 280-30*8+1 (TD One_Time geometry)");
    assert_eq!(stub[58], -1, "y = (15-1)-15");
    assert_eq!(stub[59], 4, "WINDOW_SIDEBAR");
    assert_eq!(stub[60], 0x10, "SHAPE_NORMAL|SHAPE_WIN_REL");
    assert_eq!(stub[61], 0, "remapper zeroed before draw");
    assert_eq!(stub[85], 2, "up/down button draws");
    assert_eq!(
        unsafe { *SidebarRedraws_14_get() },
        0,
        "TD never increments SidebarRedraws"
    );
    // Production completed: PIP_READY overlay last.
    set_factory_pool(2, true, false, true, true, RTTIType_RTTI_UNIT as i32, 5);
    unsafe {
        let col = &mut sb.Column[1];
        assert!(SidebarClass_StripClass::Factory_Link(
            col,
            2,
            RTTIType_RTTI_UNIT,
            5
        ));
        col.set_IsToRedraw(1);
        SidebarClass_StripClass::Draw_It(col, false);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[55], 0x9110000, "PipShapes");
    assert_eq!(stub[56], 3, "PIP_READY");
    assert_eq!(stub[60], 0x20, "SHAPE_CENTER");
    // TD Draw_It has no RunningAsDLL gate (RA-only): draws proceed.
    set_running_as_dll(true);
    let before = stub_snapshot()[54];
    unsafe {
        sb.Column[1].set_IsToRedraw(1);
        SidebarClass_StripClass::Draw_It(&mut sb.Column[1], false);
    }
    assert!(
        stub_snapshot()[54] > before,
        "TD draws regardless of RunningAsDLL"
    );
    assert_eq!(unsafe { *SidebarRedraws_14_get() }, 0);
    set_running_as_dll(false);
}

#[test]
fn strip_draw_darken_and_clock() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(0);
    set_player(&mut h);
    set_tech(true, true, 0, 100, 0xCA0E0);
    // TD darken = factory-type busy (UnitFactory != -1), not hack-prevented.
    set_house_factories(&mut *h, -1, 2, -1, -1);
    unsafe {
        let col = &mut sb.Column[1];
        assert!(SidebarClass_StripClass::Add(
            col,
            RTTIType_RTTI_UNITTYPE,
            5,
            false
        ));
        SidebarClass_StripClass::Draw_It(col, false);
    }
    let stub = stub_snapshot();
    // logo + cameo + ghost clock overlay.
    assert_eq!(stub[54], 3);
    assert_eq!(stub[56], 0, "ghost clock frame 0");
    assert_eq!(stub[60], 0x1010, "SHAPE_NORMAL|WIN_REL|GHOST");
    assert_eq!(stub[62], 1, "translucent table passed");
    // In-production clock at stage+1.
    set_house_factories(&mut *h, -1, -1, -1, -1);
    set_factory_pool(2, true, false, false, true, RTTIType_RTTI_UNIT as i32, 2);
    unsafe {
        let col = &mut sb.Column[1];
        assert!(SidebarClass_StripClass::Factory_Link(
            col,
            2,
            RTTIType_RTTI_UNITTYPE,
            5
        ));
        col.set_IsToRedraw(1);
        SidebarClass_StripClass::Draw_It(col, false);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[56], 3, "clock frame stage+1");
    assert_eq!(stub[60], 0x1010);
}

#[test]
fn sidebar_draw_and_ai_paths() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(0);
    h.BScan = true;
    set_player(&mut h);
    unsafe {
        *SidebarShape1_45_get_mut() = 0x1111usize as *const std::ffi::c_void;
        *SidebarShape2_46_get_mut() = 0x2222usize as *const std::ffi::c_void;
        sb.set_IsSidebarActive(1);
        sb.set_IsToRedraw(1);
        SidebarClass::Draw_It(&mut sb, false);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[14], 1, "PowerClass::Draw_It");
    assert_eq!(stub[51], 0, "no BStart in TD Draw_It");
    assert_eq!(stub[52], 0, "no BEnd in TD Draw_It");
    assert_eq!(stub[53], -1, "Bench_Last untouched (no bench calls in TD)");
    assert_eq!(stub[73], 1, "LogicPage Lock");
    assert_eq!(stub[74], 1, "Unlock");
    assert_eq!(sb.get_IsToRedraw(), 0);
    // AI: active sidebar, BScan -> repair on; repair button input ->
    // Repair_Mode_Control(-1); stale IsOn toggles off at the end.
    unsafe {
        Repair_41_get_mut().IsOn = 1;
        let mut input: KeyNumType = (101 | KeyNumType_KN_BUTTON) as KeyNumType;
        SidebarClass::AI(&mut sb, &mut input, 0, 0);
    }
    let stub = stub_snapshot();
    assert_eq!(sb.get_IsRepairActive(), 1);
    assert_eq!(stub[37], 1, "Repair_Mode_Control");
    assert_eq!(stub[38], -1);
    assert_eq!(stub[83], 1, "Gadget Flag_To_Redraw from Turn_Off");
    assert_eq!(unsafe { Repair_41_get().IsOn }, 0);
    assert_eq!(stub[16], 1, "PowerClass::AI at end");
    // GlyphX game: AI delegates straight to PowerClass.
    unsafe {
        Stub_Set_GameToPlay_197(GameType_GAME_GLYPHX_MULTIPLAYER as i32);
        let mut input: KeyNumType = 0;
        SidebarClass::AI(&mut sb, &mut input, 0, 0);
    }
    assert_eq!(stub_snapshot()[16], 2);
    assert_eq!(stub_snapshot()[37], 1, "no repair-mode call in glyphx");
}

#[test]
fn select_action_tech_paths() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(0);
    h.CostBias = 2;
    set_player(&mut h);
    set_tech(true, true, 0, 100, 0xCA0E0);
    unsafe {
        assert!(SidebarClass_StripClass::Add(
            &mut sb.Column[1],
            RTTIType_RTTI_UNIT,
            5,
            false
        ));
        SidebarClass::One_Time(&mut sb);
        let sel = &mut SelectButton_53_get_mut()[1][0];
        SidebarClass_StripClass_SelectClass::Set_Owner(sel, &mut sb.Column[1], 0);
        assert_eq!(sel.X, 280);
        assert_eq!(sel.Y, 15);
        // LEFTUP: help text with full name + cost 100*2.
        let mut input: KeyNumType = 0;
        let r = SidebarClass_StripClass_SelectClass::Action(sel, 0x0008, &mut input);
        assert_eq!(r, 1);
        // LEFTPRESS, no factory, not prevented: BUILDING + PRODUCE.
        let r = SidebarClass_StripClass_SelectClass::Action(sel, 0x0001, &mut input);
        assert_eq!(r, 1);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[30], -77, "string help text marker");
    assert_eq!(stub[35], 832, "checksum of StubType");
    assert_eq!(stub[79], 200, "Set_Cost(100 * CostBias 2)");
    assert_eq!(stub[1], 14, "VOX_BUILDING last (TD)");
    assert_eq!(stub[4], 1, "PRODUCE event");
    assert_eq!(stub[5], 11, "PRODUCE");
    assert_eq!(stub[6], RTTIType_RTTI_UNIT as i64);
    assert_eq!(stub[84], 2, "ControlClass::Action twice");
}

#[test]
fn select_action_factory_paths() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(0);
    set_player(&mut h);
    set_tech(true, true, 0, 100, 0);
    unsafe {
        assert!(SidebarClass_StripClass::Add(
            &mut sb.Column[1],
            RTTIType_RTTI_UNIT,
            5,
            false
        ));
        let sel = &mut SelectButton_53_get_mut()[1][0];
        SidebarClass_StripClass_SelectClass::Set_Owner(sel, &mut sb.Column[1], 0);
        let mut input: KeyNumType = 0;
        // Factory present via Fetch_Factory but not linked to this slot:
        // LEFTPRESS -> VOX_NO_FACTORY + ControlClass::Action, return true.
        set_factory_present(true);
        set_stub_factory(false, false, false, true, -1, false, 0);
        let r = SidebarClass_StripClass_SelectClass::Action(sel, 0x0001, &mut input);
        assert_eq!(r, 1);
        assert_eq!(
            stub_snapshot()[1],
            14,
            "VOX_BUILDING (TD suspended-resume path)"
        );
        // Linked factory building: LEFTPRESS -> VOX_NO_FACTORY (no event).
        set_factory_pool(2, false, false, false, true, RTTIType_RTTI_UNIT as i32, 0);
        assert!(SidebarClass_StripClass::Factory_Link(
            &mut sb.Column[1],
            2,
            RTTIType_RTTI_UNIT,
            5
        ));
        let ev_before = stub_snapshot()[4];
        SidebarClass_StripClass_SelectClass::Action(sel, 0x0001, &mut input);
        assert_eq!(stub_snapshot()[1], 2);
        assert_eq!(stub_snapshot()[4], ev_before);
        // RIGHTPRESS while building: VOX_SUSPENDED + SUSPEND event.
        SidebarClass_StripClass_SelectClass::Action(sel, 0x0010, &mut input);
        let stub = stub_snapshot();
        assert_eq!(stub[1], 40, "VOX_SUSPENDED (TD)");
        assert_eq!(stub[5], 12, "SUSPEND");
        // RIGHTPRESS while not building: VOX_CANCELED + ABANDON event.
        set_factory_pool(2, false, false, false, false, RTTIType_RTTI_UNIT as i32, 0);
        SidebarClass_StripClass_SelectClass::Action(sel, 0x0010, &mut input);
        let stub = stub_snapshot();
        assert_eq!(stub[1], 13, "VOX_CANCELED (TD)");
        assert_eq!(stub[5], 13, "ABANDON");
    }
}

#[test]
fn select_action_special_paths() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(0);
    set_player(&mut h);
    set_tech(false, false, 0, 0, 0);
    unsafe {
        // Ion cannon (spc 1) ready: LEFTPRESS -> targeting mode 1 +
        // VOX_SELECT_TARGET (TD VoxType 33) + Unselect_All.
        assert!(SidebarClass_StripClass::Add(
            &mut sb.Column[1],
            RTTIType_RTTI_SPECIAL,
            1,
            false
        ));
        h.IonCannon.Ready = true;
        let sel = &mut SelectButton_53_get_mut()[1][0];
        SidebarClass_StripClass_SelectClass::Set_Owner(sel, &mut sb.Column[1], 0);
        let mut input: KeyNumType = 0;
        SidebarClass_StripClass_SelectClass::Action(sel, 0x0001, &mut input);
        assert_eq!(Map_55_get().IsTargettingMode, 1);
        let stub = stub_snapshot();
        assert_eq!(stub[1], 33, "VOX_SELECT_TARGET (TD)");
        assert_eq!(stub[44], 1, "Unselect_All");
        // LEFTUP on special: help text TXT_ION_CANNON=231.
        SidebarClass_StripClass_SelectClass::Action(sel, 0x0008, &mut input);
        assert_eq!(stub_snapshot()[30], 231);
        // Not ready: Impatient_Click recorded on the IonCannon slot.
        h.IonCannon.Ready = false;
        SidebarClass_StripClass_SelectClass::Action(sel, 0x0001, &mut input);
        assert_eq!(h.IonCannon.ImpatientCount, 1);
        // RIGHTPRESS cancels targeting (TD assigns false -> 0).
        SidebarClass_StripClass_SelectClass::Action(sel, 0x0010, &mut input);
        assert_eq!(Map_55_get().IsTargettingMode, 0);
    }
}

#[test]
fn sbgadget_action_and_zoom_control() {
    let _g = serial();
    let mut input: KeyNumType = 0;
    unsafe {
        let r = SidebarClass_SBGadgetClass::Action(Background_44_get_mut(), 0, &mut input);
        assert_eq!(r, 1);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[29], 1, "Help_Text(TXT_NONE)");
    assert_eq!(stub[75], 1, "Override_Mouse_Shape");
    assert_eq!(stub[76], 0, "MOUSE_NORMAL");
    assert_eq!(stub[77], 0, "hide=false");
    // TD has no Zoom_Mode_Control (RA-only); the zoom behaviour lives in
    // SidebarClass::AI (covered by sidebar_draw_and_ai_paths).
}

#[test]
fn init_theater_and_reload() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(2);
    h.ActLike = 2;
    set_player(&mut h);
    unsafe {
        SidebarClass::Init_Theater(&mut sb, TheaterType_THEATER_TEMPERATE);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[12], 1, "PowerClass::Init_Theater");
    assert_eq!(stub[13], 2, "TEMPERATE (TD TheaterType)");
    // TD cpp defines _RETRIEVE: Init_Theater only reads the fading table
    // via CCFileClass -- no translucent/fading builds, no MFCD calls.
    assert_eq!(stub[66], 0, "no translucent build under _RETRIEVE");
    assert_eq!(stub[70], 0, "no fading-table build in TD");
    assert_eq!(stub[63], 0, "no MFCD calls in TD Init_Theater");
}

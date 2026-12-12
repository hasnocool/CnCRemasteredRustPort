// Parity tests for `SidebarClass`, read off the shipped source
// (`REDALERT/SIDEBAR.CPP` / `SIDEBAR.H`), not guessed. Key shipped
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

use cnc_sidebar::*;

static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> MutexGuard<'static, ()> {
    let g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    reset_recorders();
    unsafe {
        *PlayerPtr_15_get_mut() = std::ptr::null_mut();
        *Session_17_get_mut() = SessionStub { Type: 0, Play: 0 };
        *LastTheater_12_get_mut() = TheaterType_THEATER_NONE;
        *SidebarShape_30_get_mut() = std::ptr::null_mut();
        *SidebarMiddleShape_31_get_mut() = std::ptr::null_mut();
        *SidebarBottomShape_32_get_mut() = std::ptr::null_mut();
        *LogoShapes_37_get_mut() = std::ptr::null_mut();
        *ClockShapes_38_get_mut() = std::ptr::null();
        for s in SpecialShapes_39_get_mut().iter_mut() {
            *s = std::ptr::null();
        }
        Map_44_get_mut().IsTargettingMode = -1;
        Map_44_get_mut().PendingObjectPtr = std::ptr::null_mut();
        Map_44_get_mut().PendingObject = 0;
        Map_44_get_mut().PendingHouse = HousesType_HOUSE_NONE;
        Map_44_get_mut().FadingLight = std::ptr::null();
    }
    g
}

fn house_with(class_house: i32) -> Box<HouseClass> {
    let mut h = new_house();
    set_house_class_house(&mut *h, class_house);
    h
}

fn set_player(h: &mut HouseClass) {
    unsafe { *PlayerPtr_15_get_mut() = h }
}

#[test]
fn fresh_ctor_state() {
    let _g = serial();
    let sb = new_sidebar();
    let snap = snapshot(&sb);
    assert_eq!(&snap[0..8], &[0, 1, 0, 0, 0, 0, 0, 0]);
    // WindowList sidebar row from the ctor body.
    unsafe {
        let wl = WindowList_11_get();
        assert_eq!(wl[4][0], 248);
        assert_eq!(wl[4][1], 91);
        assert_eq!(wl[4][2], 80);
        assert_eq!(wl[4][3], 96);
    }
    for (c, (x, y)) in [(496, 180), (566, 180)].iter().enumerate() {
        let col = &sb.Column[c];
        assert_eq!(col.X, *x);
        assert_eq!(col.Y, *y);
        assert_eq!(col.Flasher, -1);
        assert_eq!(col.get_IsToRedraw(), 1);
        assert_eq!(col.BuildableCount, 0);
        assert_eq!(col.Buildables[0].Factory, -1);
        assert_eq!(col.Buildables[74].BuildableType, RTTIType_RTTI_NONE);
    }
    // Button statics carry the shipped default-ctor state (patch-restored).
    let st = statics_snapshot(Some(&sb));
    assert_eq!(st[5], 5, "Repair Flags LEFTPRESS|LEFTRELEASE|sticky bits");
    assert_eq!(st[6], 1, "Repair IsSticky (ToggleClass passes true)");
    // (SelectButton static-init state is verified by the differential
    // harness in a fresh process; other tests here mutate it via Init_IO.)
    // Background static: SBGadgetClass ctor geometry.
    let bg = 91 + 88;
    assert_eq!(st[bg], 496);
    assert_eq!(st[bg + 1], 154);
    assert_eq!(st[bg + 2], 157);
    assert_eq!(st[bg + 3], 244);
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
    assert_eq!(stub[63], 19, "MFCD: 2*(CLOCK+8 specials) + SIDEBAR.SHP");
    unsafe {
        let wl = WindowList_11_get();
        assert_eq!(wl[4][0], 496);
        assert_eq!(wl[4][1], 180);
        assert_eq!(wl[4][2], 160);
        assert_eq!(wl[4][3], 192);
        assert_eq!(*ClockShapes_38_get() as usize, 0x20000);
        assert_eq!(SpecialShapes_39_get()[0] as usize, 0x20010);
        assert_eq!(SpecialShapes_39_get()[7] as usize, 0x20010 + 7 * 16);
        assert_eq!(*SidebarShape_30_get() as usize, 0x20000 + 9 * 16);
    }
    // Get_Special_Cameo bounds (SPC_COUNT=8; SPC_NONE=-1 -> null).
    unsafe {
        let p = SidebarClass_StripClass::Get_Special_Cameo(
            &mut sb.Column[0],
            SpecialWeaponType_SPC_NUCLEAR_BOMB,
        );
        assert_eq!(p as usize, 0x20020);
        let none = SidebarClass_StripClass::Get_Special_Cameo(
            &mut sb.Column[0],
            SpecialWeaponType_SPC_NONE,
        );
        assert!(none.is_null());
    }
}

#[test]
fn init_io_buttons_and_zoom_gate() {
    let _g = serial();
    let mut sb = new_sidebar();
    unsafe {
        SidebarClass::Init_IO(&mut sb);
    }
    let st = statics_snapshot(Some(&sb));
    // Repair: ID 101, X (0x1f2/2)*2=498, Y (0x96/2)*2=150.
    assert_eq!(st[0], 101);
    assert_eq!(st[1], 498);
    assert_eq!(st[2], 150);
    assert_eq!(st[6], 1, "IsSticky");
    assert_eq!(st[10], 1, "IsToggleType");
    assert_eq!(st[11], 1, "ReflectButtonState");
    // Upgrade ID 103, WIN32 X = 0x21f = 543.
    assert_eq!(st[13], 103);
    assert_eq!(st[14], 543);
    // Zoom ID 105, X (0x24c/2)*2 = 588; disabled (no radar, normal game).
    assert_eq!(st[26], 105);
    assert_eq!(st[27], 588);
    assert_eq!(st[26 + 7], 1, "Zoom IsDisabled");
    // UpButton[0]: ID 200, X = 496+4, Y = 180 + 97*2 - 1 = 373.
    let up0 = 39;
    assert_eq!(st[up0], 200);
    assert_eq!(st[up0 + 1], 500);
    assert_eq!(st[up0 + 2], 373);
    // DownButton[0]: ID 210.
    assert_eq!(st[65], 210);
    // SelectButton[0][2]: ID 220 (StripClass::BUTTON_SELECT shadows the
    // cpp-local 104), X 496, Y 180 + 2*48 = 276, 64x48.
    let sel = 91 + 2 * 11;
    assert_eq!(st[sel], 220);
    assert_eq!(st[sel + 1], 496);
    assert_eq!(st[sel + 2], 276);
    assert_eq!(st[sel + 3], 64);
    assert_eq!(st[sel + 4], 48);
    assert_eq!(st[sel + 9], 0, "Strip points at column 0");
    // Zoom enable gate: radar active + zoomable enables.
    sb.IsRadarActive = true;
    set_is_zoomable(true);
    unsafe {
        SidebarClass::Init_IO(&mut sb);
    }
    let st = statics_snapshot(Some(&sb));
    assert_eq!(st[26 + 7], 0, "Zoom enabled");
    // Non-normal session also enables.
    sb.IsRadarActive = false;
    set_is_zoomable(false);
    unsafe {
        *Session_17_get_mut() = SessionStub {
            Type: GameType_GAME_GLYPHX_MULTIPLAYER as i32,
            Play: 0,
        };
        SidebarClass::Init_IO(&mut sb);
    }
    let st = statics_snapshot(Some(&sb));
    assert_eq!(st[26 + 7], 0, "Zoom enabled in glyphx session");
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
        // >= 100 reaches the switch: default -> off. Session.Play blocks.
        *Session_17_get_mut() = SessionStub { Type: 0, Play: 1 };
        assert!(SidebarClass::Activate(&mut *sb, 100));
        assert_eq!(sb.get_IsSidebarActive(), 1, "Play blocks the change");
        *Session_17_get_mut() = SessionStub { Type: 0, Play: 0 };
        assert!(SidebarClass::Activate(&mut *sb, 100));
        assert_eq!(sb.get_IsSidebarActive(), 0);
    }
    let stub = stub_snapshot();
    // Deactivate branch: 4 sidebar buttons + 2 strips*(up+down+4 select)
    // + radar/power = 18 removes; view dims (0,16,-1,-1); help; redraw.
    assert_eq!(stub[22], 18, "Remove_A_Button count");
    assert_eq!(stub[24], 1, "Set_View_Dimensions count");
    assert_eq!(stub[25], 0);
    assert_eq!(stub[26], 16);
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
        // Strip Scroll checks TopIndex (advanced by AI), not Scroller:
        // with TopIndex 0 it always accepts down-scrolls.
        assert!(SidebarClass_StripClass_Scroll(&mut sb.Column[1], false));
        assert!(SidebarClass_StripClass_Scroll(&mut sb.Column[1], false));
        assert_eq!(sb.Column[1].Scroller, 2);
        assert!(SidebarClass_StripClass_Scroll(&mut sb.Column[1], false));
        assert_eq!(sb.Column[1].Scroller, 3);
        sb.Column[1].TopIndex = 2;
        assert!(
            !SidebarClass_StripClass_Scroll(&mut sb.Column[1], false),
            "2+4 >= 6"
        );
        // Scroll up requires TopIndex != 0.
        assert!(SidebarClass_StripClass_Scroll(&mut sb.Column[1], true));
        assert_eq!(sb.Column[1].Scroller, 2);
        sb.Column[1].TopIndex = 0;
        assert!(!SidebarClass_StripClass_Scroll(&mut sb.Column[1], true));
        // Sidebar scroll both columns succeeds via column 1 (no scold);
        // an empty sidebar scolds VOC_SCOLD (72).
        assert!(SidebarClass::Scroll(&mut *sb, false, -1));
        assert!(!SidebarClass::Scroll(&mut *sb, false, 0), "empty column");
        let mut sb2 = new_sidebar();
        assert!(!SidebarClass::Scroll(&mut *sb2, false, -1));
    }
    let stub = stub_snapshot();
    assert_eq!(stub[2], 1, "one VOC_SCOLD from the both-columns miss");
    assert_eq!(stub[3], 72);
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
        assert!(SidebarClass_StripClass::Scroll(col, false));
        let mut input: KeyNumType = 0;
        // AI consumes Scroller: starts down-scroll (Slid=24, scrolling).
        assert!(SidebarClass_StripClass::AI(col, &mut input, 0, 0));
        assert_eq!(col.get_IsScrolling(), 1);
        assert_eq!(col.get_IsScrollingDown(), 1);
        // The same call starts the scroll (Slid=24) and ticks it (-12).
        assert_eq!(col.Slid, 12);
        // Next AI: 12-12=0 -> stop, TopIndex++.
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
        let up_id = UpButton_40_get()[1].ID;
        input = (up_id as i32 | KeyNumType_KN_BUTTON as i32) as KeyNumType;
        SidebarClass_StripClass::AI(col, &mut input, 0, 0);
        assert_eq!(UpButton_40_get()[1].IsPressed, 0);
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
    assert_eq!(stub[1], 4, "VOX_UNIT_READY last");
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
    set_house_super(&mut *h, 2, true, true, 0);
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
        *Session_17_get_mut() = SessionStub {
            Type: GameType_GAME_GLYPHX_MULTIPLAYER as i32,
            Play: 0,
        };
        sb.set_IsToRedraw(0);
        SidebarClass::Recalc(&mut *sb);
        assert_eq!(sb.get_IsToRedraw(), 0);
        *Session_17_get_mut() = SessionStub { Type: 0, Play: 0 };
        SidebarClass::Recalc(&mut *sb);
        assert_eq!(sb.get_IsToRedraw(), 0, "no column changed, no redraw");
        h.SuperWeapon[2].Present = false;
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
    assert_eq!(stub[57], 322, "x = 566-248+4");
    assert_eq!(stub[58], 89, "y = 180-91");
    assert_eq!(stub[59], 4, "WINDOW_SIDEBAR");
    assert_eq!(stub[60], 0x10, "SHAPE_NORMAL|SHAPE_WIN_REL");
    assert_eq!(stub[61], 0, "remapper zeroed before draw");
    assert_eq!(stub[85], 2, "up/down button draws");
    assert_eq!(unsafe { *SidebarRedraws_10_get() }, 1);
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
    // RunningAsDLL: redraws counted, nothing drawn.
    set_running_as_dll(true);
    let before = stub_snapshot()[54];
    unsafe {
        sb.Column[1].set_IsToRedraw(1);
        SidebarClass_StripClass::Draw_It(&mut sb.Column[1], false);
    }
    assert_eq!(stub_snapshot()[54], before);
    // SidebarRedraws++ sits after the RunningAsDLL return: still 2.
    assert_eq!(unsafe { *SidebarRedraws_10_get() }, 2);
    set_running_as_dll(false);
}

#[test]
fn strip_draw_darken_and_clock() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(0);
    set_player(&mut h);
    set_tech(true, true, 0, 100, 0xCA0E0);
    set_hack_prevented(true);
    unsafe {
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
    // logo + cameo + ghost clock overlay.
    assert_eq!(stub[54], 3);
    assert_eq!(stub[56], 0, "ghost clock frame 0");
    assert_eq!(stub[60], 0x1010, "SHAPE_NORMAL|WIN_REL|GHOST");
    assert_eq!(stub[62], 1, "translucent table passed");
    // In-production clock at stage+1.
    set_hack_prevented(false);
    set_factory_pool(2, true, false, false, true, RTTIType_RTTI_UNIT as i32, 2);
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
        *SidebarShape_30_get_mut() = 0x1111usize as *mut std::ffi::c_void;
        *SidebarMiddleShape_31_get_mut() = 0x2222usize as *mut std::ffi::c_void;
        *SidebarBottomShape_32_get_mut() = 0x3333usize as *mut std::ffi::c_void;
        sb.set_IsSidebarActive(1);
        sb.set_IsToRedraw(1);
        SidebarClass::Draw_It(&mut sb, false);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[14], 1, "PowerClass::Draw_It");
    assert_eq!(stub[51], 1, "BStart(BENCH_SIDEBAR)");
    assert_eq!(stub[52], 1, "BEnd");
    assert_eq!(stub[53], 1);
    assert_eq!(stub[73], 1, "LogicPage Lock");
    assert_eq!(stub[74], 1, "Unlock");
    assert_eq!(sb.get_IsToRedraw(), 0);
    // AI: active sidebar, BScan -> repair on; repair button input ->
    // Repair_Mode_Control(-1); stale IsOn toggles off at the end.
    unsafe {
        Repair_33_get_mut().IsOn = 1;
        let mut input: KeyNumType = (101 | KeyNumType_KN_BUTTON) as KeyNumType;
        SidebarClass::AI(&mut sb, &mut input, 0, 0);
    }
    let stub = stub_snapshot();
    assert_eq!(sb.get_IsRepairActive(), 1);
    assert_eq!(stub[37], 1, "Repair_Mode_Control");
    assert_eq!(stub[38], -1);
    assert_eq!(stub[83], 1, "Gadget Flag_To_Redraw from Turn_Off");
    assert_eq!(unsafe { Repair_33_get().IsOn }, 0);
    assert_eq!(stub[16], 1, "PowerClass::AI at end");
    // GlyphX session: AI delegates straight to PowerClass.
    unsafe {
        *Session_17_get_mut() = SessionStub {
            Type: GameType_GAME_GLYPHX_MULTIPLAYER as i32,
            Play: 0,
        };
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
        let sel = &mut SelectButton_42_get_mut()[1][0];
        SidebarClass_StripClass_SelectClass::Set_Owner(sel, &mut sb.Column[1], 0);
        assert_eq!(sel.X, 566);
        assert_eq!(sel.Y, 180);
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
    assert_eq!(stub[1], 13, "VOX_BUILDING last");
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
        let sel = &mut SelectButton_42_get_mut()[1][0];
        SidebarClass_StripClass_SelectClass::Set_Owner(sel, &mut sb.Column[1], 0);
        let mut input: KeyNumType = 0;
        // Factory present via Fetch_Factory but not linked to this slot:
        // LEFTPRESS -> VOX_NO_FACTORY + ControlClass::Action, return true.
        set_factory_present(true);
        set_stub_factory(false, false, false, true, -1, false, 0);
        let r = SidebarClass_StripClass_SelectClass::Action(sel, 0x0001, &mut input);
        assert_eq!(r, 1);
        assert_eq!(stub_snapshot()[1], 2, "VOX_NO_FACTORY");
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
        assert_eq!(stub[1], 26, "VOX_SUSPENDED");
        assert_eq!(stub[5], 12, "SUSPEND");
        // RIGHTPRESS while not building: VOX_CANCELED + ABANDON event.
        set_factory_pool(2, false, false, false, false, RTTIType_RTTI_UNIT as i32, 0);
        SidebarClass_StripClass_SelectClass::Action(sel, 0x0010, &mut input);
        let stub = stub_snapshot();
        assert_eq!(stub[1], 12, "VOX_CANCELED");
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
        // Sonar pulse (spc 0), ready: SPECIAL_PLACE event.
        assert!(SidebarClass_StripClass::Add(
            &mut sb.Column[1],
            RTTIType_RTTI_SPECIAL,
            0,
            false
        ));
        h.SuperWeapon[0].Ready = true;
        let sel = &mut SelectButton_42_get_mut()[1][0];
        SidebarClass_StripClass_SelectClass::Set_Owner(sel, &mut sb.Column[1], 0);
        let mut input: KeyNumType = 0;
        SidebarClass_StripClass_SelectClass::Action(sel, 0x0001, &mut input);
        let stub = stub_snapshot();
        assert_eq!(stub[5], 14, "SPECIAL_PLACE");
        assert_eq!(stub[6], 0, "SPC_SONAR_PULSE");
        // LEFTUP on special: help text id TXT_SONAR_PULSE=100.
        SidebarClass_StripClass_SelectClass::Action(sel, 0x0008, &mut input);
        assert_eq!(stub_snapshot()[30], 100);
        // Nuclear (spc 1) ready: targeting mode + VOX_SELECT_TARGET.
        assert!(SidebarClass_StripClass::Add(
            &mut sb.Column[1],
            RTTIType_RTTI_SPECIAL,
            1,
            false
        ));
        h.SuperWeapon[1].Ready = true;
        let sel1 = &mut SelectButton_42_get_mut()[1][1];
        SidebarClass_StripClass_SelectClass::Set_Owner(sel1, &mut sb.Column[1], 1);
        SidebarClass_StripClass_SelectClass::Action(sel1, 0x0001, &mut input);
        assert_eq!(Map_44_get().IsTargettingMode, 1);
        let stub = stub_snapshot();
        assert_eq!(stub[1], 23, "VOX_SELECT_TARGET");
        assert_eq!(stub[44], 1, "Unselect_All");
        // Not ready: Impatient_Click recorded on the house slot.
        h.SuperWeapon[1].Ready = false;
        SidebarClass_StripClass_SelectClass::Action(sel1, 0x0001, &mut input);
        assert_eq!(h.SuperWeapon[1].ImpatientCount, 1);
        // RIGHTPRESS cancels targeting.
        SidebarClass_StripClass_SelectClass::Action(sel1, 0x0010, &mut input);
        assert_eq!(Map_44_get().IsTargettingMode, -1);
    }
}

#[test]
fn sbgadget_action_and_zoom_control() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut input: KeyNumType = 0;
    unsafe {
        let r = SidebarClass_SBGadgetClass::Action(Background_36_get_mut(), 0, &mut input);
        assert_eq!(r, 1);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[29], 1, "Help_Text(TXT_NONE)");
    assert_eq!(stub[75], 1, "Override_Mouse_Shape");
    assert_eq!(stub[76], 0, "MOUSE_NORMAL");
    assert_eq!(stub[77], 0, "hide=false");
    // Zoom: radar off + normal session -> nothing.
    unsafe {
        SidebarClass::Zoom_Mode_Control(&mut *sb);
    }
    assert_eq!(stub_snapshot()[49], 0);
    // Radar on, zoomed -> Zoom_Mode(Coord_Cell(TacticalCoord)).
    sb.IsRadarActive = true;
    set_zoom_flags(true, false, false, false);
    unsafe {
        *TacticalCoord_13_get_mut() = 4242;
        SidebarClass::Zoom_Mode_Control(&mut *sb);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[49], 1, "Zoom_Mode");
    assert_eq!(stub[50], 4242);
    assert_eq!(stub[46], 4242, "Coord_Cell argument");
    // Radar on, not zoomed, normal session, spy-next succeeds -> nothing.
    reset_recorders();
    set_zoom_flags(false, true, false, false);
    unsafe {
        SidebarClass::Zoom_Mode_Control(&mut *sb);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[49], 0);
    assert_eq!(stub[47], 0, "no Player_Names in normal session");
}

#[test]
fn init_theater_and_reload() {
    let _g = serial();
    let mut sb = new_sidebar();
    let mut h = house_with(2); // USSR -> stripus / SIDE?US
    h.ActLike = 2;
    set_player(&mut h);
    unsafe {
        SidebarClass::Init_Theater(&mut sb, TheaterType_THEATER_TEMPERATE);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[12], 1, "PowerClass::Init_Theater");
    assert_eq!(stub[13], 0, "TEMPERATE");
    // Translucent table built by BOTH strips (theater != LastTheater,
    // which nothing here updates): cycle bytes 21 * 0x3f = 1323.
    assert_eq!(stub[66], 2);
    assert_eq!(stub[67], 1, "one TLucent entry");
    assert_eq!(stub[68], 1, "dest non-null");
    assert_eq!(stub[69], 1323);
    assert_eq!(stub[70], 2, "fading table per strip");
    assert_eq!(stub[71], 0, "BLACK");
    assert_eq!(stub[72], 100);
    // Second Init_Theater same theater: LastTheater still NONE in this
    // closure, so both strips rebuild again.
    unsafe {
        SidebarClass::Init_Theater(&mut sb, TheaterType_THEATER_TEMPERATE);
    }
    assert_eq!(stub_snapshot()[66], 4);
    // Reload_Sidebar names: SIDE1US.SHP / SIDE2US.SHP / SIDE3US.SHP
    // (checksum 83+73+68+69+49+85+83+46+83+72+80 = 731 for "SIDE1US.SHP").
    let before = stub_snapshot();
    unsafe {
        SidebarClass::Reload_Sidebar(&mut *sb);
    }
    let stub = stub_snapshot();
    assert_eq!(stub[63] - before[63], 5, "3 sidebar + 2 strip MFCD calls");
    assert_eq!(stub[64], 11, "stripus.shp length (last call)");
    assert_eq!(stub[65], 1171, "stripus.shp checksum");
    unsafe {
        // Slot order: SIDE1US/SIDE2US/SIDE3US (Reload_Sidebar) then
        // stripus.shp (strip reload) -> slot 3.
        assert_eq!(*LogoShapes_37_get() as usize, 0x20000 + 3 * 16);
    }
}

// Differential test: REDALERT/MAPEDIT.CPP (+ included MAPEDSEL.CPP) vs
// Rust (cnc_mapedit), over the shared closure in
// cpp/extracted/mapedit (mapeditstub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mapedit -isystem cpp/win32shim cpp/harness/mapedit_diff.cpp cpp/extracted/mapedit/mapedit.cpp cpp/extracted/mapedit/mapeditstub.cpp rust/target/release/libcnc_mapedit.a -lpthread -ldl -lm -o /tmp/cnc_mapedit_diff
#define private public
#define protected public
#include "mapeditstub.h"
#undef protected
#undef private
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <new>
extern "C" {
void *cnc_mapedit_new(void);
void cnc_mapedit_destroy(void *);
void cnc_mapedit_one_time(void *);
void cnc_mapedit_init_io(void *);
void cnc_mapedit_ai(void *, int *, int, int);
void cnc_mapedit_draw_it(void *, int);
int cnc_mapedit_scroll_map(void *, int, int *, int);
void cnc_mapedit_read_ini(void *);
void cnc_mapedit_write_ini(void *);
void cnc_mapedit_detach(void *, void *);
int cnc_mapedit_get_waypoint_name(void *, char *);
void cnc_mapedit_update_waypoint(void *, int);
int cnc_mapedit_add_to_list(void *, void *);
int cnc_mapedit_add_to_list_idx(void *, int);
void cnc_mapedit_main_menu(void *);
void cnc_mapedit_ai_menu(void *);
int cnc_mapedit_mouse_moved(void *);
void cnc_mapedit_fatal(void *, int);
int cnc_mapedit_verify_house(void *, int, void *);
int cnc_mapedit_cycle_house(void *, int, void *);
int cnc_mapedit_verify_house_idx(void *, int, int);
int cnc_mapedit_cycle_house_idx(void *, int, int);
int cnc_mapedit_select_object(void *);
void cnc_mapedit_select_next(void *);
void cnc_mapedit_popup_controls(void *);
void cnc_mapedit_grab_object(void *);
int cnc_mapedit_move_grabbed_object(void *);
int cnc_mapedit_change_house(void *, int);
int cnc_mapedit_placement_dialog(void *);
void cnc_mapedit_start_placement(void *);
int cnc_mapedit_place_object(void *);
void cnc_mapedit_cancel_placement(void *);
void cnc_mapedit_place_next(void *);
void cnc_mapedit_place_prev(void *);
void cnc_mapedit_place_next_category(void *);
void cnc_mapedit_place_prev_category(void *);
void cnc_mapedit_place_home(void *);
void cnc_mapedit_toggle_house(void *);
void cnc_mapedit_set_house_buttons(void *, int, int);
void cnc_mapedit_start_trigger_placement(void *);
void cnc_mapedit_stop_trigger_placement(void *);
void cnc_mapedit_place_trigger(void *);
void cnc_mapedit_start_base_building(void *);
void cnc_mapedit_cancel_base_building(void *);
void cnc_mapedit_build_base_to(void *, int);
void cnc_mapedit_clear_list(void *);
void cnc_mapedit_snapshot(void *, long long *, int);
void cnc_mapedit_record_reset(void);
void cnc_mapedit_type_count_set(int, int);
void cnc_mapedit_prep_for_add(int);
void cnc_mapedit_object_set(int, int, long long);
void cnc_mapedit_object_occupy_set(int, int, long long);
void cnc_mapedit_object_name_set(int, const char *);
void cnc_mapedit_input_set(int, int);
void cnc_mapedit_list_index_set(int);
void cnc_mapedit_cell_set(int, int, long long);
void cnc_mapedit_pooled_set(int, int, long long);
void cnc_mapedit_pooled_name_set(int, const char *);
void cnc_mapedit_current_add(int);
void cnc_mapedit_base_node_set(int, int, long long);
void cnc_mapedit_base_house_set(int);
void cnc_mapedit_base_built_set(int, int);
void cnc_mapedit_scen_percent_set(int);
void cnc_mapedit_scen_waypoint_set(int, long long);
void cnc_mapedit_verify_house_set(int);
void cnc_mapedit_cycle_house_set(int);
void cnc_mapedit_house_null_set(int);
void cnc_mapedit_can_enter_set(int);
void cnc_mapedit_spot_free_set(int);
void cnc_mapedit_closest_spot_set(long long);
void cnc_mapedit_pixel_coord_set(long long);
void cnc_mapedit_cell_object_set(int);
void cnc_mapedit_click_cell_set(int);
void cnc_mapedit_mouse_set(int, int);
void cnc_mapedit_find_or_make_set(int);
void cnc_mapedit_trigger_set(int, int);
void cnc_mapedit_cur_trigger_set(int);
void cnc_mapedit_overpass_set(int);
void cnc_mapedit_do_menu_set(int, int);
void cnc_mapedit_main_loop_set(int);
void cnc_mapedit_wwmessagebox_result_set(int);
void cnc_mapedit_placement_dialog_result_set(int);
void cnc_mapedit_place_object_result_set(int);
void cnc_mapedit_new_scenario_result_set(int);
void cnc_mapedit_load_scenario_result_set(int);
void cnc_mapedit_save_scenario_result_set(int);
void cnc_mapedit_size_map_result_set(int);
void cnc_mapedit_scenario_dialog_result_set(int);
void cnc_mapedit_select_trigger_result_set(int);
void cnc_mapedit_select_team_result_set(int);
void cnc_mapedit_team_members_result_set(int);
void cnc_mapedit_scroll_map_result_set(int);
void cnc_mapedit_tick_count_set(int);
void cnc_mapedit_down_set(int);
void cnc_mapedit_debug_map_set(int);
void cnc_mapedit_debug_flag_set(int);
void cnc_mapedit_session_type_set(int);
void cnc_mapedit_base_node_building_set(int, int);
void cnc_mapedit_house_flag_home_set(int, long long);
void cnc_mapedit_set_field(void *, int, long long);
void cnc_mapedit_grabbed_set_pooled(void *, int);
void *cnc_mapedit_current_obj0(void *);
void cnc_mapedit_buttons_set_basegauge(void *);
void cnc_mapedit_next_object_set(int);
}
extern int UnknownKey;
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; printf("FAIL [%s] %s\n", msg, #cond); } } while (0)
static long long hash_cstr(const char *s) {
    if (!s) return 0;
    unsigned long long h = 5381;
    for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
    return (long long)h;
}
static long long hash_seq(const int *seq, int n) {
    unsigned long long h = 5381;
    for (int i = 0; i < n; i++) h = h * 33 + (unsigned long long)seq[i];
    return (long long)h;
}
static void snap_cpp(MapEditClass *m, long long *out) {
    MapeditStubRecord *r = CNC_MAPEDIT_Record_Get();
    memset(out, 0, 273 * sizeof(long long));
    if (m) {
        out[0] = m->ObjCount; out[1] = m->LastChoice; out[2] = m->LastHouse;
        out[3] = m->PendingHouse; out[4] = m->BaseBuilding;
        out[5] = -1;
        for (int i = 0; i < m->ObjCount; i++)
            if (m->Objects[i] == m->PendingObject) out[5] = i;
        out[6] = m->PendingObjectPtr ? 0 : 1;
        if (m->PendingObjectPtr) {
            out[7] = m->PendingObjectPtr->TemplateIdx;
            out[8] = (long long)m->PendingObjectPtr->Coord;
            out[9] = m->PendingObjectPtr->IsTechnoFlag ? 1 : 0;
            HouseClass *h = ((TechnoClass *)m->PendingObjectPtr)->House;
            out[10] = h ? h->Idx : -1;
        } else { out[7] = -1; out[10] = -1; }
        out[11] = m->CurTrigger ? 0 : 1;
        out[12] = m->CurTrigger ? m->CurTrigger->Idx : -1;
        out[13] = m->ZoneCell; out[14] = m->ZoneOffset;
        out[15] = m->TacPixelX; out[16] = m->TacPixelY;
        out[17] = (long long)m->TacticalCoord; out[18] = (long long)m->TotalValue;
        out[19] = m->HouseList ? m->HouseList->SelectedIndex : -99;
        out[20] = m->HouseList ? 0 : 1;
        for (int i = 0; i < 9; i++) {
            out[21 + i] = m->NumType[i];
            out[30 + i] = m->TypeOffset[i];
        }
        for (int i = 0; i < 4; i++)
            out[39 + i] = m->Objects[i] ? m->Objects[i]->What_Am_I() : -99;
        if (m->Objects[0]) {
            out[43] = ((TemplateTypeClass const *)m->Objects[0])->Type;
            out[44] = ((TemplateTypeClass const *)m->Objects[0])->Width;
            out[162] = hash_cstr(m->Objects[0]->FullNameBuf);
            out[163] = m->Objects[0]->Occupy[0];
            out[164] = m->Objects[0]->Occupy[1];
        }
        out[45] = Base.Nodes.Count(); out[46] = Base.House;
        out[47] = Scen.Percent; out[48] = ScenarioInit;
        CellClass *cell0 = &CellTable[0];
        out[151] = cell0->TType; out[152] = cell0->TIcon;
        out[153] = cell0->Overlay; out[154] = cell0->OverlayData;
        out[155] = cell0->Smudge;
        out[156] = cell0->Trigger.Ptr ? cell0->Trigger.Ptr->Idx : -1;
        out[157] = cell0->Occupier ? cell0->Occupier->Idx : -1;
        if (Base.Nodes.Count() > 0) { out[158] = Base.Nodes[0].Type; out[159] = Base.Nodes[0].Cell; }
        if (Base.Nodes.Count() > 1) { out[160] = Base.Nodes[1].Type; out[161] = Base.Nodes[1].Cell; }
        out[165] = (m->PendingObjectPtr && m->PendingObjectPtr->Trigger.Ptr)
            ? m->PendingObjectPtr->Trigger.Ptr->Idx : -1;
        out[166] = r->ListCurrentIndex; out[167] = r->InputPos;
        out[168] = m->TacLeptonWidth; out[169] = m->TacLeptonHeight;
        out[170] = m->Changed; out[171] = m->LMouseDown;
        out[172] = m->CurTeam ? m->CurTeam->Idx : -1;
        out[173] = m->GrabbedObject ? m->GrabbedObject->Idx : -1;
        out[174] = m->GrabOffset; out[175] = (long long)m->LastClickTime;
        out[176] = hash_cstr(MapEditClass::HealthBuf);
        out[177] = m->MissionList ? 0 : 1;
        out[178] = m->MissionList ? m->MissionList->SelectedIndex : -99;
        out[179] = m->HealthGauge ? m->HealthGauge->Value : -99;
        out[180] = m->HealthGauge ? m->HealthGauge->Maximum : -99;
        out[181] = m->FacingDial ? m->FacingDial->Direction : -99;
        out[182] = m->BaseGauge ? m->BaseGauge->Value : -99;
        out[183] = m->BaseGauge ? m->BaseGauge->Maximum : -99;
        out[184] = m->Sellable ? m->Sellable->OnOff : -99;
        out[185] = m->Rebuildable ? m->Rebuildable->OnOff : -99;
        out[186] = m->MapArea ? 0 : 1;
        out[187] = m->HealthText ? 0 : 1;
        out[188] = m->BaseLabel ? 0 : 1;
        out[189] = CurrentObject.Count();
        out[190] = CurrentObject.Count() ? CurrentObject[0]->Idx : -1;
        out[195] = Scen.Waypoint[WAYPT_HOME];
        out[196] = Scen.Waypoint[WAYPT_REINF];
        out[197] = Scen.CarryOverMoney;
        out[198] = MouseClass::Buttons ? 0 : 1;
        out[199] = Session.Type;
    }
    out[191] = Debug_Map ? 1 : 0;
    out[192] = (long long)r->TickCountValue;
    out[193] = UnknownKey;
    out[194] = Frame;
    out[49] = r->ClearListCalls;
    for (int i = 0; i < 9; i++) out[50 + i] = r->PrepForAddCalls[i];
    out[59] = r->CreateOneOfCalls; out[60] = r->LastCreateHouse;
    out[61] = r->UnlimboCalls; out[62] = r->LastUnlimboCoord;
    out[63] = r->UnlimboScenarioInit;
    out[64] = r->MarkCalls; out[65] = r->LastMark; out[66] = r->LastMarkIdx;
    out[67] = r->CanEnterCalls; out[68] = r->LastCanEnterCell;
    out[69] = r->CellOccupierCalls; out[70] = r->RecalcCalls;
    out[71] = r->WallUpdateCalls; out[72] = r->ConcreteCalcCalls;
    out[73] = r->SetOccupyBitCalls; out[74] = r->LastSetOccupyCoord;
    out[75] = r->SpotFreeCalls; out[76] = r->ClosestCalls;
    out[77] = r->SetCursorPosCalls; out[78] = r->SetCursorShapeCalls;
    out[79] = r->LastCursorShapeNull; out[80] = r->LastCursorShapeFirst;
    out[81] = r->DefaultMouseCalls; out[82] = r->LastDefaultMouse;
    out[83] = r->OverrideMouseCalls; out[84] = r->LastOverrideMouse;
    out[85] = r->HidClearCalls; out[86] = r->FlagRedrawCalls;
    out[87] = r->LastFlagRedraw; out[88] = r->RenderCalls;
    out[89] = r->OverpassCalls; out[90] = r->OverpassValue;
    out[91] = r->VerifyHouseCalls; out[92] = r->LastVerifyHouse;
    out[93] = r->CycleHouseCalls; out[94] = r->LastCycleHouse;
    out[95] = r->HouseAsPointerCalls; out[96] = r->LastHouseArg;
    out[97] = r->InputCalls; out[98] = r->AddTailCalls;
    out[99] = r->DrawAllCalls; out[100] = r->TurnOnCalls;
    out[101] = r->TurnOffCalls; out[102] = r->ListAddItemCalls;
    out[103] = r->ListCtorCalls; out[104] = r->TextButtonCtorCalls;
    out[105] = r->MFCDRetrieveCalls; out[106] = r->DialogBoxCalls;
    out[107] = r->LastDialogX; out[108] = r->LastDialogY;
    out[109] = r->LastDialogW; out[110] = r->LastDialogH;
    out[111] = r->DrawCaptionCalls; out[112] = r->LastCaptionId;
    out[113] = r->DrawBoxCalls; out[114] = r->LastDrawBoxStyle;
    out[115] = r->ChangeWindowCalls; out[116] = r->LastWindow;
    out[117] = r->SetLogicPageCalls; out[118] = r->HideMouseCalls;
    out[119] = r->ShowMouseCalls; out[120] = r->CallBackCalls;
    out[121] = r->FancyTextCalls; out[122] = r->LastFancyFlags;
    out[123] = r->FillRectCalls; out[124] = r->DrawLineCalls;
    out[125] = r->GetColorSchemeCalls; out[126] = r->WWMessageBoxCalls;
    out[127] = r->FindOrMakeCalls; out[128] = r->ObjectDeleteCalls;
    out[129] = r->LastDeletedTemplate;
    out[130] = hash_cstr(r->LastFancyText);
    out[131] = hash_cstr(r->LastMessageBoxText);
    out[132] = hash_cstr(r->LastMFCDName);
    out[133] = r->DisplayCalls; out[134] = r->LastDisplayX;
    out[135] = r->LastDisplayY; out[136] = r->LastDisplayWindow;
    out[137] = r->LastDisplayHouse; out[138] = r->OccupyListCalls;
    out[139] = r->FullNameCalls; out[140] = r->AttachCalls;
    out[141] = r->ClickCellCalcCalls; out[142] = r->CellObjectCalls;
    out[143] = r->BaseIsBuiltCalls; out[144] = r->BaseGetBuildingCalls;
    out[145] = WindowList[WINDOW_EDITOR][WINDOWX];
    out[146] = WindowList[WINDOW_EDITOR][WINDOWY];
    out[147] = WindowList[WINDOW_EDITOR][WINDOWWIDTH];
    out[148] = WindowList[WINDOW_EDITOR][WINDOWHEIGHT];
    out[149] = WinW; out[150] = WinH;
    out[200] = r->StubPlacementDialogCalls; out[201] = r->StubStartPlacementCalls;
    out[202] = r->StubPlaceObjectCalls; out[203] = r->StubCancelPlacementCalls;
    out[204] = r->StubPlaceNextCalls; out[205] = r->StubPlacePrevCalls;
    out[206] = r->StubPlaceNextCategoryCalls; out[207] = r->StubPlacePrevCategoryCalls;
    out[208] = r->StubPlaceHomeCalls; out[209] = r->StubToggleHouseCalls;
    out[210] = r->StubSetHouseButtonsCalls; out[211] = r->StubStartTriggerPlacementCalls;
    out[212] = r->StubStopTriggerPlacementCalls; out[213] = r->StubPlaceTriggerCalls;
    out[214] = r->StubStartBaseBuildingCalls; out[215] = r->StubCancelBaseBuildingCalls;
    out[216] = r->StubBuildBaseToCalls; out[217] = r->LastBuildBasePercent;
    out[218] = r->StubNewScenarioCalls; out[219] = r->StubLoadScenarioCalls;
    out[220] = r->StubSaveScenarioCalls; out[221] = r->StubSizeMapCalls;
    out[222] = r->StubScenarioDialogCalls; out[223] = r->StubHandleTriggersCalls;
    out[224] = r->StubSelectTriggerCalls; out[225] = r->StubHandleTeamsCalls;
    out[226] = r->StubSelectTeamCalls; out[227] = r->StubTeamMembersCalls;
    out[228] = r->DoMenuCalls; out[229] = r->DoMenuResult;
    out[230] = r->StartScenarioCalls; out[231] = r->GoEditorCalls;
    out[232] = r->LastGoEditorValue; out[233] = r->EmergencyExitCalls;
    out[234] = r->MonoPrintfCalls; out[235] = r->MonoClearCalls;
    out[236] = r->FlagCellCalls; out[237] = r->TextStringCalls;
    out[238] = r->MainLoopCalls; out[239] = r->PaletteSetCalls;
    out[240] = r->MouseOneTimeCalls; out[241] = r->MouseInitIOCalls;
    out[242] = r->MouseAICalls; out[243] = r->MouseDrawItCalls;
    out[244] = r->MouseReadINICalls; out[245] = r->MouseWriteINICalls;
    out[246] = r->MouseScrollMapCalls; out[247] = r->UnselectAllCalls;
    out[248] = r->SetTacticalCalls; out[249] = r->LastTacticalCoord;
    out[250] = r->AddButtonCalls; out[251] = hash_seq(r->AddSeq, r->AddSeqLen);
    out[252] = r->RemoveButtonCalls; out[253] = hash_seq(r->RemoveSeq, r->RemoveSeqLen);
    out[254] = r->SelectCalls; out[255] = r->LastSelectedIdx;
    out[256] = r->NextObjectCalls; out[257] = r->EditCtorCalls;
    out[258] = r->EditSetFocusCalls; out[259] = r->ControlFlagRedrawCalls;
    out[260] = r->MapFlagRedrawCalls; out[261] = r->GaugeSetValueCalls;
    out[262] = r->LastGaugeValue; out[263] = r->MissionNameCalls;
    out[264] = r->DownResult; out[265] = r->UnselectCalls;
    out[266] = r->ClearOccupyCalls; out[267] = r->LastClearOccupyCoord;
    out[268] = r->LastMoveFacing; out[269] = r->LastCursorPosCell;
    out[270] = hash_cstr(r->LastStartScenarioName);
    out[271] = r->WWMessageBoxResult; out[272] = (long long)r->TickCountValue;
}
static MapEditClass *make_cpp(void) {
    static unsigned char buf[sizeof(MapEditClass)];
    memset(buf, 0, sizeof(buf));
    MapEditClass *m = new (buf) MapEditClass;
    ActiveEditor = m;
    return m;
}
static void compare(const char *tag, MapEditClass *cm, void *rm) {
    long long a[273], b[273];
    snap_cpp(cm, a);
    memset(b, 0, sizeof(b));
    cnc_mapedit_snapshot(rm, b, 273);
    char msg[160];
    for (int i = 0; i < 273; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_MAPEDIT_Record_Reset();
    cnc_mapedit_record_reset();
}
static void obj_both(int idx, int field, long long value) {
    CNC_MAPEDIT_Object_Set(idx, field, value);
    cnc_mapedit_object_set(idx, field, value);
}
static void pooled_both(int idx, int field, long long value) {
    CNC_MAPEDIT_Pooled_Set(idx, field, value);
    cnc_mapedit_pooled_set(idx, field, value);
}
int main(void) {
    // Constructor defaults.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        compare("ctor", cm, rm);
        CHECK(cm->LastHouse == HOUSE_GOOD, "ctor-house-cpp");
        CHECK(Scen.Waypoint[WAYPT_HOME] == 0, "ctor-waypt-cpp");
        cnc_mapedit_destroy(rm);
    }
    // Mouse_Moved (function statics: run before any AI call).
    {
        reset_both();
        obj_both(0, 0, RTTI_INFANTRYTYPE);
        CNC_MAPEDIT_TypeCount_Set(5, 1); cnc_mapedit_type_count_set(5, 1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        ActiveEditor = cm;
        cm->Clear_List(); cnc_mapedit_clear_list(rm);
        InfantryTypeClass::Prep_For_Add(); cnc_mapedit_prep_for_add(5);
        pooled_both(2, 15, RTTI_UNITTYPE);
        CNC_MAPEDIT_Mouse_Set(0, 0); cnc_mapedit_mouse_set(0, 0);
        CHECK(cm->Mouse_Moved() == false, "mm-still-cpp");
        CHECK(cnc_mapedit_mouse_moved(rm) == 0, "mm-still-rust");
        CNC_MAPEDIT_Mouse_Set(10, 10); cnc_mapedit_mouse_set(10, 10);
        CHECK(cm->Mouse_Moved() == false, "mm-nopending-cpp");
        CHECK(cnc_mapedit_mouse_moved(rm) == 0, "mm-nopending-rust");
        cm->PendingObject = cm->Objects[0];
        cnc_mapedit_set_field(rm, 11, 0);
        CNC_MAPEDIT_Mouse_Set(11, 10); cnc_mapedit_mouse_set(11, 10);
        CHECK(cm->Mouse_Moved() == true, "mm-infantry-cpp");
        CHECK(cnc_mapedit_mouse_moved(rm) == 1, "mm-infantry-rust");
        compare("mouse-moved-infantry", cm, rm);
        cm->PendingObject = 0; cnc_mapedit_set_field(rm, 11, -1);
        CNC_MAPEDIT_Current_Add(2); cnc_mapedit_current_add(2);
        cm->GrabbedObject = CurrentObject[0];
        cnc_mapedit_grabbed_set_pooled(rm, 2);
        CNC_MAPEDIT_Mouse_Set(20, 20); cnc_mapedit_mouse_set(20, 20);
        CHECK(cm->Mouse_Moved() == false, "mm-samecell-cpp");
        CHECK(cnc_mapedit_mouse_moved(rm) == 0, "mm-samecell-rust");
        cm->ZoneCell = 7; cnc_mapedit_set_field(rm, 4, 7);
        CNC_MAPEDIT_Mouse_Set(21, 20); cnc_mapedit_mouse_set(21, 20);
        CHECK(cm->Mouse_Moved() == true, "mm-cellchange-cpp");
        CHECK(cnc_mapedit_mouse_moved(rm) == 1, "mm-cellchange-rust");
        CNC_MAPEDIT_Mouse_Set(21, 20); cnc_mapedit_mouse_set(21, 20);
        CHECK(cm->Mouse_Moved() == false, "mm-still2-cpp");
        CHECK(cnc_mapedit_mouse_moved(rm) == 0, "mm-still2-rust");
        compare("mouse-moved", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // Clear_List / Add_To_List / Verify_House / Cycle_House.
    {
        reset_both();
        obj_both(0, 0, RTTI_TEMPLATETYPE); obj_both(0, 6, (1 << HOUSE_GREECE) | (1 << HOUSE_USSR));
        obj_both(1, 0, RTTI_UNITTYPE);
        CNC_MAPEDIT_TypeCount_Set(0, 1); cnc_mapedit_type_count_set(0, 1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        ActiveEditor = cm;
        cm->Clear_List(); cnc_mapedit_clear_list(rm);
        TemplateTypeClass::Prep_For_Add(); cnc_mapedit_prep_for_add(0);
        compare("prep-template", cm, rm);
        CHECK(cm->Add_To_List(cm->Objects[0]) == true, "add-cpp");
        CHECK(cnc_mapedit_add_to_list_idx(rm, 0) == 1, "add-rust");
        compare("add-to-list", cm, rm);
        CHECK(cm->Verify_House(HOUSE_GREECE, cm->Objects[0]) == true, "verify-cpp");
        CHECK(cnc_mapedit_verify_house_idx(rm, HOUSE_GREECE, 0) == 1, "verify-rust");
        CHECK(cm->Verify_House(HOUSE_SPAIN, cm->Objects[0]) == false, "verify2-cpp");
        CHECK(cnc_mapedit_verify_house_idx(rm, HOUSE_SPAIN, 0) == 0, "verify2-rust");
        CHECK(cm->Cycle_House(HOUSE_SPAIN, cm->Objects[0]) == HOUSE_GREECE, "cycle-cpp");
        CHECK(cnc_mapedit_cycle_house_idx(rm, HOUSE_SPAIN, 0) == HOUSE_GREECE, "cycle-rust");
        CHECK(cm->Cycle_House(HOUSE_MULTI8, cm->Objects[0]) == HOUSE_FIRST, "cycle-wrap-cpp");
        CHECK(cnc_mapedit_cycle_house_idx(rm, HOUSE_MULTI8, 0) == HOUSE_FIRST, "cycle-wrap-rust");
        CHECK(cm->Add_To_List(0) == false, "add-null-cpp");
        CHECK(cnc_mapedit_add_to_list(rm, 0) == 0, "add-null-rust");
        compare("verify-cycle", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // One_Time / Init_IO / Read_INI / Write_INI.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        cm->One_Time(); cnc_mapedit_one_time(rm);
        compare("one-time", cm, rm);
        CHECK(cm->HealthGauge && cm->HealthGauge->Maximum == 0x100, "healthgauge-cpp");
        cm->Init_IO(); cnc_mapedit_init_io(rm);
        compare("init-io-normal", cm, rm);
        Debug_Map = true; cnc_mapedit_debug_map_set(1);
        cm->Init_IO(); cnc_mapedit_init_io(rm);
        compare("init-io-editor", cm, rm);
        CCINIClass ini;
        cm->Read_INI(ini); cnc_mapedit_read_ini(rm);
        cm->Write_INI(ini); cnc_mapedit_write_ini(rm);
        compare("read-write-ini", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // Draw_It variants.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        cm->Draw_It(true); cnc_mapedit_draw_it(rm, 1);
        compare("draw-notdebug", cm, rm);
        cm->One_Time(); cnc_mapedit_one_time(rm);
        Debug_Map = true; cnc_mapedit_debug_map_set(1);
        cm->Draw_It(true); cnc_mapedit_draw_it(rm, 1);
        compare("draw-debug-nobuttons", cm, rm);
        cnc_mapedit_buttons_set_basegauge(rm);
        MouseClass::Buttons = cm->BaseGauge;
        CNC_MAPEDIT_Current_Add(2); cnc_mapedit_current_add(2);
        CNC_MAPEDIT_PooledName_Set(2, "UnitA"); cnc_mapedit_pooled_name_set(2, "UnitA");
        pooled_both(2, 8, 77);
        cm->Draw_It(true); cnc_mapedit_draw_it(rm, 1);
        compare("draw-debug-buttons", cm, rm);
        cm->Draw_It(false); cnc_mapedit_draw_it(rm, 0);
        compare("draw-debug-unforced", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // Main_Menu selections.
    {
        reset_both();
        CNC_MAPEDIT_DoMenu_Set(2, 0); cnc_mapedit_do_menu_set(2, 0);
        CNC_MAPEDIT_SaveScenarioResult_Set(0); cnc_mapedit_save_scenario_result_set(0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        cm->Changed = 1; cnc_mapedit_set_field(rm, 14, 1);
        cm->Main_Menu(); cnc_mapedit_main_menu(rm);
        compare("menu-save", cm, rm);
        CHECK(cm->Changed == 0, "menu-save-changed-cpp");
        cnc_mapedit_destroy(rm);
    }
    {
        reset_both();
        CNC_MAPEDIT_DoMenu_Set(0, KN_ESC); cnc_mapedit_do_menu_set(0, KN_ESC);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        cm->Main_Menu(); cnc_mapedit_main_menu(rm);
        compare("menu-esc", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // AI_Menu: Edit Teams selection.
    {
        reset_both();
        CNC_MAPEDIT_DoMenu_Set(2, 0); cnc_mapedit_do_menu_set(2, 0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        cm->AI_Menu(); cnc_mapedit_ai_menu(rm);
        compare("ai-menu-teams", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // AI_Menu: Edit Triggers with CurTrigger set.
    {
        reset_both();
        CNC_MAPEDIT_DoMenu_Set(1, 0); cnc_mapedit_do_menu_set(1, 0);
        CNC_MAPEDIT_CurTrigger_Set(3); cnc_mapedit_cur_trigger_set(3);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        cm->CurTrigger = &TriggerTable[3];
        cnc_mapedit_set_field(rm, 10, 3);
        cm->AI_Menu(); cnc_mapedit_ai_menu(rm);
        compare("ai-menu-triggers", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // AI: Debug_Map=0 passthrough.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        int in_cpp = 12345, in_rs = 12345;
        cm->AI(in_cpp, 0, 0); cnc_mapedit_ai(rm, &in_rs, 0, 0);
        compare("ai-passthrough", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // AI: F2 toggle out of editor (Debug_Flag on, Debug_Map on, Changed=0).
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        cm->One_Time(); cnc_mapedit_one_time(rm);
        Debug_Map = true; cnc_mapedit_debug_map_set(1);
        CNC_MAPEDIT_DebugFlag_Set(1); cnc_mapedit_debug_flag_set(1);
        CNC_MAPEDIT_Mouse_Set(0, 0); cnc_mapedit_mouse_set(0, 0);
        CNC_MAPEDIT_ClickCell_Set(-1); cnc_mapedit_click_cell_set(-1);
        int in_cpp = KN_F2, in_rs = KN_F2;
        cm->AI(in_cpp, 0, 0); cnc_mapedit_ai(rm, &in_rs, 0, 0);
        compare("ai-f2", cm, rm);
        CHECK(in_cpp == in_rs, "ai-f2-input");
        cnc_mapedit_destroy(rm);
    }
    // AI: INSERT enters placement (stub recorder).
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        Debug_Map = true; cnc_mapedit_debug_map_set(1);
        CNC_MAPEDIT_Mouse_Set(0, 0); cnc_mapedit_mouse_set(0, 0);
        CNC_MAPEDIT_ClickCell_Set(-1); cnc_mapedit_click_cell_set(-1);
        int in_cpp = KN_INSERT, in_rs = KN_INSERT;
        cm->AI(in_cpp, 0, 0); cnc_mapedit_ai(rm, &in_rs, 0, 0);
        compare("ai-insert", cm, rm);
        CHECK(in_cpp == KN_NONE && in_rs == KN_NONE, "ai-insert-input");
        cnc_mapedit_destroy(rm);
    }
    // AI: LMOUSE down, select miss -> CurrentCell from Click_Cell_Calc.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        Debug_Map = true; cnc_mapedit_debug_map_set(1);
        CNC_MAPEDIT_Mouse_Set(50, 60); cnc_mapedit_mouse_set(50, 60);
        CNC_MAPEDIT_ClickCell_Set(300); cnc_mapedit_click_cell_set(300);
        CNC_MAPEDIT_CellObject_Set(-1); cnc_mapedit_cell_object_set(-1);
        CNC_MAPEDIT_Down_Set(1); cnc_mapedit_down_set(1);
        CNC_MAPEDIT_TickCount_Set(1234); cnc_mapedit_tick_count_set(1234);
        int in_cpp = MAP_AREA | KN_BUTTON, in_rs = MAP_AREA | KN_BUTTON;
        cm->AI(in_cpp, 0, 0); cnc_mapedit_ai(rm, &in_rs, 0, 0);
        compare("ai-lmouse-select-miss", cm, rm);
        CHECK(cm->CurrentCell == 300, "ai-lmouse-cell-cpp");
        cnc_mapedit_destroy(rm);
    }
    // AI: DELETE removes trigger from current object.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        Debug_Map = true; cnc_mapedit_debug_map_set(1);
        CNC_MAPEDIT_Mouse_Set(0, 0); cnc_mapedit_mouse_set(0, 0);
        CNC_MAPEDIT_ClickCell_Set(-1); cnc_mapedit_click_cell_set(-1);
        CNC_MAPEDIT_Current_Add(2); cnc_mapedit_current_add(2);
        CNC_MAPEDIT_Pooled_Set(2, 17, 3); cnc_mapedit_pooled_set(2, 17, 3);
        CNC_MAPEDIT_Trigger_Set(3, ATTACH_OBJECT); cnc_mapedit_trigger_set(3, ATTACH_OBJECT);
        int in_cpp = KN_DELETE, in_rs = KN_DELETE;
        cm->AI(in_cpp, 0, 0); cnc_mapedit_ai(rm, &in_rs, 0, 0);
        compare("ai-delete-trigger", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // AI: TAB Select_Next (mapedsel TU).
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        cm->One_Time(); cnc_mapedit_one_time(rm);
        Debug_Map = true; cnc_mapedit_debug_map_set(1);
        CNC_MAPEDIT_Mouse_Set(0, 0); cnc_mapedit_mouse_set(0, 0);
        CNC_MAPEDIT_ClickCell_Set(-1); cnc_mapedit_click_cell_set(-1);
        pooled_both(2, 1, (long long)XY_Coord((LEPTON)(10 * 256 + 128), (LEPTON)(20 * 256 + 128)));
        pooled_both(4, 1, (long long)XY_Coord((LEPTON)(100 * 256), (LEPTON)(5 * 256)));
        pooled_both(4, 0, 0);
        pooled_both(2, 0, 1); pooled_both(2, 11, RTTI_UNITTYPE);
        cm->TacLeptonWidth = (LEPTON)(24 * 256); cm->TacLeptonHeight = (LEPTON)(18 * 256);
        cnc_mapedit_set_field(rm, 21, 24 * 256); cnc_mapedit_set_field(rm, 22, 18 * 256);
        cm->TacticalCoord = 0; cnc_mapedit_set_field(rm, 8, 0);
        CNC_MAPEDIT_Current_Add(2); cnc_mapedit_current_add(2);
        CNC_MAPEDIT_NextObject_Set(4); cnc_mapedit_next_object_set(4);
        int in_cpp = KN_TAB, in_rs = KN_TAB;
        cm->AI(in_cpp, 0, 0); cnc_mapedit_ai(rm, &in_rs, 0, 0);
        compare("ai-tab-select-next", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // AI: POPUP_SELLABLE toggles building sell flag.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        cm->One_Time(); cnc_mapedit_one_time(rm);
        Debug_Map = true; cnc_mapedit_debug_map_set(1);
        CNC_MAPEDIT_Mouse_Set(0, 0); cnc_mapedit_mouse_set(0, 0);
        CNC_MAPEDIT_ClickCell_Set(-1); cnc_mapedit_click_cell_set(-1);
        CNC_MAPEDIT_Current_Add(3); cnc_mapedit_current_add(3);
        pooled_both(3, 5, RTTI_BUILDING);
        pooled_both(3, 18, 1);
        pooled_both(3, 13, 0);
        int in_cpp = POPUP_SELLABLE | KN_BUTTON, in_rs = POPUP_SELLABLE | KN_BUTTON;
        cm->AI(in_cpp, 0, 0); cnc_mapedit_ai(rm, &in_rs, 0, 0);
        compare("ai-sellable", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // AI: ESC with message-box rc=1 stays in editor.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        Debug_Map = true; cnc_mapedit_debug_map_set(1);
        CNC_MAPEDIT_Mouse_Set(0, 0); cnc_mapedit_mouse_set(0, 0);
        CNC_MAPEDIT_ClickCell_Set(-1); cnc_mapedit_click_cell_set(-1);
        CNC_MAPEDIT_WWMessageBoxResult_Set(1); cnc_mapedit_wwmessagebox_result_set(1);
        int in_cpp = KN_ESC, in_rs = KN_ESC;
        cm->AI(in_cpp, 0, 0); cnc_mapedit_ai(rm, &in_rs, 0, 0);
        compare("ai-esc-stay", cm, rm);
        CHECK(in_cpp == KN_NONE && in_rs == KN_NONE, "ai-esc-input");
        cnc_mapedit_destroy(rm);
    }
    // Scroll_Map.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        CNC_MAPEDIT_ScrollMapResult_Set(1); cnc_mapedit_scroll_map_result_set(1);
        Debug_Map = true; cnc_mapedit_debug_map_set(1);
        int d1 = 5, d2 = 5;
        CHECK(cm->Scroll_Map(0, d1, true) == true, "scroll-cpp");
        CHECK(cnc_mapedit_scroll_map(rm, 0, &d2, 1) == 1, "scroll-rust");
        compare("scroll-debug", cm, rm);
        Debug_Map = false; cnc_mapedit_debug_map_set(0);
        CHECK(cm->Scroll_Map(0, d1, true) == true, "scroll2-cpp");
        CHECK(cnc_mapedit_scroll_map(rm, 0, &d2, 1) == 1, "scroll2-rust");
        compare("scroll-nodebug", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // Detach clears GrabbedObject only for the grabbed ptr.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        CNC_MAPEDIT_Current_Add(4); cnc_mapedit_current_add(4);
        cm->GrabbedObject = CurrentObject[0];
        cnc_mapedit_grabbed_set_pooled(rm, 4);
        cm->Detach(CurrentObject[0]);
        cnc_mapedit_detach(rm, cnc_mapedit_current_obj0(rm));
        compare("detach", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // Get_Waypoint_Name OK and ESC.
    {
        reset_both();
        CNC_MAPEDIT_Input_Set(0, KN_RETURN); cnc_mapedit_input_set(0, KN_RETURN);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        char buf_cpp[4] = {0, 0, 0, 0};
        char buf_rs[4] = {0, 0, 0, 0};
        CHECK(cm->Get_Waypoint_Name(buf_cpp) == true, "waypt-ok-cpp");
        CHECK(cnc_mapedit_get_waypoint_name(rm, buf_rs) == 1, "waypt-ok-rust");
        compare("waypt-ok", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    {
        reset_both();
        CNC_MAPEDIT_Input_Set(0, KN_ESC); cnc_mapedit_input_set(0, KN_ESC);
        CNC_MAPEDIT_MainLoop_Set(0); cnc_mapedit_main_loop_set(0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        char buf_cpp[4] = {0, 0, 0, 0};
        char buf_rs[4] = {0, 0, 0, 0};
        CHECK(cm->Get_Waypoint_Name(buf_cpp) == false, "waypt-esc-cpp");
        CHECK(cnc_mapedit_get_waypoint_name(rm, buf_rs) == 0, "waypt-esc-rust");
        compare("waypt-esc", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    // Update_Waypoint.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        Scen.Waypoint[WAYPT_HOME] = 100;
        cnc_mapedit_scen_waypoint_set(WAYPT_HOME, 100);
        cm->CurrentCell = 200; cnc_mapedit_set_field(rm, 18, 200);
        cm->Update_Waypoint(WAYPT_HOME);
        cnc_mapedit_update_waypoint(rm, WAYPT_HOME);
        compare("update-waypoint", cm, rm);
        CHECK(Scen.Waypoint[WAYPT_HOME] == 200, "waypt-home-cpp");
        cnc_mapedit_destroy(rm);
    }
    // Select_Object miss with current (mapedsel TU) + Change_House.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_new();
        cm->One_Time(); cnc_mapedit_one_time(rm);
        CNC_MAPEDIT_Mouse_Set(100, 100); cnc_mapedit_mouse_set(100, 100);
        CNC_MAPEDIT_ClickCell_Set(0x0203); cnc_mapedit_click_cell_set(0x0203);
        CNC_MAPEDIT_CellObject_Set(-1); cnc_mapedit_cell_object_set(-1);
        CNC_MAPEDIT_Current_Add(2); cnc_mapedit_current_add(2);
        CHECK(cm->Select_Object() == -1, "sel-miss-cpp");
        CHECK(cnc_mapedit_select_object(rm) == -1, "sel-miss-rust");
        compare("sel-miss", cm, rm);
        pooled_both(3, 0, 1); pooled_both(3, 5, RTTI_UNIT);
        CNC_MAPEDIT_Current_Add(3); cnc_mapedit_current_add(3);
        // Change_House on pooled3 (now CurrentObject[0] after Select miss
        // unselected; re-add happened above as second entry? CurrentObject
        // was cleared by Unselect_All in Select miss, then Add(3) only.)
        CHECK(cm->Change_House(HOUSE_USSR) == true, "change-house-cpp");
        CHECK(cnc_mapedit_change_house(rm, HOUSE_USSR) == 1, "change-house-rust");
        compare("change-house", cm, rm);
        cnc_mapedit_destroy(rm);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}

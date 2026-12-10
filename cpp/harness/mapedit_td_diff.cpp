// Differential test: TIBERIANDAWN/MAPEDIT.CPP + MAPEDSEL.CPP vs Rust
// (cnc_mapedit_td), over the shared closure in
// cpp/extracted/mapedit_td (mapedittdstub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS -Icpp/extracted/mapedit_td -isystem cpp/win32shim cpp/harness/mapedit_td_diff.cpp cpp/extracted/mapedit_td/mapedit_td.cpp cpp/extracted/mapedit_td/mapedittdstub.cpp rust/target/release/libcnc_mapedit_td.a -lpthread -ldl -lm -o /tmp/cnc_mapedit_td_diff
#define private public
#define protected public
#include "mapedittdstub.h"
#undef protected
#undef private
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <new>
extern "C" {
void *cnc_mapedit_td_new(void);
void cnc_mapedit_td_destroy(void *);
void cnc_mapedit_td_one_time(void *);
void cnc_mapedit_td_init_io(void *);
void cnc_mapedit_td_ai(void *, int *, int, int);
void cnc_mapedit_td_draw_it(void *, int);
int cnc_mapedit_td_scroll_map(void *, int, int *, int);
void cnc_mapedit_td_read_ini(void *, char *);
void cnc_mapedit_td_write_ini(void *, char *);
void cnc_mapedit_td_detach(void *, void *);
void cnc_mapedit_td_clear_list(void *);
int cnc_mapedit_td_add_to_list(void *, void *);
void cnc_mapedit_td_main_menu(void *);
void cnc_mapedit_td_ai_menu(void *);
int cnc_mapedit_td_mouse_moved(void *);
int cnc_mapedit_td_verify_house(void *, int, void *);
int cnc_mapedit_td_cycle_house(void *, int, void *);
int cnc_mapedit_td_select_object(void *);
void cnc_mapedit_td_select_next(void *);
void cnc_mapedit_td_popup_controls(void *);
void cnc_mapedit_td_grab_object(void *);
int cnc_mapedit_td_move_grabbed_object(void *);
int cnc_mapedit_td_change_house(void *, int);
void cnc_mapedit_td_set_field(void *, int, long long);
void cnc_mapedit_td_set_pending_object(void *, int);
void cnc_mapedit_td_set_grabbed_object(void *, int);
void cnc_mapedit_td_set_cur_trigger(void *, int);
void cnc_mapedit_td_set_waypoint(void *, int, int);
void cnc_mapedit_td_snapshot(void *, long long *, int);
void cnc_mapedit_td_record_reset(void);
void cnc_mapedit_td_object_set(int, int, long long);
void cnc_mapedit_td_type_set(int, int, long long);
void cnc_mapedit_td_type_name_set(int, char const *);
void cnc_mapedit_td_cell_set(int, int, long long);
void cnc_mapedit_td_cell_trigger_set(int, int);
void cnc_mapedit_td_house_set(int, int, long long);
void cnc_mapedit_td_house_count_set(int);
void cnc_mapedit_td_base_node_set(int, int, long long);
void cnc_mapedit_td_mouse_set(int, int);
void cnc_mapedit_td_tick_set(long long);
void cnc_mapedit_td_frame_set(int);
void cnc_mapedit_td_unknown_key_set(int);
void cnc_mapedit_td_debug_set(int, int);
void cnc_mapedit_td_scen_player_set(int);
void cnc_mapedit_td_scenario_init_set(int);
void cnc_mapedit_td_do_menu_set(int, int);
void cnc_mapedit_td_message_box_set(int);
void cnc_mapedit_td_ww_get_profile_set(int);
void cnc_mapedit_td_keyboard_down_set(int);
void cnc_mapedit_td_click_cell_set(int);
void cnc_mapedit_td_cell_object_set(int);
void cnc_mapedit_td_pixel_coord_set(long long);
void cnc_mapedit_td_spot_free_set(int);
void cnc_mapedit_td_closest_spot_set(long long);
void cnc_mapedit_td_can_enter_set(int);
void cnc_mapedit_td_list_index_set(int);
void cnc_mapedit_td_map_cell_set(int, int, int, int);
void cnc_mapedit_td_scenario_name_set(char const *);
void cnc_mapedit_td_result_set(int, int);
void cnc_mapedit_td_current_object_set(int, int);
void *cnc_mapedit_td_pooled_ptr(int);
void *cnc_mapedit_td_type_ptr(int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; printf("FAIL [%s] %s\n", msg, #cond); } } while (0)
static long long hash_cstr(const char *s) {
    if (!s) return 0;
    unsigned long long h = 5381;
    for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
    return (long long)h;
}
static long long hash_seq(const int *seq, int len) {
    unsigned long long h = 5381;
    for (int i = 0; i < len; i++) h = h * 33 + (unsigned int)seq[i];
    return (long long)h;
}
static long long pooled_idx_of(ObjectClass *o) {
    if (!o) return -1;
    for (int i = 0; i < 8; i++) if (CNC_MAPEDIT_TD_Pooled_Ptr(i) == o) return i;
    return -2;
}
static long long type_idx_of(ObjectTypeClass const *t) {
    if (!t) return -1;
    for (int i = 0; i < 64; i++) if (CNC_MAPEDIT_TD_Type_Ptr(i) == t) return i;
    return -2;
}
static long long trigger_idx_of(TriggerClass *t) {
    if (!t) return -1;
    return t->Idx;
}
static long long house_idx_of(HouseClass *h) {
    if (!h) return -1;
    return h->Idx;
}
static void snap_cpp(MapEditClass *m, long long *out) {
    MapeditTdStubRecord *r = CNC_MAPEDIT_TD_Record_Get();
    memset(out, 0, 275 * sizeof(long long));
    if (m) {
        out[0] = (int)m->ScenVar;
        out[1] = m->ObjCount;
        out[2] = m->LastChoice;
        out[3] = (int)m->LastHouse;
        out[4] = pooled_idx_of(m->GrabbedObject);
        out[5] = m->GrabOffset;
        out[6] = (long long)m->LastClickTime;
        out[7] = m->CurTrigger == NULL ? 1 : 0;
        out[8] = trigger_idx_of(m->CurTrigger);
        out[9] = m->CurTeam == NULL ? 1 : 0;
        out[10] = m->Changed;
        out[11] = m->LMouseDown;
        out[12] = m->BaseBuilding;
        out[13] = m->BasePercent;
        for (int i = 0; i < 8; i++) { out[14 + i] = m->NumType[i]; out[22 + i] = m->TypeOffset[i]; }
        for (int i = 0; i < 4; i++) out[30 + i] = type_idx_of(m->Objects[i]);
        out[34] = m->GDIButton == NULL ? 1 : 0;
        out[35] = m->MissionList == NULL ? 1 : 0;
        out[36] = m->HealthGauge == NULL ? 1 : 0;
        out[37] = m->FacingDial == NULL ? 1 : 0;
        out[38] = m->MapArea == NULL ? 1 : 0;
        out[39] = m->HealthText == NULL ? 1 : 0;
        out[40] = m->BaseGauge == NULL ? 1 : 0;
        out[41] = m->BaseLabel == NULL ? 1 : 0;
        out[42] = m->CurrentCell;
        out[43] = (long long)m->TacticalCoord;
        out[44] = m->ZoneCell;
        out[45] = m->TacPixelX;
        out[46] = m->TacPixelY;
        out[47] = m->TacLeptonWidth;
        out[48] = m->TacLeptonHeight;
        out[49] = m->PendingObject == NULL ? 1 : 0;
        out[50] = type_idx_of(m->PendingObject);
        out[51] = (int)m->PendingHouse;
        out[52] = (long long)m->TotalValue;
        out[53] = m->CarryOverMoney;
        out[54] = m->Waypoint[0];
        out[55] = m->Waypoint[26];
        out[56] = m->Waypoint[27];
    }
    out[57] = CellTable[0].IsWaypoint;
    out[58] = CellTable[0].IsTrigger;
    out[59] = CellTable[0].TType;
    out[60] = trigger_idx_of(CellTable[0].Trigger);
    out[61] = pooled_idx_of(CellTable[0].Occupier);
    out[62] = CurrentObject.Count_;
    out[63] = CurrentObject.Count_ > 0 ? pooled_idx_of(CurrentObject[0]) : -1;
    if (CurrentObject.Count_ > 0 && CurrentObject[0]) {
        ObjectClass *o = CurrentObject[0];
        out[64] = o->What_Am_I();
        out[65] = (long long)o->Coord;
        out[66] = o->Strength;
        out[67] = o->Get_Mission();
        out[68] = (int)o->Owner();
        out[69] = type_idx_of(&o->Class_Of());
        out[70] = trigger_idx_of(o->Trigger);
        out[71] = ((TechnoClass *)o)->PrimaryFacing.Get();
        out[72] = house_idx_of(((TechnoClass *)o)->House);
        out[73] = ((UnitClass *)o)->SecondaryFacing.Get();
    }
    out[74] = Base.Nodes.Count_;
    if (Base.Nodes.Count_ > 0) {
        out[75] = pooled_idx_of((ObjectClass *)Base.Nodes.Items[0].Building);
        out[76] = (long long)Base.Nodes.Items[0].Coord;
    }
    out[77] = Debug_Map ? 1 : 0;
    out[78] = Debug_Flag ? 1 : 0;
    out[79] = Debug_Passable ? 1 : 0;
    out[80] = ScenarioInit;
    out[81] = Frame;
    out[82] = UnknownKey;
    out[83] = (int)ScenPlayer;
    out[84] = hash_cstr(MapEditClass::HealthBuf);
    out[100] = r->MouseOneTimeCalls; out[101] = r->MouseInitIOCalls; out[102] = r->MouseAICalls;
    out[103] = r->LastMouseAIInput; out[104] = r->MouseDrawItCalls; out[105] = r->MouseReadINICalls;
    out[106] = r->MouseWriteINICalls; out[107] = r->MouseScrollMapCalls; out[108] = r->RenderCalls;
    out[109] = r->UnselectAllCalls; out[110] = r->SetTacticalCalls; out[111] = r->LastTacticalCoord;
    out[112] = r->SetCursorPosCalls; out[113] = r->LastCursorPosCell;
    out[114] = r->ControlCtorCalls; out[115] = r->TextButtonCtorCalls; out[116] = r->ListCtorCalls;
    out[117] = r->GaugeCtorCalls; out[118] = r->TriColorCtorCalls; out[119] = r->DialCtorCalls;
    out[120] = r->TextLabelCtorCalls;
    out[121] = r->GaugeSetValueCalls; out[122] = r->LastGaugeValue; out[123] = r->GaugeSetMaximumCalls;
    out[124] = r->LastGaugeMaximum; out[125] = r->ThumbCalls; out[126] = r->RedLimitCalls; out[127] = r->YellowLimitCalls;
    out[128] = r->AddItemCalls; out[129] = r->LastAddItemHash; out[130] = r->ListIndexOverride;
    out[131] = r->AddButtonCalls; out[132] = r->RemoveButtonCalls;
    out[133] = hash_seq(r->AddSeq, r->AddSeqLen); out[134] = hash_seq(r->RemoveSeq, r->RemoveSeqLen);
    out[135] = r->DoMenuCalls; out[136] = r->DoMenuPos; out[137] = r->LastDoMenuHash;
    out[138] = r->MessageBoxCalls; out[139] = r->MessageBoxResult; out[140] = r->LastMessageHash;
    out[141] = r->GoEditorCalls; out[142] = r->LastGoEditorValue; out[143] = r->ProgEndCalls;
    out[144] = r->StartScenarioCalls; out[145] = hash_cstr(r->LastStartScenarioName);
    out[146] = r->WWGetProfileCalls; out[147] = r->WWGetProfileResult;
    out[148] = r->LastWWGetSectionHash; out[149] = r->LastWWGetKeyHash;
    out[150] = r->WWWriteProfileCalls; out[151] = r->LastWWWriteValue;
    out[152] = r->SetHouseButtonsCalls; out[153] = r->LastHouseButtonsHouse; out[154] = r->LastHouseButtonsBase;
    out[155] = r->StubPlacementDialogCalls; out[156] = r->PlacementDialogResult;
    out[157] = r->StubStartPlacementCalls; out[158] = r->StubPlaceObjectCalls; out[159] = r->PlaceObjectResult;
    out[160] = r->StubCancelPlacementCalls; out[161] = r->StubPlaceNextCalls; out[162] = r->StubPlacePrevCalls;
    out[163] = r->StubPlaceNextCategoryCalls; out[164] = r->StubPlacePrevCategoryCalls;
    out[165] = r->StubPlaceHomeCalls; out[166] = r->StubToggleHouseCalls;
    out[167] = r->StubStartTriggerPlacementCalls; out[168] = r->StubStopTriggerPlacementCalls;
    out[169] = r->StubPlaceTriggerCalls; out[170] = r->StubStartBaseBuildingCalls;
    out[171] = r->StubCancelBaseBuildingCalls; out[172] = r->StubBuildBaseToCalls; out[173] = r->LastBuildBasePercent;
    out[174] = r->StubNewScenarioCalls; out[175] = r->NewScenarioResult;
    out[176] = r->StubLoadScenarioCalls; out[177] = r->LoadScenarioResult;
    out[178] = r->StubSaveScenarioCalls; out[179] = r->SaveScenarioResult;
    out[180] = r->StubSizeMapCalls; out[181] = r->SizeMapResult;
    out[182] = r->LastSizeMapX; out[183] = r->LastSizeMapY; out[184] = r->LastSizeMapW; out[185] = r->LastSizeMapH;
    out[186] = r->StubScenarioDialogCalls; out[187] = r->ScenarioDialogResult;
    out[188] = r->StubHandleTriggersCalls; out[189] = r->StubSelectTriggerCalls; out[190] = r->SelectTriggerResult;
    out[191] = r->StubEditTriggerCalls; out[192] = r->EditTriggerResult;
    out[193] = r->StubImportTriggersCalls; out[194] = r->ImportTriggersResult;
    out[195] = r->StubImportTeamsCalls; out[196] = r->ImportTeamsResult;
    out[197] = r->StubHandleTeamsCalls; out[198] = r->StubSelectTeamCalls; out[199] = r->SelectTeamResult;
    out[200] = r->StubEditTeamCalls; out[201] = r->EditTeamResult;
    out[202] = r->StubTeamMembersCalls; out[203] = r->TeamMembersResult; out[204] = r->LastTeamMembersHouse;
    out[205] = r->StubDrawMemberCalls; out[206] = r->StubBuildMissionListCalls;
    out[207] = r->SelectCalls; out[208] = r->LastSelectedIdx; out[209] = r->UnselectCalls; out[210] = r->LastUnselectedIdx;
    out[211] = r->MarkCalls; out[212] = r->LastMark; out[213] = r->LastMarkIdx;
    out[214] = r->CanEnterCalls; out[215] = r->LastCanEnterCell; out[216] = r->CanEnterResult;
    out[217] = r->MoveCalls; out[218] = r->LastMoveFacing; out[219] = r->LastMoveIdx;
    out[220] = r->ObjectDeleteCalls; out[221] = r->LastDeletedIdx;
    out[222] = r->OccupyCalls; out[223] = r->LastOccupyCoord;
    out[224] = r->SpotFreeCalls; out[225] = r->SpotFreeResult; out[226] = r->ClosestCalls; out[227] = r->ClosestResult;
    out[228] = r->ClickCellCalcCalls; out[229] = r->ClickCellResult; out[230] = r->CellObjectCalls; out[231] = r->CellObjectResult;
    out[232] = r->PixelCoordResult;
    out[233] = r->DefaultMouseCalls; out[234] = r->LastDefaultMouse;
    out[235] = r->OverrideMouseCalls; out[236] = r->LastOverrideMouse;
    out[237] = r->FlagRedrawCalls; out[238] = r->FlagCellCalls; out[239] = r->LastFlagCell;
    out[240] = r->HidClearCalls;
    out[241] = r->FillRectCalls; out[242] = r->LastFillX1; out[243] = r->LastFillY1;
    out[244] = r->LastFillX2; out[245] = r->LastFillY2; out[246] = r->LastFillColor;
    out[247] = r->FancyCalls; out[248] = r->LastFancyTextHash; out[249] = r->LastFancyX;
    out[250] = r->LastFancyY; out[251] = r->LastFancyBack; out[252] = r->LastFancyFlags; out[253] = r->LastFancyQuant;
    out[254] = r->HideMouseCalls; out[255] = r->ShowMouseCalls; out[256] = r->CallBackCalls;
    out[257] = r->HouseAsPointerCalls; out[258] = r->LastHouseArg;
    out[259] = r->FlagAttachCalls; out[260] = r->LastFlagAttachCell; out[261] = r->FlagAttachUnit;
    out[262] = r->FlagRemoveCalls;
    out[263] = r->KeyboardDownCalls; out[264] = r->KeyboardDownResult;
    out[265] = r->TextStringCalls; out[266] = r->LastTextStringId; out[267] = r->MissionNameCalls;
    out[268] = r->HouseCount; out[269] = r->TickValue;
    out[270] = MapCellX; out[271] = MapCellY; out[272] = MapCellWidth; out[273] = MapCellHeight;
    out[274] = hash_cstr(ScenarioName);
}
static MapEditClass *make_cpp(void) {
    static unsigned char buf[sizeof(MapEditClass)];
    memset(buf, 0, sizeof(buf));
    return new (buf) MapEditClass;
}
static void compare(const char *tag, MapEditClass *cm, void *rm) {
    long long a[275], b[275];
    snap_cpp(cm, a);
    memset(b, 0, sizeof(b));
    cnc_mapedit_td_snapshot(rm, b, 275);
    char msg[200];
    for (int i = 0; i < 275; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_MAPEDIT_TD_Record_Reset();
    cnc_mapedit_td_record_reset();
}
static void both_object_set(int idx, int field, long long v) { CNC_MAPEDIT_TD_Object_Set(idx, field, v); cnc_mapedit_td_object_set(idx, field, v); }
static void both_type_set(int idx, int field, long long v) { CNC_MAPEDIT_TD_Type_Set(idx, field, v); cnc_mapedit_td_type_set(idx, field, v); }
static void both_cell_set(int cell, int field, long long v) { CNC_MAPEDIT_TD_Cell_Set(cell, field, v); cnc_mapedit_td_cell_set(cell, field, v); }
static void both_field(MapEditClass *cm, void *rm, int f, long long v) {
    cnc_mapedit_td_set_field(rm, f, v);
    switch (f) {
    case 0: cm->Changed = (int)v; break;
    case 1: cm->LMouseDown = (int)v; break;
    case 2: cm->BaseBuilding = (int)v; break;
    case 3: cm->BasePercent = (int)v; break;
    case 4: cm->LastHouse = (HousesType)(int)v; break;
    case 5: cm->LastChoice = (int)v; break;
    case 6: cm->CurrentCell = (int)v; break;
    case 7: cm->TacPixelX = (int)v; break;
    case 8: cm->TacPixelY = (int)v; break;
    case 9: cm->TacLeptonWidth = (LEPTON)(short)v; break;
    case 10: cm->TacLeptonHeight = (LEPTON)(short)v; break;
    case 11: cm->TacticalCoord = (COORDINATE)v; break;
    case 12: cm->ZoneCell = (int)v; break;
    case 13: cm->TotalValue = (long)v; break;
    case 14: cm->CarryOverMoney = (int)v; break;
    case 15: cm->PendingHouse = (HousesType)(int)v; break;
    case 16: cm->LastClickTime = (unsigned long)v; break;
    case 17: cm->GrabOffset = (int)v; break;
    default: break;
    }
}
#define KN_LMOUSE 0x0201
#define KN_RMOUSE 0x0202
#define KN_F2 0x3C
#define KN_CTRL_BIT 0x2000
#define KN_SHIFT_BIT 0x4000
#define KN_ALT_BIT 0x1000
#define KN_BUTTON 0x8000
#define KN_INSERT 0x52
#define KN_LEFT 0x4B
#define KN_HOME 0x47
#define KN_DELETE 0x53
#define KN_TAB 0x0F
#define KN_ESC 0x1B
int main(void) {
    // Ctor defaults.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        compare("ctor", cm, rm);
        CHECK(cm->ScenVar == SCEN_VAR_A && cm->BasePercent == 100, "ctor-defaults");
        cnc_mapedit_td_destroy(rm);
    }
    // Clear_List + Add_To_List over the RTTI categories.
    {
        reset_both();
        both_type_set(0, 0, 70); // RTTI_TEMPLATETYPE
        both_type_set(1, 0, 11); // RTTI_UNITTYPE
        both_type_set(2, 0, 21); // RTTI_INFANTRYTYPE
        both_type_set(3, 0, 51); // RTTI_BUILDINGTYPE
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        CHECK(cm->Add_To_List(CNC_MAPEDIT_TD_Type_Ptr(0)) == true, "add-tmpl-cpp");
        CHECK(cnc_mapedit_td_add_to_list(rm, cnc_mapedit_td_type_ptr(0)) == 1, "add-tmpl-rust");
        CHECK(cm->Add_To_List(CNC_MAPEDIT_TD_Type_Ptr(1)) == true, "add-unit-cpp");
        CHECK(cnc_mapedit_td_add_to_list(rm, cnc_mapedit_td_type_ptr(1)) == 1, "add-unit-rust");
        CHECK(cm->Add_To_List(CNC_MAPEDIT_TD_Type_Ptr(2)) == true, "add-inf-cpp");
        CHECK(cnc_mapedit_td_add_to_list(rm, cnc_mapedit_td_type_ptr(2)) == 1, "add-inf-rust");
        CHECK(cm->Add_To_List(CNC_MAPEDIT_TD_Type_Ptr(3)) == true, "add-bldg-cpp");
        CHECK(cnc_mapedit_td_add_to_list(rm, cnc_mapedit_td_type_ptr(3)) == 1, "add-bldg-rust");
        CHECK(cm->Add_To_List(NULL) == false, "add-null-cpp");
        CHECK(cnc_mapedit_td_add_to_list(rm, NULL) == 0, "add-null-rust");
        compare("addlist", cm, rm);
        CHECK(cm->ObjCount == 4 && cm->NumType[0] == 1 && cm->NumType[4] == 1 && cm->NumType[5] == 1 && cm->NumType[7] == 1, "addlist-counts");
        cm->Clear_List(); cnc_mapedit_td_clear_list(rm);
        compare("clearlist", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    // One_Time creates the popup controls.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        compare("onetime", cm, rm);
        CHECK(cm->MapArea && cm->MissionList && cm->HealthGauge && cm->BaseGauge, "onetime-buttons");
        CHECK(CNC_MAPEDIT_TD_Record_Get()->AddItemCalls == 8, "onetime-missions");
        CHECK(CNC_MAPEDIT_TD_Record_Get()->LastGaugeValue == 100, "onetime-basepct");
        cnc_mapedit_td_destroy(rm);
    }
    // Init_IO: normal mode delegates to MouseClass.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->Init_IO(); cnc_mapedit_td_init_io(rm);
        compare("initio-normal", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    // Init_IO: editor mode adds base controls.
    {
        reset_both();
        CNC_MAPEDIT_TD_Debug_Set(0, 1); cnc_mapedit_td_debug_set(0, 1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        cm->Init_IO(); cnc_mapedit_td_init_io(rm);
        compare("initio-editor", cm, rm);
        CHECK(CNC_MAPEDIT_TD_Record_Get()->AddButtonCalls == 3, "initio-adds");
        cnc_mapedit_td_destroy(rm);
    }
    // Read_INI / Write_INI round-trip BasePercent through the profile shim.
    {
        reset_both();
        CNC_MAPEDIT_TD_WWGetProfile_Set(42); cnc_mapedit_td_ww_get_profile_set(42);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        char buf1[64] = ""; char buf2[64] = "";
        cm->Read_INI(buf1); cnc_mapedit_td_read_ini(rm, buf2);
        compare("readini", cm, rm);
        CHECK(cm->BasePercent == 42, "readini-percent");
        cm->Write_INI(buf1); cnc_mapedit_td_write_ini(rm, buf2);
        compare("writeini", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    // Verify_House / Cycle_House over the ownable mask.
    {
        reset_both();
        both_type_set(0, 1, (1 << 0) | (1 << 5)); // GOOD | MULTI2
        both_type_set(1, 1, 0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        CHECK(cm->Verify_House(HOUSE_GOOD, CNC_MAPEDIT_TD_Type_Ptr(0)) == true, "verify-good");
        CHECK(cnc_mapedit_td_verify_house(rm, HOUSE_GOOD, cnc_mapedit_td_type_ptr(0)) == 1, "verify-good-rust");
        CHECK(cm->Verify_House(HOUSE_BAD, CNC_MAPEDIT_TD_Type_Ptr(0)) == false, "verify-bad");
        CHECK(cnc_mapedit_td_verify_house(rm, HOUSE_BAD, cnc_mapedit_td_type_ptr(0)) == 0, "verify-bad-rust");
        CHECK(cm->Cycle_House(HOUSE_GOOD, CNC_MAPEDIT_TD_Type_Ptr(0)) == HOUSE_MULTI2, "cycle-next");
        CHECK(cnc_mapedit_td_cycle_house(rm, HOUSE_GOOD, cnc_mapedit_td_type_ptr(0)) == HOUSE_MULTI2, "cycle-next-rust");
        CHECK(cm->Cycle_House(HOUSE_MULTI2, CNC_MAPEDIT_TD_Type_Ptr(0)) == HOUSE_GOOD, "cycle-wrap");
        CHECK(cnc_mapedit_td_cycle_house(rm, HOUSE_MULTI2, cnc_mapedit_td_type_ptr(0)) == HOUSE_GOOD, "cycle-wrap-rust");
        CHECK(cm->Cycle_House(HOUSE_GOOD, CNC_MAPEDIT_TD_Type_Ptr(1)) == HOUSE_NONE, "cycle-none");
        CHECK(cnc_mapedit_td_cycle_house(rm, HOUSE_GOOD, cnc_mapedit_td_type_ptr(1)) == HOUSE_NONE, "cycle-none-rust");
        compare("verifycycle", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    // Mouse_Moved: infantry always moves; others need a zone-cell change.
    {
        reset_both();
        both_type_set(0, 0, 21); // RTTI_INFANTRYTYPE
        both_type_set(1, 0, 11); // RTTI_UNITTYPE
        CNC_MAPEDIT_TD_Mouse_Set(0, 0); cnc_mapedit_td_mouse_set(0, 0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->PendingObject = CNC_MAPEDIT_TD_Type_Ptr(0);
        cnc_mapedit_td_set_pending_object(rm, 0);
        bool a = cm->Mouse_Moved(); int b = cnc_mapedit_td_mouse_moved(rm);
        CHECK(a == false && b == 0, "mm-still");
        CNC_MAPEDIT_TD_Mouse_Set(10, 10); cnc_mapedit_td_mouse_set(10, 10);
        a = cm->Mouse_Moved(); b = cnc_mapedit_td_mouse_moved(rm);
        CHECK(a == true && b == 1, "mm-inf-move");
        a = cm->Mouse_Moved(); b = cnc_mapedit_td_mouse_moved(rm);
        CHECK(a == false && b == 0, "mm-inf-still");
        cm->PendingObject = CNC_MAPEDIT_TD_Type_Ptr(1);
        cnc_mapedit_td_set_pending_object(rm, 1);
        CNC_MAPEDIT_TD_Mouse_Set(20, 20); cnc_mapedit_td_mouse_set(20, 20);
        a = cm->Mouse_Moved(); b = cnc_mapedit_td_mouse_moved(rm);
        CHECK(a == false && b == 0, "mm-unit-samezone");
        both_field(cm, rm, 12, 7); // ZoneCell
        CNC_MAPEDIT_TD_Mouse_Set(30, 30); cnc_mapedit_td_mouse_set(30, 30);
        a = cm->Mouse_Moved(); b = cnc_mapedit_td_mouse_moved(rm);
        CHECK(a == true && b == 1, "mm-unit-zonechange");
        compare("mousemoved", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }

    // Select_Object hit: selects pooled2 and pops controls up.
    {
        reset_both();
        both_type_set(0, 0, 11); both_type_set(0, 1, 7); both_type_set(0, 2, 200);
        both_object_set(2, 0, 1); both_object_set(2, 2, 11); both_object_set(2, 3, 8390016);
        both_object_set(2, 4, 100); both_object_set(2, 5, 0); both_object_set(2, 6, 128);
        both_object_set(2, 7, 1); both_object_set(2, 8, 0); both_object_set(2, 10, 64);
        CNC_MAPEDIT_TD_ClickCell_Set(5); cnc_mapedit_td_click_cell_set(5);
        CNC_MAPEDIT_TD_CellObject_Set(2); cnc_mapedit_td_cell_object_set(2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        int ra = cm->Select_Object(); int rb = cnc_mapedit_td_select_object(rm);
        CHECK(ra == 0 && rb == 0, "sel-hit-rc");
        compare("sel-hit", cm, rm);
        CHECK(CurrentObject.Count_ == 1 && pooled_idx_of(CurrentObject[0]) == 2, "sel-hit-current");
        cnc_mapedit_td_destroy(rm);
    }
    // Select_Object miss: unselects and hides controls.
    {
        reset_both();
        CNC_MAPEDIT_TD_CellObject_Set(-1); cnc_mapedit_td_cell_object_set(-1);
        CNC_MAPEDIT_TD_CurrentObject_Set(1, 1); cnc_mapedit_td_current_object_set(1, 1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        CNC_MAPEDIT_TD_CurrentObject_Set(1, 1); cnc_mapedit_td_current_object_set(1, 1);
        int ra = cm->Select_Object(); int rb = cnc_mapedit_td_select_object(rm);
        CHECK(ra == -1 && rb == -1, "sel-miss-rc");
        compare("sel-miss", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    // Popup_Controls with no current object: removes all, re-adds base three.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        cm->Popup_Controls(); cnc_mapedit_td_popup_controls(rm);
        compare("popup-empty", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    // Grab_Object + Move_Grabbed_Object (infantry free-spot path).
    {
        reset_both();
        both_object_set(3, 0, 1); both_object_set(3, 1, 1); both_object_set(3, 2, 20);
        both_object_set(3, 3, 8390016); both_object_set(3, 8, 0);
        CNC_MAPEDIT_TD_PixelCoord_Set(0x00110022); cnc_mapedit_td_pixel_coord_set(0x00110022);
        CNC_MAPEDIT_TD_ClosestSpot_Set(0x00220033); cnc_mapedit_td_closest_spot_set(0x00220033);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        CNC_MAPEDIT_TD_CurrentObject_Set(3, 1); cnc_mapedit_td_current_object_set(3, 1);
        both_field(cm, rm, 12, 5); // ZoneCell = object's cell
        cm->Grab_Object(); cnc_mapedit_td_grab_object(rm);
        int ra = cm->Move_Grabbed_Object(); int rb = cnc_mapedit_td_move_grabbed_object(rm);
        CHECK(ra == 0 && rb == 0, "move-inf-rc");
        compare("move-inf", cm, rm);
        CHECK(CNC_MAPEDIT_TD_Pooled_Ptr(3)->Coord == 0x00220033, "move-inf-coord");
        cnc_mapedit_td_destroy(rm);
    }
    // Move_Grabbed_Object (building blocked by Can_Enter_Cell).
    {
        reset_both();
        both_object_set(4, 0, 1); both_object_set(4, 2, 50);
        both_object_set(4, 3, 8519680); both_object_set(4, 8, 0);
        CNC_MAPEDIT_TD_CanEnter_Set(1); cnc_mapedit_td_can_enter_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        CNC_MAPEDIT_TD_CurrentObject_Set(4, 1); cnc_mapedit_td_current_object_set(4, 1);
        both_field(cm, rm, 12, 6); // ZoneCell = object's cell (6<<8|128,128 -> 8519680)
        cm->Grab_Object(); cnc_mapedit_td_grab_object(rm);
        int ra = cm->Move_Grabbed_Object(); int rb = cnc_mapedit_td_move_grabbed_object(rm);
        CHECK(ra == -1 && rb == -1, "move-bldg-blocked");
        compare("move-bldg", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    // Change_House: valid transfer and invalid house.
    {
        reset_both();
        both_type_set(0, 0, 11); both_type_set(0, 1, 3); // GOOD|BAD
        both_object_set(2, 0, 1); both_object_set(2, 2, 11); both_object_set(2, 7, 0); both_object_set(2, 8, 0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        CNC_MAPEDIT_TD_CurrentObject_Set(2, 1); cnc_mapedit_td_current_object_set(2, 1);
        bool a = cm->Change_House(HOUSE_BAD); int b = cnc_mapedit_td_change_house(rm, HOUSE_BAD);
        CHECK(a == true && b == 1, "change-ok");
        a = cm->Change_House(HOUSE_NEUTRAL); b = cnc_mapedit_td_change_house(rm, HOUSE_NEUTRAL);
        CHECK(a == false && b == 0, "change-invalid");
        compare("changehouse", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    // AI: INSERT starts placement.
    {
        reset_both();
        CNC_MAPEDIT_TD_Debug_Set(0, 1); cnc_mapedit_td_debug_set(0, 1);
        CNC_MAPEDIT_TD_ClickCell_Set(7); cnc_mapedit_td_click_cell_set(7);
        CNC_MAPEDIT_TD_Mouse_Set(10, 10); cnc_mapedit_td_mouse_set(10, 10);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        both_field(cm, rm, 9, 2560); both_field(cm, rm, 10, 2560);
        int in1 = KN_INSERT, in2 = KN_INSERT;
        cm->AI(in1, 0, 0); cnc_mapedit_td_ai(rm, &in2, 0, 0);
        CHECK(in1 == 0 && in2 == 0, "ai-insert-input");
        compare("ai-insert", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    // AI: LEFT with pending object places prev.
    {
        reset_both();
        CNC_MAPEDIT_TD_Debug_Set(0, 1); cnc_mapedit_td_debug_set(0, 1);
        CNC_MAPEDIT_TD_Mouse_Set(10, 10); cnc_mapedit_td_mouse_set(10, 10);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        cm->PendingObject = CNC_MAPEDIT_TD_Type_Ptr(0);
        cnc_mapedit_td_set_pending_object(rm, 0);
        int in1 = KN_LEFT, in2 = KN_LEFT;
        cm->AI(in1, 0, 0); cnc_mapedit_td_ai(rm, &in2, 0, 0);
        compare("ai-left", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    // AI: SHIFT-HOME sets the home waypoint from the tactical coord.
    {
        reset_both();
        CNC_MAPEDIT_TD_Debug_Set(0, 1); cnc_mapedit_td_debug_set(0, 1);
        CNC_MAPEDIT_TD_Mouse_Set(10, 10); cnc_mapedit_td_mouse_set(10, 10);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        both_field(cm, rm, 11, 0x02000300LL); // TacticalCoord cell (3,2)
        int in1 = KN_HOME | KN_SHIFT_BIT, in2 = KN_HOME | KN_SHIFT_BIT;
        cm->AI(in1, 0, 0); cnc_mapedit_td_ai(rm, &in2, 0, 0);
        compare("ai-shifthome", cm, rm);
        CHECK(cm->Waypoint[WAYPT_HOME] == 515, "ai-home-cell");
        cnc_mapedit_td_destroy(rm);
    }
    // AI: F2 toggles editor mode off via Go_Editor.
    {
        reset_both();
        CNC_MAPEDIT_TD_Debug_Set(1, 1); cnc_mapedit_td_debug_set(1, 1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        int in1 = KN_F2 | KN_CTRL_BIT, in2 = KN_F2 | KN_CTRL_BIT;
        cm->AI(in1, 0, 0); cnc_mapedit_td_ai(rm, &in2, 0, 0);
        compare("ai-f2", cm, rm);
        CHECK(CNC_MAPEDIT_TD_Record_Get()->GoEditorCalls == 1, "ai-f2-goeditor");
        cnc_mapedit_td_destroy(rm);
    }
    // AI: DELETE removes a base-node building and deletes the object.
    {
        reset_both();
        CNC_MAPEDIT_TD_Debug_Set(0, 1); cnc_mapedit_td_debug_set(0, 1);
        CNC_MAPEDIT_TD_Mouse_Set(10, 10); cnc_mapedit_td_mouse_set(10, 10);
        both_object_set(1, 0, 1); both_object_set(1, 2, 50); both_object_set(1, 8, 0);
        both_type_set(0, 0, 51); both_type_set(0, 3, 0);
        CNC_MAPEDIT_TD_BaseNode_Set(0, 1, 12345); cnc_mapedit_td_base_node_set(0, 1, 12345);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        CNC_MAPEDIT_TD_CurrentObject_Set(1, 1); cnc_mapedit_td_current_object_set(1, 1);
        int in1 = KN_DELETE, in2 = KN_DELETE;
        cm->AI(in1, 0, 0); cnc_mapedit_td_ai(rm, &in2, 0, 0);
        compare("ai-delete", cm, rm);
        CHECK(Base.Nodes.Count_ == 0, "ai-delete-node");
        CHECK(CNC_MAPEDIT_TD_Record_Get()->ObjectDeleteCalls == 1, "ai-delete-obj");
        cnc_mapedit_td_destroy(rm);
    }
    // AI: TAB selects next object.
    {
        reset_both();
        CNC_MAPEDIT_TD_Debug_Set(0, 1); cnc_mapedit_td_debug_set(0, 1);
        CNC_MAPEDIT_TD_Mouse_Set(10, 10); cnc_mapedit_td_mouse_set(10, 10);
        both_object_set(1, 0, 1); both_object_set(1, 2, 11); both_object_set(1, 8, 0); both_object_set(1, 3, 8390016);
        both_object_set(2, 0, 1); both_object_set(2, 2, 11); both_object_set(2, 8, 0); both_object_set(2, 3, 8390016);
        both_type_set(0, 0, 11); both_type_set(0, 1, 7);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        CNC_MAPEDIT_TD_CurrentObject_Set(1, 1); cnc_mapedit_td_current_object_set(1, 1);
        both_field(cm, rm, 9, 2560); both_field(cm, rm, 10, 2560);
        int in1 = KN_TAB, in2 = KN_TAB;
        cm->AI(in1, 0, 0); cnc_mapedit_td_ai(rm, &in2, 0, 0);
        compare("ai-tab", cm, rm);
        CHECK(CurrentObject.Count_ == 1 && pooled_idx_of(CurrentObject[0]) == 2, "ai-tab-next");
        cnc_mapedit_td_destroy(rm);
    }
    // AI: MAP_AREA click selects object and grabs it.
    {
        reset_both();
        CNC_MAPEDIT_TD_Debug_Set(0, 1); cnc_mapedit_td_debug_set(0, 1);
        CNC_MAPEDIT_TD_KeyboardDown_Set(1); cnc_mapedit_td_keyboard_down_set(1);
        CNC_MAPEDIT_TD_ClickCell_Set(5); cnc_mapedit_td_click_cell_set(5);
        CNC_MAPEDIT_TD_CellObject_Set(2); cnc_mapedit_td_cell_object_set(2);
        CNC_MAPEDIT_TD_Tick_Set(777); cnc_mapedit_td_tick_set(777);
        CNC_MAPEDIT_TD_Mouse_Set(10, 10); cnc_mapedit_td_mouse_set(10, 10);
        both_type_set(0, 0, 11); both_type_set(0, 1, 7); both_type_set(0, 2, 200);
        both_object_set(2, 0, 1); both_object_set(2, 2, 11); both_object_set(2, 3, 8390016);
        both_object_set(2, 4, 100); both_object_set(2, 6, 128); both_object_set(2, 7, 1); both_object_set(2, 8, 0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        both_field(cm, rm, 12, 5);
        int in1 = MAP_AREA | KN_BUTTON, in2 = MAP_AREA | KN_BUTTON;
        cm->AI(in1, 0, 0); cnc_mapedit_td_ai(rm, &in2, 0, 0);
        compare("ai-click", cm, rm);
        CHECK(cm->GrabbedObject && pooled_idx_of(cm->GrabbedObject) == 2, "ai-click-grabbed");
        CHECK(cm->LastClickTime == 777, "ai-click-time");
        cnc_mapedit_td_destroy(rm);
    }
    // AI: BASEPERCENT button builds base to gauge value.
    {
        reset_both();
        CNC_MAPEDIT_TD_Debug_Set(0, 1); cnc_mapedit_td_debug_set(0, 1);
        CNC_MAPEDIT_TD_Mouse_Set(10, 10); cnc_mapedit_td_mouse_set(10, 10);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->One_Time(); cnc_mapedit_td_one_time(rm);
        both_field(cm, rm, 3, 50); // BasePercent
        int in1 = POPUP_BASEPERCENT | KN_BUTTON, in2 = POPUP_BASEPERCENT | KN_BUTTON;
        cm->AI(in1, 0, 0); cnc_mapedit_td_ai(rm, &in2, 0, 0);
        compare("ai-basepct", cm, rm);
        CHECK(cm->BasePercent == 100, "ai-basepct-val");
        cnc_mapedit_td_destroy(rm);
    }
    // Main_Menu: Save selection clears Changed.
    {
        reset_both();
        CNC_MAPEDIT_TD_DoMenu_Set(0, 2); cnc_mapedit_td_do_menu_set(0, 2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->Changed = 1; cnc_mapedit_td_set_field(rm, 0, 1);
        cm->Main_Menu(); cnc_mapedit_td_main_menu(rm);
        compare("menu-save", cm, rm);
        CHECK(cm->Changed == 0, "menu-save-changed");
        cnc_mapedit_td_destroy(rm);
    }
    // Main_Menu: Play selection starts the scenario.
    {
        reset_both();
        CNC_MAPEDIT_TD_DoMenu_Set(0, 7); cnc_mapedit_td_do_menu_set(0, 7);
        CNC_MAPEDIT_TD_ScenarioName_Set("scen1.ini"); cnc_mapedit_td_scenario_name_set("scen1.ini");
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->Main_Menu(); cnc_mapedit_td_main_menu(rm);
        compare("menu-play", cm, rm);
        CHECK(CNC_MAPEDIT_TD_Record_Get()->StartScenarioCalls == 1, "menu-play-start");
        cnc_mapedit_td_destroy(rm);
    }
    // Main_Menu: ESC unknown key breaks out immediately.
    {
        reset_both();
        CNC_MAPEDIT_TD_DoMenu_Set(0, 0); cnc_mapedit_td_do_menu_set(0, 0);
        CNC_MAPEDIT_TD_UnknownKey_Set(KN_ESC); cnc_mapedit_td_unknown_key_set(KN_ESC);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->Main_Menu(); cnc_mapedit_td_main_menu(rm);
        compare("menu-esc", cm, rm);
        CHECK(CNC_MAPEDIT_TD_Record_Get()->StubNewScenarioCalls == 0, "menu-esc-nonew");
        cnc_mapedit_td_destroy(rm);
    }
    // AI_Menu: team editing and base building selections.
    {
        reset_both();
        CNC_MAPEDIT_TD_DoMenu_Set(0, 4); cnc_mapedit_td_do_menu_set(0, 4);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->AI_Menu(); cnc_mapedit_td_ai_menu(rm);
        compare("aimenu-teams", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    {
        reset_both();
        CNC_MAPEDIT_TD_DoMenu_Set(0, 0); cnc_mapedit_td_do_menu_set(0, 0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->AI_Menu(); cnc_mapedit_td_ai_menu(rm);
        compare("aimenu-base", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    // Draw_It: normal mode delegates only; editor mode prints the header.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->Draw_It(true); cnc_mapedit_td_draw_it(rm, 1);
        compare("draw-normal", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    {
        reset_both();
        CNC_MAPEDIT_TD_Debug_Set(0, 1); cnc_mapedit_td_debug_set(0, 1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        both_field(cm, rm, 13, 12345);
        cm->Draw_It(true); cnc_mapedit_td_draw_it(rm, 1);
        compare("draw-editor", cm, rm);
        CHECK(CNC_MAPEDIT_TD_Record_Get()->LastFancyQuant == 12345, "draw-totalvalue");
        cnc_mapedit_td_destroy(rm);
    }
    // Scroll_Map: editor redraw flag only in debug mode.
    {
        reset_both();
        CNC_MAPEDIT_TD_Debug_Set(0, 1); cnc_mapedit_td_debug_set(0, 1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        int d1 = 5, d2 = 5;
        bool a = cm->Scroll_Map(0, d1, true); int b = cnc_mapedit_td_scroll_map(rm, 0, &d2, 1);
        CHECK(a == true && b == 1, "scroll-debug");
        compare("scroll-debug", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    // Detach clears only a matching grabbed object.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedit_td_new();
        cm->GrabbedObject = CNC_MAPEDIT_TD_Pooled_Ptr(2);
        cnc_mapedit_td_set_grabbed_object(rm, 2);
        cm->Detach(CNC_MAPEDIT_TD_Pooled_Ptr(3)); cnc_mapedit_td_detach(rm, cnc_mapedit_td_pooled_ptr(3));
        CHECK(cm->GrabbedObject != NULL, "detach-other");
        cm->Detach(CNC_MAPEDIT_TD_Pooled_Ptr(2)); cnc_mapedit_td_detach(rm, cnc_mapedit_td_pooled_ptr(2));
        CHECK(cm->GrabbedObject == NULL, "detach-match");
        compare("detach", cm, rm);
        cnc_mapedit_td_destroy(rm);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}

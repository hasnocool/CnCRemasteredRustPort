// Differential test: TIBERIANDAWN/MAPEDDLG.CPP vs Rust (cnc_mapeddlg_td), over the
// shared closure in cpp/extracted/mapeddlg_td (mapeddlgtdstub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS -Icpp/extracted/mapeddlg_td -isystem cpp/win32shim cpp/harness/mapeddlg_td_diff.cpp cpp/extracted/mapeddlg_td/mapeddlg_td.cpp cpp/extracted/mapeddlg_td/mapeddlgtdstub.cpp rust/target/release/libcnc_mapeddlg_td.a -lpthread -ldl -lm -o /tmp/cnc_mapeddlg_td_diff
#define private public
#define protected public
#include "mapeddlgtdstub.h"
#undef protected
#undef private
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <new>
extern "C" {
void *cnc_mapeddlg_td_new(void);
void cnc_mapeddlg_td_destroy(void *);
int cnc_mapeddlg_td_new_scenario(void *);
int cnc_mapeddlg_td_load_scenario(void *);
int cnc_mapeddlg_td_save_scenario(void *);
int cnc_mapeddlg_td_pick_scenario(void *, char const *, int *, int *, int *, int *, int);
int cnc_mapeddlg_td_size_map(void *, int, int, int, int);
int cnc_mapeddlg_td_scenario_dialog(void *);
void cnc_mapeddlg_td_handle_triggers(void *);
int cnc_mapeddlg_td_select_trigger(void *);
int cnc_mapeddlg_td_edit_trigger(void *);
int cnc_mapeddlg_td_import_triggers(void *);
int cnc_mapeddlg_td_import_teams(void *);
void cnc_mapeddlg_td_set_field(void *, int, long long);
void cnc_mapeddlg_td_set_scen(void *, int, long long);
void cnc_mapeddlg_td_set_scenario_name(void *, char const *);
void cnc_mapeddlg_td_set_cur_trigger(void *, int);
void cnc_mapeddlg_td_set_cur_team(void *, int);
void cnc_mapeddlg_td_set_player_ptr(int);
long long cnc_mapeddlg_td_cur_trigger_idx(void *);
long long cnc_mapeddlg_td_cur_team_idx(void *);
void *cnc_mapeddlg_td_trigger_ptr(int);
void *cnc_mapeddlg_td_team_ptr(int);
void *cnc_mapeddlg_td_house_ptr(int);
void cnc_mapeddlg_td_snapshot(void *, long long *, int);
void cnc_mapeddlg_td_record_reset(void);
void cnc_mapeddlg_td_new_trigger_fails_set(int);
void cnc_mapeddlg_td_fill_in_set(int, int, int);
void cnc_mapeddlg_td_need_mask_set(int, int);
void cnc_mapeddlg_td_input_set(int, int);
void cnc_mapeddlg_td_input_clear(void);
void cnc_mapeddlg_td_mouse_set(int, int);
void cnc_mapeddlg_td_message_box_set(int);
void cnc_mapeddlg_td_read_ini_set(int);
void cnc_mapeddlg_td_list_index_set(int);
void cnc_mapeddlg_td_house_set(int, int, long long);
void cnc_mapeddlg_td_house_name_set(int, char const *);
void cnc_mapeddlg_td_trigger_set(int, int, long long);
void cnc_mapeddlg_td_trigger_name_set(int, char const *);
void cnc_mapeddlg_td_cell_set(int, int, long long);
void cnc_mapeddlg_td_object_set(int, int, long long);
void cnc_mapeddlg_td_terrain_set(int, int, long long);
void cnc_mapeddlg_td_template_set(int, int);
void cnc_mapeddlg_td_file_available_set(int);
void cnc_mapeddlg_td_fopen_set(int);
void cnc_mapeddlg_td_ini_set(char const *);
void cnc_mapeddlg_td_build_mplayer_id_set(int);
void cnc_mapeddlg_td_checked_mask_set(int);
void cnc_mapeddlg_td_surfaces_set(int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; printf("FAIL [%s] %s\n", msg, #cond); } } while (0)
static long long hash_cstr(const char *s) {
    if (!s) return 0;
    unsigned long long h = 5381;
    for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
    return (long long)h;
}
static long long trigger_idx_of(TriggerClass *t) {
    if (!t) return -1;
    for (int i = 0; i < 16; i++) if (CNC_MAPEDDLG_TD_Trigger_Ptr(i) == t) return i;
    return -2;
}
static long long team_idx_of(TeamTypeClass *t) {
    if (!t) return -1;
    for (int i = 0; i < 16; i++) if (CNC_MAPEDDLG_TD_Team_Ptr(i) == t) return i;
    return -2;
}
static long long object_idx_of(ObjectClass *o) {
    if (!o) return -1;
    for (int i = 0; i < 8; i++) if (CNC_MAPEDDLG_TD_Object_Ptr(i) == o) return i;
    return -2;
}
static void snap_cpp(MapEditClass *m, long long *out) {
    MapeddlgTdStubRecord *r = CNC_MAPEDDLG_TD_Record_Get();
    memset(out, 0, 235 * sizeof(long long));
    if (m) {
        out[0] = m->Changed;
        out[1] = m->CurTrigger == NULL ? 1 : 0;
        out[2] = trigger_idx_of(m->CurTrigger);
        out[3] = (int)m->LastHouse;
        out[4] = (long long)m->TacticalCoord;
        out[5] = team_idx_of(m->CurTeam);
        out[6] = m->Scenario;
        out[7] = (int)m->ScenPlayer;
        out[8] = (int)m->ScenDir;
        out[9] = (int)m->ScenVar;
        out[10] = hash_cstr(m->ScenarioName);
        out[11] = m->Waypoint[WAYPT_HOME];
        out[12] = m->Waypoint[WAYPT_REINF];
    }
    out[20] = (int)Theater;
    out[21] = BuildLevel;
    out[22] = MPlayerLocalID;
    out[23] = MPlayerCount;
    out[24] = ScenarioInit;
    out[25] = MapCellX; out[26] = MapCellY; out[27] = MapCellWidth; out[28] = MapCellHeight;
    out[29] = PlayerPtr == NULL ? 1 : 0;
    out[30] = PlayerPtr ? PlayerPtr->Idx : -1;
    out[31] = (PlayerPtr && PlayerPtr->IsHuman) ? 1 : 0;
    out[32] = (int)Base.House;
    {
        HouseClass *h0 = CNC_MAPEDDLG_TD_House_Ptr(0);
        out[33] = (long long)h0->Credits;
        out[34] = (int)h0->Edge;
        out[35] = h0->IsHuman ? 1 : 0;
        out[36] = h0->Class ? (int)h0->Class->House : -1;
        HouseClass *h1 = CNC_MAPEDDLG_TD_House_Ptr(1);
        out[37] = (long long)h1->Credits;
        out[38] = (int)h1->Edge;
        out[39] = h1->IsHuman ? 1 : 0;
    }
    out[40] = HouseTriggers[0].Count_;
    out[41] = HouseTriggers[1].Count_;
    out[42] = HouseTriggers[2].Count_;
    {
        TriggerClass *t0 = CNC_MAPEDDLG_TD_Trigger_Ptr(0);
        out[43] = (int)t0->Event;
        out[44] = (int)t0->Action;
        out[45] = (long long)t0->Data;
        out[46] = (int)t0->House;
        out[47] = team_idx_of(t0->Team);
        out[48] = (int)t0->IsPersistant;
        out[49] = hash_cstr(t0->IniName);
    }
    out[50] = CellTable[0].TType;
    out[51] = CellTable[0].TIcon;
    out[52] = CellTable[0].IsWaypoint;
    out[53] = CellTable[0].LandTypeVal;
    out[54] = object_idx_of(CellTable[0].Occupier);
    out[55] = CellTable[0].Terrain ? CellTable[0].Terrain->Idx : -1;
    out[100] = r->NewTriggerFails; out[101] = r->NewCalls; out[102] = r->DeleteCalls;
    out[103] = r->RemoveTriggerCalls; out[104] = r->FillInCalls; out[105] = r->LastFillInNameHash;
    out[106] = r->FillInHouse; out[107] = r->FillInEvent; out[108] = r->FillInAction;
    out[109] = r->NameFromEventCalls; out[110] = r->NameFromActionCalls; out[111] = r->EventFromNameCalls;
    out[112] = r->EventNeedDataMask; out[113] = r->EventNeedHouseMask; out[114] = r->EventNeedObjectMask;
    out[115] = r->ActionNeedTeamMask; out[116] = r->HouseTriggersAddCalls; out[117] = r->DynVecAddCalls;
    out[118] = r->DynVecClearCalls; out[119] = r->MessageBoxCalls; out[120] = r->MessageBoxResult;
    out[121] = hash_cstr(r->LastMessage);
    out[122] = r->HouseCtorCalls; out[123] = r->LastHouseCtorIdx;
    out[124] = r->HouseAsPointerCalls; out[125] = r->LastHouseArg;
    out[126] = r->ClearScenarioCalls; out[127] = r->InitClearCalls; out[128] = r->FillInDataCalls;
    out[129] = r->ReadIniCalls; out[130] = r->ReadIniResult; out[131] = r->LastReadIniHash;
    out[132] = r->WriteIniCalls; out[133] = r->LastWriteIniHash;
    out[134] = r->SetScenarioNameCalls; out[135] = r->LastSetScenNum; out[136] = r->LastSetScenPlayer;
    out[137] = r->LastSetScenDir; out[138] = r->LastSetScenVar;
    out[139] = r->InitTheaterCalls; out[140] = r->LastInitTheater; out[141] = r->TypeInitCalls;
    out[142] = r->TerrainDeleteCalls; out[143] = r->LastDeletedTerrainIdx; out[144] = r->TemplateAsRefCalls;
    out[145] = r->LockCalls; out[146] = r->UnlockCalls;
    out[147] = r->DrawRectCalls; out[148] = r->LastRectX1; out[149] = r->LastRectY1;
    out[150] = r->LastRectX2; out[151] = r->LastRectY2; out[152] = r->LastRectColor;
    out[153] = r->FillRectCalls; out[154] = r->LastFillX1; out[155] = r->LastFillY1;
    out[156] = r->LastFillX2; out[157] = r->LastFillY2; out[158] = r->LastFillColor;
    out[159] = r->PutPixelCalls; out[160] = r->LastPutPixelX; out[161] = r->LastPutPixelY; out[162] = r->LastPutPixelColor;
    out[163] = r->DrawLineCalls;
    out[164] = r->DialogBoxCalls; out[165] = r->LastBoxX; out[166] = r->LastBoxY; out[167] = r->LastBoxW; out[168] = r->LastBoxH;
    out[169] = r->DrawCaptionCalls; out[170] = r->LastCaptionText;
    out[171] = r->FancyCalls; out[172] = r->LastFancyTextHash; out[173] = r->LastFancyX;
    out[174] = r->LastFancyY; out[175] = r->LastFancyFore; out[176] = r->LastFancyBack; out[177] = r->LastFancyFlags;
    out[178] = r->SetLogicPageCalls; out[179] = r->HidClearCalls; out[180] = r->FlagRedrawCalls;
    out[181] = r->FlagCellCalls; out[182] = r->LastFlagCell; out[183] = r->RenderCalls;
    out[184] = r->CallBackCalls; out[185] = r->HideMouseCalls; out[186] = r->ShowMouseCalls;
    out[187] = r->InputCalls; out[188] = r->InputPos;
    out[189] = r->TextButtonCtorCalls; out[190] = r->EditCtorCalls; out[191] = r->ListCtorCalls;
    out[192] = r->CheckListCtorCalls; out[193] = r->AddTailCalls; out[194] = r->AddItemCalls;
    out[195] = r->LastAddItemHash; out[196] = r->RemoveItemCalls; out[197] = r->GetItemCalls;
    out[198] = r->CheckItemCalls; out[199] = r->IsCheckedCalls;
    out[200] = r->SetTabsCalls; out[201] = r->LastTabs[0]; out[202] = r->LastTabs[1]; out[203] = r->LastTabs[2]; out[204] = r->LastTabs[3];
    out[205] = r->ZapCalls; out[206] = r->DrawAllCalls; out[207] = r->FlagListRedrawCalls;
    out[208] = r->TurnOnCalls; out[209] = r->TurnOffCalls;
    out[210] = r->SetSelectedIndexCalls; out[211] = r->LastSelectedIndex; out[212] = r->ListIndexOverride;
    out[213] = r->SetTextCalls; out[214] = r->GetTextCalls;
    out[215] = r->SetHouseButtonsCalls; out[216] = r->LastHouseButtonsHouse; out[217] = r->LastHouseButtonsBase;
    out[218] = r->HandleTeamsCalls;
    out[219] = r->FileAvailableResult; out[220] = r->FileReadCalls; out[221] = r->FileCloseCalls;
    out[222] = r->LastFileNameHash; out[223] = r->IniGetStringCalls;
    out[224] = r->FopenCalls; out[225] = r->FopenResult; out[226] = r->FcloseCalls;
    out[227] = r->BuildMPlayerIDCalls; out[228] = r->LastBuildMPlayerArg; out[229] = r->BuildMPlayerIDResult;
    out[230] = r->SetPaletteCalls; out[231] = r->SetTacticalCalls; out[232] = r->LastTacticalCoord;
    out[233] = r->SurfacesSet;
    out[234] = r->CheckedMaskOverride;
}
static MapEditClass *make_cpp(void) {
    static unsigned char buf[sizeof(MapEditClass)];
    memset(buf, 0, sizeof(buf));
    return new (buf) MapEditClass;
}
static void compare(const char *tag, MapEditClass *cm, void *rm) {
    long long a[235], b[235];
    snap_cpp(cm, a);
    memset(b, 0, sizeof(b));
    cnc_mapeddlg_td_snapshot(rm, b, 235);
    char msg[200];
    for (int i = 0; i < 235; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_MAPEDDLG_TD_Record_Reset();
    cnc_mapeddlg_td_record_reset();
}
static void input_both(int idx, int key) { CNC_MAPEDDLG_TD_Input_Set(idx, key); cnc_mapeddlg_td_input_set(idx, key); }
static void both_house_set(int idx, int f, long long v) { CNC_MAPEDDLG_TD_House_Set(idx, f, v); cnc_mapeddlg_td_house_set(idx, f, v); }
static void both_trigger_set(int idx, int f, long long v) { CNC_MAPEDDLG_TD_Trigger_Set(idx, f, v); cnc_mapeddlg_td_trigger_set(idx, f, v); }
static void both_trigger_name_set(int idx, const char *n) { CNC_MAPEDDLG_TD_TriggerName_Set(idx, n); cnc_mapeddlg_td_trigger_name_set(idx, n); }
static void both_scen(MapEditClass *cm, void *rm, int f, long long v) {
    cnc_mapeddlg_td_set_scen(rm, f, v);
    switch (f) {
    case 0: cm->Scenario = (int)v; break;
    case 1: cm->ScenPlayer = (ScenarioPlayerType)(char)v; break;
    case 2: cm->ScenDir = (ScenarioDirType)(char)v; break;
    case 3: cm->ScenVar = (ScenarioVarType)(char)v; break;
    case 4: cm->Waypoint[WAYPT_HOME] = (int)v; break;
    case 5: cm->Waypoint[WAYPT_REINF] = (int)v; break;
    case 6: cm->TacticalCoord = (COORDINATE)v; break;
    default: break;
    }
}
#define KN_BUTTON 0x8000
#define KN_ESC 0x1B
#define KN_LMOUSE 0x0201
#define KN_RLSE_BIT 0x4000
#define PK_OK (106 | KN_BUTTON)
#define PK_CANCEL (107 | KN_BUTTON)
#define PK_VARC (111 | KN_BUTTON)
#define PK_VARL (113 | KN_BUTTON)
#define PK_EAST (104 | KN_BUTTON)
#define PK_NOD (101 | KN_BUTTON)
#define SZ_OK (100 | KN_BUTTON)
#define SZ_CANCEL (101 | KN_BUTTON)
#define SD_GDI_E (106 | KN_BUTTON)
#define SD_OK (113 | KN_BUTTON)
#define SD_CANCEL (114 | KN_BUTTON)
#define TG_LIST (100 | KN_BUTTON)
#define TG_EDIT (101 | KN_BUTTON)
#define TG_NEW (102 | KN_BUTTON)
#define TG_DELETE (103 | KN_BUTTON)
#define TG_OK (104 | KN_BUTTON)
#define ET_NOD (106 | KN_BUTTON)
#define ET_PERSIST (116 | KN_BUTTON)
#define ET_OK (118 | KN_BUTTON)
#define ET_CANCEL (119 | KN_BUTTON)
#define IM_OK (101 | KN_BUTTON)
#define IM_CANCEL (102 | KN_BUTTON)
int main(void) {
    // Pick_Scenario: immediate OK keeps incoming values (multi=1).
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        int sn1 = 5, sn2 = 5;
        ScenarioPlayerType pl1 = SCEN_PLAYER_GDI, pl2 = SCEN_PLAYER_GDI;
        ScenarioDirType dr1 = SCEN_DIR_WEST, dr2 = SCEN_DIR_WEST;
        ScenarioVarType vr1 = SCEN_VAR_A, vr2 = SCEN_VAR_A;
        input_both(0, PK_OK);
        int ra = cm->Pick_Scenario("New Scenario", &sn1, &pl1, &dr1, &vr1, 1);
        int rb = cnc_mapeddlg_td_pick_scenario(rm, "New Scenario", &sn2, (int *)&pl2, (int *)&dr2, (int *)&vr2, 1);
        CHECK(ra == 0 && rb == 0, "pick-ok-rc");
        CHECK(sn1 == 5 && sn2 == 5 && pl1 == SCEN_PLAYER_GDI && dr1 == SCEN_DIR_WEST && vr1 == SCEN_VAR_A, "pick-ok-vals");
        compare("pick-ok", cm, rm);
        cnc_mapeddlg_td_destroy(rm);
    }
    // Pick_Scenario: toggles var/dir/player (multi=0), then OK.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        int sn1 = 5, sn2 = 5;
        ScenarioPlayerType pl1 = SCEN_PLAYER_GDI, pl2 = SCEN_PLAYER_GDI;
        ScenarioDirType dr1 = SCEN_DIR_WEST, dr2 = SCEN_DIR_WEST;
        ScenarioVarType vr1 = SCEN_VAR_A, vr2 = SCEN_VAR_A;
        input_both(0, PK_VARL);
        input_both(1, PK_EAST);
        input_both(2, PK_NOD);
        input_both(3, PK_OK);
        int ra = cm->Pick_Scenario("Pick", &sn1, &pl1, &dr1, &vr1, 0);
        int rb = cnc_mapeddlg_td_pick_scenario(rm, "Pick", &sn2, (int *)&pl2, (int *)&dr2, (int *)&vr2, 0);
        CHECK(ra == 0 && rb == 0, "pick-tog-rc");
        CHECK(pl1 == SCEN_PLAYER_NOD && dr1 == SCEN_DIR_EAST && vr1 == SCEN_VAR_LOSE, "pick-tog-vals");
        CHECK(pl2 == SCEN_PLAYER_NOD && dr2 == SCEN_DIR_EAST && vr2 == SCEN_VAR_LOSE, "pick-tog-vals-rust");
        compare("pick-tog", cm, rm);
        cnc_mapeddlg_td_destroy(rm);
    }
    // Pick_Scenario: cancel returns -1.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        int sn1 = 5, sn2 = 5;
        ScenarioPlayerType pl1 = SCEN_PLAYER_GDI, pl2 = SCEN_PLAYER_GDI;
        ScenarioDirType dr1 = SCEN_DIR_WEST, dr2 = SCEN_DIR_WEST;
        ScenarioVarType vr1 = SCEN_VAR_A, vr2 = SCEN_VAR_A;
        input_both(0, PK_CANCEL);
        CHECK(cm->Pick_Scenario("Pick", &sn1, &pl1, &dr1, &vr1, 1) == -1, "pick-cancel-cpp");
        CHECK(cnc_mapeddlg_td_pick_scenario(rm, "Pick", &sn2, (int *)&pl2, (int *)&dr2, (int *)&vr2, 1) == -1, "pick-cancel-rust");
        compare("pick-cancel", cm, rm);
        cnc_mapeddlg_td_destroy(rm);
    }
    // New_Scenario: GDI player, houses created, centered 20x20 map.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        both_scen(cm, rm, 0, 5);
        both_scen(cm, rm, 1, 0);
        both_scen(cm, rm, 2, 1);
        both_scen(cm, rm, 3, 0);
        input_both(0, PK_OK);
        input_both(1, SZ_OK);
        int ra = cm->New_Scenario(); int rb = cnc_mapeddlg_td_new_scenario(rm);
        CHECK(ra == 0 && rb == 0, "newscen-rc");
        compare("newscen", cm, rm);
        CHECK(CNC_MAPEDDLG_TD_Record_Get()->HouseCtorCalls == 10, "newscen-houses");
        CHECK(MapCellX == 38 && MapCellY == 38 && MapCellWidth == 20 && MapCellHeight == 20, "newscen-mapcell");
        CHECK(cm->Waypoint[WAYPT_HOME] == 12336, "newscen-waypt");
        CHECK(cm->LastHouse == HOUSE_GOOD, "newscen-lasthouse");
        CHECK(Base.House == HOUSE_BAD, "newscen-base");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Load_Scenario multiplayer: MPlayerID scripted, INI read ok.
    {
        reset_both();
        CNC_MAPEDDLG_TD_BuildMPlayerID_Set(77); cnc_mapeddlg_td_build_mplayer_id_set(77);
        CNC_MAPEDDLG_TD_ReadIni_Set(1); cnc_mapeddlg_td_read_ini_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        both_scen(cm, rm, 0, 1);
        both_scen(cm, rm, 1, 4);
        both_scen(cm, rm, 2, 1);
        both_scen(cm, rm, 3, 0);
        input_both(0, PK_OK);
        int ra = cm->Load_Scenario(); int rb = cnc_mapeddlg_td_load_scenario(rm);
        CHECK(ra == 0 && rb == 0, "loadmp-rc");
        compare("loadmp", cm, rm);
        CHECK(MPlayerLocalID == 77 && MPlayerCount == 1, "loadmp-id");
        CHECK(cm->LastHouse == HOUSE_MULTI1, "loadmp-lasthouse");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Load_Scenario read failure: message box.
    {
        reset_both();
        CNC_MAPEDDLG_TD_ReadIni_Set(0); cnc_mapeddlg_td_read_ini_set(0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        both_scen(cm, rm, 1, 0);
        input_both(0, PK_OK);
        int ra = cm->Load_Scenario(); int rb = cnc_mapeddlg_td_load_scenario(rm);
        CHECK(ra == 0 && rb == 0, "loadfail-rc");
        compare("loadfail", cm, rm);
        CHECK(strcmp(CNC_MAPEDDLG_TD_Record_Get()->LastMessage, "Unable to read scenario!") == 0, "loadfail-text");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Save_Scenario: existing file + NO answer aborts.
    {
        reset_both();
        CNC_MAPEDDLG_TD_Fopen_Set(1); cnc_mapeddlg_td_fopen_set(1);
        CNC_MAPEDDLG_TD_MessageBox_Set(1); cnc_mapeddlg_td_message_box_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        both_scen(cm, rm, 0, 5);
        both_scen(cm, rm, 1, 0);
        both_scen(cm, rm, 2, 1);
        both_scen(cm, rm, 3, 0);
        input_both(0, PK_OK);
        int ra = cm->Save_Scenario(); int rb = cnc_mapeddlg_td_save_scenario(rm);
        CHECK(ra == -1 && rb == -1, "saveexists-rc");
        compare("saveexists", cm, rm);
        CHECK(CNC_MAPEDDLG_TD_Record_Get()->FcloseCalls == 1, "saveexists-fclose");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Save_Scenario: no existing file writes the INI.
    {
        reset_both();
        both_house_set(1, 0, 0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        both_scen(cm, rm, 0, 5);
        both_scen(cm, rm, 1, 0);
        both_scen(cm, rm, 2, 1);
        both_scen(cm, rm, 3, 0);
        input_both(0, PK_OK);
        int ra = cm->Save_Scenario(); int rb = cnc_mapeddlg_td_save_scenario(rm);
        CHECK(ra == 0 && rb == 0, "savenew-rc");
        compare("savenew", cm, rm);
        CHECK(strcmp(cm->ScenarioName, "SCG05AW.INI") == 0, "savenew-name");
        CHECK(CNC_MAPEDDLG_TD_Record_Get()->WriteIniCalls == 1, "savenew-write");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Size_Map: centered 20x20 OK clamps home waypoint.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        both_scen(cm, rm, 4, 0);
        input_both(0, SZ_OK);
        int ra = cm->Size_Map(-1, -1, 20, 20); int rb = cnc_mapeddlg_td_size_map(rm, -1, -1, 20, 20);
        CHECK(ra == 0 && rb == 0, "sizemap-rc");
        compare("sizemap", cm, rm);
        CHECK(MapCellX == 38 && MapCellY == 38 && MapCellWidth == 20, "sizemap-cell");
        CHECK(cm->Waypoint[WAYPT_HOME] == 9766, "sizemap-waypt");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Size_Map: cancel leaves globals untouched.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        input_both(0, SZ_CANCEL);
        int ra = cm->Size_Map(-1, -1, 20, 20); int rb = cnc_mapeddlg_td_size_map(rm, -1, -1, 20, 20);
        CHECK(ra == -1 && rb == -1, "sizemap-cancel");
        compare("sizemap-cancel", cm, rm);
        cnc_mapeddlg_td_destroy(rm);
    }
    // Size_Map: corner grab + release + OK.
    {
        reset_both();
        CNC_MAPEDDLG_TD_Mouse_Set(191, 109); cnc_mapeddlg_td_mouse_set(191, 109);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        input_both(0, KN_LMOUSE);
        input_both(1, 0);
        input_both(2, KN_LMOUSE | KN_RLSE_BIT);
        input_both(3, SZ_OK);
        int ra = cm->Size_Map(-1, -1, 20, 20); int rb = cnc_mapeddlg_td_size_map(rm, -1, -1, 20, 20);
        CHECK(ra == 0 && rb == 0, "sizemap-drag-rc");
        compare("sizemap-drag", cm, rm);
        cnc_mapeddlg_td_destroy(rm);
    }
    // Scenario_Dialog: edge toggle + OK writes credits/edges back.
    {
        reset_both();
        both_house_set(1, 2, 5000); both_house_set(1, 3, 0);
        both_house_set(2, 2, 3000); both_house_set(2, 3, 1);
        both_house_set(3, 2, 1000); both_house_set(3, 3, 0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        both_scen(cm, rm, 1, 0);
        input_both(0, SD_GDI_E);
        input_both(1, SD_OK);
        int ra = cm->Scenario_Dialog(); int rb = cnc_mapeddlg_td_scenario_dialog(rm);
        CHECK(ra == 0 && rb == 0, "scendlg-rc");
        compare("scendlg", cm, rm);
        CHECK(CNC_MAPEDDLG_TD_House_Ptr(1)->Edge == SOURCE_EAST, "scendlg-edge");
        CHECK(CNC_MAPEDDLG_TD_House_Ptr(1)->Credits == 5000, "scendlg-credits");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Scenario_Dialog: cancel returns -1 without write-back.
    {
        reset_both();
        both_house_set(1, 2, 5000); both_house_set(1, 3, 0);
        both_house_set(2, 2, 3000); both_house_set(3, 2, 1000);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        both_scen(cm, rm, 1, 0);
        input_both(0, SD_CANCEL);
        int ra = cm->Scenario_Dialog(); int rb = cnc_mapeddlg_td_scenario_dialog(rm);
        CHECK(ra == -1 && rb == -1, "scendlg-cancel");
        compare("scendlg-cancel", cm, rm);
        cnc_mapeddlg_td_destroy(rm);
    }
    // Scenario_Dialog: theater change clears incompatible cells/terrain.
    {
        reset_both();
        both_house_set(1, 2, 5000); both_house_set(2, 2, 3000); both_house_set(3, 2, 1000);
        CNC_MAPEDDLG_TD_Cell_Set(0, 0, 6); cnc_mapeddlg_td_cell_set(0, 0, 6);
        CNC_MAPEDDLG_TD_Cell_Set(0, 1, 7); cnc_mapeddlg_td_cell_set(0, 1, 7);
        CNC_MAPEDDLG_TD_Cell_Set(0, 5, 0); cnc_mapeddlg_td_cell_set(0, 5, 0);
        CNC_MAPEDDLG_TD_Template_Set(6, 1); cnc_mapeddlg_td_template_set(6, 1);
        CNC_MAPEDDLG_TD_Terrain_Set(0, 0, 0); cnc_mapeddlg_td_terrain_set(0, 0, 0);
        CNC_MAPEDDLG_TD_Terrain_Set(0, 1, 1); cnc_mapeddlg_td_terrain_set(0, 1, 1);
        CNC_MAPEDDLG_TD_ListIndex_Set(2); cnc_mapeddlg_td_list_index_set(2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        both_scen(cm, rm, 1, 0);
        input_both(0, SD_OK);
        int ra = cm->Scenario_Dialog(); int rb = cnc_mapeddlg_td_scenario_dialog(rm);
        CHECK(ra == 0 && rb == 0, "scendlg-theater-rc");
        compare("scendlg-theater", cm, rm);
        CHECK(CellTable[0].TType == TEMPLATE_NONE && CellTable[0].TIcon == 0, "scendlg-cell-cleared");
        CHECK(CNC_MAPEDDLG_TD_Record_Get()->TerrainDeleteCalls == 1, "scendlg-terrain-del");
        CHECK(CNC_MAPEDDLG_TD_Record_Get()->LastInitTheater == THEATER_DESERT, "scendlg-init-theater");
        cnc_mapeddlg_td_destroy(rm);
    }

    // Select_Trigger: OK keeps preset; list click moves to index 1.
    {
        reset_both();
        both_trigger_name_set(0, "Bravo");
        both_trigger_name_set(1, "Alpha");
        both_trigger_set(0, 0, 1); both_trigger_set(0, 1, 1); both_trigger_set(0, 3, 0); both_trigger_set(0, 4, -1);
        both_trigger_set(1, 0, 2); both_trigger_set(1, 1, 0); both_trigger_set(1, 3, -1); both_trigger_set(1, 4, -1);
        CNC_MAPEDDLG_TD_NeedMask_Set(1, 2); cnc_mapeddlg_td_need_mask_set(1, 2);
        CNC_MAPEDDLG_TD_NeedMask_Set(3, 2); cnc_mapeddlg_td_need_mask_set(3, 2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        cm->CurTrigger = CNC_MAPEDDLG_TD_Trigger_Ptr(0);
        cnc_mapeddlg_td_set_cur_trigger(rm, 0);
        input_both(0, TG_OK);
        int ra = cm->Select_Trigger(); int rb = cnc_mapeddlg_td_select_trigger(rm);
        CHECK(ra == 0 && rb == 0, "seltrig-rc");
        compare("seltrig", cm, rm);
        CHECK(cm->CurTrigger && trigger_idx_of(cm->CurTrigger) == 0, "seltrig-cur");
        cnc_mapeddlg_td_destroy(rm);
    }
    {
        reset_both();
        both_trigger_name_set(0, "Bravo");
        both_trigger_name_set(1, "Alpha");
        both_trigger_set(0, 0, 1); both_trigger_set(0, 1, 1); both_trigger_set(0, 3, 0); both_trigger_set(0, 4, -1);
        both_trigger_set(1, 0, 2); both_trigger_set(1, 1, 0); both_trigger_set(1, 3, -1); both_trigger_set(1, 4, -1);
        CNC_MAPEDDLG_TD_NeedMask_Set(1, 2); cnc_mapeddlg_td_need_mask_set(1, 2);
        CNC_MAPEDDLG_TD_NeedMask_Set(3, 2); cnc_mapeddlg_td_need_mask_set(3, 2);
        CNC_MAPEDDLG_TD_ListIndex_Set(1); cnc_mapeddlg_td_list_index_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        cm->CurTrigger = CNC_MAPEDDLG_TD_Trigger_Ptr(0);
        cnc_mapeddlg_td_set_cur_trigger(rm, 0);
        input_both(0, TG_LIST);
        input_both(1, TG_OK);
        int ra = cm->Select_Trigger(); int rb = cnc_mapeddlg_td_select_trigger(rm);
        CHECK(ra == 0 && rb == 0, "seltrig-list-rc");
        compare("seltrig-list", cm, rm);
        CHECK(cm->CurTrigger && trigger_idx_of(cm->CurTrigger) == 1, "seltrig-list-cur");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Edit_Trigger direct: house/persist toggles saved on OK; cancel discards.
    {
        reset_both();
        both_trigger_name_set(0, "AB12");
        both_trigger_set(0, 0, 1); both_trigger_set(0, 1, 1); both_trigger_set(0, 2, 500);
        both_trigger_set(0, 3, 0); both_trigger_set(0, 4, -1); both_trigger_set(0, 5, 0);
        CNC_MAPEDDLG_TD_NeedMask_Set(0, 2); cnc_mapeddlg_td_need_mask_set(0, 2);
        CNC_MAPEDDLG_TD_NeedMask_Set(1, 2); cnc_mapeddlg_td_need_mask_set(1, 2);
        CNC_MAPEDDLG_TD_NeedMask_Set(3, 2); cnc_mapeddlg_td_need_mask_set(3, 2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        cm->CurTrigger = CNC_MAPEDDLG_TD_Trigger_Ptr(0);
        cnc_mapeddlg_td_set_cur_trigger(rm, 0);
        input_both(0, ET_NOD);
        input_both(1, ET_PERSIST);
        input_both(2, ET_OK);
        int ra = cm->Edit_Trigger(); int rb = cnc_mapeddlg_td_edit_trigger(rm);
        CHECK(ra == 0 && rb == 0, "edittrig-rc");
        compare("edittrig", cm, rm);
        CHECK(CNC_MAPEDDLG_TD_Trigger_Ptr(0)->House == HOUSE_BAD, "edittrig-house");
        CHECK(CNC_MAPEDDLG_TD_Trigger_Ptr(0)->IsPersistant == TriggerClass::PERSISTANT, "edittrig-persist");
        CHECK(CNC_MAPEDDLG_TD_Trigger_Ptr(0)->Data == 500, "edittrig-data");
        cnc_mapeddlg_td_destroy(rm);
    }
    {
        reset_both();
        both_trigger_name_set(0, "AB12");
        both_trigger_set(0, 0, 1); both_trigger_set(0, 1, 1); both_trigger_set(0, 2, 500);
        both_trigger_set(0, 3, 0); both_trigger_set(0, 4, -1); both_trigger_set(0, 5, 0);
        CNC_MAPEDDLG_TD_NeedMask_Set(0, 2); cnc_mapeddlg_td_need_mask_set(0, 2);
        CNC_MAPEDDLG_TD_NeedMask_Set(1, 2); cnc_mapeddlg_td_need_mask_set(1, 2);
        CNC_MAPEDDLG_TD_NeedMask_Set(3, 2); cnc_mapeddlg_td_need_mask_set(3, 2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        cm->CurTrigger = CNC_MAPEDDLG_TD_Trigger_Ptr(0);
        cnc_mapeddlg_td_set_cur_trigger(rm, 0);
        input_both(0, ET_NOD);
        input_both(1, ET_CANCEL);
        int ra = cm->Edit_Trigger(); int rb = cnc_mapeddlg_td_edit_trigger(rm);
        CHECK(ra == -1 && rb == -1, "edittrig-cancel");
        compare("edittrig-cancel", cm, rm);
        CHECK(CNC_MAPEDDLG_TD_Trigger_Ptr(0)->House == HOUSE_GOOD, "edittrig-cancel-house");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Handle_Triggers: edit existing sets Changed.
    {
        reset_both();
        both_trigger_name_set(0, "AB12");
        both_trigger_set(0, 0, 1); both_trigger_set(0, 1, 1); both_trigger_set(0, 2, 500);
        both_trigger_set(0, 3, 0); both_trigger_set(0, 4, -1); both_trigger_set(0, 5, 0);
        both_trigger_name_set(1, "Alpha");
        both_trigger_set(1, 0, 2); both_trigger_set(1, 1, 0); both_trigger_set(1, 3, -1); both_trigger_set(1, 4, -1);
        CNC_MAPEDDLG_TD_NeedMask_Set(0, 2); cnc_mapeddlg_td_need_mask_set(0, 2);
        CNC_MAPEDDLG_TD_NeedMask_Set(1, 2); cnc_mapeddlg_td_need_mask_set(1, 2);
        CNC_MAPEDDLG_TD_NeedMask_Set(3, 2); cnc_mapeddlg_td_need_mask_set(3, 2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        cm->CurTrigger = CNC_MAPEDDLG_TD_Trigger_Ptr(0);
        cnc_mapeddlg_td_set_cur_trigger(rm, 0);
        input_both(0, TG_EDIT);
        input_both(1, ET_OK);
        input_both(2, TG_OK);
        cm->Handle_Triggers(); cnc_mapeddlg_td_handle_triggers(rm);
        compare("trig-edit", cm, rm);
        CHECK(cm->Changed == 1, "trig-edit-changed");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Handle_Triggers: new trigger, edit cancelled -> deleted.
    {
        reset_both();
        both_trigger_name_set(0, "Bravo");
        both_trigger_name_set(1, "Alpha");
        both_trigger_set(0, 0, 1); both_trigger_set(1, 0, 2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        input_both(0, TG_NEW);
        input_both(1, ET_CANCEL);
        input_both(2, TG_OK);
        cm->Handle_Triggers(); cnc_mapeddlg_td_handle_triggers(rm);
        compare("trig-newcancel", cm, rm);
        CHECK(CNC_MAPEDDLG_TD_Record_Get()->DeleteCalls == 1, "trig-newcancel-del");
        CHECK(cm->CurTrigger && trigger_idx_of(cm->CurTrigger) == 0, "trig-newcancel-cur");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Handle_Triggers: delete removes the current trigger.
    {
        reset_both();
        both_trigger_name_set(0, "Bravo");
        both_trigger_name_set(1, "Alpha");
        both_trigger_set(0, 0, 1); both_trigger_set(1, 0, 2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        cm->CurTrigger = CNC_MAPEDDLG_TD_Trigger_Ptr(0);
        cnc_mapeddlg_td_set_cur_trigger(rm, 0);
        input_both(0, TG_DELETE);
        input_both(1, TG_OK);
        cm->Handle_Triggers(); cnc_mapeddlg_td_handle_triggers(rm);
        compare("trig-delete", cm, rm);
        CHECK(CNC_MAPEDDLG_TD_Record_Get()->RemoveTriggerCalls == 1, "trig-delete-remove");
        CHECK(cm->Changed == 1, "trig-delete-changed");
        CHECK(cm->CurTrigger && trigger_idx_of(cm->CurTrigger) == 1, "trig-delete-cur");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Import_Triggers: checked item creates a trigger for its house.
    {
        reset_both();
        CNC_MAPEDDLG_TD_Ini_Set("[Triggers]\nT1=Credits,Action1,x,GDI,100\nT2=Time,Action2,x,zzz,0\n");
        cnc_mapeddlg_td_ini_set("[Triggers]\nT1=Credits,Action1,x,GDI,100\nT2=Time,Action2,x,zzz,0\n");
        CNC_MAPEDDLG_TD_HouseName_Set(1, "GDI"); cnc_mapeddlg_td_house_name_set(1, "GDI");
        CNC_MAPEDDLG_TD_NeedMask_Set(1, 2); cnc_mapeddlg_td_need_mask_set(1, 2);
        CNC_MAPEDDLG_TD_FillIn_Set(0, 1, 1); cnc_mapeddlg_td_fill_in_set(0, 1, 1);
        CNC_MAPEDDLG_TD_CheckedMask_Set(1); cnc_mapeddlg_td_checked_mask_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        input_both(0, IM_OK);
        int ra = cm->Import_Triggers(); int rb = cnc_mapeddlg_td_import_triggers(rm);
        CHECK(ra == 0 && rb == 0, "imptrig-rc");
        compare("imptrig", cm, rm);
        CHECK(CNC_MAPEDDLG_TD_Record_Get()->FillInCalls == 1, "imptrig-fill");
        CHECK(HouseTriggers[0].Count_ == 1, "imptrig-house");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Import_Triggers: cancel imports nothing.
    {
        reset_both();
        CNC_MAPEDDLG_TD_Ini_Set("[Triggers]\nT1=Credits,Action1,x,GDI,100\n");
        cnc_mapeddlg_td_ini_set("[Triggers]\nT1=Credits,Action1,x,GDI,100\n");
        CNC_MAPEDDLG_TD_HouseName_Set(1, "GDI"); cnc_mapeddlg_td_house_name_set(1, "GDI");
        CNC_MAPEDDLG_TD_CheckedMask_Set(1); cnc_mapeddlg_td_checked_mask_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        input_both(0, IM_CANCEL);
        int ra = cm->Import_Triggers(); int rb = cnc_mapeddlg_td_import_triggers(rm);
        CHECK(ra == -1 && rb == -1, "imptrig-cancel");
        compare("imptrig-cancel", cm, rm);
        CHECK(CNC_MAPEDDLG_TD_Record_Get()->FillInCalls == 0, "imptrig-cancel-nofill");
        cnc_mapeddlg_td_destroy(rm);
    }
    // Import_Triggers: missing MASTER.INI returns -1 immediately.
    {
        reset_both();
        CNC_MAPEDDLG_TD_FileAvailable_Set(0); cnc_mapeddlg_td_file_available_set(0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        int ra = cm->Import_Triggers(); int rb = cnc_mapeddlg_td_import_triggers(rm);
        CHECK(ra == -1 && rb == -1, "imptrig-nofile");
        compare("imptrig-nofile", cm, rm);
        cnc_mapeddlg_td_destroy(rm);
    }
    // Import_Teams: checked item fills in a team.
    {
        reset_both();
        CNC_MAPEDDLG_TD_Ini_Set("[TeamTypes]\nTM1=GDI,0,0,0,0,0,0,0,0,0,2,E1,E2\n");
        cnc_mapeddlg_td_ini_set("[TeamTypes]\nTM1=GDI,0,0,0,0,0,0,0,0,0,2,E1,E2\n");
        CNC_MAPEDDLG_TD_HouseName_Set(1, "GDI"); cnc_mapeddlg_td_house_name_set(1, "GDI");
        CNC_MAPEDDLG_TD_CheckedMask_Set(1); cnc_mapeddlg_td_checked_mask_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_td_new();
        input_both(0, IM_OK);
        int ra = cm->Import_Teams(); int rb = cnc_mapeddlg_td_import_teams(rm);
        CHECK(ra == 0 && rb == 0, "impteam-rc");
        compare("impteam", cm, rm);
        CHECK(CNC_MAPEDDLG_TD_Record_Get()->FillInCalls == 1, "impteam-fill");
        CHECK(CNC_MAPEDDLG_TD_Record_Get()->LastFillInNameHash == hash_cstr("TM1"), "impteam-name");
        cnc_mapeddlg_td_destroy(rm);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}

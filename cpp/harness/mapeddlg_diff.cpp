// Differential test: REDALERT/MAPEDDLG.CPP vs Rust (cnc_mapeddlg), over the
// shared closure in cpp/extracted/mapeddlg (mapeddlgstub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mapeddlg -isystem cpp/win32shim cpp/harness/mapeddlg_diff.cpp cpp/extracted/mapeddlg/mapeddlg.cpp cpp/extracted/mapeddlg/mapeddlgstub.cpp rust/target/release/libcnc_mapeddlg.a -lpthread -ldl -lm -o /tmp/cnc_mapeddlg_diff
#define private public
#define protected public
#include "mapeddlgstub.h"
#undef protected
#undef private
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <new>
extern "C" {
void *cnc_mapeddlg_new(void);
void cnc_mapeddlg_destroy(void *);
int cnc_mapeddlg_new_scenario(void *);
int cnc_mapeddlg_load_scenario(void *);
int cnc_mapeddlg_save_scenario(void *);
int cnc_mapeddlg_pick_scenario(void *, char const *, int *, int *, int *, int *);
int cnc_mapeddlg_size_map(void *, int, int, int, int);
int cnc_mapeddlg_scenario_dialog(void *);
void cnc_mapeddlg_handle_triggers(void *);
int cnc_mapeddlg_select_trigger(void *);
void cnc_mapeddlg_set_field(void *, int, long long);
void cnc_mapeddlg_set_cur_trigger(void *, int);
void cnc_mapeddlg_set_player_ptr(int);
long long cnc_mapeddlg_cur_trigger_idx(void *);
void *cnc_mapeddlg_trigger_ptr(int);
void *cnc_mapeddlg_house_ptr(int);
void cnc_mapeddlg_snapshot(void *, long long *, int);
void cnc_mapeddlg_record_reset(void);
void cnc_mapeddlg_new_trigger_fails_set(int);
void cnc_mapeddlg_edit_trigger_set(int);
void cnc_mapeddlg_attaches_set(int);
void cnc_mapeddlg_input_set(int, int);
void cnc_mapeddlg_input_clear(void);
void cnc_mapeddlg_mouse_set(int, int);
void cnc_mapeddlg_logic_lock_set(int);
void cnc_mapeddlg_read_scenario_set(int);
void cnc_mapeddlg_list_index_set(int);
void cnc_mapeddlg_scen_set(int, long long);
void cnc_mapeddlg_scen_name_set(char const *);
void cnc_mapeddlg_scen_description_set(char const *);
void cnc_mapeddlg_house_set(int, int, long long);
void cnc_mapeddlg_house_control_set(int, int, long long);
void cnc_mapeddlg_house_name_set(int, char const *);
void cnc_mapeddlg_trigger_set(int, int, long long);
void cnc_mapeddlg_trigger_name_set(int, char const *);
void cnc_mapeddlg_theater_name_set(int, char const *);
void cnc_mapeddlg_cell_set(int, int, long long);
void cnc_mapeddlg_object_set(int, int, long long);
void cnc_mapeddlg_terrain_set(int, int, long long);
void cnc_mapeddlg_template_set(int, int);
void cnc_mapeddlg_session_set(int, long long);
void cnc_mapeddlg_session_handle_set(char const *);
void cnc_mapeddlg_rule_set(int);
void cnc_mapeddlg_last_theater_set(int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; printf("FAIL [%s] %s\n", msg, #cond); } } while (0)
static long long hash_cstr(const char *s) {
    if (!s) return 0;
    unsigned long long h = 5381;
    for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
    return (long long)h;
}
static long long trigger_idx_of(TriggerTypeClass *t) {
    if (!t) return -1;
    for (int i = 0; i < 16; i++) if (CNC_MAPEDDLG_Trigger_Ptr(i) == t) return i;
    return -2;
}
static long long object_idx_of(ObjectClass *o) {
    if (!o) return -1;
    for (int i = 0; i < 8; i++) if (CNC_MAPEDDLG_Object_Ptr(i) == o) return i;
    return -2;
}
static void snap_cpp(MapEditClass *m, long long *out) {
    MapeddlgStubRecord *r = CNC_MAPEDDLG_Record_Get();
    memset(out, 0, 221 * sizeof(long long));
    if (m) {
        out[0] = m->Changed;
        out[1] = m->CurTrigger == NULL ? 1 : 0;
        out[2] = trigger_idx_of(m->CurTrigger);
        out[3] = (int)m->LastHouse;
        out[4] = (long long)m->TacticalCoord;
    }
    out[10] = Scen.Scenario;
    out[11] = (int)Scen.Theater;
    out[12] = (int)Scen.IntroMovie;
    out[13] = (int)Scen.BriefMovie;
    out[14] = (int)Scen.ActionMovie;
    out[15] = (int)Scen.WinMovie;
    out[16] = (int)Scen.LoseMovie;
    out[17] = (int)Scen.TransitTheme;
    out[18] = Scen.IsToInherit ? 1 : 0;
    out[19] = Scen.IsToCarryOver ? 1 : 0;
    out[20] = Scen.IsTanyaEvac ? 1 : 0;
    out[21] = Scen.IsEndOfGame ? 1 : 0;
    out[22] = Scen.IsInheritTimer ? 1 : 0;
    out[23] = Scen.IsNoSpyPlane ? 1 : 0;
    out[24] = Scen.IsSkipScore ? 1 : 0;
    out[25] = Scen.IsNoMapSel ? 1 : 0;
    out[26] = Scen.IsOneTimeOnly ? 1 : 0;
    out[27] = Scen.IsTruckCrate ? 1 : 0;
    out[28] = Scen.IsMoneyTiberium ? 1 : 0;
    out[29] = Scen.Waypoint[WAYPT_HOME];
    out[30] = Scen.Waypoint[WAYPT_REINF];
    out[31] = hash_cstr(Scen.Description);
    out[32] = hash_cstr(Scen.ScenarioName);
    out[33] = PlayerPtr == NULL ? 1 : 0;
    out[34] = PlayerPtr ? PlayerPtr->Idx : -1;
    if (PlayerPtr) { out[35] = PlayerPtr->IsHuman ? 1 : 0; out[36] = PlayerPtr->IsPlayerControl ? 1 : 0; }
    out[37] = (int)Base.House;
    out[38] = (int)LastTheater;
    out[39] = ScenarioInit;
    out[40] = MapCellX; out[41] = MapCellY; out[42] = MapCellWidth; out[43] = MapCellHeight;
    {
        HouseClass *h0 = CNC_MAPEDDLG_House_Ptr(0);
        out[44] = h0->Control.InitialCredits; out[45] = h0->Control.TechLevel; out[46] = h0->Control.Edge;
        out[47] = h0->Control.MaxUnit; out[48] = h0->Control.MaxInfantry; out[49] = h0->Control.IQ;
        out[50] = (long long)h0->Control.Allies; out[51] = h0->IsHuman ? 1 : 0;
        out[52] = h0->IsPlayerControl ? 1 : 0;
        out[53] = h0->Class ? (int)h0->Class->House : -1;
        HouseClass *h1 = CNC_MAPEDDLG_House_Ptr(1);
        out[54] = h1->Control.InitialCredits; out[55] = h1->Control.TechLevel; out[56] = h1->Control.Edge;
        out[57] = h1->Control.MaxUnit; out[58] = h1->Control.IQ; out[59] = (long long)h1->Control.Allies;
    }
    out[60] = Session.NumPlayers;
    out[61] = Session.Players.Count_;
    out[62] = (int)Session.House;
    out[63] = Session.ColorIdx;
    out[64] = hash_cstr(Session.Handle);
    if (Session.Players.Count_ > 0 && Session.Players.Items[0]) {
        out[65] = hash_cstr(Session.Players.Items[0]->Name);
        out[66] = (int)Session.Players.Items[0]->Player.House;
        out[67] = Session.Players.Items[0]->Player.Color;
    }
    out[68] = CellTable[0].TType;
    out[69] = CellTable[0].TIcon;
    out[70] = CellTable[0].IsWaypoint;
    out[71] = CellTable[0].LandTypeVal;
    out[72] = object_idx_of(CellTable[0].Occupier);
    out[73] = CellTable[0].Terrain ? CellTable[0].Terrain->Idx : -1;
    out[74] = Rule.MaxIQ;
    out[100] = r->NewTriggerFails; out[101] = r->NewCalls; out[102] = r->DeleteCalls;
    out[103] = r->EditTriggerCalls; out[104] = r->LastEditTriggerIdx; out[105] = r->EditTriggerResult;
    out[106] = r->AttachesResult; out[107] = r->DetachAllCalls; out[108] = r->LastDetachTarget;
    out[109] = r->MessageBoxCalls; out[110] = hash_cstr(r->LastMessage);
    out[111] = r->HouseCtorCalls; out[112] = r->LastHouseCtorIdx;
    out[113] = r->HouseAsPointerCalls; out[114] = r->LastHouseArg;
    out[115] = r->ClearScenarioCalls; out[116] = r->FillInDataCalls;
    out[117] = r->ReadScenarioINICalls; out[118] = r->ReadScenarioResult; out[119] = r->LastReadScenarioHash;
    out[120] = r->WriteScenarioINICalls; out[121] = r->LastWriteScenarioHash;
    out[122] = r->ClearVectorCalls; out[123] = r->GamePaletteSetCalls;
    out[124] = r->SetScenarioNameCalls; out[125] = r->LastSetScenNum; out[126] = r->LastSetScenPlayer;
    out[127] = r->LastSetScenDir; out[128] = r->LastSetScenVar; out[129] = r->DisectCalls;
    out[130] = r->InitTheaterCalls; out[131] = r->LastInitTheater; out[132] = r->ResetTheaterShapesCalls;
    out[133] = r->TypeInitCalls; out[134] = r->TerrainDeleteCalls; out[135] = r->LastDeletedTerrainIdx;
    out[136] = r->TemplateAsRefCalls;
    out[137] = r->LockCalls; out[138] = r->LogicLockResult; out[139] = r->UnlockCalls;
    out[140] = r->DrawRectCalls; out[141] = r->LastRectX1; out[142] = r->LastRectY1;
    out[143] = r->LastRectX2; out[144] = r->LastRectY2; out[145] = r->LastRectColor;
    out[146] = r->FillRectCalls; out[147] = r->LastFillX1; out[148] = r->LastFillY1;
    out[149] = r->LastFillX2; out[150] = r->LastFillY2; out[151] = r->LastFillColor;
    out[152] = r->PutPixelCalls; out[153] = r->LastPutPixelX; out[154] = r->LastPutPixelY; out[155] = r->LastPutPixelColor;
    out[156] = r->DrawLineCalls;
    out[157] = r->DialogBoxCalls; out[158] = r->LastBoxX; out[159] = r->LastBoxY; out[160] = r->LastBoxW; out[161] = r->LastBoxH;
    out[162] = r->DrawCaptionCalls; out[163] = r->LastCaptionHash;
    out[164] = r->FancyCalls; out[165] = r->LastFancyTextHash; out[166] = r->LastFancyX;
    out[167] = r->LastFancyY; out[168] = r->LastFancyBack; out[169] = r->LastFancyFlags; out[170] = r->LastFancyQuant;
    out[171] = r->PlainTextCalls; out[172] = r->LastPlainTextHash; out[173] = r->LastPlainX;
    out[174] = r->LastPlainY; out[175] = r->LastPlainFore;
    out[176] = r->SetLogicPageCalls; out[177] = r->HidClearCalls; out[178] = r->FlagRedrawCalls;
    out[179] = r->FlagCellCalls; out[180] = r->LastFlagCell; out[181] = r->RenderCalls;
    out[182] = r->CallBackCalls; out[183] = r->HideMouseCalls; out[184] = r->ShowMouseCalls;
    out[185] = r->InputCalls; out[186] = r->InputPos;
    out[187] = r->TextButtonCtorCalls; out[188] = r->EditCtorCalls; out[189] = r->ListCtorCalls;
    out[190] = r->DropListCtorCalls; out[191] = r->CheckBoxCtorCalls; out[192] = r->CheckListCtorCalls;
    out[193] = r->SliderCtorCalls; out[194] = r->StaticButtonCtorCalls; out[195] = r->TListCtorCalls;
    out[196] = r->AddTailCalls; out[197] = r->AddItemCalls; out[198] = r->LastAddItemHash;
    out[199] = r->CheckItemCalls; out[200] = r->IsCheckedCalls;
    out[201] = r->SliderSetValueCalls; out[202] = r->LastSliderValue;
    out[203] = r->SliderSetMaximumCalls; out[204] = r->LastSliderMaximum;
    out[205] = r->CollapseCalls; out[206] = r->MFCDCalls; out[207] = r->LastMFCDHash;
    out[208] = r->SetTextCalls; out[209] = r->GetTextCalls; out[210] = r->DrawMeCalls;
    out[211] = r->DrawAllCalls; out[212] = r->FlagListRedrawCalls;
    out[213] = r->TurnOnCalls; out[214] = r->TurnOffCalls;
    out[215] = r->SetSelectedIndexCalls; out[216] = r->LastSelectedIndex; out[217] = r->ListIndexOverride;
    out[218] = r->SortCalls; out[219] = r->SetTacticalCalls; out[220] = r->LastTacticalCoord;
}
static MapEditClass *make_cpp(void) {
    static unsigned char buf[sizeof(MapEditClass)];
    memset(buf, 0, sizeof(buf));
    return new (buf) MapEditClass;
}
static void compare(const char *tag, MapEditClass *cm, void *rm) {
    long long a[221], b[221];
    snap_cpp(cm, a);
    memset(b, 0, sizeof(b));
    cnc_mapeddlg_snapshot(rm, b, 221);
    char msg[200];
    for (int i = 0; i < 221; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_MAPEDDLG_Record_Reset();
    cnc_mapeddlg_record_reset();
}
static void input_both(int idx, int key) { CNC_MAPEDDLG_Input_Set(idx, key); cnc_mapeddlg_input_set(idx, key); }
static void both_house_set(int idx, int f, long long v) { CNC_MAPEDDLG_House_Set(idx, f, v); cnc_mapeddlg_house_set(idx, f, v); }
static void both_house_control_set(int idx, int f, long long v) { CNC_MAPEDDLG_HouseControl_Set(idx, f, v); cnc_mapeddlg_house_control_set(idx, f, v); }
static void both_trigger_name_set(int idx, const char *n) { CNC_MAPEDDLG_TriggerName_Set(idx, n); cnc_mapeddlg_trigger_name_set(idx, n); }
#define KN_BUTTON 0x8000
#define KN_ESC 0x1B
#define KN_RETURN 0x0D
#define KN_LMOUSE 0x0201
#define KN_RLSE_BIT 0x4000
#define PK_GDI (100 | KN_BUTTON)
#define PK_NOD (101 | KN_BUTTON)
#define PK_NEUTRAL (102 | KN_BUTTON)
#define PK_MPLAYER (103 | KN_BUTTON)
#define PK_EAST (104 | KN_BUTTON)
#define PK_WEST (105 | KN_BUTTON)
#define PK_OK (106 | KN_BUTTON)
#define PK_CANCEL (107 | KN_BUTTON)
#define PK_VARA (109 | KN_BUTTON)
#define PK_VARC (111 | KN_BUTTON)
#define SZ_OK (100 | KN_BUTTON)
#define SZ_CANCEL (101 | KN_BUTTON)
#define SD_OK (128 | KN_BUTTON)
#define SD_CANCEL (129 | KN_BUTTON)
#define TG_LIST (100 | KN_BUTTON)
#define TG_EDIT (101 | KN_BUTTON)
#define TG_NEW (102 | KN_BUTTON)
#define TG_DELETE (103 | KN_BUTTON)
#define TG_OK (104 | KN_BUTTON)
int main(void) {
    // Pick_Scenario: immediate OK keeps the incoming values.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        int sn1 = 5, sn2 = 5;
        ScenarioPlayerType pl1 = SCEN_PLAYER_USSR, pl2 = SCEN_PLAYER_USSR;
        ScenarioDirType dr1 = SCEN_DIR_WEST, dr2 = SCEN_DIR_WEST;
        ScenarioVarType vr1 = SCEN_VAR_A, vr2 = SCEN_VAR_A;
        input_both(0, PK_OK);
        int ra = cm->Pick_Scenario("New Scenario", sn1, pl1, dr1, vr1);
        int rb = cnc_mapeddlg_pick_scenario(rm, "New Scenario", &sn2, (int *)&pl2, (int *)&dr2, (int *)&vr2);
        CHECK(ra == 0 && rb == 0, "pick-ok-rc");
        CHECK(sn1 == 5 && sn2 == 5 && pl1 == SCEN_PLAYER_USSR && dr1 == SCEN_DIR_WEST && vr1 == SCEN_VAR_A, "pick-ok-vals");
        compare("pick-ok", cm, rm);
        cnc_mapeddlg_destroy(rm);
    }
    // Pick_Scenario: toggles var/dir/player, then OK.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        int sn1 = 5, sn2 = 5;
        ScenarioPlayerType pl1 = SCEN_PLAYER_USSR, pl2 = SCEN_PLAYER_USSR;
        ScenarioDirType dr1 = SCEN_DIR_WEST, dr2 = SCEN_DIR_WEST;
        ScenarioVarType vr1 = SCEN_VAR_A, vr2 = SCEN_VAR_A;
        input_both(0, PK_VARC);
        input_both(1, PK_EAST);
        input_both(2, PK_MPLAYER);
        input_both(3, PK_OK);
        int ra = cm->Pick_Scenario("Pick", sn1, pl1, dr1, vr1);
        int rb = cnc_mapeddlg_pick_scenario(rm, "Pick", &sn2, (int *)&pl2, (int *)&dr2, (int *)&vr2);
        CHECK(ra == 0 && rb == 0, "pick-tog-rc");
        CHECK(pl1 == SCEN_PLAYER_MPLAYER && dr1 == SCEN_DIR_EAST && vr1 == SCEN_VAR_C, "pick-tog-vals");
        CHECK(pl2 == SCEN_PLAYER_MPLAYER && dr2 == SCEN_DIR_EAST && vr2 == SCEN_VAR_C, "pick-tog-vals-rust");
        compare("pick-tog", cm, rm);
        cnc_mapeddlg_destroy(rm);
    }
    // Pick_Scenario: cancel returns -1.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        int sn1 = 5, sn2 = 5;
        ScenarioPlayerType pl1 = SCEN_PLAYER_USSR, pl2 = SCEN_PLAYER_USSR;
        ScenarioDirType dr1 = SCEN_DIR_WEST, dr2 = SCEN_DIR_WEST;
        ScenarioVarType vr1 = SCEN_VAR_A, vr2 = SCEN_VAR_A;
        input_both(0, PK_CANCEL);
        CHECK(cm->Pick_Scenario("Pick", sn1, pl1, dr1, vr1) == -1, "pick-cancel-cpp");
        CHECK(cnc_mapeddlg_pick_scenario(rm, "Pick", &sn2, (int *)&pl2, (int *)&dr2, (int *)&vr2) == -1, "pick-cancel-rust");
        compare("pick-cancel", cm, rm);
        cnc_mapeddlg_destroy(rm);
    }
    // New_Scenario: USSR player, houses created, size map centered 30x30.
    {
        reset_both();
        both_house_set(3, 0, 2); // HouseTable[3].Class = USSR type (PlayerPtr preset)
        CNC_MAPEDDLG_House_Set(3, 1, 1); cnc_mapeddlg_house_set(3, 1, 1);
        PlayerPtr = CNC_MAPEDDLG_House_Ptr(3);
        cnc_mapeddlg_set_player_ptr(3);
        CNC_MAPEDDLG_ScenName_Set("SCU05AW.INI"); cnc_mapeddlg_scen_name_set("SCU05AW.INI");
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        input_both(0, PK_OK);
        input_both(1, SZ_OK);
        int ra = cm->New_Scenario(); int rb = cnc_mapeddlg_new_scenario(rm);
        CHECK(ra == 0 && rb == 0, "newscen-rc");
        compare("newscen", cm, rm);
        CHECK(CNC_MAPEDDLG_Record_Get()->HouseCtorCalls == 14, "newscen-houses");
        CHECK(MapCellX == 49 && MapCellY == 49 && MapCellWidth == 30 && MapCellHeight == 30, "newscen-mapcell");
        CHECK(cm->LastHouse == HOUSE_GOOD, "newscen-lasthouse");
        cnc_mapeddlg_destroy(rm);
    }
    // Load_Scenario: multiplayer registers the session player and reads the INI.
    {
        reset_both();
        CNC_MAPEDDLG_ScenName_Set("SCM01AW.INI"); cnc_mapeddlg_scen_name_set("SCM01AW.INI");
        CNC_MAPEDDLG_SessionHandle_Set("Player1"); cnc_mapeddlg_session_handle_set("Player1");
        CNC_MAPEDDLG_Session_Set(1, 8); cnc_mapeddlg_session_set(1, 8); // HOUSE_GOOD
        CNC_MAPEDDLG_Session_Set(2, 3); cnc_mapeddlg_session_set(2, 3);
        CNC_MAPEDDLG_ReadScenario_Set(1); cnc_mapeddlg_read_scenario_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        input_both(0, PK_MPLAYER);
        input_both(1, PK_OK);
        int ra = cm->Load_Scenario(); int rb = cnc_mapeddlg_load_scenario(rm);
        CHECK(ra == 0 && rb == 0, "loadmp-rc");
        compare("loadmp", cm, rm);
        CHECK(Session.NumPlayers == 1 && Session.Players.Count_ == 1, "loadmp-players");
        CHECK(cm->LastHouse == HOUSE_MULTI1, "loadmp-lasthouse");
        cnc_mapeddlg_destroy(rm);
    }
    // Load_Scenario: read failure prompts for the CD (Greece, scen<20).
    {
        reset_both();
        CNC_MAPEDDLG_ScenName_Set("SCG05AW.INI"); cnc_mapeddlg_scen_name_set("SCG05AW.INI");
        CNC_MAPEDDLG_ReadScenario_Set(0); cnc_mapeddlg_read_scenario_set(0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        input_both(0, PK_OK);
        int ra = cm->Load_Scenario(); int rb = cnc_mapeddlg_load_scenario(rm);
        CHECK(ra == 0 && rb == 0, "loadfail-rc");
        compare("loadfail", cm, rm);
        CHECK(CNC_MAPEDDLG_Record_Get()->MessageBoxCalls == 1, "loadfail-msg");
        CHECK(strcmp(CNC_MAPEDDLG_Record_Get()->LastMessage, "Please insert Red Alert CD1") == 0, "loadfail-text");
        cnc_mapeddlg_destroy(rm);
    }
    // Save_Scenario: writes the composed scenario name.
    {
        reset_both();
        both_house_set(3, 0, 2);
        CNC_MAPEDDLG_House_Set(3, 1, 1); cnc_mapeddlg_house_set(3, 1, 1);
        CNC_MAPEDDLG_ScenName_Set("SCU07BW.INI"); cnc_mapeddlg_scen_name_set("SCU07BW.INI");
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        input_both(0, PK_OK);
        int ra = cm->Save_Scenario(); int rb = cnc_mapeddlg_save_scenario(rm);
        CHECK(ra == 0 && rb == 0, "savescen-rc");
        compare("savescen", cm, rm);
        CHECK(strcmp(Scen.ScenarioName, "SCU07BW.INI") == 0, "savescen-name");
        cnc_mapeddlg_destroy(rm);
    }
    // Size_Map: centered 30x30 OK clamps the home waypoint into bounds.
    {
        reset_both();
        CNC_MAPEDDLG_Scen_Set(8, 0); cnc_mapeddlg_scen_set(8, 0); // Waypoint[HOME] = 0
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        input_both(0, SZ_OK);
        int ra = cm->Size_Map(-1, -1, 30, 30); int rb = cnc_mapeddlg_size_map(rm, -1, -1, 30, 30);
        CHECK(ra == 0 && rb == 0, "sizemap-rc");
        compare("sizemap", cm, rm);
        CHECK(MapCellX == 49 && MapCellY == 49 && MapCellWidth == 30, "sizemap-cell");
        CHECK(Scen.Waypoint[WAYPT_HOME] == 12593, "sizemap-waypt");
        cnc_mapeddlg_destroy(rm);
    }
    // Size_Map: cancel leaves globals untouched.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        input_both(0, SZ_CANCEL);
        int ra = cm->Size_Map(-1, -1, 30, 30); int rb = cnc_mapeddlg_size_map(rm, -1, -1, 30, 30);
        CHECK(ra == -1 && rb == -1, "sizemap-cancel");
        compare("sizemap-cancel", cm, rm);
        cnc_mapeddlg_destroy(rm);
    }
    // Size_Map: corner grab + release + OK.
    {
        reset_both();
        CNC_MAPEDDLG_Mouse_Set(95, 75); cnc_mapeddlg_mouse_set(95, 75);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        input_both(0, KN_LMOUSE);
        input_both(1, 0);
        input_both(2, KN_LMOUSE | KN_RLSE_BIT);
        input_both(3, SZ_OK);
        int ra = cm->Size_Map(-1, -1, 30, 30); int rb = cnc_mapeddlg_size_map(rm, -1, -1, 30, 30);
        CHECK(ra == 0 && rb == 0, "sizemap-drag-rc");
        compare("sizemap-drag", cm, rm);
        cnc_mapeddlg_destroy(rm);
    }
    // Scenario_Dialog: OK writes back house control data.
    {
        reset_both();
        for (int hi = 1; hi <= 14; hi++) both_house_set(hi, 0, hi - 1); // As_Pointer for every house
        CNC_MAPEDDLG_House_Set(2, 2, 1); cnc_mapeddlg_house_set(2, 2, 1); // IsPlayerControl on Greece
        both_house_control_set(1, 0, 5000); both_house_control_set(1, 1, 3); both_house_control_set(1, 2, 2);
        both_house_control_set(1, 3, 10); both_house_control_set(1, 4, 4); both_house_control_set(1, 5, 2);
        both_house_control_set(1, 6, 2);
        PlayerPtr = CNC_MAPEDDLG_House_Ptr(1);
        cnc_mapeddlg_set_player_ptr(1);
        CNC_MAPEDDLG_ScenDescription_Set("Test Scen"); cnc_mapeddlg_scen_description_set("Test Scen");
        CNC_MAPEDDLG_Scen_Set(10, 1); cnc_mapeddlg_scen_set(10, 1); // IsToInherit
        CNC_MAPEDDLG_Scen_Set(15, 1); cnc_mapeddlg_scen_set(15, 1); // IsNoSpyPlane
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        input_both(0, SD_OK);
        int ra = cm->Scenario_Dialog(); int rb = cnc_mapeddlg_scenario_dialog(rm);
        CHECK(ra == 0 && rb == 0, "scendlg-rc");
        compare("scendlg", cm, rm);
        CHECK(Base.House == HOUSE_SPAIN, "scendlg-basehouse");
        CHECK(PlayerPtr->IsPlayerControl == true, "scendlg-playerctl");
        cnc_mapeddlg_destroy(rm);
    }
    // Scenario_Dialog: cancel returns -1 without write-back.
    {
        reset_both();
        for (int hi = 1; hi <= 14; hi++) both_house_set(hi, 0, hi - 1);
        PlayerPtr = CNC_MAPEDDLG_House_Ptr(1);
        cnc_mapeddlg_set_player_ptr(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        input_both(0, SD_CANCEL);
        int ra = cm->Scenario_Dialog(); int rb = cnc_mapeddlg_scenario_dialog(rm);
        CHECK(ra == -1 && rb == -1, "scendlg-cancel");
        compare("scendlg-cancel", cm, rm);
        cnc_mapeddlg_destroy(rm);
    }
    // Handle_Triggers: edit existing trigger sets Changed.
    {
        reset_both();
        both_trigger_name_set(0, "Bravo");
        both_trigger_name_set(1, "Alpha");
        CNC_MAPEDDLG_EditTrigger_Set(1); cnc_mapeddlg_edit_trigger_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        cm->CurTrigger = CNC_MAPEDDLG_Trigger_Ptr(0);
        cnc_mapeddlg_set_cur_trigger(rm, 0);
        input_both(0, TG_EDIT);
        input_both(1, TG_OK);
        cm->Handle_Triggers(); cnc_mapeddlg_handle_triggers(rm);
        compare("trig-edit", cm, rm);
        CHECK(cm->Changed == 1, "trig-edit-changed");
        CHECK(cm->CurTrigger && trigger_idx_of(cm->CurTrigger) == 0, "trig-edit-cur");
        cnc_mapeddlg_destroy(rm);
    }
    // Handle_Triggers: new trigger, edit cancelled -> deleted.
    {
        reset_both();
        both_trigger_name_set(0, "Bravo");
        both_trigger_name_set(1, "Alpha");
        CNC_MAPEDDLG_EditTrigger_Set(0); cnc_mapeddlg_edit_trigger_set(0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        input_both(0, TG_NEW);
        input_both(1, TG_OK);
        cm->Handle_Triggers(); cnc_mapeddlg_handle_triggers(rm);
        compare("trig-newcancel", cm, rm);
        CHECK(CNC_MAPEDDLG_Record_Get()->DeleteCalls == 1, "trig-newcancel-del");
        CHECK(cm->CurTrigger && trigger_idx_of(cm->CurTrigger) == 1, "trig-newcancel-cur");
        cnc_mapeddlg_destroy(rm);
    }
    // Handle_Triggers: delete detaches and deletes the current trigger.
    {
        reset_both();
        both_trigger_name_set(0, "Bravo");
        both_trigger_name_set(1, "Alpha");
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        cm->CurTrigger = CNC_MAPEDDLG_Trigger_Ptr(1);
        cnc_mapeddlg_set_cur_trigger(rm, 1);
        input_both(0, TG_DELETE);
        input_both(1, TG_OK);
        cm->Handle_Triggers(); cnc_mapeddlg_handle_triggers(rm);
        compare("trig-delete", cm, rm);
        CHECK(CNC_MAPEDDLG_Record_Get()->DetachAllCalls == 1, "trig-delete-detach");
        CHECK(cm->Changed == 1, "trig-delete-changed");
        cnc_mapeddlg_destroy(rm);
    }
    // Handle_Triggers: allocation failure shows the message box.
    {
        reset_both();
        both_trigger_name_set(0, "Bravo");
        both_trigger_name_set(1, "Alpha");
        CNC_MAPEDDLG_NewTriggerFails_Set(1); cnc_mapeddlg_new_trigger_fails_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        input_both(0, TG_NEW);
        input_both(1, TG_OK);
        cm->Handle_Triggers(); cnc_mapeddlg_handle_triggers(rm);
        compare("trig-newfail", cm, rm);
        CHECK(strcmp(CNC_MAPEDDLG_Record_Get()->LastMessage, "No more triggers available.") == 0, "trig-newfail-msg");
        cnc_mapeddlg_destroy(rm);
    }
    // Select_Trigger: list click keeps the sorted selection.
    {
        reset_both();
        both_trigger_name_set(0, "Bravo");
        both_trigger_name_set(1, "Alpha");
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapeddlg_new();
        cm->CurTrigger = CNC_MAPEDDLG_Trigger_Ptr(0);
        cnc_mapeddlg_set_cur_trigger(rm, 0);
        input_both(0, TG_LIST);
        input_both(1, TG_OK);
        int ra = cm->Select_Trigger(); int rb = cnc_mapeddlg_select_trigger(rm);
        CHECK(ra == 0 && rb == 0, "seltrig-rc");
        compare("seltrig", cm, rm);
        CHECK(cm->CurTrigger && trigger_idx_of(cm->CurTrigger) == 0, "seltrig-cur");
        cnc_mapeddlg_destroy(rm);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}

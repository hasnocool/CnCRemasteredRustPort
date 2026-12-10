// Differential test: TIBERIANDAWN/MAPEDTM.CPP vs Rust (cnc_mapedtm_td), over the
// shared closure in cpp/extracted/mapedtm_td (mapedtmtdstub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS -Icpp/extracted/mapedtm_td -isystem cpp/win32shim cpp/harness/mapedtm_td_diff.cpp cpp/extracted/mapedtm_td/mapedtm_td.cpp cpp/extracted/mapedtm_td/mapedtmtdstub.cpp rust/target/release/libcnc_mapedtm_td.a -lpthread -ldl -lm -o /tmp/cnc_mapedtm_td_diff
#define private public
#define protected public
#include "mapedtmtdstub.h"
#undef protected
#undef private
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <new>
extern "C" {
void *cnc_mapedtm_td_new(void);
void cnc_mapedtm_td_destroy(void *);
void cnc_mapedtm_td_handle_teams(void *, char const *);
int cnc_mapedtm_td_select_team(void *, char const *);
int cnc_mapedtm_td_edit_team(void *);
int cnc_mapedtm_td_team_members(void *, int);
void cnc_mapedtm_td_draw_member(void *, void const *, int, int, int, int, int);
void cnc_mapedtm_td_set_cur_team(void *, int);
long long cnc_mapedtm_td_cur_team_idx(void *);
void *cnc_mapedtm_td_team_ptr(int);
void const *cnc_mapedtm_td_type_ptr(int);
void cnc_mapedtm_td_snapshot(void *, long long *, int);
void cnc_mapedtm_td_record_reset(void);
void cnc_mapedtm_td_new_fails_set(int);
void cnc_mapedtm_td_input_set(int, int);
void cnc_mapedtm_td_input_clear(void);
void cnc_mapedtm_td_tick_set(long long);
void cnc_mapedtm_td_mouse_set(int, int);
void cnc_mapedtm_td_win_set(int, int);
void cnc_mapedtm_td_verify_house_set(int);
void cnc_mapedtm_td_list_index_set(int, int);
void cnc_mapedtm_td_surfaces_set(int);
void cnc_mapedtm_td_scen_player_set(int);
void cnc_mapedtm_td_team_set(int, int, long long);
void cnc_mapedtm_td_team_name_set(int, char const *);
long long cnc_mapedtm_td_team_get(int, int);
void cnc_mapedtm_td_type_name_set(int, char const *);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; printf("FAIL [%s] %s\n", msg, #cond); } } while (0)
static long long hash_cstr(const char *s) {
    if (!s) return 0;
    unsigned long long h = 5381;
    for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
    return (long long)h;
}
static long long team_idx_of(TeamTypeClass *t) {
    if (!t) return -1;
    for (int i = 0; i < 64; i++) if (CNC_MAPEDTM_TD_Team_Ptr(i) == t) return i;
    return -2;
}
static void snap_cpp(MapEditClass *m, long long *out) {
    MapedtmTdStubRecord *r = CNC_MAPEDTM_TD_Record_Get();
    memset(out, 0, 120 * sizeof(long long));
    if (m) {
        out[0] = m->CurTeam == NULL ? 1 : 0;
        out[1] = team_idx_of(m->CurTeam);
        out[2] = m->Changed;
        if (m->CurTeam) {
            TeamTypeClass *t = m->CurTeam;
            out[87] = t->RecruitPriority;
            out[88] = t->MaxAllowed;
            out[89] = t->InitNum;
            out[90] = t->Fear;
            out[91] = (int)t->House;
            out[92] = t->MissionCount;
            out[93] = t->ClassCount;
            out[94] = t->IsRoundAbout ? 1 : 0;
            out[95] = t->IsLearning ? 1 : 0;
            out[96] = t->IsSuicide ? 1 : 0;
            out[97] = t->IsAutocreate ? 1 : 0;
            out[98] = t->IsMercenary ? 1 : 0;
            out[99] = t->IsPrebuilt ? 1 : 0;
            out[100] = t->IsReinforcable ? 1 : 0;
            out[101] = t->IsActive ? 1 : 0;
            out[102] = hash_cstr(t->IniName);
            for (int i = 0; i < 3; i++) {
                out[103 + i * 2] = t->Class[i] ? t->Class[i]->Idx : -1;
                out[104 + i * 2] = t->DesiredNum[i];
            }
            for (int i = 0; i < 3; i++) {
                out[109 + i * 2] = (int)t->MissionList[i].Mission;
                out[110 + i * 2] = t->MissionList[i].Argument;
            }
        }
    }
    out[3] = r->NewTeamFails; out[4] = r->NewCalls; out[5] = r->DeleteCalls;
    out[6] = r->RemoveCalls; out[7] = r->LastRemoveIdx;
    out[8] = r->SetNameCalls; out[9] = r->LastSetNameHash;
    out[10] = r->MessageBoxCalls; out[11] = hash_cstr(r->LastMessage);
    out[12] = TeamTypes.Count_;
    out[13] = r->InputCalls; out[14] = r->InputPos;
    out[15] = r->CallBackCalls;
    out[16] = r->HideMouseCalls; out[17] = r->ShowMouseCalls;
    out[18] = r->HidClearCalls; out[19] = r->FlagRedrawCalls; out[20] = r->RenderCalls;
    out[21] = r->DialogBoxCalls;
    out[22] = r->LastBoxX; out[23] = r->LastBoxY; out[24] = r->LastBoxW; out[25] = r->LastBoxH;
    out[26] = r->DrawCaptionCalls; out[27] = r->LastCaptionText;
    out[28] = r->FancyCalls; out[29] = r->LastFancyTextHash;
    out[30] = r->LastFancyX; out[31] = r->LastFancyY; out[32] = r->LastFancyBack;
    out[33] = r->LastFancyFlags; out[34] = r->LastFancyQuant;
    out[35] = r->SetLogicPageCalls;
    out[36] = r->TextButtonCtorCalls; out[37] = r->EditCtorCalls; out[38] = r->ListCtorCalls;
    out[39] = r->AddTailCalls; out[40] = r->AddItemCalls; out[41] = r->LastAddItemHash;
    out[42] = r->RemoveItemCalls; out[43] = r->LastRemovedItemHash; out[44] = r->GetItemCalls;
    out[45] = r->SetTabsCalls;
    out[46] = r->LastTabs[0]; out[47] = r->LastTabs[1]; out[48] = r->LastTabs[2]; out[49] = r->LastTabs[3];
    out[50] = r->DrawAllCalls; out[51] = r->TurnOnCalls; out[52] = r->TurnOffCalls;
    out[53] = r->DisplayCalls;
    out[54] = r->LastDisplayIdx; out[55] = r->LastDisplayX; out[56] = r->LastDisplayY;
    out[57] = r->LastDisplayWindow; out[58] = r->LastDisplayHouse;
    out[59] = r->DrawBoxCalls;
    out[60] = r->LastDrawBoxX; out[61] = r->LastDrawBoxY;
    out[62] = r->LastDrawBoxW; out[63] = r->LastDrawBoxH; out[64] = r->LastDrawBoxStyle;
    out[65] = r->ChangeWindowCalls; out[66] = r->LastChangeWindow;
    out[67] = r->FillRectCalls;
    out[68] = r->LastFillX1; out[69] = r->LastFillY1; out[70] = r->LastFillX2; out[71] = r->LastFillY2;
    out[72] = r->LastFillColor;
    out[73] = r->HiresCalls; out[74] = r->LastHiresHash;
    out[75] = r->EditSetTextCalls; out[76] = r->LastEditSetTextId;
    out[77] = r->LastEditSetTextHash; out[78] = r->LastEditSetTextLen;
    out[79] = r->VerifyHouseCalls; out[80] = r->LastVerifyHouse; out[81] = r->LastVerifyObjIdx;
    out[82] = r->VerifyHouseResult;
    out[83] = r->SetHouseButtonsCalls; out[84] = r->LastHouseButtonsHouse; out[85] = r->LastHouseButtonsBase;
    out[86] = r->TickValue;
    out[115] = r->TeamListIndex; out[116] = r->Mission1Index; out[117] = r->Mission2Index;
    out[118] = (int)ScenPlayer;
    out[119] = AllSurfaces.SurfacesRestored ? 1 : 0;
}
static MapEditClass *make_cpp(void) {
    static unsigned char buf[sizeof(MapEditClass)];
    memset(buf, 0, sizeof(buf));
    return new (buf) MapEditClass;
}
static void compare(const char *tag, MapEditClass *cm, void *rm) {
    long long a[120], b[120];
    snap_cpp(cm, a);
    memset(b, 0, sizeof(b));
    cnc_mapedtm_td_snapshot(rm, b, 120);
    char msg[200];
    for (int i = 0; i < 120; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_MAPEDTM_TD_Record_Reset();
    cnc_mapedtm_td_record_reset();
}
static void input_both(int idx, int key) {
    CNC_MAPEDTM_TD_Input_Set(idx, key);
    cnc_mapedtm_td_input_set(idx, key);
}
static void team_name_both(int idx, const char *name) {
    CNC_MAPEDTM_TD_TeamName_Set(idx, name);
    cnc_mapedtm_td_team_name_set(idx, name);
}
static void team_set_both(int idx, int field, long long v) {
    CNC_MAPEDTM_TD_Team_Set(idx, field, v);
    cnc_mapedtm_td_team_set(idx, field, v);
}
static void script_teams3(void) {
    team_name_both(0, "Bravo");
    team_name_both(1, "Alpha");
    team_name_both(2, "Charlie");
}
#define K_TEAM_LIST (100 | 0x8000)
#define K_EDIT (101 | 0x8000)
#define K_NEW (102 | 0x8000)
#define K_DELETE (103 | 0x8000)
#define K_OK (104 | 0x8000)
#define K_TM_OK (100 | 0x8000)
#define K_TM_CANCEL (101 | 0x8000)
#define K_ET_OK (129 | 0x8000)
#define K_ET_CANCEL (130 | 0x8000)
#define K_ET_ROUNDABOUT (115 | 0x8000)
#define K_ET_LEARNING (116 | 0x8000)
#define K_ET_GDI (105 | 0x8000)
#define K_ET_ADD (124 | 0x8000)
#define KN_LMOUSE 0x0201
#define KN_RLSE_BIT 0x4000
int main(void) {
    // Select_Team: immediate OK; CurTeam defaults to first team (no sort in TD).
    {
        reset_both();
        script_teams3();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        input_both(0, K_OK);
        CHECK(cm->Select_Team("Teams") == 0, "sel-ok-cpp");
        CHECK(cnc_mapedtm_td_select_team(rm, "Teams") == 0, "sel-ok-rust");
        compare("sel-ok", cm, rm);
        CHECK(cm->CurTeam && team_idx_of(cm->CurTeam) == 0, "sel-ok-curteam");
        CHECK(cnc_mapedtm_td_cur_team_idx(rm) == 0, "sel-ok-curteam-rust");
        cnc_mapedtm_td_destroy(rm);
    }
    // Select_Team: preset CurTeam (Alpha); Edit returns 1.
    {
        reset_both();
        script_teams3();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        cm->CurTeam = CNC_MAPEDTM_TD_Team_Ptr(1);
        cnc_mapedtm_td_set_cur_team(rm, 1);
        input_both(0, K_EDIT);
        CHECK(cm->Select_Team("Teams") == 1, "sel-edit-cpp");
        CHECK(cnc_mapedtm_td_select_team(rm, "Teams") == 1, "sel-edit-rust");
        compare("sel-edit", cm, rm);
        CHECK(cm->CurTeam && team_idx_of(cm->CurTeam) == 1, "sel-edit-curteam");
        cnc_mapedtm_td_destroy(rm);
    }
    // Select_Team: list click selects team 2 via scripted index, then OK.
    {
        reset_both();
        script_teams3();
        CNC_MAPEDTM_TD_ListIndex_Set(0, 2); cnc_mapedtm_td_list_index_set(0, 2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        input_both(0, K_TEAM_LIST);
        input_both(1, K_OK);
        CHECK(cm->Select_Team("Teams") == 0, "sel-list-cpp");
        CHECK(cnc_mapedtm_td_select_team(rm, "Teams") == 0, "sel-list-rust");
        compare("sel-list-ok", cm, rm);
        CHECK(cm->CurTeam && team_idx_of(cm->CurTeam) == 2, "sel-list-curteam");
        cnc_mapedtm_td_destroy(rm);
    }
    // Select_Team: no teams; Edit is a no-op, OK exits with CurTeam null.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        input_both(0, K_EDIT);
        input_both(1, K_OK);
        CHECK(cm->Select_Team("Teams") == 0, "sel-empty-cpp");
        CHECK(cnc_mapedtm_td_select_team(rm, "Teams") == 0, "sel-empty-rust");
        compare("sel-empty", cm, rm);
        CHECK(cm->CurTeam == NULL && cnc_mapedtm_td_cur_team_idx(rm) == -1, "sel-empty-curteam");
        cnc_mapedtm_td_destroy(rm);
    }
    // Handle_Teams: Edit success sets Changed.
    {
        reset_both();
        script_teams3();
        team_set_both(1, 17, 1);
        team_set_both(1, 25, 5); team_set_both(1, 26, 2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        cm->CurTeam = CNC_MAPEDTM_TD_Team_Ptr(1);
        cnc_mapedtm_td_set_cur_team(rm, 1);
        input_both(0, K_EDIT);
        input_both(1, K_ET_OK);
        input_both(2, K_OK);
        cm->Handle_Teams("Teams"); cnc_mapedtm_td_handle_teams(rm, "Teams");
        compare("handle-edit-ok", cm, rm);
        CHECK(cm->Changed == 1, "handle-edit-changed");
        cnc_mapedtm_td_destroy(rm);
    }
    // Handle_Teams: Edit cancel leaves Changed clear.
    {
        reset_both();
        script_teams3();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        cm->CurTeam = CNC_MAPEDTM_TD_Team_Ptr(1);
        cnc_mapedtm_td_set_cur_team(rm, 1);
        input_both(0, K_EDIT);
        input_both(1, K_ET_CANCEL);
        input_both(2, K_OK);
        cm->Handle_Teams("Teams"); cnc_mapedtm_td_handle_teams(rm, "Teams");
        compare("handle-edit-cancel", cm, rm);
        CHECK(cm->Changed == 0, "handle-editcancel-unchanged");
        cnc_mapedtm_td_destroy(rm);
    }
    // Handle_Teams: New + Edit OK (fresh heap team).
    {
        reset_both();
        script_teams3();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        input_both(0, K_NEW);
        input_both(1, K_ET_OK);
        input_both(2, K_OK);
        cm->Handle_Teams("Teams"); cnc_mapedtm_td_handle_teams(rm, "Teams");
        compare("handle-new-ok", cm, rm);
        CHECK(cm->Changed == 1, "handle-new-changed");
        cnc_mapedtm_td_destroy(rm);
    }
    // Handle_Teams: New + Edit cancel deletes the fresh team.
    {
        reset_both();
        script_teams3();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        input_both(0, K_NEW);
        input_both(1, K_ET_CANCEL);
        input_both(2, K_OK);
        cm->Handle_Teams("Teams"); cnc_mapedtm_td_handle_teams(rm, "Teams");
        compare("handle-new-cancel", cm, rm);
        CHECK(cm->Changed == 0, "handle-newcancel-unchanged");
        cnc_mapedtm_td_destroy(rm);
    }
    // Handle_Teams: New allocation failure shows the message box.
    {
        reset_both();
        script_teams3();
        CNC_MAPEDTM_TD_NewFails_Set(1); cnc_mapedtm_td_new_fails_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        input_both(0, K_NEW);
        input_both(1, K_OK);
        cm->Handle_Teams("Teams"); cnc_mapedtm_td_handle_teams(rm, "Teams");
        compare("handle-new-fail", cm, rm);
        cnc_mapedtm_td_destroy(rm);
    }
    // Handle_Teams: Delete removes CurTeam from TeamTypes.
    {
        reset_both();
        script_teams3();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        cm->CurTeam = CNC_MAPEDTM_TD_Team_Ptr(1);
        cnc_mapedtm_td_set_cur_team(rm, 1);
        input_both(0, K_DELETE);
        input_both(1, K_OK);
        cm->Handle_Teams("Teams"); cnc_mapedtm_td_handle_teams(rm, "Teams");
        compare("handle-delete", cm, rm);
        CHECK(cm->CurTeam && team_idx_of(cm->CurTeam) == 0 && cnc_mapedtm_td_cur_team_idx(rm) == 0, "handle-delete-curteam");
        CHECK(TeamTypes.Count_ == 2, "handle-delete-count");
        cnc_mapedtm_td_destroy(rm);
    }
    // Edit_Team direct: toggles + house button + OK save.
    {
        reset_both();
        team_name_both(0, "Bravo");
        team_set_both(0, 12, 3); team_set_both(0, 13, 5); team_set_both(0, 14, 2); team_set_both(0, 15, 1);
        team_set_both(0, 16, 1); // HOUSE_BAD
        team_set_both(0, 18, 1); // IsRoundAbout
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        cm->CurTeam = CNC_MAPEDTM_TD_Team_Ptr(0);
        cnc_mapedtm_td_set_cur_team(rm, 0);
        input_both(0, K_ET_ROUNDABOUT);
        input_both(1, K_ET_LEARNING);
        input_both(2, K_ET_GDI);
        input_both(3, K_ET_OK);
        CHECK(cm->Edit_Team() == 0, "edit-ok-cpp");
        CHECK(cnc_mapedtm_td_edit_team(rm) == 0, "edit-ok-rust");
        compare("edit-ok", cm, rm);
        CHECK(CNC_MAPEDTM_TD_Team_Get(0, 16) == 0, "edit-house-gdi");
        CHECK(CNC_MAPEDTM_TD_Team_Get(0, 18) == 0, "edit-roundabout-off");
        CHECK(CNC_MAPEDTM_TD_Team_Get(0, 19) == 1, "edit-learning-on");
        CHECK(cnc_mapedtm_td_team_get(0, 16) == 0, "edit-house-gdi-rust");
        cnc_mapedtm_td_destroy(rm);
    }
    // Edit_Team direct: Add mission from left list (index 5 = MOVE), then OK.
    {
        reset_both();
        team_name_both(0, "Bravo");
        CNC_MAPEDTM_TD_ListIndex_Set(1, 5); cnc_mapedtm_td_list_index_set(1, 5);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        cm->CurTeam = CNC_MAPEDTM_TD_Team_Ptr(0);
        cnc_mapedtm_td_set_cur_team(rm, 0);
        input_both(0, K_ET_ADD);
        input_both(1, K_ET_OK);
        CHECK(cm->Edit_Team() == 0, "edit-add-cpp");
        CHECK(cnc_mapedtm_td_edit_team(rm) == 0, "edit-add-rust");
        compare("edit-add", cm, rm);
        CHECK(CNC_MAPEDTM_TD_Team_Get(0, 17) == 1, "edit-add-count");
        CHECK(CNC_MAPEDTM_TD_Team_Get(0, 25) == 5, "edit-add-mission");
        CHECK(cnc_mapedtm_td_team_get(0, 25) == 5, "edit-add-mission-rust");
        cnc_mapedtm_td_destroy(rm);
    }
    // Team_Members: OK with preset members, rewritten in type order.
    {
        reset_both();
        CNC_MAPEDTM_TD_TypeName_Set(0, "E1"); cnc_mapedtm_td_type_name_set(0, "E1");
        CNC_MAPEDTM_TD_TypeName_Set(25, "MTNK"); cnc_mapedtm_td_type_name_set(25, "MTNK");
        team_set_both(0, 1, 2);
        team_set_both(0, 2, 25); team_set_both(0, 3, 3);
        team_set_both(0, 4, 0); team_set_both(0, 5, 2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        cm->CurTeam = CNC_MAPEDTM_TD_Team_Ptr(0);
        cnc_mapedtm_td_set_cur_team(rm, 0);
        input_both(0, K_TM_OK);
        CHECK(cm->Team_Members(HOUSE_GOOD) == 0, "tm-ok-cpp");
        CHECK(cnc_mapedtm_td_team_members(rm, HOUSE_GOOD) == 0, "tm-ok-rust");
        compare("tm-ok", cm, rm);
        CHECK(CNC_MAPEDTM_TD_Team_Get(0, 1) == 2, "tm-classcount");
        CHECK(CNC_MAPEDTM_TD_Team_Get(0, 2) == 0 && CNC_MAPEDTM_TD_Team_Get(0, 3) == 2, "tm-m0-cpp");
        CHECK(CNC_MAPEDTM_TD_Team_Get(0, 4) == 25 && CNC_MAPEDTM_TD_Team_Get(0, 5) == 3, "tm-m1-cpp");
        CHECK(cnc_mapedtm_td_team_get(0, 2) == 0 && cnc_mapedtm_td_team_get(0, 3) == 2, "tm-m0-rust");
        CHECK(cnc_mapedtm_td_team_get(0, 4) == 25 && cnc_mapedtm_td_team_get(0, 5) == 3, "tm-m1-rust");
        cnc_mapedtm_td_destroy(rm);
    }
    // Team_Members: mouse-hold increment on Unit0 (global idx25).
    {
        reset_both();
        CNC_MAPEDTM_TD_TypeName_Set(25, "MTNK"); cnc_mapedtm_td_type_name_set(25, "MTNK");
        team_set_both(0, 1, 2);
        team_set_both(0, 2, 25); team_set_both(0, 3, 3);
        team_set_both(0, 4, 0); team_set_both(0, 5, 2);
        CNC_MAPEDTM_TD_Tick_Set(1000); cnc_mapedtm_td_tick_set(1000);
        CNC_MAPEDTM_TD_Mouse_Set(480, 150); cnc_mapedtm_td_mouse_set(480, 150);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        cm->CurTeam = CNC_MAPEDTM_TD_Team_Ptr(0);
        cnc_mapedtm_td_set_cur_team(rm, 0);
        input_both(0, 0);
        input_both(1, KN_LMOUSE);
        input_both(2, KN_LMOUSE | KN_RLSE_BIT);
        input_both(3, K_TM_OK);
        CHECK(cm->Team_Members(HOUSE_GOOD) == 0, "tm-inc-cpp");
        CHECK(cnc_mapedtm_td_team_members(rm, HOUSE_GOOD) == 0, "tm-inc-rust");
        compare("tm-inc", cm, rm);
        CHECK(CNC_MAPEDTM_TD_Team_Get(0, 5) == 4, "tm-inc-qty-cpp");
        CHECK(cnc_mapedtm_td_team_get(0, 5) == 4, "tm-inc-qty-rust");
        cnc_mapedtm_td_destroy(rm);
    }
    // Team_Members: cancel leaves members untouched.
    {
        reset_both();
        team_set_both(0, 1, 2);
        team_set_both(0, 2, 25); team_set_both(0, 3, 3);
        team_set_both(0, 4, 0); team_set_both(0, 5, 2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        cm->CurTeam = CNC_MAPEDTM_TD_Team_Ptr(0);
        cnc_mapedtm_td_set_cur_team(rm, 0);
        input_both(0, K_TM_CANCEL);
        CHECK(cm->Team_Members(HOUSE_GOOD) == -1, "tm-cancel-cpp");
        CHECK(cnc_mapedtm_td_team_members(rm, HOUSE_GOOD) == -1, "tm-cancel-rust");
        compare("tm-cancel", cm, rm);
        CHECK(CNC_MAPEDTM_TD_Team_Get(0, 2) == 25 && CNC_MAPEDTM_TD_Team_Get(0, 3) == 3, "tm-cancel-m0");
        CHECK(cnc_mapedtm_td_team_get(0, 2) == 25 && cnc_mapedtm_td_team_get(0, 3) == 3, "tm-cancel-m0-rust");
        cnc_mapedtm_td_destroy(rm);
    }
    // Draw_Member direct: geometry + display + quantity print.
    {
        reset_both();
        CNC_MAPEDTM_TD_Win_Set(640, 400); cnc_mapedtm_td_win_set(640, 400);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_td_new();
        cm->Draw_Member(&UnitTypeClass::As_Reference(0), 7, 4, HOUSE_BAD, 16, 42);
        cnc_mapedtm_td_draw_member(rm, cnc_mapedtm_td_type_ptr(25), 7, 4, HOUSE_BAD, 16, 42);
        compare("draw-member", cm, rm);
        CHECK(CNC_MAPEDTM_TD_Record_Get()->LastDisplayIdx == 25, "draw-idx");
        cnc_mapedtm_td_destroy(rm);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}

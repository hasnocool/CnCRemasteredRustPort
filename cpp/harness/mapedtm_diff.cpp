// Differential test: REDALERT/MAPEDTM.CPP vs Rust (cnc_mapedtm), over the
// shared closure in cpp/extracted/mapedtm (mapedtmstub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DREDALERT_EXPORTS -Icpp/extracted/mapedtm -isystem cpp/win32shim cpp/harness/mapedtm_diff.cpp cpp/extracted/mapedtm/mapedtm.cpp cpp/extracted/mapedtm/mapedtmstub.cpp rust/target/release/libcnc_mapedtm.a -lpthread -ldl -lm -o /tmp/cnc_mapedtm_diff
#define private public
#define protected public
#include "mapedtmstub.h"
#undef protected
#undef private
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <new>
extern "C" {
void *cnc_mapedtm_new(void);
void cnc_mapedtm_destroy(void *);
void cnc_mapedtm_handle_teams(void *, char const *);
int cnc_mapedtm_select_team(void *, char const *);
int cnc_mapedtm_team_members(void *, int);
void cnc_mapedtm_draw_member(void *, void const *, int, int, int);
void cnc_mapedtm_set_cur_team(void *, int);
long long cnc_mapedtm_cur_team_idx(void *);
void *cnc_mapedtm_team_ptr(int);
void const *cnc_mapedtm_type_ptr(int);
void cnc_mapedtm_snapshot(void *, long long *, int);
void cnc_mapedtm_record_reset(void);
void cnc_mapedtm_edit_set(int);
void cnc_mapedtm_new_fails_set(int);
void cnc_mapedtm_input_set(int, int);
void cnc_mapedtm_input_clear(void);
void cnc_mapedtm_tick_set(long long);
void cnc_mapedtm_mouse_set(int, int);
void cnc_mapedtm_win_set(int, int);
void cnc_mapedtm_team_set(int, int, long long);
void cnc_mapedtm_team_name_set(int, char const *);
long long cnc_mapedtm_team_get(int, int);
void cnc_mapedtm_type_name_set(int, char const *);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; printf("FAIL [%s] %s\n", msg, #cond); } } while (0)
static long long hash_cstr(const char *s) {
    if (!s) return 0;
    unsigned long long h = 5381;
    for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
    return (long long)h;
}
static void snap_cpp(MapEditClass *m, long long *out) {
    MapedtmStubRecord *r = CNC_MAPEDTM_Record_Get();
    memset(out, 0, 71 * sizeof(long long));
    if (m) {
        out[0] = m->CurTeam == NULL ? 1 : 0;
        out[1] = m->CurTeam ? m->CurTeam->Idx : -1;
        out[2] = m->Changed;
    }
    out[3] = r->EditResult; out[4] = r->NewTeamFails;
    out[5] = r->EditCalls; out[6] = r->LastEditIdx;
    out[7] = r->NewCalls; out[8] = r->DeleteCalls;
    out[9] = r->DetachAllCalls; out[10] = r->LastDetachTarget;
    out[11] = r->MessageBoxCalls; out[12] = hash_cstr(r->LastMessage);
    out[13] = TeamTypes.Count_;
    out[14] = r->InputCalls; out[15] = r->InputPos;
    out[16] = r->CallBackCalls;
    out[17] = r->HideMouseCalls; out[18] = r->ShowMouseCalls;
    out[19] = r->HidClearCalls; out[20] = r->FlagRedrawCalls; out[21] = r->RenderCalls;
    out[22] = r->DialogBoxCalls;
    out[23] = r->LastBoxX; out[24] = r->LastBoxY; out[25] = r->LastBoxW; out[26] = r->LastBoxH;
    out[27] = r->DrawCaptionCalls; out[28] = r->LastCaptionText;
    out[29] = r->FancyCalls; out[30] = r->LastFancyTextHash;
    out[31] = r->LastFancyX; out[32] = r->LastFancyY; out[33] = r->LastFancyBack;
    out[34] = r->LastFancyFlags; out[35] = r->LastFancyQuant;
    out[36] = r->MFCDCalls; out[37] = hash_cstr(r->LastMFCDName);
    out[38] = r->SetLogicPageCalls;
    out[39] = r->TextButtonCtorCalls; out[40] = r->ListCtorCalls;
    out[41] = r->AddTailCalls; out[42] = r->AddItemCalls;
    out[43] = r->SetTabsCalls;
    out[44] = r->LastTabs[0]; out[45] = r->LastTabs[1];
    out[46] = r->LastTabs[2]; out[47] = r->LastTabs[3];
    out[48] = r->SortCalls; out[49] = r->DrawAllCalls;
    out[50] = r->DisplayCalls;
    out[51] = r->LastDisplayIdx; out[52] = r->LastDisplayX; out[53] = r->LastDisplayY;
    out[54] = r->LastDisplayWindow; out[55] = r->LastDisplayHouse;
    out[56] = r->DrawBoxCalls;
    out[57] = r->LastDrawBoxX; out[58] = r->LastDrawBoxY;
    out[59] = r->LastDrawBoxW; out[60] = r->LastDrawBoxH; out[61] = r->LastDrawBoxStyle;
    out[62] = r->ChangeWindowCalls; out[63] = r->LastChangeWindow;
    out[64] = r->FillRectCalls;
    out[65] = r->LastFillX1; out[66] = r->LastFillY1;
    out[67] = r->LastFillX2; out[68] = r->LastFillY2; out[69] = r->LastFillColor;
    out[70] = r->TickValue;
}
static MapEditClass *make_cpp(void) {
    static unsigned char buf[sizeof(MapEditClass)];
    memset(buf, 0, sizeof(buf));
    return new (buf) MapEditClass;
}
static void compare(const char *tag, MapEditClass *cm, void *rm) {
    long long a[71], b[71];
    snap_cpp(cm, a);
    memset(b, 0, sizeof(b));
    cnc_mapedtm_snapshot(rm, b, 71);
    char msg[160];
    for (int i = 0; i < 71; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_MAPEDTM_Record_Reset();
    cnc_mapedtm_record_reset();
}
static void input_both(int idx, int key) {
    CNC_MAPEDTM_Input_Set(idx, key);
    cnc_mapedtm_input_set(idx, key);
}
static void team_name_both(int idx, const char *name) {
    CNC_MAPEDTM_TeamName_Set(idx, name);
    cnc_mapedtm_team_name_set(idx, name);
}
static void team_set_both(int idx, int field, long long v) {
    CNC_MAPEDTM_Team_Set(idx, field, v);
    cnc_mapedtm_team_set(idx, field, v);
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
int main(void) {
    // Select_Team: immediate OK picks sorted-first team as CurTeam.
    {
        reset_both();
        script_teams3();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        input_both(0, K_OK);
        CHECK(cm->Select_Team("Teams") == 0, "sel-ok-cpp");
        CHECK(cnc_mapedtm_select_team(rm, "Teams") == 0, "sel-ok-rust");
        compare("sel-ok", cm, rm);
        CHECK(cm->CurTeam && cm->CurTeam->Idx == 1, "sel-ok-curteam");
        CHECK(cnc_mapedtm_cur_team_idx(rm) == 1, "sel-ok-curteam-rust");
        cnc_mapedtm_destroy(rm);
    }
    // Select_Team: preset CurTeam (Bravo) found in sorted list; Edit returns 1.
    {
        reset_both();
        script_teams3();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        cm->CurTeam = CNC_MAPEDTM_Team_Ptr(0);
        cnc_mapedtm_set_cur_team(rm, 0);
        input_both(0, K_EDIT);
        CHECK(cm->Select_Team("Teams") == 1, "sel-edit-cpp");
        CHECK(cnc_mapedtm_select_team(rm, "Teams") == 1, "sel-edit-rust");
        compare("sel-edit", cm, rm);
        CHECK(cm->CurTeam && cm->CurTeam->Idx == 0, "sel-edit-curteam");
        cnc_mapedtm_destroy(rm);
    }
    // Select_Team: list click (no-op state), then OK.
    {
        reset_both();
        script_teams3();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        input_both(0, K_TEAM_LIST);
        input_both(1, K_OK);
        CHECK(cm->Select_Team("Teams") == 0, "sel-list-cpp");
        CHECK(cnc_mapedtm_select_team(rm, "Teams") == 0, "sel-list-rust");
        compare("sel-list-ok", cm, rm);
        cnc_mapedtm_destroy(rm);
    }
    // Select_Team: no teams; Edit is a no-op, OK exits with CurTeam null.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        input_both(0, K_EDIT);
        input_both(1, K_OK);
        CHECK(cm->Select_Team("Teams") == 0, "sel-empty-cpp");
        CHECK(cnc_mapedtm_select_team(rm, "Teams") == 0, "sel-empty-rust");
        compare("sel-empty", cm, rm);
        CHECK(cm->CurTeam == NULL && cnc_mapedtm_cur_team_idx(rm) == -1, "sel-empty-curteam");
        cnc_mapedtm_destroy(rm);
    }
    // Handle_Teams: Edit success sets Changed.
    {
        reset_both();
        script_teams3();
        CNC_MAPEDTM_Edit_Set(1); cnc_mapedtm_edit_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        cm->CurTeam = CNC_MAPEDTM_Team_Ptr(1);
        cnc_mapedtm_set_cur_team(rm, 1);
        input_both(0, K_EDIT);
        input_both(1, K_OK);
        cm->Handle_Teams("Teams"); cnc_mapedtm_handle_teams(rm, "Teams");
        compare("handle-edit-ok", cm, rm);
        CHECK(cm->Changed == 1, "handle-edit-changed");
        cnc_mapedtm_destroy(rm);
    }
    // Handle_Teams: Edit failure leaves Changed clear.
    {
        reset_both();
        script_teams3();
        CNC_MAPEDTM_Edit_Set(0); cnc_mapedtm_edit_set(0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        cm->CurTeam = CNC_MAPEDTM_Team_Ptr(1);
        cnc_mapedtm_set_cur_team(rm, 1);
        input_both(0, K_EDIT);
        input_both(1, K_OK);
        cm->Handle_Teams("Teams"); cnc_mapedtm_handle_teams(rm, "Teams");
        compare("handle-edit-fail", cm, rm);
        CHECK(cm->Changed == 0, "handle-editfail-unchanged");
        cnc_mapedtm_destroy(rm);
    }
    // Handle_Teams: New + Edit success.
    {
        reset_both();
        script_teams3();
        CNC_MAPEDTM_Edit_Set(1); cnc_mapedtm_edit_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        input_both(0, K_NEW);
        input_both(1, K_OK);
        cm->Handle_Teams("Teams"); cnc_mapedtm_handle_teams(rm, "Teams");
        compare("handle-new-ok", cm, rm);
        CHECK(cm->Changed == 1, "handle-new-changed");
        cnc_mapedtm_destroy(rm);
    }
    // Handle_Teams: New + Edit cancel deletes the fresh team.
    {
        reset_both();
        script_teams3();
        CNC_MAPEDTM_Edit_Set(0); cnc_mapedtm_edit_set(0);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        input_both(0, K_NEW);
        input_both(1, K_OK);
        cm->Handle_Teams("Teams"); cnc_mapedtm_handle_teams(rm, "Teams");
        compare("handle-new-cancel", cm, rm);
        CHECK(cm->Changed == 0, "handle-newcancel-unchanged");
        cnc_mapedtm_destroy(rm);
    }
    // Handle_Teams: New allocation failure shows the message box.
    {
        reset_both();
        script_teams3();
        CNC_MAPEDTM_Edit_Set(1); cnc_mapedtm_edit_set(1);
        CNC_MAPEDTM_NewFails_Set(1); cnc_mapedtm_new_fails_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        input_both(0, K_NEW);
        input_both(1, K_OK);
        cm->Handle_Teams("Teams"); cnc_mapedtm_handle_teams(rm, "Teams");
        compare("handle-new-fail", cm, rm);
        cnc_mapedtm_destroy(rm);
    }
    // Handle_Teams: New (edit ok) then Delete with zero teams in list.
    {
        reset_both();
        CNC_MAPEDTM_Edit_Set(1); cnc_mapedtm_edit_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        input_both(0, K_NEW);
        input_both(1, K_DELETE);
        input_both(2, K_OK);
        cm->Handle_Teams("Teams"); cnc_mapedtm_handle_teams(rm, "Teams");
        compare("handle-new-delete", cm, rm);
        CHECK(cm->CurTeam == NULL && cnc_mapedtm_cur_team_idx(rm) == -1, "handle-delete-curteam");
        cnc_mapedtm_destroy(rm);
    }
    // Team_Members: OK with preset members, rewritten in type order.
    {
        reset_both();
        CNC_MAPEDTM_TypeName_Set(0, "InfZero"); cnc_mapedtm_type_name_set(0, "InfZero");
        CNC_MAPEDTM_TypeName_Set(5, "UnitZero"); cnc_mapedtm_type_name_set(5, "UnitZero");
        team_set_both(0, 1, 2); // ClassCount
        team_set_both(0, 2, 5); team_set_both(0, 3, 3); // member0 Unit0 x3
        team_set_both(0, 4, 0); team_set_both(0, 5, 2); // member1 Inf0 x2
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        cm->CurTeam = CNC_MAPEDTM_Team_Ptr(0);
        cnc_mapedtm_set_cur_team(rm, 0);
        input_both(0, K_TM_OK);
        CHECK(cm->Team_Members(HOUSE_GREECE) == 0, "tm-ok-cpp");
        CHECK(cnc_mapedtm_team_members(rm, HOUSE_GREECE) == 0, "tm-ok-rust");
        compare("tm-ok", cm, rm);
        CHECK(CNC_MAPEDTM_Team_Get(0, 1) == 2, "tm-classcount");
        CHECK(CNC_MAPEDTM_Team_Get(0, 2) == 0 && CNC_MAPEDTM_Team_Get(0, 3) == 2, "tm-m0-cpp");
        CHECK(CNC_MAPEDTM_Team_Get(0, 4) == 5 && CNC_MAPEDTM_Team_Get(0, 5) == 3, "tm-m1-cpp");
        CHECK(cnc_mapedtm_team_get(0, 2) == 0 && cnc_mapedtm_team_get(0, 3) == 2, "tm-m0-rust");
        CHECK(cnc_mapedtm_team_get(0, 4) == 5 && cnc_mapedtm_team_get(0, 5) == 3, "tm-m1-rust");
        cnc_mapedtm_destroy(rm);
    }
    // Team_Members: mouse-hold increment on Unit0 (global idx5).
    {
        reset_both();
        CNC_MAPEDTM_TypeName_Set(5, "UnitZero"); cnc_mapedtm_type_name_set(5, "UnitZero");
        team_set_both(0, 1, 2);
        team_set_both(0, 2, 5); team_set_both(0, 3, 3);
        team_set_both(0, 4, 0); team_set_both(0, 5, 2);
        CNC_MAPEDTM_Tick_Set(1000); cnc_mapedtm_tick_set(1000);
        CNC_MAPEDTM_Mouse_Set(362, 29); cnc_mapedtm_mouse_set(362, 29);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        cm->CurTeam = CNC_MAPEDTM_Team_Ptr(0);
        cnc_mapedtm_set_cur_team(rm, 0);
        input_both(0, 0);            // default: compute curclass=5
        input_both(1, KN_LMOUSE);    // press: held -> increment to 4
        input_both(2, KN_LMOUSE | KN_RLSE_BIT);
        input_both(3, K_TM_OK);
        CHECK(cm->Team_Members(HOUSE_GREECE) == 0, "tm-inc-cpp");
        CHECK(cnc_mapedtm_team_members(rm, HOUSE_GREECE) == 0, "tm-inc-rust");
        compare("tm-inc", cm, rm);
        CHECK(CNC_MAPEDTM_Team_Get(0, 5) == 4, "tm-inc-qty-cpp");
        CHECK(cnc_mapedtm_team_get(0, 5) == 4, "tm-inc-qty-rust");
        cnc_mapedtm_destroy(rm);
    }
    // Team_Members: cancel leaves members untouched.
    {
        reset_both();
        team_set_both(0, 1, 2);
        team_set_both(0, 2, 5); team_set_both(0, 3, 3);
        team_set_both(0, 4, 0); team_set_both(0, 5, 2);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        cm->CurTeam = CNC_MAPEDTM_Team_Ptr(0);
        cnc_mapedtm_set_cur_team(rm, 0);
        input_both(0, K_TM_CANCEL);
        CHECK(cm->Team_Members(HOUSE_GREECE) == -1, "tm-cancel-cpp");
        CHECK(cnc_mapedtm_team_members(rm, HOUSE_GREECE) == -1, "tm-cancel-rust");
        compare("tm-cancel", cm, rm);
        CHECK(CNC_MAPEDTM_Team_Get(0, 2) == 5 && CNC_MAPEDTM_Team_Get(0, 3) == 3, "tm-cancel-m0");
        CHECK(cnc_mapedtm_team_get(0, 2) == 5 && cnc_mapedtm_team_get(0, 3) == 3, "tm-cancel-m0-rust");
        cnc_mapedtm_destroy(rm);
    }
    // Draw_Member direct: geometry + display + quantity print.
    {
        reset_both();
        CNC_MAPEDTM_Win_Set(640, 400); cnc_mapedtm_win_set(640, 400);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedtm_new();
        cm->Draw_Member(&UnitTypeClass::As_Reference(0), 7, 4, HOUSE_USSR);
        cnc_mapedtm_draw_member(rm, cnc_mapedtm_type_ptr(5), 7, 4, HOUSE_USSR);
        compare("draw-member", cm, rm);
        CHECK(CNC_MAPEDTM_Record_Get()->LastDisplayIdx == 5, "draw-idx");
        cnc_mapedtm_destroy(rm);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}

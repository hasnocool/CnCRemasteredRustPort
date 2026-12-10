// Differential test: TIBERIANDAWN/MAPEDSEL.CPP vs Rust (cnc_mapedsel_td_td), over the
// shared closure in cpp/extracted/mapedsel_td (mapedseltdstub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS -Icpp/extracted/mapedsel_td -isystem cpp/win32shim cpp/harness/mapedsel_td_diff.cpp cpp/extracted/mapedsel_td/mapedsel_td.cpp cpp/extracted/mapedsel_td/mapedseltdstub.cpp rust/target/release/libcnc_mapedsel_td_td.a -lpthread -ldl -lm -o /tmp/cnc_mapedsel_td_td_diff
#define private public
#define protected public
#include "mapedseltdstub.h"
#undef protected
#undef private
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <new>
extern "C" {
void *cnc_mapedsel_td_new(void);
void cnc_mapedsel_td_destroy(void *);
int cnc_mapedsel_td_select_object(void *);
void cnc_mapedsel_td_select_next(void *);
void cnc_mapedsel_td_popup_controls(void *);
void cnc_mapedsel_td_grab_object(void *);
int cnc_mapedsel_td_move_grabbed_object(void *);
int cnc_mapedsel_td_change_house(void *, int);
void cnc_mapedsel_td_snapshot(void *, long long *, int);
void cnc_mapedsel_td_record_reset(void);
void cnc_mapedsel_td_mouse_set(int, int);
void cnc_mapedsel_td_click_cell_set(int);
void cnc_mapedsel_td_cell_object_set(int);
void cnc_mapedsel_td_next_object_set(int);
void cnc_mapedsel_td_spot_free_set(int);
void cnc_mapedsel_td_closest_spot_set(long long);
void cnc_mapedsel_td_pixel_coord_set(long long);
void cnc_mapedsel_td_can_enter_set(int);
void cnc_mapedsel_td_house_null_set(int);
void cnc_mapedsel_td_scenario_init_set(int);
void cnc_mapedsel_td_object_set(int, int, long long);
long long cnc_mapedsel_td_object_get(int, int);
void cnc_mapedsel_td_current_clear(void);
void cnc_mapedsel_td_current_add(int);
void cnc_mapedsel_td_base_add_node(int, long long);
void cnc_mapedsel_td_base_clear(void);
void cnc_mapedsel_td_player_set(int);
void *cnc_mapedsel_td_new_gadget(int);
void cnc_mapedsel_td_destroy_gadget(void *);
void cnc_mapedsel_td_set_button(void *, int, void *);
void cnc_mapedsel_td_set_field(void *, int, long long);
void cnc_mapedsel_td_verify_house_set(int);
void cnc_mapedsel_td_scen_player_set(int);
void cnc_mapedsel_td_buttons_set(int);
}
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
static long long obj_idx(ObjectClass *o) { return o ? o->Idx : -1; }
static void snap_cpp(MapEditClass *m, long long *out) {
    MapedselTdStubRecord *r = CNC_MAPEDSEL_TD_Record_Get();
    memset(out, 0, 130 * sizeof(long long));
    if (m) {
        out[0] = CurrentObject.Count();
        out[1] = CurrentObject.Count() ? obj_idx(CurrentObject[0]) : -1;
        out[2] = obj_idx(m->GrabbedObject);
        out[3] = m->GrabOffset;
        out[4] = m->ZoneCell;
        out[5] = (long long)m->TacticalCoord;
        out[6] = m->TacPixelX; out[7] = m->TacPixelY;
        out[8] = m->TacLeptonWidth; out[9] = m->TacLeptonHeight;
        GadgetClass *gadgets[14] = {m->GDIButton, m->NODButton, m->NeutralButton,
            m->Multi1Button, m->Multi2Button, m->Multi3Button, m->Multi4Button,
            m->MissionList, m->HealthGauge, m->FacingDial, m->MapArea,
            m->HealthText, m->BaseGauge, m->BaseLabel};
        for (int i = 0; i < 14; i++) {
            if (gadgets[i]) {
                out[12 + i] = gadgets[i]->SelectedIndex;
                out[26 + i] = gadgets[i]->Value;
                out[40 + i] = gadgets[i]->Direction;
                out[54 + i] = gadgets[i]->OnOff;
            }
        }
    }
    out[68] = ScenarioInit;
    out[69] = hash_cstr(MapEditClass::HealthBuf);
    out[70] = r->SelectCalls; out[71] = r->LastSelectedIdx;
    out[72] = r->UnselectCalls; out[73] = r->SetTacticalCalls;
    out[74] = r->LastTacticalCoord; out[75] = r->ScenarioInitAtTactical;
    out[76] = r->DefaultMouseCalls; out[77] = r->LastDefaultMouse;
    out[78] = r->OverrideMouseCalls; out[79] = r->LastOverrideMouse;
    out[80] = r->HidClearCalls; out[81] = r->FlagRedrawCalls;
    out[82] = r->LastFlagRedraw;
    out[83] = r->ClickCellCalcCalls; out[84] = r->LastClickX; out[85] = r->LastClickY;
    out[86] = r->CellObjectCalls; out[87] = r->NextObjectCalls;
    out[88] = r->AddButtonCalls; out[89] = hash_seq(r->AddSeq, r->AddSeqLen);
    out[90] = r->RemoveButtonCalls; out[91] = hash_seq(r->RemoveSeq, r->RemoveSeqLen);
    out[92] = r->MarkCalls; out[93] = r->LastMark; out[94] = r->LastMarkIdx;
    out[95] = r->CanEnterCalls; out[96] = r->LastCanEnterCell;
    out[97] = r->SpotFreeCalls; out[98] = r->ClosestCalls;
    out[99] = r->ClearOccupyCalls; out[100] = r->LastClearOccupyCoord;
    out[101] = r->SetOccupyCalls; out[102] = r->LastSetOccupyCoord;
    out[103] = r->PlayerHouseIdx; out[104] = r->HouseNullLast;
    out[105] = r->BaseIsNodeCalls; out[106] = r->BaseGetNodeCalls;
    out[107] = Base.NodeCount > 0 ? Base.Nodes[0].Coord : 0;
    out[108] = r->VerifyHouseCalls; out[109] = r->LastVerifyHouse;
    out[110] = r->SetHouseButtonsCalls; out[111] = r->LastSetHouseButtonsHouse;
    out[112] = r->LastSetHouseButtonsBase;
    out[113] = ScenPlayer;
    out[114] = MouseClass::Buttons ? 0 : 1;
}
static MapEditClass *make_cpp(void) {
    static unsigned char buf[sizeof(MapEditClass)];
    memset(buf, 0, sizeof(buf));
    return new (buf) MapEditClass;
}
static GadgetClass *gadgets_cpp[14];
static void *gadgets_rs[14];
static void setup_gadgets(MapEditClass *cm, void *rm) {
    for (int i = 0; i < 14; i++) {
        gadgets_cpp[i] = new GadgetClass;
        gadgets_cpp[i]->Id = i + 1;
        gadgets_rs[i] = cnc_mapedsel_td_new_gadget(i + 1);
    }
    cm->GDIButton = gadgets_cpp[0]; cm->NODButton = gadgets_cpp[1];
    cm->NeutralButton = gadgets_cpp[2]; cm->Multi1Button = gadgets_cpp[3];
    cm->Multi2Button = gadgets_cpp[4]; cm->Multi3Button = gadgets_cpp[5];
    cm->Multi4Button = gadgets_cpp[6]; cm->MissionList = gadgets_cpp[7];
    cm->HealthGauge = gadgets_cpp[8]; cm->FacingDial = gadgets_cpp[9];
    cm->MapArea = gadgets_cpp[10]; cm->HealthText = gadgets_cpp[11];
    cm->BaseGauge = gadgets_cpp[12]; cm->BaseLabel = gadgets_cpp[13];
    for (int i = 0; i < 14; i++) cnc_mapedsel_td_set_button(rm, i, gadgets_rs[i]);
}
static void free_gadgets(void) {
    for (int i = 0; i < 14; i++) {
        delete gadgets_cpp[i];
        cnc_mapedsel_td_destroy_gadget(gadgets_rs[i]);
    }
}
static void compare(const char *tag, MapEditClass *cm, void *rm) {
    long long a[130], b[130];
    snap_cpp(cm, a);
    memset(b, 0, sizeof(b));
    cnc_mapedsel_td_snapshot(rm, b, 130);
    char msg[160];
    for (int i = 0; i < 130; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_MAPEDSEL_TD_Record_Reset();
    cnc_mapedsel_td_record_reset();
}
static void obj_both(int idx, int field, long long value) {
    CNC_MAPEDSEL_TD_Object_Set(idx, field, value);
    cnc_mapedsel_td_object_set(idx, field, value);
}
static void current_add_both(int idx) {
    CNC_MAPEDSEL_TD_Current_Add(idx);
    cnc_mapedsel_td_current_add(idx);
}
static void base_add_both(int idx, long long cell) {
    CNC_MAPEDSEL_TD_Base_Add_Node(idx, cell);
    cnc_mapedsel_td_base_add_node(idx, cell);
}
int main(void) {
    // Select_Object: miss with empty current, miss with current, hit, same-object.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedsel_td_new();
        setup_gadgets(cm, rm);
        cm->TacPixelX = 10; cm->TacPixelY = 20;
        cnc_mapedsel_td_set_field(rm, 2, 10); cnc_mapedsel_td_set_field(rm, 3, 20);
        CNC_MAPEDSEL_TD_Mouse_Set(100, 100); cnc_mapedsel_td_mouse_set(100, 100);
        CNC_MAPEDSEL_TD_ClickCell_Set(0x0203); cnc_mapedsel_td_click_cell_set(0x0203);
        CNC_MAPEDSEL_TD_CellObject_Set(-1); cnc_mapedsel_td_cell_object_set(-1);
        CHECK(cm->Select_Object() == -1, "sel-miss-cpp");
        CHECK(cnc_mapedsel_td_select_object(rm) == -1, "sel-miss-rust");
        compare("sel-miss-empty", cm, rm);

        current_add_both(2);
        CHECK(cm->Select_Object() == -1, "sel-miss2-cpp");
        CHECK(cnc_mapedsel_td_select_object(rm) == -1, "sel-miss2-rust");
        compare("sel-miss-current", cm, rm);

        // Hit a techno unit (idx3): popup fills unit controls.
        obj_both(3, 3, 1);          // IsTechno
        obj_both(3, 2, RTTI_UNIT);  // RTTI
        obj_both(3, 11, RTTI_UNITTYPE);
        obj_both(3, 5, MISSION_HUNT);
        obj_both(3, 6, 128);        // HealthRatio
        obj_both(3, 1, 256);        // Strength
        obj_both(3, 8, 5);          // PrimaryFacing
        obj_both(3, 7, HOUSE_GOOD);
        current_add_both(2);
        CNC_MAPEDSEL_TD_CellObject_Set(3); cnc_mapedsel_td_cell_object_set(3);
        CHECK(cm->Select_Object() == 0, "sel-hit-cpp");
        CHECK(cnc_mapedsel_td_select_object(rm) == 0, "sel-hit-rust");
        compare("sel-hit", cm, rm);
        CHECK(strcmp(MapEditClass::HealthBuf, "256") == 0, "healthbuf");

        // Same object again: no reselect work.
        CHECK(cm->Select_Object() == 0, "sel-same-cpp");
        CHECK(cnc_mapedsel_td_select_object(rm) == 0, "sel-same-rust");
        compare("sel-same", cm, rm);
        free_gadgets();
        cnc_mapedsel_td_destroy(rm);
    }
    // Select_Next: scrolls tactical view to the next object.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedsel_td_new();
        setup_gadgets(cm, rm);
        // obj2 at cell (10,20), obj4 (next, non-techno) at cell (100,5).
        obj_both(2, 0, (long long)XY_Coord((LEPTON)(10*256+128), (LEPTON)(20*256+128)));
        obj_both(4, 0, (long long)XY_Coord((LEPTON)(100*256), (LEPTON)(5*256)));
        obj_both(4, 3, 0);
        cm->TacLeptonWidth = (LEPTON)(24*256); cm->TacLeptonHeight = (LEPTON)(18*256);
        cnc_mapedsel_td_set_field(rm, 4, 24*256); cnc_mapedsel_td_set_field(rm, 5, 18*256);
        cm->TacticalCoord = XY_Coord(0,0); cnc_mapedsel_td_set_field(rm, 1, 0);
        current_add_both(2);
        CNC_MAPEDSEL_TD_NextObject_Set(4); cnc_mapedsel_td_next_object_set(4);
        cm->Select_Next(); cnc_mapedsel_td_select_next(rm);
        compare("sel-next", cm, rm);
        CHECK(cm->TacticalCoord == (long long)XY_Coord((LEPTON)(77<<8), 0), "tactical-expected");
        free_gadgets();
        cnc_mapedsel_td_destroy(rm);
    }
    // Popup_Controls: building with turret, building without, non-techno.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedsel_td_new();
        setup_gadgets(cm, rm);
        obj_both(5, 3, 1); obj_both(5, 2, RTTI_BUILDING); obj_both(5, 11, RTTI_BUILDINGTYPE);
        obj_both(5, 12, 1); obj_both(5, 9, 1); obj_both(5, 10, 0);
        obj_both(5, 6, 64); obj_both(5, 1, 100); obj_both(5, 8, 3); obj_both(5, 7, HOUSE_BAD);
        current_add_both(5);
        cm->Popup_Controls(); cnc_mapedsel_td_popup_controls(rm);
        compare("popup-building-turret", cm, rm);
        CHECK(strcmp(MapEditClass::HealthBuf, "100") == 0, "healthbuf-bldg");

        obj_both(5, 12, 0);
        cm->Popup_Controls(); cnc_mapedsel_td_popup_controls(rm);
        compare("popup-building-noturret", cm, rm);

        obj_both(5, 3, 0);
        cm->Popup_Controls(); cnc_mapedsel_td_popup_controls(rm);
        compare("popup-nontechno", cm, rm);
        free_gadgets();
        cnc_mapedsel_td_destroy(rm);
    }
    // Grab_Object + Move_Grabbed_Object: infantry paths.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedsel_td_new();
        setup_gadgets(cm, rm);
        long long coord2 = (long long)XY_Coord((LEPTON)(10*256+128), (LEPTON)(20*256+128));
        obj_both(2, 0, coord2);
        cm->ZoneCell = 5125; cnc_mapedsel_td_set_field(rm, 0, 5125);
        current_add_both(2);
        cm->Grab_Object(); cnc_mapedsel_td_grab_object(rm);
        compare("grab", cm, rm);

        obj_both(7, 4, 1); obj_both(7, 0, 0x00030004LL);
        cnc_mapedsel_td_set_field(rm, 7, 7);
        cnc_mapedsel_td_current_add(7);
        CNC_MAPEDSEL_TD_Current_Add(7);
        cm->GrabbedObject = CurrentObject[CurrentObject.Count() - 1];
        CNC_MAPEDSEL_TD_Mouse_Set(50, 60); cnc_mapedsel_td_mouse_set(50, 60);
        CNC_MAPEDSEL_TD_PixelCoord_Set(0x00090009LL); cnc_mapedsel_td_pixel_coord_set(0x00090009LL);
        CNC_MAPEDSEL_TD_SpotFree_Set(1); cnc_mapedsel_td_spot_free_set(1);
        CNC_MAPEDSEL_TD_ClosestSpot_Set(0x000A000ALL); cnc_mapedsel_td_closest_spot_set(0x000A000ALL);
        CHECK(cm->Move_Grabbed_Object() == 0, "move-inf-cpp");
        CHECK(cnc_mapedsel_td_move_grabbed_object(rm) == 0, "move-inf-rust");
        compare("move-inf-ok", cm, rm);
        CHECK(CNC_MAPEDSEL_TD_Object_Get(7, 0) == 0x000A000ALL, "inf-coord-cpp");
        CHECK(cnc_mapedsel_td_object_get(7, 0) == 0x000A000ALL, "inf-coord-rust");

        CNC_MAPEDSEL_TD_SpotFree_Set(0); cnc_mapedsel_td_spot_free_set(0);
        CHECK(cm->Move_Grabbed_Object() == -1, "move-inf-fail-cpp");
        CHECK(cnc_mapedsel_td_move_grabbed_object(rm) == -1, "move-inf-fail-rust");
        compare("move-inf-fail", cm, rm);
        CHECK(CNC_MAPEDSEL_TD_Object_Get(7, 0) == 0x000A000ALL, "inf-coord-kept-cpp");
        CHECK(cnc_mapedsel_td_object_get(7, 0) == 0x000A000ALL, "inf-coord-kept-rust");
        free_gadgets();
        cnc_mapedsel_td_destroy(rm);
    }
    // Move_Grabbed_Object: building (whole coord + base node) and blocked.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedsel_td_new();
        setup_gadgets(cm, rm);
        obj_both(8, 3, 1); obj_both(8, 4, 0); obj_both(8, 2, RTTI_BUILDING);
        obj_both(8, 0, 0);
        cm->ZoneCell = 5125; cnc_mapedsel_td_set_field(rm, 0, 5125);
        cm->GrabOffset = 5; cnc_mapedsel_td_set_field(rm, 6, 5);
        CNC_MAPEDSEL_TD_Current_Add(8);
        cm->GrabbedObject = CurrentObject[0];
        cnc_mapedsel_td_set_field(rm, 7, 8);
        cnc_mapedsel_td_current_add(8);
        base_add_both(8, 999);
        CNC_MAPEDSEL_TD_CanEnter_Set(0); cnc_mapedsel_td_can_enter_set(0);
        CHECK(cm->Move_Grabbed_Object() == 0, "move-bldg-cpp");
        CHECK(cnc_mapedsel_td_move_grabbed_object(rm) == 0, "move-bldg-rust");
        compare("move-bldg-ok", cm, rm);
        long long want_coord = (long long)XY_Coord((LEPTON)(10*256), (LEPTON)(20*256));
        CHECK(CNC_MAPEDSEL_TD_Object_Get(8, 0) == want_coord, "bldg-coord-cpp");
        CHECK(cnc_mapedsel_td_object_get(8, 0) == want_coord, "bldg-coord-rust");

        CNC_MAPEDSEL_TD_CanEnter_Set(1); cnc_mapedsel_td_can_enter_set(1);
        CHECK(cm->Move_Grabbed_Object() == -1, "move-bldg-blocked-cpp");
        CHECK(cnc_mapedsel_td_move_grabbed_object(rm) == -1, "move-bldg-blocked-rust");
        compare("move-bldg-blocked", cm, rm);
        free_gadgets();
        cnc_mapedsel_td_destroy(rm);
    }
    // Popup_Controls TD house buttons: mplayer + verify ok + Buttons set.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedsel_td_new();
        setup_gadgets(cm, rm);
        obj_both(6, 3, 1); obj_both(6, 2, RTTI_UNIT); obj_both(6, 11, RTTI_UNITTYPE);
        obj_both(6, 6, 10); obj_both(6, 1, 50); obj_both(6, 8, 2); obj_both(6, 7, HOUSE_GOOD);
        current_add_both(6);
        CNC_MAPEDSEL_TD_VerifyHouse_Set(1); cnc_mapedsel_td_verify_house_set(1);
        CNC_MAPEDSEL_TD_ScenPlayer_Set(SCEN_PLAYER_MPLAYER); cnc_mapedsel_td_scen_player_set(SCEN_PLAYER_MPLAYER);
        CNC_MAPEDSEL_TD_Buttons_Set(0); cnc_mapedsel_td_buttons_set(0);
        MouseClass::Buttons = gadgets_cpp[0];
        cm->Popup_Controls(); cnc_mapedsel_td_popup_controls(rm);
        compare("popup-mplayer-house", cm, rm);
        CNC_MAPEDSEL_TD_ScenPlayer_Set(SCEN_PLAYER_GDI); cnc_mapedsel_td_scen_player_set(SCEN_PLAYER_GDI);
        cm->Popup_Controls(); cnc_mapedsel_td_popup_controls(rm);
        compare("popup-gdi-house", cm, rm);
        free_gadgets();
        cnc_mapedsel_td_destroy(rm);
    }
    // Change_House: guards and success paths.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedsel_td_new();
        setup_gadgets(cm, rm);
        CHECK(cm->Change_House(HOUSE_BAD) == false, "ch-no-current-cpp");
        CHECK(cnc_mapedsel_td_change_house(rm, HOUSE_BAD) == 0, "ch-no-current-rust");
        compare("ch-empty", cm, rm);

        obj_both(9, 3, 0);
        current_add_both(9);
        CHECK(cm->Change_House(HOUSE_BAD) == false, "ch-nontechno-cpp");
        CHECK(cnc_mapedsel_td_change_house(rm, HOUSE_BAD) == 0, "ch-nontechno-rust");
        compare("ch-nontechno", cm, rm);

        CNC_MAPEDSEL_TD_Record_Reset(); cnc_mapedsel_td_record_reset();
        obj_both(9, 3, 1); obj_both(9, 2, RTTI_BUILDING);
        current_add_both(9);
        base_add_both(9, 42);
        CHECK(cm->Change_House(HOUSE_BAD) == false, "ch-base-node-cpp");
        CHECK(cnc_mapedsel_td_change_house(rm, HOUSE_BAD) == 0, "ch-base-node-rust");
        compare("ch-base", cm, rm);

        CNC_MAPEDSEL_TD_Record_Reset(); cnc_mapedsel_td_record_reset();
        obj_both(9, 3, 1); obj_both(9, 2, RTTI_UNIT);
        current_add_both(9);
        CNC_MAPEDSEL_TD_HouseNull_Set(1); cnc_mapedsel_td_house_null_set(1);
        CHECK(cm->Change_House(HOUSE_BAD) == false, "ch-nullhouse-cpp");
        CHECK(cnc_mapedsel_td_change_house(rm, HOUSE_BAD) == 0, "ch-nullhouse-rust");
        compare("ch-null", cm, rm);

        // TD Change_House rejects when Verify_House fails.
        CHECK(cm->Change_House(HOUSE_BAD) == false, "ch-verify-fail-cpp");
        CHECK(cnc_mapedsel_td_change_house(rm, HOUSE_BAD) == 0, "ch-verify-fail-rust");
        compare("ch-verify-fail", cm, rm);
        CNC_MAPEDSEL_TD_VerifyHouse_Set(1); cnc_mapedsel_td_verify_house_set(1);
        CNC_MAPEDSEL_TD_HouseNull_Set(0); cnc_mapedsel_td_house_null_set(0);
        PlayerPtr = HouseClass::As_Pointer(HOUSE_GOOD); cnc_mapedsel_td_player_set(HOUSE_GOOD);
        CHECK(cm->Change_House(HOUSE_BAD) == true, "ch-ok-cpp");
        CHECK(cnc_mapedsel_td_change_house(rm, HOUSE_BAD) == 1, "ch-ok-rust");
        compare("ch-ok", cm, rm);
        CHECK(CNC_MAPEDSEL_TD_Object_Get(9, 13) == HOUSE_BAD, "ch-house-cpp");
        CHECK(cnc_mapedsel_td_object_get(9, 13) == HOUSE_BAD, "ch-house-rust");
        CHECK(CNC_MAPEDSEL_TD_Object_Get(9, 14) == 0, "ch-owned-cpp");
        CHECK(cnc_mapedsel_td_object_get(9, 14) == 0, "ch-owned-rust");

        CHECK(cm->Change_House(HOUSE_GOOD) == true, "ch-player-cpp");
        CHECK(cnc_mapedsel_td_change_house(rm, HOUSE_GOOD) == 1, "ch-player-rust");
        compare("ch-player", cm, rm);
        CHECK(CNC_MAPEDSEL_TD_Object_Get(9, 14) == 0, "ch-owned2-cpp");
        CHECK(cnc_mapedsel_td_object_get(9, 14) == 0, "ch-owned2-rust");
        free_gadgets();
        cnc_mapedsel_td_destroy(rm);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}

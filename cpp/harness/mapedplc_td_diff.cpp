// Differential test: TIBERIANDAWN/MAPEDPLC.CPP vs Rust (cnc_mapedplc_td_td), over the
// shared closure in cpp/extracted/mapedplc_td (mapedplctdstub.h/.cpp recorder).
// Build: clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED -DENGLISH -DWIN32 -DNDEBUG -D_WINDOWS -D_USRDLL -DTIBERIANDAWN_EXPORTS -Icpp/extracted/mapedplc_td -isystem cpp/win32shim cpp/harness/mapedplc_td_diff.cpp cpp/extracted/mapedplc_td/mapedplc_td.cpp cpp/extracted/mapedplc_td/mapedplctdstub.cpp rust/target/release/libcnc_mapedplc_td_td.a -lpthread -ldl -lm -o /tmp/cnc_mapedplc_td_td_diff
#define private public
#define protected public
#include "mapedplctdstub.h"
#undef protected
#undef private
#include <cstdio>
#include <cstdint>
#include <cstring>
#include <new>
extern "C" {
void *cnc_mapedplc_td_new(void);
void cnc_mapedplc_td_destroy(void *);
int cnc_mapedplc_td_placement_dialog(void *);
void cnc_mapedplc_td_start_placement(void *);
int cnc_mapedplc_td_place_object(void *);
void cnc_mapedplc_td_cancel_placement(void *);
void cnc_mapedplc_td_place_next(void *);
void cnc_mapedplc_td_place_prev(void *);
void cnc_mapedplc_td_place_next_category(void *);
void cnc_mapedplc_td_place_prev_category(void *);
void cnc_mapedplc_td_place_home(void *);
void cnc_mapedplc_td_toggle_house(void *);
void cnc_mapedplc_td_set_house_buttons(void *, int, int);
void cnc_mapedplc_td_start_trigger_placement(void *);
void cnc_mapedplc_td_stop_trigger_placement(void *);
void cnc_mapedplc_td_place_trigger(void *);
void cnc_mapedplc_td_start_base_building(void *);
void cnc_mapedplc_td_cancel_base_building(void *);
void cnc_mapedplc_td_build_base_to(void *, int);
void cnc_mapedplc_td_clear_list(void *);
void cnc_mapedplc_td_snapshot(void *, long long *, int);
void cnc_mapedplc_td_record_reset(void);
void cnc_mapedplc_td_type_count_set(int, int);
void cnc_mapedplc_td_object_set(int, int, long long);
void cnc_mapedplc_td_object_occupy_set(int, int, long long);
void cnc_mapedplc_td_object_name_set(int, const char *);
void cnc_mapedplc_td_input_set(int, int);
void cnc_mapedplc_td_list_index_set(int);
void cnc_mapedplc_td_cell_set(int, int, long long);
void cnc_mapedplc_td_pooled_set(int, int, long long);
void cnc_mapedplc_td_base_node_set(int, int, long long);
void cnc_mapedplc_td_base_house_set(int);
void cnc_mapedplc_td_base_built_set(int, int);
void cnc_mapedplc_td_scen_percent_set(int);
void cnc_mapedplc_td_verify_house_set(int);
void cnc_mapedplc_td_cycle_house_set(int);
void cnc_mapedplc_td_house_null_set(int);
void cnc_mapedplc_td_can_enter_set(int);
void cnc_mapedplc_td_spot_free_set(int);
void cnc_mapedplc_td_closest_spot_set(long long);
void cnc_mapedplc_td_pixel_coord_set(long long);
void cnc_mapedplc_td_cell_object_set(int);
void cnc_mapedplc_td_click_cell_set(int);
void cnc_mapedplc_td_mouse_set(int, int);
void cnc_mapedplc_td_find_or_make_set(int);
void cnc_mapedplc_td_trigger_set(int, int);
void cnc_mapedplc_td_cur_trigger_set(int);
void cnc_mapedplc_td_overpass_set(int);
void cnc_mapedplc_td_set_field(void *, int, long long);
void *cnc_mapedplc_td_new_list(void);
void cnc_mapedplc_td_destroy_list(void *);
void cnc_mapedplc_td_set_house_list(void *, void *);
void cnc_mapedplc_td_scenplayer_set(int);
void cnc_mapedplc_td_gadget_set(int, int);
}
static int checks = 0, failures = 0;
#define CHECK(cond, msg) do { checks++; if (!(cond)) { failures++; printf("FAIL [%s] %s\n", msg, #cond); } } while (0)
static long long hash_cstr(const char *s) {
    if (!s) return 0;
    unsigned long long h = 5381;
    for (const unsigned char *p = (const unsigned char *)s; *p; p++) h = h * 33 + *p;
    return (long long)h;
}
static long long obj_table_index(ObjectTypeClass const *o) {
    if (!o) return -1;
    extern TemplateTypeClass ObjectTableForIndex[];
    (void)o;
    return -2;
}
static void snap_cpp(MapEditClass *m, long long *out) {
    MapedplcTdStubRecord *r = CNC_MAPEDPLC_TD_Record_Get();
    memset(out, 0, 180 * sizeof(long long));
    if (m) {
        out[0] = m->ObjCount; out[1] = m->LastChoice; out[2] = m->LastHouse;
        out[3] = m->PendingHouse; out[4] = m->BaseBuilding;
        out[5] = m->PendingObject ? (long long)(m->PendingObject - (ObjectTypeClass const *)nullptr) : -1;
        // PendingObject index via Objects[] identity search below.
        out[5] = -1;
        for (int i = 0; i < m->ObjCount; i++)
            if (m->Objects[i] == m->PendingObject) out[5] = i;
        if (!m->PendingObject && out[5] < 0) {
            // PendingObject may point at the type table directly.
            out[5] = -1;
        }
        out[6] = m->PendingObjectPtr ? 0 : 1;
        if (m->PendingObjectPtr) {
            out[7] = m->PendingObjectPtr->TemplateIdx;
            out[8] = (long long)m->PendingObjectPtr->Coord;
            out[9] = m->PendingObjectPtr->IsTechnoFlag ? 1 : 0;
            HouseClass *h = ((TechnoClass *)m->PendingObjectPtr)->House;
            out[10] = h ? h->Idx : -1;
        } else {
            out[7] = -1; out[10] = -1;
        }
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
        out[156] = cell0->Trigger ? cell0->Trigger->Idx : -1;
        out[157] = -1;
        for (int i = 0; i < 8; i++) {
            // occupier identity vs pooled table not visible; use Idx
            if (cell0->Occupier && cell0->Occupier->Idx == i &&
                cell0->Occupier == nullptr) out[157] = i;
        }
        out[157] = cell0->Occupier ? cell0->Occupier->Idx : -1;
        if (Base.Nodes.Count() > 0) {
            out[158] = Base.Nodes[0].Type; out[159] = (long long)Base.Nodes[0].Coord;
        }
        if (Base.Nodes.Count() > 1) {
            out[160] = Base.Nodes[1].Type; out[161] = (long long)Base.Nodes[1].Coord;
        }
        out[165] = (m->PendingObjectPtr && m->PendingObjectPtr->Trigger)
            ? m->PendingObjectPtr->Trigger->Idx : -1;
        out[166] = r->ListCurrentIndex; out[167] = r->InputPos;
        out[168] = m->TacLeptonWidth; out[169] = m->TacLeptonHeight;
    }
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
    for (int i = 0; i < 10; i++) out[170 + i] = GadgetTable[i].OnOff;
}
static MapEditClass *make_cpp(void) {
    static unsigned char buf[sizeof(MapEditClass)];
    memset(buf, 0, sizeof(buf));
    return new (buf) MapEditClass;
}
static void compare(const char *tag, MapEditClass *cm, void *rm) {
    long long a[180], b[180];
    snap_cpp(cm, a);
    memset(b, 0, sizeof(b));
    cnc_mapedplc_td_snapshot(rm, b, 180);
    char msg[160];
    for (int i = 0; i < 180; i++) {
        snprintf(msg, sizeof(msg), "%s snapshot[%d] cpp=%lld rust=%lld", tag, i, a[i], b[i]);
        CHECK(a[i] == b[i], msg);
    }
}
static void reset_both(void) {
    CNC_MAPEDPLC_TD_Record_Reset();
    cnc_mapedplc_td_record_reset();
}
static void type_counts_both(void) {
    int counts[9] = {2, 1, 0, 1, 2, 1, 0, 2, 1};
    for (int i = 0; i < 9; i++) {
        CNC_MAPEDPLC_TD_TypeCount_Set(i, counts[i]);
        cnc_mapedplc_td_type_count_set(i, counts[i]);
    }
}
static void obj_both(int idx, int field, long long value) {
    CNC_MAPEDPLC_TD_Object_Set(idx, field, value);
    cnc_mapedplc_td_object_set(idx, field, value);
}
static void occupy_both(int idx, int pos, long long value) {
    CNC_MAPEDPLC_TD_Object_Occupy_Set(idx, pos, value);
    cnc_mapedplc_td_object_occupy_set(idx, pos, value);
}
static void name_both(int idx, const char *name) {
    CNC_MAPEDPLC_TD_Object_Name_Set(idx, name);
    cnc_mapedplc_td_object_name_set(idx, name);
}
static void pooled_both(int idx, int field, long long value) {
    CNC_MAPEDPLC_TD_Pooled_Set(idx, field, value);
    cnc_mapedplc_td_pooled_set(idx, field, value);
}
static void setup_objects_both(void) {
    type_counts_both();
    obj_both(0, 0, RTTI_TEMPLATETYPE); obj_both(0, 1, 5); obj_both(0, 2, 2);
    occupy_both(0, 0, 0); occupy_both(0, 1, 1); occupy_both(0, 2, 64); occupy_both(0, 3, 65);
    name_both(0, "TemplateA");
    obj_both(1, 0, RTTI_TEMPLATETYPE); obj_both(1, 1, 6); obj_both(1, 2, 1);
    occupy_both(1, 0, 0); name_both(1, "TemplateB");
    obj_both(2, 0, RTTI_OVERLAYTYPE); obj_both(2, 3, 1); name_both(2, "OverlayA");
    obj_both(3, 0, RTTI_TERRAINTYPE); name_both(3, "TerrainA");
    obj_both(4, 0, RTTI_UNITTYPE); name_both(4, "UnitA");
    obj_both(5, 0, RTTI_UNITTYPE); obj_both(5, 4, 1); name_both(5, "UnitB");
    obj_both(6, 0, RTTI_INFANTRYTYPE); name_both(6, "InfantryA");
    obj_both(7, 0, RTTI_BUILDINGTYPE); obj_both(7, 1, 3); name_both(7, "BuildingA");
    obj_both(8, 0, RTTI_BUILDINGTYPE); obj_both(8, 1, 4); name_both(8, "BuildingB");
    obj_both(9, 0, RTTI_AIRCRAFTTYPE); name_both(9, "AircraftA");
    pooled_both(4, 0, 1); pooled_both(4, 2, HOUSE_BAD);
    pooled_both(6, 0, 1);
    pooled_both(7, 0, 1);
}
static void pending_ptr_both(MapEditClass *cm, void *rm, int obj_idx) {
    cm->PendingObjectPtr = cm->PendingObject->Create_One_Of(
        HouseClass::As_Pointer(cm->PendingHouse));
    cnc_mapedplc_td_set_field(rm, 11, obj_idx);
    cnc_mapedplc_td_set_field(rm, 12, obj_idx);
    cm->PendingObject = cm->Objects[obj_idx];
}
static void gadgets_both(void) {
    for (int i = 0; i < 10; i++) {
        CNC_MAPEDPLC_TD_Gadget_Set(i, 100 + i);
        cnc_mapedplc_td_gadget_set(i, 100 + i);
    }
}
int main(void) {
    // Start_Placement normal mode.
    {
        reset_both(); setup_objects_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->LastChoice = 4; cm->LastHouse = HOUSE_BAD;
        cnc_mapedplc_td_set_field(rm, 0, 4); cnc_mapedplc_td_set_field(rm, 1, HOUSE_BAD);
        cm->Start_Placement(); cnc_mapedplc_td_start_placement(rm);
        compare("start-placement", cm, rm);
        CHECK(cm->PendingObject == cm->Objects[4], "start-pending-cpp");
        cnc_mapedplc_td_destroy(rm);
    }
    // Start_Placement base-building clamps to first building.
    {
        reset_both(); setup_objects_both();
        CNC_MAPEDPLC_TD_BaseHouse_Set(HOUSE_GOOD); cnc_mapedplc_td_base_house_set(HOUSE_GOOD);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->BaseBuilding = 1; cnc_mapedplc_td_set_field(rm, 3, 1);
        cm->LastChoice = 0; cm->LastHouse = HOUSE_BAD;
        cnc_mapedplc_td_set_field(rm, 0, 0); cnc_mapedplc_td_set_field(rm, 1, HOUSE_BAD);
        cm->Start_Placement(); cnc_mapedplc_td_start_placement(rm);
        compare("start-placement-base", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    // Start_Placement with Create_One_Of failing: message box path.
    {
        reset_both(); setup_objects_both();
        obj_both(4, 4, 1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->LastChoice = 4; cm->LastHouse = HOUSE_BAD;
        cnc_mapedplc_td_set_field(rm, 0, 4); cnc_mapedplc_td_set_field(rm, 1, HOUSE_BAD);
        cm->Start_Placement(); cnc_mapedplc_td_start_placement(rm);
        compare("start-placement-fail", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    // Placement_Dialog TD: house buttons + Verify/Cycle, nav, ESC.
    {
        reset_both(); setup_objects_both(); gadgets_both();
        CNC_MAPEDPLC_TD_VerifyHouse_Set(1); cnc_mapedplc_td_verify_house_set(1);
        int keys[] = {KN_RIGHT, (101 | KN_BUTTON), KN_ESC};
        for (int i = 0; i < 3; i++) {
            CNC_MAPEDPLC_TD_Input_Set(i, keys[i]);
            cnc_mapedplc_td_input_set(i, keys[i]);
        }
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        int rc_cpp = cm->Placement_Dialog();
        int rc_rs = cnc_mapedplc_td_placement_dialog(rm);
        CHECK(rc_cpp == -1, "dialog-esc-cpp");
        CHECK(rc_rs == -1, "dialog-esc-rust");
        compare("dialog-td-nav", cm, rm);
        CHECK(cm->LastHouse == HOUSE_BAD, "dialog-house-cpp");
        cnc_mapedplc_td_destroy(rm);
    }
    // Placement_Dialog: OK via KN_RETURN.
    {
        reset_both(); setup_objects_both(); gadgets_both();
        CNC_MAPEDPLC_TD_VerifyHouse_Set(1); cnc_mapedplc_td_verify_house_set(1);
        CNC_MAPEDPLC_TD_Input_Set(0, KN_RETURN); cnc_mapedplc_td_input_set(0, KN_RETURN);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        CHECK(cm->Placement_Dialog() == 0, "dialog-ok-cpp");
        CHECK(cnc_mapedplc_td_placement_dialog(rm) == 0, "dialog-ok-rust");
        compare("dialog-ok", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    // Placement_Dialog: no objects -> -1 immediately.
    {
        reset_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        CHECK(cm->Placement_Dialog() == -1, "dialog-empty-cpp");
        CHECK(cnc_mapedplc_td_placement_dialog(rm) == -1, "dialog-empty-rust");
        compare("dialog-empty", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    // Place_Object template: occupier can re-enter -> placed.
    {
        reset_both(); setup_objects_both();
        CNC_MAPEDPLC_TD_Overpass_Set(4242); cnc_mapedplc_td_overpass_set(4242);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->Start_Placement(); cnc_mapedplc_td_start_placement(rm);
        // Re-point pending at TemplateA (index 0) with a created ptr.
        cm->PendingObject = cm->Objects[0];
        cm->PendingObjectPtr = cm->PendingObject->Create_One_Of(
            HouseClass::As_Pointer(cm->PendingHouse));
        cnc_mapedplc_td_set_field(rm, 11, 0);
        cnc_mapedplc_td_set_field(rm, 12, 0);
        cm->ZoneCell = 1000; cnc_mapedplc_td_set_field(rm, 4, 1000);
        cm->ZoneOffset = 0; cnc_mapedplc_td_set_field(rm, 5, 0);
        pooled_both(1, 1, 0x1234);
        CNC_MAPEDPLC_TD_Cell_Set(232, 0, 1); cnc_mapedplc_td_cell_set(232, 0, 1);
        CNC_MAPEDPLC_TD_CanEnter_Set(0); cnc_mapedplc_td_can_enter_set(0);
        CHECK(cm->Place_Object() == 0, "place-template-cpp");
        CHECK(cnc_mapedplc_td_place_object(rm) == 0, "place-template-rust");
        compare("place-template", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    // Place_Object template blocked by occupier.
    {
        reset_both(); setup_objects_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->Start_Placement(); cnc_mapedplc_td_start_placement(rm);
        cm->PendingObject = cm->Objects[0];
        cm->PendingObjectPtr = cm->PendingObject->Create_One_Of(
            HouseClass::As_Pointer(cm->PendingHouse));
        cnc_mapedplc_td_set_field(rm, 11, 0);
        cnc_mapedplc_td_set_field(rm, 12, 0);
        cm->ZoneCell = 1000; cnc_mapedplc_td_set_field(rm, 4, 1000);
        CNC_MAPEDPLC_TD_Cell_Set(232, 0, 1); cnc_mapedplc_td_cell_set(232, 0, 1);
        CNC_MAPEDPLC_TD_CanEnter_Set(1); cnc_mapedplc_td_can_enter_set(1);
        CHECK(cm->Place_Object() == -1, "place-template-blocked-cpp");
        CHECK(cnc_mapedplc_td_place_object(rm) == -1, "place-template-blocked-rust");
        compare("place-template-blocked", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    // Place_Object infantry: free spot found / not found.
    {
        reset_both(); setup_objects_both();
        CNC_MAPEDPLC_TD_Mouse_Set(50, 60); cnc_mapedplc_td_mouse_set(50, 60);
        CNC_MAPEDPLC_TD_PixelCoord_Set(0x00090009LL); cnc_mapedplc_td_pixel_coord_set(0x00090009LL);
        CNC_MAPEDPLC_TD_ClosestSpot_Set(0x000A000ALL); cnc_mapedplc_td_closest_spot_set(0x000A000ALL);
        CNC_MAPEDPLC_TD_SpotFree_Set(1); cnc_mapedplc_td_spot_free_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->Start_Placement(); cnc_mapedplc_td_start_placement(rm);
        cm->PendingObject = cm->Objects[6];
        cm->PendingObjectPtr = cm->PendingObject->Create_One_Of(
            HouseClass::As_Pointer(cm->PendingHouse));
        cnc_mapedplc_td_set_field(rm, 11, 6);
        cnc_mapedplc_td_set_field(rm, 12, 6);
        CHECK(cm->Place_Object() == 0, "place-infantry-cpp");
        CHECK(cnc_mapedplc_td_place_object(rm) == 0, "place-infantry-rust");
        compare("place-infantry", cm, rm);
        CNC_MAPEDPLC_TD_SpotFree_Set(0); cnc_mapedplc_td_spot_free_set(0);
        cm->PendingObject = cm->Objects[6];
        cm->PendingObjectPtr = cm->PendingObject->Create_One_Of(
            HouseClass::As_Pointer(cm->PendingHouse));
        cnc_mapedplc_td_set_field(rm, 11, 6);
        cnc_mapedplc_td_set_field(rm, 12, 6);
        CHECK(cm->Place_Object() == -1, "place-infantry-nospot-cpp");
        CHECK(cnc_mapedplc_td_place_object(rm) == -1, "place-infantry-nospot-rust");
        compare("place-infantry-nospot", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    // Place_Object generic unit + overlay tiberium.
    {
        reset_both(); setup_objects_both();
        CNC_MAPEDPLC_TD_Overpass_Set(777); cnc_mapedplc_td_overpass_set(777);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->Start_Placement(); cnc_mapedplc_td_start_placement(rm);
        cm->ZoneCell = 1000; cnc_mapedplc_td_set_field(rm, 4, 1000);
        CHECK(cm->Place_Object() == 0, "place-unit-cpp");
        CHECK(cnc_mapedplc_td_place_object(rm) == 0, "place-unit-rust");
        compare("place-unit", cm, rm);
        cm->PendingObject = cm->Objects[2];
        cm->PendingObjectPtr = cm->PendingObject->Create_One_Of(
            HouseClass::As_Pointer(cm->PendingHouse));
        cnc_mapedplc_td_set_field(rm, 11, 2);
        cnc_mapedplc_td_set_field(rm, 12, 2);
        CHECK(cm->Place_Object() == 0, "place-overlay-cpp");
        CHECK(cnc_mapedplc_td_place_object(rm) == 0, "place-overlay-rust");
        compare("place-overlay", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    // Cancel_Placement deletes the pending object.
    {
        reset_both(); setup_objects_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->Start_Placement(); cnc_mapedplc_td_start_placement(rm);
        cm->Cancel_Placement(); cnc_mapedplc_td_cancel_placement(rm);
        compare("cancel-placement", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    // Place_Next skips Create_One_Of failures; Place_Prev likewise.
    {
        reset_both(); setup_objects_both();
        CNC_MAPEDPLC_TD_VerifyHouse_Set(1); cnc_mapedplc_td_verify_house_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->LastChoice = 4; cm->LastHouse = HOUSE_BAD;
        cnc_mapedplc_td_set_field(rm, 0, 4); cnc_mapedplc_td_set_field(rm, 1, HOUSE_BAD);
        cm->Start_Placement(); cnc_mapedplc_td_start_placement(rm);
        cm->Place_Next(); cnc_mapedplc_td_place_next(rm);
        compare("place-next-skip", cm, rm);
        CHECK(cm->LastChoice == 6, "place-next-choice-cpp");
        cm->Place_Prev(); cnc_mapedplc_td_place_prev(rm);
        compare("place-prev-skip", cm, rm);
        CHECK(cm->LastChoice == 4, "place-prev-choice-cpp");
        cnc_mapedplc_td_destroy(rm);
    }
    // Place_Next/Prev_Category.
    {
        reset_both(); setup_objects_both();
        CNC_MAPEDPLC_TD_VerifyHouse_Set(1); cnc_mapedplc_td_verify_house_set(1);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->LastChoice = 4; cm->LastHouse = HOUSE_BAD;
        cnc_mapedplc_td_set_field(rm, 0, 4); cnc_mapedplc_td_set_field(rm, 1, HOUSE_BAD);
        cm->Start_Placement(); cnc_mapedplc_td_start_placement(rm);
        cm->Place_Next_Category(); cnc_mapedplc_td_place_next_category(rm);
        compare("place-next-cat", cm, rm);
        CHECK(cm->LastChoice == 6, "next-cat-cpp");
        cm->Place_Prev_Category(); cnc_mapedplc_td_place_prev_category(rm);
        compare("place-prev-cat", cm, rm);
        CHECK(cm->LastChoice == 4, "prev-cat-cpp");
        cm->BaseBuilding = 1; cnc_mapedplc_td_set_field(rm, 3, 1);
        cm->Place_Next_Category(); cnc_mapedplc_td_place_next_category(rm);
        compare("place-next-cat-baseguard", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    // Place_Home with Verify_House failing -> Cycle_House.
    {
        reset_both(); setup_objects_both();
        CNC_MAPEDPLC_TD_CycleHouse_Set(HOUSE_BAD); cnc_mapedplc_td_cycle_house_set(HOUSE_BAD);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->LastChoice = 4; cm->LastHouse = HOUSE_GOOD;
        cnc_mapedplc_td_set_field(rm, 0, 4); cnc_mapedplc_td_set_field(rm, 1, HOUSE_GOOD);
        cm->Start_Placement(); cnc_mapedplc_td_start_placement(rm);
        cm->Place_Home(); cnc_mapedplc_td_place_home(rm);
        compare("place-home-cycle", cm, rm);
        CHECK(cm->LastChoice == 0 && cm->LastHouse == HOUSE_BAD, "place-home-cpp");
        cnc_mapedplc_td_destroy(rm);
    }
    // Toggle_House: techno cycles, non-techno and base-building return.
    {
        reset_both(); setup_objects_both();
        CNC_MAPEDPLC_TD_CycleHouse_Set(HOUSE_BAD); cnc_mapedplc_td_cycle_house_set(HOUSE_BAD);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->LastChoice = 4; cm->LastHouse = HOUSE_GOOD;
        cnc_mapedplc_td_set_field(rm, 0, 4); cnc_mapedplc_td_set_field(rm, 1, HOUSE_GOOD);
        cm->Start_Placement(); cnc_mapedplc_td_start_placement(rm);
        pooled_both(4, 2, HOUSE_GOOD);
        cm->Toggle_House(); cnc_mapedplc_td_toggle_house(rm);
        compare("toggle-house", cm, rm);
        CHECK(cm->PendingHouse == HOUSE_BAD, "toggle-pending-cpp");
        pooled_both(4, 0, 0);
        cm->PendingObjectPtr = cm->PendingObject->Create_One_Of(
            HouseClass::As_Pointer(cm->PendingHouse));
        cnc_mapedplc_td_set_field(rm, 12, 4);
        cm->Toggle_House(); cnc_mapedplc_td_toggle_house(rm);
        compare("toggle-nontecho", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    // Set_House_Buttons TD: Extract_Gadget by id, Turn_On/Off per house.
    {
        reset_both(); setup_objects_both(); gadgets_both();
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->Set_House_Buttons(HOUSE_BAD, 0, 100);
        cnc_mapedplc_td_set_house_buttons(rm, HOUSE_BAD, 100);
        compare("set-house-buttons", cm, rm);
        CHECK(GadgetTable[1].OnOff == 1, "set-house-on-cpp");
        cnc_mapedplc_td_destroy(rm);
    }
    // Trigger placement start/stop + Place_Trigger TD branches.
    {
        reset_both(); setup_objects_both();
        CNC_MAPEDPLC_TD_Mouse_Set(50, 60); cnc_mapedplc_td_mouse_set(50, 60);
        CNC_MAPEDPLC_TD_ClickCell_Set(300); cnc_mapedplc_td_click_cell_set(300);
        CNC_MAPEDPLC_TD_CellObject_Set(2); cnc_mapedplc_td_cell_object_set(2);
        CNC_MAPEDPLC_TD_Trigger_Set(3, 1001); cnc_mapedplc_td_trigger_set(3, 1001);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->CurTrigger = &TriggerTable[3];
        cnc_mapedplc_td_set_field(rm, 10, 3);
        cm->Start_Trigger_Placement(); cnc_mapedplc_td_start_trigger_placement(rm);
        compare("trigger-start", cm, rm);
        cm->Place_Trigger(); cnc_mapedplc_td_place_trigger(rm);
        compare("trigger-place-object", cm, rm);
        CNC_MAPEDPLC_TD_CellObject_Set(-1); cnc_mapedplc_td_cell_object_set(-1);
        CNC_MAPEDPLC_TD_Trigger_Set(3, 5); cnc_mapedplc_td_trigger_set(3, 5);
        cm->Place_Trigger(); cnc_mapedplc_td_place_trigger(rm);
        compare("trigger-place-cell", cm, rm);
        cm->Stop_Trigger_Placement(); cnc_mapedplc_td_stop_trigger_placement(rm);
        compare("trigger-stop", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    // Build_Base_To: dismantle built, build to percent, unlimbo failure.
    {
        reset_both(); setup_objects_both();
        CNC_MAPEDPLC_TD_BaseNode_Set(0, 3, 1000); cnc_mapedplc_td_base_node_set(0, 3, 1000);
        CNC_MAPEDPLC_TD_BaseNode_Set(1, 4, 1001); cnc_mapedplc_td_base_node_set(1, 4, 1001);
        CNC_MAPEDPLC_TD_BaseNode_Set(2, 5, 1002); cnc_mapedplc_td_base_node_set(2, 5, 1002);
        CNC_MAPEDPLC_TD_BaseBuilt_Set(0, 1); cnc_mapedplc_td_base_built_set(0, 1);
        CNC_MAPEDPLC_TD_BaseHouse_Set(HOUSE_GOOD); cnc_mapedplc_td_base_house_set(HOUSE_GOOD);
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->Build_Base_To(50); cnc_mapedplc_td_build_base_to(rm, 50);
        compare("build-base-50", cm, rm);
        pooled_both(3, 3, 0);
        cm->Build_Base_To(100); cnc_mapedplc_td_build_base_to(rm, 100);
        compare("build-base-fail", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    // Start/Cancel_Base_Building.
    {
        reset_both(); setup_objects_both();
        CNC_MAPEDPLC_TD_BaseNode_Set(0, 3, 1000); cnc_mapedplc_td_base_node_set(0, 3, 1000);
        CNC_MAPEDPLC_TD_BaseHouse_Set(HOUSE_GOOD); cnc_mapedplc_td_base_house_set(HOUSE_GOOD);
        CNC_MAPEDPLC_TD_ScenPercent_Set(40); cnc_mapedplc_td_scen_percent_set(40);
        // BasePercent set per-object below via set_field 14.
        MapEditClass *cm = make_cpp(); void *rm = cnc_mapedplc_td_new();
        cm->LastChoice = 0; cm->LastHouse = HOUSE_BAD;
        cnc_mapedplc_td_set_field(rm, 0, 0); cnc_mapedplc_td_set_field(rm, 1, HOUSE_BAD);
        cm->BasePercent = 40; cnc_mapedplc_td_set_field(rm, 14, 40);
        cm->Start_Base_Building(); cnc_mapedplc_td_start_base_building(rm);
        compare("start-base-building", cm, rm);
        cm->Cancel_Base_Building(); cnc_mapedplc_td_cancel_base_building(rm);
        compare("cancel-base-building", cm, rm);
        cnc_mapedplc_td_destroy(rm);
    }
    printf("%d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}

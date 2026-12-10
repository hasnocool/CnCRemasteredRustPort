// Differential test: `ObjectClass`/`ObjectTypeClass` from
// TIBERIANDAWN/OBJECT.CPP (cpp/extracted/object_td) vs the cpp2rust
// translation (rust/cnc_object_td).
//
// The C++ side is the shipped OBJECT.CPP compiled against the closure
// stub (objectstub.cpp: Map/Logic/CurrentObject/vectors/Special/
// PlayerPtr, the Modify_Damage/Target_Legal knobs, the Mono recorder);
// the Rust side is the release staticlib behind the C ABI in lib.rs.
// Both sides reset through their world_reset (CNC_ObjectCpp_World_Reset
// mirrors the Rust object_td_world_reset defaults) and are driven with
// the same operations; every answer is checked against the other side
// and against the shipped value read off OBJECT.CPP.
//
// What is swept: the ObjectTypeClass constructor and one-line queries
// (Max_Pips/Dimensions/Cost_Of/Time_To_Build/Who_Can_Build_Me/
// Get_Cameo_Data/Get_Image_Data/Occupy_List/Overlap_List), the
// ObjectClass constructor defaults, the coordinate/mission/RTTI
// defaults, Full_Name and Health_Ratio through ClassOf, the
// Take_Damage result ladder (LIGHT/HALF/MAJOR/DESTROYED, the immune
// and zero guards, the Modify_Damage knob, the trigger spring), the
// Limbo/Unlimbo gates and success path, and Debug_Dump over the Mono
// recorder (Text_Print/Set_Cursor/Printf recorders compared as
// strings). The three dispatch overrides (Is_Techno/In_Which_Layer/
// What_Am_I recorder fields) exist only on the Rust side; the C++
// stub answers them with the shipped ObjectClass bodies, so those
// pins are Rust-only, as is GameFoot's infantry RTTI override.
//
// Build/run (mirrors cpp/harness/run.sh conventions):
//   clang++ -std=c++14 -O2 -w -fms-extensions -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/object_td -isystem cpp/win32shim \
//     cpp/harness/object_td_diff.cpp \
//     cpp/extracted/object_td/object.cpp \
//     cpp/extracted/object_td/objectstub.cpp \
//     rust/target/release/libcnc_object_td.a -lpthread -ldl -lm \
//     -o /tmp/cnc_object_td_diff
#include "cstdint"
#include "cstdio"
#include "cstring"
#include "object.h"

// C ABI of the Rust translation (rust/cnc_object_td/src/lib.rs).
extern "C" {
void cnc_object_td_world_reset(void);
void *cnc_object_td_player_new(int house);
void cnc_object_td_player_destroy(void *player);
void cnc_object_td_set_player(void *player);
void cnc_object_td_set_modify_damage(int value);
int cnc_object_td_modify_damage_calls(void);
void *cnc_object_td_type_new(int sentient, int flammable, int crushable, int stealthy, int selectable, int legal, int insignificant, int immune, int name, const char *ini, int armor, int strength);
void cnc_object_td_type_destroy(void *ty);
int cnc_object_td_type_name(void *ty);
void cnc_object_td_type_ini_name(void *ty, char *out);
int cnc_object_td_type_armor(void *ty);
int cnc_object_td_type_max_strength(void *ty);
int cnc_object_td_type_flags(void *ty);
int cnc_object_td_type_max_pips(void *ty);
void cnc_object_td_type_dimensions(void *ty, int *w, int *h);
int cnc_object_td_type_cost(void *ty);
int cnc_object_td_type_time_to_build(void *ty, int house);
int cnc_object_td_type_who_null(void *ty);
int cnc_object_td_type_cameo_null(void *ty);
int cnc_object_td_type_image_null(void *ty);
int cnc_object_td_type_occupy(void *ty, int idx);
int cnc_object_td_type_overlap(void *ty, int idx);
void *cnc_object_td_object_new(void);
void cnc_object_td_object_destroy(void *obj);
void cnc_object_td_obj_set_class_of(void *obj, void *ty);
unsigned int cnc_object_td_obj_coord(void *obj);
void cnc_object_td_obj_set_coord(void *obj, unsigned int value);
int cnc_object_td_obj_strength(void *obj);
void cnc_object_td_obj_set_strength(void *obj, int value);
int cnc_object_td_obj_is_in_limbo(void *obj);
int cnc_object_td_obj_is_down(void *obj);
int cnc_object_td_obj_is_to_display(void *obj);
void cnc_object_td_obj_set_is_active(void *obj, int value);
void cnc_object_td_obj_set_is_down(void *obj, int value);
void cnc_object_td_obj_set_can_enter(void *obj, int value);
int cnc_object_td_obj_owner_house(void *obj);
unsigned int cnc_object_td_obj_target_coord(void *obj);
unsigned int cnc_object_td_obj_center_coord(void *obj);
unsigned int cnc_object_td_obj_render_coord(void *obj);
unsigned int cnc_object_td_obj_docking_coord(void *obj);
unsigned int cnc_object_td_obj_sort_y(void *obj);
unsigned int cnc_object_td_obj_fire_coord(void *obj, int which);
int cnc_object_td_obj_fire_distance(void *obj, int which);
int cnc_object_td_obj_get_mission(void *obj);
int cnc_object_td_obj_what_am_i(void *obj);
int cnc_object_td_obj_is_techno(void *obj);
int cnc_object_td_obj_in_which_layer(void *obj);
int cnc_object_td_obj_full_name(void *obj);
unsigned int cnc_object_td_obj_health_ratio(void *obj);
int cnc_object_td_obj_as_target(void *obj);
int cnc_object_td_obj_weapon_range(void *obj, int which);
void cnc_object_td_obj_set_techno_override(void *obj, int value);
void cnc_object_td_obj_set_layer_override(void *obj, int value);
void cnc_object_td_obj_set_rtti_override(void *obj, int value);
int cnc_object_td_obj_take_damage(void *obj, int *damage, int distance, int warhead, void *source);
int cnc_object_td_obj_limbo(void *obj);
int cnc_object_td_obj_unlimbo(void *obj, unsigned int coord, int dir);
void cnc_object_td_obj_debug_dump(void *obj, void *mono);
void *cnc_object_td_trigger_new(void);
void cnc_object_td_trigger_destroy(void *trigger);
void cnc_object_td_obj_set_trigger(void *obj, void *trigger);
int cnc_object_td_trigger_spring_calls(void *trigger);
int cnc_object_td_trigger_last_event(void *trigger);
void *cnc_object_td_techno_new(void);
void cnc_object_td_techno_destroy(void *techno);
void cnc_object_td_techno_set_risk(void *techno, int value);
int cnc_object_td_techno_risk(void *techno);
int cnc_object_td_techno_is_techno(void *techno);
void *cnc_object_td_mono_new(void);
void cnc_object_td_mono_destroy(void *mono);
int cnc_object_td_mono_text_calls(void);
int cnc_object_td_mono_last_text_x(void);
int cnc_object_td_mono_last_text_y(void);
int cnc_object_td_mono_cursor_x(void);
int cnc_object_td_mono_cursor_y(void);
void cnc_object_td_mono_last_text(char *out, int cap);
void cnc_object_td_mono_printf_buf(char *out, int cap);
void *cnc_object_td_foot_new(void);
void cnc_object_td_foot_destroy(void *foot);
int cnc_object_td_foot_what_am_i(void *foot);
}

static int checks = 0;
static int failures = 0;
#define CHECK_EQ(a, b) do { checks++; auto _a = (a); auto _b = (b); if (!(_a == _b)) { failures++; std::printf("FAIL line %d: %s == %s\n", __LINE__, #a, #b); } } while (0)
#define CHECK_STR(a, b) do { checks++; if (std::strcmp((a), (b)) != 0) { failures++; std::printf("FAIL line %d: %s == %s (%s vs %s)\n", __LINE__, #a, #b, (a), (b)); } } while (0)

static HouseTypeClass cxx_player_type;
static HouseClass cxx_player;
static void *rust_player = 0;

static void reset_both(void)
{
    CNC_ObjectCpp_World_Reset();
    cnc_object_td_world_reset();
}

static void player_both(void)
{
    cxx_player_type.House = HOUSE_FIRST;
    cxx_player.Class = &cxx_player_type;
    PlayerPtr = &cxx_player;
    if (rust_player == 0) {
        rust_player = cnc_object_td_player_new(0);
    }
    cnc_object_td_set_player(rust_player);
}

int main()
{
    // --- ObjectTypeClass ctor + one-line queries (OBJECT.CPP:111-269)
    {
        ObjectTypeClass cxx_ty(true, false, true, false, true, true, false, true, 42, "ABCD", (ArmorType)3, 77);
        void *rust_ty = cnc_object_td_type_new(1, 0, 1, 0, 1, 1, 0, 1, 42, "ABCD", 3, 77);
        int cxx_flags = (cxx_ty.IsSentient ? 1 : 0) + (cxx_ty.IsFlammable ? 2 : 0) + (cxx_ty.IsCrushable ? 4 : 0) + (cxx_ty.IsStealthy ? 8 : 0) + (cxx_ty.IsSelectable ? 16 : 0) + (cxx_ty.IsLegalTarget ? 32 : 0) + (cxx_ty.IsInsignificant ? 64 : 0) + (cxx_ty.IsImmune ? 128 : 0);
        CHECK_EQ(cxx_flags, 1 + 4 + 16 + 32 + 128);
        CHECK_EQ(cnc_object_td_type_flags(rust_ty), cxx_flags);
        CHECK_EQ(cxx_ty.Name, 42);
        CHECK_EQ(cnc_object_td_type_name(rust_ty), cxx_ty.Name);
        CHECK_EQ(std::memcmp(cxx_ty.IniName, "ABCD\0\0\0\0\0", 9), 0);
        char ini[9];
        cnc_object_td_type_ini_name(rust_ty, ini);
        CHECK_EQ(std::memcmp(ini, cxx_ty.IniName, 9), 0);
        CHECK_EQ((int)cxx_ty.Armor, 3);
        CHECK_EQ(cnc_object_td_type_armor(rust_ty), 3);
        CHECK_EQ((int)cxx_ty.MaxStrength, 77);
        CHECK_EQ(cnc_object_td_type_max_strength(rust_ty), 77);
        CHECK_EQ(cxx_ty.Max_Pips(), 0);
        CHECK_EQ(cnc_object_td_type_max_pips(rust_ty), 0);
        int cw = 0, ch = 0;
        cxx_ty.Dimensions(cw, ch);
        CHECK_EQ(cw, 10);
        CHECK_EQ(ch, 10);
        int rw = 0, rh = 0;
        cnc_object_td_type_dimensions(rust_ty, &rw, &rh);
        CHECK_EQ(rw, cw);
        CHECK_EQ(rh, ch);
        CHECK_EQ(cxx_ty.Cost_Of(), 0);
        CHECK_EQ(cnc_object_td_type_cost(rust_ty), 0);
        CHECK_EQ(cxx_ty.Time_To_Build(HOUSE_NONE), 0);
        CHECK_EQ(cnc_object_td_type_time_to_build(rust_ty, -1), 0);
        CHECK_EQ(cxx_ty.Who_Can_Build_Me(false, false, HOUSE_NONE) == 0, true);
        CHECK_EQ(cnc_object_td_type_who_null(rust_ty), 1);
        CHECK_EQ(cxx_ty.Get_Cameo_Data() == 0, true);
        CHECK_EQ(cnc_object_td_type_cameo_null(rust_ty), 1);
        CHECK_EQ(cxx_ty.Get_Image_Data() == 0, true);
        CHECK_EQ(cnc_object_td_type_image_null(rust_ty), 1);
        short const *cocc = cxx_ty.Occupy_List(false);
        CHECK_EQ((int)cocc[0], 0);
        CHECK_EQ((int)cocc[1], REFRESH_EOL);
        CHECK_EQ(cnc_object_td_type_occupy(rust_ty, 0), 0);
        CHECK_EQ(cnc_object_td_type_occupy(rust_ty, 1), REFRESH_EOL);
        short const *cover = cxx_ty.Overlap_List();
        CHECK_EQ((int)cover[0], REFRESH_EOL);
        CHECK_EQ(cnc_object_td_type_overlap(rust_ty, 0), REFRESH_EOL);
        cnc_object_td_type_destroy(rust_ty);
    }

    // --- ObjectClass ctor defaults (OBJECT.CPP:290-303)
    {
        ObjectClass cxx_obj;
        void *rust_obj = cnc_object_td_object_new();
        CHECK_EQ(cxx_obj.Coord, 0xFFFFFFFFu);
        CHECK_EQ(cnc_object_td_obj_coord(rust_obj), cxx_obj.Coord);
        CHECK_EQ((int)cxx_obj.Strength, 255);
        CHECK_EQ(cnc_object_td_obj_strength(rust_obj), 255);
        CHECK_EQ((int)cxx_obj.IsInLimbo, 1);
        CHECK_EQ(cnc_object_td_obj_is_in_limbo(rust_obj), 1);
        CHECK_EQ((int)cxx_obj.IsDown, 0);
        CHECK_EQ(cnc_object_td_obj_is_down(rust_obj), 0);
        CHECK_EQ((int)cxx_obj.IsToDamage, 0);
        CHECK_EQ((int)cxx_obj.IsToDisplay, 0);
        CHECK_EQ(cnc_object_td_obj_is_to_display(rust_obj), 0);
        CHECK_EQ((int)cxx_obj.IsSelected, 0);
        CHECK_EQ((int)cxx_obj.IsSelectedMask, 0);
        CHECK_EQ((int)cxx_obj.IsAnimAttached, 0);
        CHECK_EQ((int)cxx_obj.Owner(), (int)HOUSE_NONE);
        CHECK_EQ(cnc_object_td_obj_owner_house(rust_obj), (int)HOUSE_NONE);
        CHECK_EQ((int)cxx_obj.Get_Mission(), (int)MISSION_NONE);
        CHECK_EQ(cnc_object_td_obj_get_mission(rust_obj), (int)MISSION_NONE);
        CHECK_EQ((int)cxx_obj.What_Am_I(), (int)RTTI_OBJECT);
        CHECK_EQ(cnc_object_td_obj_what_am_i(rust_obj), (int)RTTI_OBJECT);
        CHECK_EQ(cxx_obj.Is_Techno() ? 1 : 0, 0);
        CHECK_EQ(cnc_object_td_obj_is_techno(rust_obj), 0);
        CHECK_EQ((int)cxx_obj.In_Which_Layer(), (int)LAYER_GROUND);
        CHECK_EQ(cnc_object_td_obj_in_which_layer(rust_obj), (int)LAYER_GROUND);
        // Rust-only dispatch overrides (recorder fields).
        cnc_object_td_obj_set_techno_override(rust_obj, 1);
        CHECK_EQ(cnc_object_td_obj_is_techno(rust_obj), 1);
        cnc_object_td_obj_set_techno_override(rust_obj, 0);
        CHECK_EQ(cnc_object_td_obj_is_techno(rust_obj), 0);
        cnc_object_td_obj_set_layer_override(rust_obj, 2);
        CHECK_EQ(cnc_object_td_obj_in_which_layer(rust_obj), (int)LAYER_TOP);
        cnc_object_td_obj_set_layer_override(rust_obj, -1);
        CHECK_EQ(cnc_object_td_obj_in_which_layer(rust_obj), (int)LAYER_NONE);
        cnc_object_td_obj_set_rtti_override(rust_obj, (int)RTTI_INFANTRY);
        CHECK_EQ(cnc_object_td_obj_what_am_i(rust_obj), (int)RTTI_INFANTRY);
        cnc_object_td_object_destroy(rust_obj);
    }

    // --- Coordinate defaults all answer Coord (OBJECT.CPP:556-566)
    {
        ObjectClass cxx_obj;
        void *rust_obj = cnc_object_td_object_new();
        cxx_obj.Coord = 0xABCDEF01u;
        cnc_object_td_obj_set_coord(rust_obj, 0xABCDEF01u);
        CHECK_EQ(cxx_obj.Target_Coord(), 0xABCDEF01u);
        CHECK_EQ(cnc_object_td_obj_target_coord(rust_obj), cxx_obj.Target_Coord());
        CHECK_EQ(cxx_obj.Center_Coord(), 0xABCDEF01u);
        CHECK_EQ(cnc_object_td_obj_center_coord(rust_obj), cxx_obj.Center_Coord());
        CHECK_EQ(cxx_obj.Render_Coord(), 0xABCDEF01u);
        CHECK_EQ(cnc_object_td_obj_render_coord(rust_obj), cxx_obj.Render_Coord());
        CHECK_EQ(cxx_obj.Docking_Coord(), 0xABCDEF01u);
        CHECK_EQ(cnc_object_td_obj_docking_coord(rust_obj), cxx_obj.Docking_Coord());
        CHECK_EQ(cxx_obj.Sort_Y(), 0xABCDEF01u);
        CHECK_EQ(cnc_object_td_obj_sort_y(rust_obj), cxx_obj.Sort_Y());
        CHECK_EQ(cxx_obj.Fire_Coord(0), 0xABCDEF01u);
        CHECK_EQ(cnc_object_td_obj_fire_coord(rust_obj, 0), cxx_obj.Fire_Coord(0));
        FireDataType cfire = cxx_obj.Fire_Data(0);
        CHECK_EQ(cfire.Center, 0xABCDEF01u);
        CHECK_EQ(cfire.Distance, 0);
        CHECK_EQ(cnc_object_td_obj_fire_distance(rust_obj, 0), 0);
        CHECK_EQ((int)cxx_obj.As_Target(), (int)TARGET_NONE);
        CHECK_EQ(cnc_object_td_obj_as_target(rust_obj), (int)TARGET_NONE);
        CHECK_EQ(cxx_obj.Weapon_Range(0), 0);
        CHECK_EQ(cnc_object_td_obj_weapon_range(rust_obj, 0), 0);
        CHECK_EQ(cxx_obj.In_Range(0xABCDEF01u, 10) ? 1 : 0, 0);
        CHECK_EQ(cxx_obj.Catch_Fire() ? 1 : 0, 0);
        CHECK_EQ(cxx_obj.Exit_Object(0), 0);
        cnc_object_td_object_destroy(rust_obj);
    }

    // --- Full_Name + Health_Ratio through ClassOf
    {
        ObjectTypeClass cxx_ty(false, false, false, false, true, true, false, false, 7, "TEST", ARMOR_NONE, 100);
        void *rust_ty = cnc_object_td_type_new(0, 0, 0, 0, 1, 1, 0, 0, 7, "TEST", 0, 100);
        ObjectClass cxx_obj;
        cxx_obj.ClassOf = &cxx_ty;
        void *rust_obj = cnc_object_td_object_new();
        cnc_object_td_obj_set_class_of(rust_obj, rust_ty);
        CHECK_EQ(cxx_obj.Full_Name(), 7);
        CHECK_EQ(cnc_object_td_obj_full_name(rust_obj), 7);
        cxx_obj.Strength = 50;
        cnc_object_td_obj_set_strength(rust_obj, 50);
        CHECK_EQ(cxx_obj.Health_Ratio(), 128u);
        CHECK_EQ(cnc_object_td_obj_health_ratio(rust_obj), 128u);
        cxx_obj.Strength = 100;
        cnc_object_td_obj_set_strength(rust_obj, 100);
        CHECK_EQ(cxx_obj.Health_Ratio(), 256u);
        CHECK_EQ(cnc_object_td_obj_health_ratio(rust_obj), 256u);
        cxx_obj.Strength = 0;
        cnc_object_td_obj_set_strength(rust_obj, 0);
        CHECK_EQ(cxx_obj.Health_Ratio(), 0u);
        CHECK_EQ(cnc_object_td_obj_health_ratio(rust_obj), 0u);
        cnc_object_td_object_destroy(rust_obj);
        cnc_object_td_type_destroy(rust_ty);
        ObjectTypeClass cxx_ty0(false, false, false, false, true, true, false, false, 7, "TEST", ARMOR_NONE, 0);
        void *rust_ty0 = cnc_object_td_type_new(0, 0, 0, 0, 1, 1, 0, 0, 7, "TEST", 0, 0);
        ObjectClass cxx_obj0;
        cxx_obj0.ClassOf = &cxx_ty0;
        cxx_obj0.Strength = 10;
        void *rust_obj0 = cnc_object_td_object_new();
        cnc_object_td_obj_set_class_of(rust_obj0, rust_ty0);
        cnc_object_td_obj_set_strength(rust_obj0, 10);
        CHECK_EQ(cxx_obj0.Health_Ratio(), 65535u);
        CHECK_EQ(cnc_object_td_obj_health_ratio(rust_obj0), 65535u);
        cnc_object_td_object_destroy(rust_obj0);
        cnc_object_td_type_destroy(rust_ty0);
    }

    // --- Take_Damage ladder (OBJECT.CPP:1383-1467), identity modify
    {
        reset_both();
        player_both();
        ObjectTypeClass cxx_ty(false, false, false, false, true, true, false, false, 7, "TEST", ARMOR_NONE, 100);
        void *rust_ty = cnc_object_td_type_new(0, 0, 0, 0, 1, 1, 0, 0, 7, "TEST", 0, 100);
        ObjectClass cxx_obj;
        cxx_obj.ClassOf = &cxx_ty;
        cxx_obj.Strength = 100;
        void *rust_obj = cnc_object_td_object_new();
        cnc_object_td_obj_set_class_of(rust_obj, rust_ty);
        cnc_object_td_obj_set_strength(rust_obj, 100);
        int steps[5] = {10, 60, 29, 5, 5};
        int expect_result[5] = {RESULT_LIGHT, RESULT_HALF, RESULT_MAJOR, RESULT_DESTROYED, RESULT_NONE};
        int expect_applied[5] = {10, 60, 29, 1, 5};
        int expect_strength[5] = {90, 30, 1, 0, 0};
        for (int i = 0; i != 5; i++) {
            int cdmg = steps[i];
            int rdmg = steps[i];
            ResultType cresult = cxx_obj.Take_Damage(cdmg, 0, WARHEAD_NONE, 0);
            int rresult = cnc_object_td_obj_take_damage(rust_obj, &rdmg, 0, 0, 0);
            CHECK_EQ((int)cresult, expect_result[i]);
            CHECK_EQ(rresult, expect_result[i]);
            CHECK_EQ(cdmg, expect_applied[i]);
            CHECK_EQ(rdmg, expect_applied[i]);
            CHECK_EQ((int)cxx_obj.Strength, expect_strength[i]);
            CHECK_EQ(cnc_object_td_obj_strength(rust_obj), expect_strength[i]);
        }
        CHECK_EQ(CNC_ObjectCpp_ModifyDamage_Calls(), 4);
        CHECK_EQ(cnc_object_td_modify_damage_calls(), 4);
        CHECK_EQ(CNC_ObjectCpp_ModifyDamage_LastDamage(), 5);
        CHECK_EQ(CNC_ObjectCpp_ModifyDamage_LastDistance(), 0);
        cnc_object_td_object_destroy(rust_obj);
        cnc_object_td_type_destroy(rust_ty);
    }

    // --- Take_Damage immune, zero and knob guards
    {
        reset_both();
        player_both();
        ObjectTypeClass cxx_ty(true, false, false, false, true, true, false, true, 7, "TEST", ARMOR_NONE, 100);
        void *rust_ty = cnc_object_td_type_new(1, 0, 0, 0, 1, 1, 0, 1, 7, "TEST", 0, 100);
        ObjectClass cxx_obj;
        cxx_obj.ClassOf = &cxx_ty;
        cxx_obj.Strength = 100;
        void *rust_obj = cnc_object_td_object_new();
        cnc_object_td_obj_set_class_of(rust_obj, rust_ty);
        cnc_object_td_obj_set_strength(rust_obj, 100);
        int cdmg = 10;
        int rdmg = 10;
        CHECK_EQ((int)cxx_obj.Take_Damage(cdmg, 0, WARHEAD_NONE, 0), (int)RESULT_NONE);
        CHECK_EQ(cnc_object_td_obj_take_damage(rust_obj, &rdmg, 0, 0, 0), (int)RESULT_NONE);
        CHECK_EQ(cdmg, 10);
        CHECK_EQ(rdmg, 10);
        CHECK_EQ((int)cxx_obj.Strength, 100);
        CHECK_EQ(cnc_object_td_obj_strength(rust_obj), 100);
        CHECK_EQ(CNC_ObjectCpp_ModifyDamage_Calls(), 0);
        CHECK_EQ(cnc_object_td_modify_damage_calls(), 0);
        cdmg = 0;
        rdmg = 0;
        CHECK_EQ((int)cxx_obj.Take_Damage(cdmg, 0, WARHEAD_NONE, 0), (int)RESULT_NONE);
        CHECK_EQ(cnc_object_td_obj_take_damage(rust_obj, &rdmg, 0, 0, 0), (int)RESULT_NONE);
        CHECK_EQ(CNC_ObjectCpp_ModifyDamage_Calls(), 0);
        CHECK_EQ(cnc_object_td_modify_damage_calls(), 0);
        cnc_object_td_object_destroy(rust_obj);
        cnc_object_td_type_destroy(rust_ty);
        ObjectTypeClass cxx_ty2(false, false, false, false, true, true, false, false, 7, "TEST", ARMOR_NONE, 100);
        void *rust_ty2 = cnc_object_td_type_new(0, 0, 0, 0, 1, 1, 0, 0, 7, "TEST", 0, 100);
        ObjectClass cxx_obj2;
        cxx_obj2.ClassOf = &cxx_ty2;
        cxx_obj2.Strength = 100;
        void *rust_obj2 = cnc_object_td_object_new();
        cnc_object_td_obj_set_class_of(rust_obj2, rust_ty2);
        cnc_object_td_obj_set_strength(rust_obj2, 100);
        CNC_ObjectCpp_Set_ModifyDamage(0);
        cnc_object_td_set_modify_damage(0);
        cdmg = 10;
        rdmg = 10;
        CHECK_EQ((int)cxx_obj2.Take_Damage(cdmg, 0, WARHEAD_NONE, 0), (int)RESULT_NONE);
        CHECK_EQ(cnc_object_td_obj_take_damage(rust_obj2, &rdmg, 0, 0, 0), (int)RESULT_NONE);
        CHECK_EQ(cdmg, 0);
        CHECK_EQ(rdmg, 0);
        CHECK_EQ((int)cxx_obj2.Strength, 100);
        CHECK_EQ(cnc_object_td_obj_strength(rust_obj2), 100);
        CHECK_EQ(CNC_ObjectCpp_ModifyDamage_Calls(), 1);
        CHECK_EQ(cnc_object_td_modify_damage_calls(), 1);
        cnc_object_td_object_destroy(rust_obj2);
        cnc_object_td_type_destroy(rust_ty2);
    }

    // --- Take_Damage trigger springs only on non-fatal sourced hits
    {
        reset_both();
        player_both();
        ObjectTypeClass cxx_ty(false, false, false, false, true, true, false, false, 7, "TEST", ARMOR_NONE, 100);
        void *rust_ty = cnc_object_td_type_new(0, 0, 0, 0, 1, 1, 0, 0, 7, "TEST", 0, 100);
        TriggerClass cxx_trigger;
        void *rust_trigger = cnc_object_td_trigger_new();
        TechnoClass cxx_source;
        void *rust_source = cnc_object_td_techno_new();
        ObjectClass cxx_obj;
        cxx_obj.ClassOf = &cxx_ty;
        cxx_obj.Strength = 100;
        cxx_obj.Trigger = &cxx_trigger;
        void *rust_obj = cnc_object_td_object_new();
        cnc_object_td_obj_set_class_of(rust_obj, rust_ty);
        cnc_object_td_obj_set_strength(rust_obj, 100);
        cnc_object_td_obj_set_trigger(rust_obj, rust_trigger);
        int cdmg = 10;
        int rdmg = 10;
        CHECK_EQ((int)cxx_obj.Take_Damage(cdmg, 0, WARHEAD_NONE, &cxx_source), (int)RESULT_LIGHT);
        CHECK_EQ(cnc_object_td_obj_take_damage(rust_obj, &rdmg, 0, 0, rust_source), (int)RESULT_LIGHT);
        CHECK_EQ(cxx_trigger.SpringCalls, 1);
        CHECK_EQ(cnc_object_td_trigger_spring_calls(rust_trigger), 1);
        CHECK_EQ((int)cxx_trigger.LastEvent, (int)EVENT_ATTACKED);
        CHECK_EQ(cnc_object_td_trigger_last_event(rust_trigger), (int)EVENT_ATTACKED);
        CHECK_EQ(cxx_trigger.LastObject == &cxx_obj, true);
        cdmg = 500;
        rdmg = 500;
        CHECK_EQ((int)cxx_obj.Take_Damage(cdmg, 0, WARHEAD_NONE, &cxx_source), (int)RESULT_DESTROYED);
        CHECK_EQ(cnc_object_td_obj_take_damage(rust_obj, &rdmg, 0, 0, rust_source), (int)RESULT_DESTROYED);
        CHECK_EQ((int)cxx_obj.Strength, 0);
        CHECK_EQ(cnc_object_td_obj_strength(rust_obj), 0);
        CHECK_EQ(cxx_trigger.SpringCalls, 1);
        CHECK_EQ(cnc_object_td_trigger_spring_calls(rust_trigger), 1);
        cnc_object_td_trigger_destroy(rust_trigger);
        cnc_object_td_techno_destroy(rust_source);
        cnc_object_td_object_destroy(rust_obj);
        cnc_object_td_type_destroy(rust_ty);
    }

    // --- Limbo/Unlimbo gates and success path (OBJECT.CPP:1140-1219)
    {
        reset_both();
        ObjectTypeClass cxx_ty(false, false, false, false, true, true, false, false, 7, "TEST", ARMOR_NONE, 100);
        void *rust_ty = cnc_object_td_type_new(0, 0, 0, 0, 1, 1, 0, 0, 7, "TEST", 0, 100);
        ObjectClass cxx_obj;
        cxx_obj.ClassOf = &cxx_ty;
        void *rust_obj = cnc_object_td_object_new();
        cnc_object_td_obj_set_class_of(rust_obj, rust_ty);
        CHECK_EQ(cxx_obj.Limbo() ? 1 : 0, 0);
        CHECK_EQ(cnc_object_td_obj_limbo(rust_obj), 0);
        cxx_obj.IsDown = true;
        cnc_object_td_obj_set_is_down(rust_obj, 1);
        CHECK_EQ(cxx_obj.Unlimbo(0x1111u, DIR_N) ? 1 : 0, 0);
        CHECK_EQ(cnc_object_td_obj_unlimbo(rust_obj, 0x1111u, 0), 0);
        CHECK_EQ(cxx_obj.Coord, 0xFFFFFFFFu);
        CHECK_EQ(cnc_object_td_obj_coord(rust_obj), 0xFFFFFFFFu);
        cxx_obj.IsDown = false;
        cnc_object_td_obj_set_is_down(rust_obj, 0);
        cxx_obj.CanEnterResult = MOVE_NO;
        cnc_object_td_obj_set_can_enter(rust_obj, (int)MOVE_NO);
        CHECK_EQ(cxx_obj.Unlimbo(0x2222u, DIR_N) ? 1 : 0, 0);
        CHECK_EQ(cnc_object_td_obj_unlimbo(rust_obj, 0x2222u, 0), 0);
        CHECK_EQ((int)cxx_obj.IsInLimbo, 1);
        CHECK_EQ(cnc_object_td_obj_is_in_limbo(rust_obj), 1);
        CHECK_EQ(cxx_obj.Coord, 0xFFFFFFFFu);
        CHECK_EQ(cnc_object_td_obj_coord(rust_obj), 0xFFFFFFFFu);
        cxx_obj.CanEnterResult = MOVE_OK;
        cnc_object_td_obj_set_can_enter(rust_obj, (int)MOVE_OK);
        CHECK_EQ(cxx_obj.Unlimbo(0x3333u, DIR_N) ? 1 : 0, 0);
        CHECK_EQ(cnc_object_td_obj_unlimbo(rust_obj, 0x3333u, 0), 0);
        CHECK_EQ((int)cxx_obj.IsInLimbo, 0);
        CHECK_EQ(cnc_object_td_obj_is_in_limbo(rust_obj), 0);
        CHECK_EQ(cxx_obj.Coord, 0x3333u);
        CHECK_EQ(cnc_object_td_obj_coord(rust_obj), 0x3333u);
        ObjectClass cxx_obj2;
        cxx_obj2.ClassOf = &cxx_ty;
        cxx_obj2.Set_Active();
        void *rust_obj2 = cnc_object_td_object_new();
        cnc_object_td_obj_set_class_of(rust_obj2, rust_ty);
        cnc_object_td_obj_set_is_active(rust_obj2, 1);
        CHECK_EQ(cxx_obj2.Unlimbo(0x4444u, DIR_N) ? 1 : 0, 1);
        CHECK_EQ(cnc_object_td_obj_unlimbo(rust_obj2, 0x4444u, 0), 1);
        CHECK_EQ(cxx_obj2.Coord, 0x4444u);
        CHECK_EQ(cnc_object_td_obj_coord(rust_obj2), 0x4444u);
        CHECK_EQ((int)cxx_obj2.IsInLimbo, 0);
        CHECK_EQ(cnc_object_td_obj_is_in_limbo(rust_obj2), 0);
        CHECK_EQ((int)cxx_obj2.IsDown, 1);
        CHECK_EQ(cnc_object_td_obj_is_down(rust_obj2), 1);
        CHECK_EQ((int)cxx_obj2.IsToDisplay, 1);
        CHECK_EQ(cnc_object_td_obj_is_to_display(rust_obj2), 1);
        CHECK_EQ(cxx_obj2.Limbo() ? 1 : 0, 1);
        CHECK_EQ(cnc_object_td_obj_limbo(rust_obj2), 1);
        CHECK_EQ((int)cxx_obj2.IsInLimbo, 1);
        CHECK_EQ(cnc_object_td_obj_is_in_limbo(rust_obj2), 1);
        CHECK_EQ((int)cxx_obj2.IsDown, 0);
        CHECK_EQ(cnc_object_td_obj_is_down(rust_obj2), 0);
        CHECK_EQ((int)cxx_obj2.IsToDisplay, 0);
        CHECK_EQ(cnc_object_td_obj_is_to_display(rust_obj2), 0);
        CHECK_EQ(cxx_obj2.Limbo() ? 1 : 0, 0);
        CHECK_EQ(cnc_object_td_obj_limbo(rust_obj2), 0);
        cnc_object_td_object_destroy(rust_obj);
        cnc_object_td_object_destroy(rust_obj2);
        cnc_object_td_type_destroy(rust_ty);
    }

    // --- Techno/foot recorder spot checks
    {
        TechnoClass cxx_techno;
        CHECK_EQ(cxx_techno.Is_Techno() ? 1 : 0, 1);
        CHECK_EQ(cxx_techno.Risk(), 0);
        cxx_techno.RiskValue = 9;
        CHECK_EQ(cxx_techno.Risk(), 9);
        void *rust_techno = cnc_object_td_techno_new();
        CHECK_EQ(cnc_object_td_techno_is_techno(rust_techno), 1);
        CHECK_EQ(cnc_object_td_techno_risk(rust_techno), 0);
        cnc_object_td_techno_set_risk(rust_techno, 9);
        CHECK_EQ(cnc_object_td_techno_risk(rust_techno), 9);
        cnc_object_td_techno_destroy(rust_techno);
        void *rust_foot = cnc_object_td_foot_new();
        CHECK_EQ(cnc_object_td_foot_what_am_i(rust_foot), (int)RTTI_INFANTRY);
        cnc_object_td_foot_destroy(rust_foot);
    }

    // --- Debug_Dump over the Mono recorder (OBJECT.CPP:994-1005)
    {
        reset_both();
        player_both();
        ObjectTypeClass cxx_ty(false, false, false, false, true, true, false, false, 7, "TEST", ARMOR_NONE, 100);
        void *rust_ty = cnc_object_td_type_new(0, 0, 0, 0, 1, 1, 0, 0, 7, "TEST", 0, 100);
        ObjectClass cxx_obj;
        cxx_obj.ClassOf = &cxx_ty;
        cxx_obj.Coord = 0x1234u;
        cxx_obj.Strength = 100;
        void *rust_obj = cnc_object_td_object_new();
        cnc_object_td_obj_set_class_of(rust_obj, rust_ty);
        cnc_object_td_obj_set_coord(rust_obj, 0x1234u);
        cnc_object_td_obj_set_strength(rust_obj, 100);
        MonoClass cxx_mono;
        cxx_obj.Debug_Dump(&cxx_mono);
        void *rust_mono = cnc_object_td_mono_new();
        cnc_object_td_obj_debug_dump(rust_obj, rust_mono);
        CHECK_EQ(CNC_ObjectCpp_Mono_TextCalls(), 4);
        CHECK_EQ(cnc_object_td_mono_text_calls(), 4);
        CHECK_STR(CNC_ObjectCpp_Mono_LastText(), "X");
        char rtext[64];
        cnc_object_td_mono_last_text(rtext, 64);
        CHECK_STR(rtext, "X");
        CHECK_EQ(CNC_ObjectCpp_Mono_LastTextX(), 16);
        CHECK_EQ(cnc_object_td_mono_last_text_x(), 16);
        CHECK_EQ(CNC_ObjectCpp_Mono_LastTextY(), 7);
        CHECK_EQ(cnc_object_td_mono_last_text_y(), 7);
        CHECK_EQ(CNC_ObjectCpp_Mono_CursorX(), 20);
        CHECK_EQ(cnc_object_td_mono_cursor_x(), 20);
        CHECK_EQ(CNC_ObjectCpp_Mono_CursorY(), 3);
        CHECK_EQ(cnc_object_td_mono_cursor_y(), 3);
        CHECK_STR(CNC_ObjectCpp_Mono_PrintfBuf(), "100[100]");
        char rbuf[64];
        cnc_object_td_mono_printf_buf(rbuf, 64);
        CHECK_STR(rbuf, "100[100]");
        cnc_object_td_mono_destroy(rust_mono);
        cnc_object_td_object_destroy(rust_obj);
        cnc_object_td_type_destroy(rust_ty);
    }

    if (rust_player != 0) {
        cnc_object_td_player_destroy(rust_player);
    }
    std::printf("object_td_diff: %d checks, %d failures\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
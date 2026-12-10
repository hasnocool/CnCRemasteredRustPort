// Differential test: `BuildingClass` from TIBERIANDAWN/BUILDING.CPP vs the
// cpp2rust translation.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include "building.h"
extern "C" {
void *cnc_building_td_new(int type_, int house);
void cnc_building_td_destroy(void *b);
int cnc_building_td_to_struct(const void *b);
void cnc_building_td_set_building_type(int struct_type, int cost, int power, int drain, int capacity, int max_strength, int primary, int two_shooter, int max_ammo, int sight, int is_factory, int to_build);
int cnc_building_td_power_output(const void *b);
int cnc_building_td_as_target(const void *b);
unsigned cnc_building_td_center_coord(const void *b);
unsigned cnc_building_td_target_coord(const void *b);
int cnc_building_td_refund_amount(const void *b);
int cnc_building_td_pip_count(const void *b);
bool cnc_building_td_can_demolish(const void *b);
bool cnc_building_td_can_capture(const void *b);
int cnc_building_td_fire_direction(const void *b);
int cnc_building_td_get_strength(const void *b);
void cnc_building_td_set_strength(void *b, int v);
unsigned cnc_building_td_get_coord(const void *b);
void cnc_building_td_set_coord(void *b, unsigned v);
int cnc_building_td_get_bstate(const void *b);
void cnc_building_td_set_bstate(void *b, int v);
int cnc_building_td_get_actlike(const void *b);
unsigned cnc_building_td_get_is_captured(const void *b);
int cnc_building_td_validate(const void *b);
void cnc_building_td_set_game_to_play(int v);
void cnc_building_td_set_scenario_init(int v);
}
static int checks = 0;
static int failures = 0;
#define CHECK(cond) do { checks++; if (!(cond)) { failures++; if (failures <= 40) std::printf("FAIL line %d: %s\n", __LINE__, #cond); } } while (0)
#define CHECK_EQ(a, b) do { checks++; auto _a = (a); auto _b = (b); if (!(_a == _b)) { failures++; if (failures <= 40) std::printf("FAIL line %d: %s == %s (%lld vs %lld)\n", __LINE__, #a, #b, (long long)_a, (long long)_b); } } while (0)
static void fixture(void) {
    BuildingTypes[STRUCT_WEAP].Type = STRUCT_WEAP;
    BuildingTypes[STRUCT_WEAP].Cost = 2000;
    BuildingTypes[STRUCT_WEAP].Power = 0;
    BuildingTypes[STRUCT_WEAP].Drain = 30;
    BuildingTypes[STRUCT_WEAP].Capacity = 0;
    BuildingTypes[STRUCT_WEAP].MaxStrength = 400;
    BuildingTypes[STRUCT_WEAP].Primary = WEAPON_NONE;
    BuildingTypes[STRUCT_WEAP].IsTwoShooter = 0;
    BuildingTypes[STRUCT_WEAP].MaxAmmo = 0;
    BuildingTypes[STRUCT_WEAP].SightRange = 5;
    BuildingTypes[STRUCT_WEAP].IsFactory = 1;
    BuildingTypes[STRUCT_WEAP].ToBuild = RTTI_UNITTYPE;
    BuildingTypes[STRUCT_POWER].Type = STRUCT_POWER;
    BuildingTypes[STRUCT_POWER].Cost = 300;
    BuildingTypes[STRUCT_POWER].Power = 100;
    BuildingTypes[STRUCT_POWER].Drain = 0;
    BuildingTypes[STRUCT_POWER].Capacity = 0;
    BuildingTypes[STRUCT_POWER].MaxStrength = 500;
    BuildingTypes[STRUCT_POWER].Primary = WEAPON_NONE;
    BuildingTypes[STRUCT_POWER].IsTwoShooter = 0;
    BuildingTypes[STRUCT_POWER].MaxAmmo = 0;
    BuildingTypes[STRUCT_POWER].SightRange = 0;
    BuildingTypes[STRUCT_REFINERY].Type = STRUCT_REFINERY;
    BuildingTypes[STRUCT_REFINERY].Cost = 2000;
    BuildingTypes[STRUCT_REFINERY].Power = -10;
    BuildingTypes[STRUCT_REFINERY].Drain = 0;
    BuildingTypes[STRUCT_REFINERY].Capacity = 1000;
    BuildingTypes[STRUCT_REFINERY].MaxStrength = 1000;
    BuildingTypes[STRUCT_REFINERY].Primary = WEAPON_NONE;
    BuildingTypes[STRUCT_REFINERY].MaxAmmo = 0;
    BuildingTypes[STRUCT_HAND].Type = STRUCT_HAND;
    BuildingTypes[STRUCT_HAND].Cost = 1000;
    BuildingTypes[STRUCT_HAND].MaxStrength = 300;
    BuildingTypes[STRUCT_HAND].Primary = WEAPON_NONE;
    cnc_building_td_set_building_type(STRUCT_WEAP, 2000, 0, 30, 0, 400, WEAPON_NONE, 0, 0, 5, 1, RTTI_UNITTYPE);
    cnc_building_td_set_building_type(STRUCT_POWER, 300, 100, 0, 0, 500, WEAPON_NONE, 0, 0, 0, 0, RTTI_NONE);
    cnc_building_td_set_building_type(STRUCT_REFINERY, 2000, -10, 0, 1000, 1000, WEAPON_NONE, 0, 0, 0, 0, RTTI_NONE);
    cnc_building_td_set_building_type(STRUCT_HAND, 1000, 0, 0, 0, 300, WEAPON_NONE, 0, 0, 0, 0, RTTI_NONE);
    GameToPlay = GAME_NORMAL;
    cnc_building_td_set_game_to_play(GAME_NORMAL);
    ScenarioInit = 0;
    cnc_building_td_set_scenario_init(0);
}
int main(void) {
    fixture();
    // ctor + captured flips
    {
        BuildingClass cpp(STRUCT_WEAP, HOUSE_GOOD);
        void *rs = cnc_building_td_new(STRUCT_WEAP, HOUSE_GOOD);
        CHECK_EQ((int)cpp, cnc_building_td_to_struct(rs));
        CHECK_EQ((int)cpp.Strength, cnc_building_td_get_strength(rs));
        CHECK_EQ((int)cpp.ActLike, cnc_building_td_get_actlike(rs));
        CHECK_EQ((int)cpp.IsCaptured, (int)cnc_building_td_get_is_captured(rs));
        CHECK_EQ((int)cpp.BState, cnc_building_td_get_bstate(rs));
        cnc_building_td_destroy(rs);
    }
    {
        BuildingClass cpp(STRUCT_HAND, HOUSE_GOOD);
        void *rs = cnc_building_td_new(STRUCT_HAND, HOUSE_GOOD);
        CHECK_EQ((int)cpp.ActLike, cnc_building_td_get_actlike(rs));
        CHECK_EQ((int)cpp.IsCaptured, (int)cnc_building_td_get_is_captured(rs));
        CHECK_EQ((int)cpp.ActLike, HOUSE_BAD);
        CHECK_EQ((int)cpp.IsCaptured, 1);
        cnc_building_td_destroy(rs);
    }
    {
        BuildingClass cpp(STRUCT_WEAP, HOUSE_BAD);
        void *rs = cnc_building_td_new(STRUCT_WEAP, HOUSE_BAD);
        CHECK_EQ((int)cpp.ActLike, cnc_building_td_get_actlike(rs));
        CHECK_EQ((int)cpp.IsCaptured, (int)cnc_building_td_get_is_captured(rs));
        CHECK_EQ((int)cpp.ActLike, HOUSE_GOOD);
        CHECK_EQ((int)cpp.IsCaptured, 1);
        cnc_building_td_destroy(rs);
    }
    // Power_Output (LastStrength=0 after ctor -> 0 on both sides)
    {
        BuildingClass cpp(STRUCT_POWER, HOUSE_GOOD);
        void *rs = cnc_building_td_new(STRUCT_POWER, HOUSE_GOOD);
        CHECK_EQ(cpp.Power_Output(), cnc_building_td_power_output(rs));
        cnc_building_td_destroy(rs);
    }
    // As_Target / coords / refund / pips / demolish / capture / fire direction
    {
        BuildingClass cpp(STRUCT_WEAP, HOUSE_GOOD);
        void *rs = cnc_building_td_new(STRUCT_WEAP, HOUSE_GOOD);
        cpp.Coord = 0x00020003; cnc_building_td_set_coord(rs, 0x00020003);
        CHECK_EQ((int)cpp.As_Target(), cnc_building_td_as_target(rs));
        CHECK_EQ((int)cpp.Center_Coord(), (int)cnc_building_td_center_coord(rs));
        CHECK_EQ((int)cpp.Target_Coord(), (int)cnc_building_td_target_coord(rs));
        CHECK_EQ(cpp.Refund_Amount(), cnc_building_td_refund_amount(rs));
        CHECK_EQ(cpp.Pip_Count(), cnc_building_td_pip_count(rs));
        CHECK_EQ((int)cpp.Can_Demolish(), (int)cnc_building_td_can_demolish(rs));
        CHECK_EQ((int)cpp.Can_Capture(), (int)cnc_building_td_can_capture(rs));
        CHECK_EQ((int)cpp.Fire_Direction(), cnc_building_td_fire_direction(rs));
        CHECK_EQ(cpp.Validate(), cnc_building_td_validate(rs));
        cnc_building_td_destroy(rs);
    }
    // strength mutation does not affect Power_Output scaling inputs beyond LastStrength (still 0)
    {
        BuildingClass cpp(STRUCT_POWER, HOUSE_GOOD);
        void *rs = cnc_building_td_new(STRUCT_POWER, HOUSE_GOOD);
        cpp.Strength = 250; cnc_building_td_set_strength(rs, 250);
        CHECK_EQ((int)cpp.Strength, cnc_building_td_get_strength(rs));
        CHECK_EQ(cpp.Power_Output(), cnc_building_td_power_output(rs));
        cnc_building_td_destroy(rs);
    }
    std::printf("all ok: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}

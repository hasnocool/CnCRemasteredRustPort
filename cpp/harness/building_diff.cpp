// Differential test: `BuildingClass` from REDALERT/BUILDING.CPP vs the
// cpp2rust translation (rust/cnc_building).
//
// Adapted from building_td_diff.cpp: same drive pattern (fixture type
// slots, fresh objects per case, destroy after), against the RA surface.
// Differences from the TD harness, all RA-surface driven:
//   * BuildingTypes is a DynamicVectorClass<BuildingTypeClass*> here, so
//     the fixture calloc-allocates each slot (the Rust setter allocates
//     a zeroed slot the same way) instead of indexing a static array;
//   * no cnc_building_validate / cnc_building_set_game_to_play in the RA
//     ABI -- Validate is dropped and the game mode is set through
//     Session.Type (cnc_building_set_session_type);
//   * no TD-specific ActLike/IsCaptured pins (RA capture semantics
//     differ); every check is C++-vs-Rust agreement.
//
// BLOCKER (not wired into run.sh): the RA extracted stub cannot construct
// a BuildingClass at all. TechnoClass::TechnoClass (buildingstub.cpp:405)
// initialises House to 0 and ignores its house argument, while the shipped
// BuildingClass ctor init list reads House->ActLike (building.cpp:1603) --
// segfault on first construction (verified under gdb). The TD stub/ctor
// pair does not deref House there, which is why building_td_diff runs.
// Fix belongs to the extraction lane (stub TechnoClass ctor must resolve
// House via HouseClass::As_Pointer); wire this harness once it lands.
//
//
// Build/run (mirrors cpp/harness/run.sh):
//   clang++ -std=c++14 -O2 -w -DTRUE_FALSE_DEFINED \
//     -Icpp/extracted/building -isystem cpp/win32shim \
//     cpp/harness/building_diff.cpp cpp/extracted/building/building.cpp \
//     cpp/extracted/building/buildingstub.cpp \
//     rust/target/release/libcnc_building.a -lpthread -ldl -lm \
//     -o /tmp/cnc_building_diff
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include "building.h"
extern "C" {
void *cnc_building_new(int type_, int house);
void cnc_building_destroy(void *b);
int cnc_building_to_struct(const void *b);
void cnc_building_set_building_type(int struct_type, int cost, int power, int drain, int capacity, int max_strength, int primary, int two_shooter, int max_ammo, int sight, int is_factory, int to_build);
int cnc_building_power_output(const void *b);
int cnc_building_as_target(const void *b);
unsigned cnc_building_center_coord(const void *b);
unsigned cnc_building_target_coord(const void *b);
int cnc_building_refund_amount(const void *b);
int cnc_building_pip_count(const void *b);
bool cnc_building_can_demolish(const void *b);
bool cnc_building_can_capture(const void *b);
int cnc_building_fire_direction(const void *b);
int cnc_building_get_strength(const void *b);
void cnc_building_set_strength(void *b, int v);
unsigned cnc_building_get_coord(const void *b);
void cnc_building_set_coord(void *b, unsigned v);
int cnc_building_get_bstate(const void *b);
void cnc_building_set_bstate(void *b, int v);
int cnc_building_get_actlike(const void *b);
unsigned cnc_building_get_is_captured(const void *b);
void cnc_building_set_scenario_init(int v);
void cnc_building_set_session_type(int v);
}
static int checks = 0;
static int failures = 0;
#define CHECK_EQ(a, b) do { checks++; auto _a = (a); auto _b = (b); if (!(_a == _b)) { failures++; if (failures <= 40) std::printf("FAIL line %d: %s == %s (%lld vs %lld)\n", __LINE__, #a, #b, (long long)_a, (long long)_b); } } while (0)
static void fixture_type(StructType t, int cost, int power, int drain, unsigned capacity,
	int max_strength, WeaponType primary, int two_shooter, int max_ammo, int sight,
	int is_factory, RTTIType to_build)
{
	BuildingTypeClass *&slot = BuildingTypes.Ptr((int)t);
	if (!slot) slot = (BuildingTypeClass *)std::calloc(1, sizeof(BuildingTypeClass));
	slot->Type = t;
	slot->Cost = cost;
	slot->Power = power;
	slot->Drain = drain;
	slot->Capacity = capacity;
	slot->MaxStrength = (unsigned short)max_strength;
	slot->Primary = primary;
	slot->IsTwoShooter = two_shooter != 0;
	slot->MaxAmmo = max_ammo;
	slot->SightRange = sight;
	slot->IsFactory = is_factory != 0;
	slot->ToBuild = to_build;
	cnc_building_set_building_type((int)t, cost, power, drain, (int)capacity, max_strength,
		(int)primary, two_shooter, max_ammo, sight, is_factory, (int)to_build);
}
static void fixture(void) {
    fixture_type(STRUCT_WEAP, 2000, 0, 30, 0, 400, WEAPON_NONE, 0, 0, 5, 1, RTTI_UNITTYPE);
    fixture_type(STRUCT_POWER, 300, 100, 0, 0, 500, WEAPON_NONE, 0, 0, 0, 0, RTTI_NONE);
    fixture_type(STRUCT_REFINERY, 2000, -10, 0, 1000, 1000, WEAPON_NONE, 0, 0, 0, 0, RTTI_NONE);
    fixture_type(STRUCT_CONST, 1000, 0, 0, 0, 300, WEAPON_NONE, 0, 0, 0, 0, RTTI_NONE);
    Session.Type = GAME_NORMAL;
    cnc_building_set_session_type(GAME_NORMAL);
    ScenarioInit = 0;
    cnc_building_set_scenario_init(0);
}
int main(void) {
    fixture();
    // ctor state
    {
        BuildingClass cpp(STRUCT_WEAP, HOUSE_GOOD);
        void *rs = cnc_building_new(STRUCT_WEAP, HOUSE_GOOD);
        CHECK_EQ((int)cpp, cnc_building_to_struct(rs));
        CHECK_EQ((int)cpp.Strength, cnc_building_get_strength(rs));
        CHECK_EQ((int)cpp.ActLike, cnc_building_get_actlike(rs));
        CHECK_EQ((int)cpp.IsCaptured, (int)cnc_building_get_is_captured(rs));
        CHECK_EQ((int)cpp.BState, cnc_building_get_bstate(rs));
        CHECK_EQ((int)cpp.Coord, (int)cnc_building_get_coord(rs));
        cnc_building_destroy(rs);
    }
    {
        BuildingClass cpp(STRUCT_CONST, HOUSE_GOOD);
        void *rs = cnc_building_new(STRUCT_CONST, HOUSE_GOOD);
        CHECK_EQ((int)cpp.ActLike, cnc_building_get_actlike(rs));
        CHECK_EQ((int)cpp.IsCaptured, (int)cnc_building_get_is_captured(rs));
        cnc_building_destroy(rs);
    }
    {
        BuildingClass cpp(STRUCT_WEAP, HOUSE_BAD);
        void *rs = cnc_building_new(STRUCT_WEAP, HOUSE_BAD);
        CHECK_EQ((int)cpp.ActLike, cnc_building_get_actlike(rs));
        CHECK_EQ((int)cpp.IsCaptured, (int)cnc_building_get_is_captured(rs));
        cnc_building_destroy(rs);
    }
    // Power_Output (LastStrength=0 after ctor -> 0 on both sides)
    {
        BuildingClass cpp(STRUCT_POWER, HOUSE_GOOD);
        void *rs = cnc_building_new(STRUCT_POWER, HOUSE_GOOD);
        CHECK_EQ(cpp.Power_Output(), cnc_building_power_output(rs));
        cnc_building_destroy(rs);
    }
    // As_Target / coords / refund / pips / demolish / capture / fire direction
    {
        BuildingClass cpp(STRUCT_WEAP, HOUSE_GOOD);
        void *rs = cnc_building_new(STRUCT_WEAP, HOUSE_GOOD);
        cpp.Coord = 0x00020003; cnc_building_set_coord(rs, 0x00020003);
        CHECK_EQ((int)cpp.As_Target(), cnc_building_as_target(rs));
        CHECK_EQ((int)cpp.Center_Coord(), (int)cnc_building_center_coord(rs));
        CHECK_EQ((int)cpp.Target_Coord(), (int)cnc_building_target_coord(rs));
        CHECK_EQ(cpp.Refund_Amount(), cnc_building_refund_amount(rs));
        CHECK_EQ(cpp.Pip_Count(), cnc_building_pip_count(rs));
        CHECK_EQ((int)cpp.Can_Demolish(), (int)cnc_building_can_demolish(rs));
        CHECK_EQ((int)cpp.Can_Capture(), (int)cnc_building_can_capture(rs));
        CHECK_EQ((int)cpp.Fire_Direction(), cnc_building_fire_direction(rs));
        cnc_building_destroy(rs);
    }
    // strength mutation
    {
        BuildingClass cpp(STRUCT_POWER, HOUSE_GOOD);
        void *rs = cnc_building_new(STRUCT_POWER, HOUSE_GOOD);
        cpp.Strength = 250; cnc_building_set_strength(rs, 250);
        CHECK_EQ((int)cpp.Strength, cnc_building_get_strength(rs));
        CHECK_EQ(cpp.Power_Output(), cnc_building_power_output(rs));
        cpp.BState = BSTATE_ACTIVE; cnc_building_set_bstate(rs, BSTATE_ACTIVE);
        CHECK_EQ((int)cpp.BState, cnc_building_get_bstate(rs));
        cnc_building_destroy(rs);
    }
    std::printf("all ok: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}

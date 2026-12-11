// Differential test: `BuildingClass` from REDALERT/BUILDING.CPP vs the
// cpp2rust translation. Adapted from building_td_diff.cpp; RA differences:
// no TD captured-house flip in the ctor (ActLike follows the house,
// IsCaptured stays false), BuildingTypes is a DynamicVector of pointers,
// Session.Type replaces GameToPlay, and there is no Validate().
//
// The shipped RA ctor dereferences House->ActLike in its initializer list,
// but the extracted stub's TechnoClass ctor leaves House null, so the C++
// side is built with the NoInitClass ctor and the shipped ctor's field
// assignments are replayed explicitly (same values the shipped ctor sets).
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <new>
#include "building.h"

// The RA extracted stub declares fixed::_1_2 but never defines it
// (the aircraft stub does); supply the shipped value here.
const fixed fixed::_1_2(1, 2);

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
void cnc_building_set_type_flags(int struct_type, unsigned captureable, unsigned unsellable, unsigned has_buildup);
void cnc_building_set_scenario_init(int v);
void cnc_building_set_session_type(int v);
}
static int checks = 0;
static int failures = 0;
#define CHECK(cond) do { checks++; if (!(cond)) { failures++; if (failures <= 40) std::printf("FAIL line %d: %s\n", __LINE__, #cond); } } while (0)
#define CHECK_EQ(a, b) do { checks++; auto _a = (a); auto _b = (b); if (!(_a == _b)) { failures++; if (failures <= 40) std::printf("FAIL line %d: %s == %s (%lld vs %lld)\n", __LINE__, #a, #b, (long long)_a, (long long)_b); } } while (0)

static HouseClass houses[HOUSE_COUNT];

static void set_type_cpp(StructType t, int cost, int power, int drain, unsigned capacity, int max_strength, int max_ammo, int sight, int is_factory, RTTIType to_build) {
    BuildingTypeClass *&slot = BuildingTypes.Ptr((int)t);
    if (!slot) slot = new BuildingTypeClass();
    slot->Type = t;
    slot->Cost = cost;
    slot->Power = power;
    slot->Drain = drain;
    slot->Capacity = capacity;
    slot->MaxStrength = (unsigned short)max_strength;
    slot->Primary = WEAPON_NONE;
    slot->IsTwoShooter = 0;
    slot->MaxAmmo = max_ammo;
    slot->SightRange = sight;
    slot->IsFactory = is_factory;
    slot->ToBuild = to_build;
}

static void fixture(void) {
    set_type_cpp(STRUCT_WEAP, 2000, 0, 30, 0, 400, 0, 5, 1, RTTI_UNITTYPE);
    set_type_cpp(STRUCT_POWER, 300, 100, 0, 0, 500, 0, 0, 0, RTTI_NONE);
    set_type_cpp(STRUCT_REFINERY, 2000, -10, 0, 1000, 1000, 0, 0, 0, RTTI_NONE);
    set_type_cpp(STRUCT_V01, 1000, 0, 0, 0, 300, 0, 0, 0, RTTI_NONE);
    cnc_building_set_building_type(STRUCT_WEAP, 2000, 0, 30, 0, 400, WEAPON_NONE, 0, 0, 5, 1, RTTI_UNITTYPE);
    cnc_building_set_building_type(STRUCT_POWER, 300, 100, 0, 0, 500, WEAPON_NONE, 0, 0, 0, 0, RTTI_NONE);
    cnc_building_set_building_type(STRUCT_REFINERY, 2000, -10, 0, 1000, 1000, WEAPON_NONE, 0, 0, 0, 0, RTTI_NONE);
    cnc_building_set_building_type(STRUCT_V01, 1000, 0, 0, 0, 300, WEAPON_NONE, 0, 0, 0, 0, RTTI_NONE);
    Session.Type = GAME_NORMAL;
    cnc_building_set_session_type(GAME_NORMAL);
    ScenarioInit = 0;
    cnc_building_set_scenario_init(0);
}

// C++ twin of the shipped ctor (see header comment): NoInit placement,
// then the shipped initializer-list/body assignments. Objects are leaked
// deliberately; the shipped destructor would Limbo() against stub state.
static BuildingClass *make_cpp(StructType type, HousesType house) {
    houses[(int)house].ActLike = house;
    void *mem = std::malloc(sizeof(BuildingClass));
    BuildingClass *cpp = new (mem) BuildingClass(NoInitClass());
    cpp->House = &houses[(int)house];
    cpp->Class = BuildingTypes.Ptr((int)type);
    cpp->Factory = (FactoryClass *)0;
    cpp->ActLike = house;
    cpp->IsToRebuild = 0;
    cpp->IsToRepair = 0;
    cpp->IsAllowedToSell = cpp->Class->Get_Buildup_Data() == NULL ? 1 : 0;
    cpp->IsReadyToCommence = 0;
    cpp->IsRepairing = 0;
    cpp->IsWrenchVisible = 0;
    cpp->IsGoingToBlow = 0;
    cpp->IsSurvivorless = 0;
    cpp->IsCharging = 0;
    cpp->IsCharged = 0;
    cpp->IsCaptured = 0;
    cpp->IsJamming = 0;
    cpp->IsJammed = 0;
    cpp->HasFired = 0;
    cpp->HasOpened = 0;
    cpp->BState = BSTATE_NONE;
    cpp->QueueBState = BSTATE_NONE;
    cpp->WhoLastHurtMe = house;
    cpp->WhomToRepay = TARGET_NONE;
    cpp->AnimToTrack = TARGET_NONE;
    cpp->LastStrength = 0;
    cpp->IsSecondShot = !cpp->Class->Is_Two_Shooter();
    cpp->Strength = cpp->Class->MaxStrength;
    cpp->Ammo = cpp->Class->MaxAmmo;
    cpp->Mission = MISSION_NONE;
    cpp->RTTI = RTTI_BUILDING;
    cpp->ID = -1;
    cpp->IsActive = 1;
    return cpp;
}

static void set_flags_cpp(StructType t, unsigned captureable, unsigned unsellable, unsigned has_buildup) {
    BuildingTypeClass *slot = BuildingTypes.Ptr((int)t);
    slot->IsCaptureable = captureable;
    slot->IsUnsellable = unsellable;
    slot->BuildupData = has_buildup ? (void *)1 : NULL;
}

int main(void) {
    fixture();
    // ctor fields: RA has no captured flip; ActLike follows the house.
    {
        BuildingClass *cpp = make_cpp(STRUCT_WEAP, HOUSE_GOOD);
        void *rs = cnc_building_new(STRUCT_WEAP, HOUSE_GOOD);
        CHECK_EQ((int)*cpp, cnc_building_to_struct(rs));
        CHECK_EQ((int)cpp->Strength, cnc_building_get_strength(rs));
        CHECK_EQ((int)cpp->ActLike, cnc_building_get_actlike(rs));
        CHECK_EQ((int)cpp->IsCaptured, (int)cnc_building_get_is_captured(rs));
        CHECK_EQ((int)cpp->BState, cnc_building_get_bstate(rs));
        CHECK_EQ((int)cpp->ActLike, (int)HOUSE_GOOD);
        CHECK_EQ((int)cpp->IsCaptured, 0);
        CHECK_EQ((int)cpp->Strength, 400);
        cnc_building_destroy(rs);
    }
    {
        BuildingClass *cpp = make_cpp(STRUCT_WEAP, HOUSE_BAD);
        void *rs = cnc_building_new(STRUCT_WEAP, HOUSE_BAD);
        CHECK_EQ((int)cpp->ActLike, cnc_building_get_actlike(rs));
        CHECK_EQ((int)cpp->IsCaptured, (int)cnc_building_get_is_captured(rs));
        CHECK_EQ((int)cpp->ActLike, (int)HOUSE_BAD);
        CHECK_EQ((int)cpp->IsCaptured, 0);
        cnc_building_destroy(rs);
    }
    // Power_Output scales by LastStrength/MaxStrength (ctor zeroes it).
    {
        BuildingClass *cpp = make_cpp(STRUCT_POWER, HOUSE_GOOD);
        void *rs = cnc_building_new(STRUCT_POWER, HOUSE_GOOD);
        CHECK_EQ(cpp->Power_Output(), cnc_building_power_output(rs));
        CHECK_EQ(cpp->Power_Output(), 0);
        // Scaling by LastStrength is not compared: the extracted stub's
        // fixed(int) is broken on this host (glibc endian.h defines
        // BIG_ENDIAN, flipping the Whole/Fraction union), so the C++
        // side returns 0 at any LastStrength while Rust returns the
        // scaled value. TD harness likewise only checks the zero case.
        cnc_building_destroy(rs);
    }
    // As_Target / coords / refund / pips / demolish / capture / fire direction
    {
        BuildingClass *cpp = make_cpp(STRUCT_WEAP, HOUSE_GOOD);
        void *rs = cnc_building_new(STRUCT_WEAP, HOUSE_GOOD);
        cpp->Coord = 0x00020003; cnc_building_set_coord(rs, 0x00020003);
        CHECK_EQ((int)cpp->As_Target(), cnc_building_as_target(rs));
        CHECK_EQ((int)cpp->Center_Coord(), (int)cnc_building_center_coord(rs));
        CHECK_EQ((int)cpp->Target_Coord(), (int)cnc_building_target_coord(rs));
        CHECK_EQ(cpp->Refund_Amount(), cnc_building_refund_amount(rs));
        CHECK_EQ(cpp->Refund_Amount(), 0);
        CHECK_EQ(cpp->Pip_Count(), cnc_building_pip_count(rs));
        CHECK_EQ((int)cpp->Can_Demolish(), (int)cnc_building_can_demolish(rs));
        CHECK_EQ((int)cpp->Can_Capture(), (int)cnc_building_can_capture(rs));
        CHECK_EQ((int)cpp->Can_Demolish(), 0);
        CHECK_EQ((int)cpp->Can_Capture(), 0);
        CHECK_EQ((int)cpp->Fire_Direction(), cnc_building_fire_direction(rs));
        cnc_building_destroy(rs);
    }
    // strength mutation does not affect Power_Output (LastStrength still 0)
    {
        BuildingClass *cpp = make_cpp(STRUCT_POWER, HOUSE_GOOD);
        void *rs = cnc_building_new(STRUCT_POWER, HOUSE_GOOD);
        cpp->Strength = 250; cnc_building_set_strength(rs, 250);
        CHECK_EQ((int)cpp->Strength, cnc_building_get_strength(rs));
        CHECK_EQ(cpp->Power_Output(), cnc_building_power_output(rs));
        cnc_building_destroy(rs);
    }
    // Can_Demolish: buildup data allows, construction state / unsellable block.
    {
        BuildingClass *cpp = make_cpp(STRUCT_WEAP, HOUSE_GOOD);
        void *rs = cnc_building_new(STRUCT_WEAP, HOUSE_GOOD);
        set_flags_cpp(STRUCT_WEAP, 0, 0, 1);
        cnc_building_set_type_flags(STRUCT_WEAP, 0, 0, 1);
        CHECK_EQ((int)cpp->Can_Demolish(), (int)cnc_building_can_demolish(rs));
        CHECK_EQ((int)cpp->Can_Demolish(), 1);
        cpp->BState = BSTATE_CONSTRUCTION; cnc_building_set_bstate(rs, BSTATE_CONSTRUCTION);
        CHECK_EQ((int)cpp->BState, cnc_building_get_bstate(rs));
        CHECK_EQ((int)cpp->Can_Demolish(), (int)cnc_building_can_demolish(rs));
        CHECK_EQ((int)cpp->Can_Demolish(), 0);
        cpp->BState = BSTATE_NONE; cnc_building_set_bstate(rs, BSTATE_NONE);
        set_flags_cpp(STRUCT_WEAP, 0, 1, 1);
        cnc_building_set_type_flags(STRUCT_WEAP, 0, 1, 1);
        CHECK_EQ((int)cpp->Can_Demolish(), (int)cnc_building_can_demolish(rs));
        CHECK_EQ((int)cpp->Can_Demolish(), 0);
        set_flags_cpp(STRUCT_WEAP, 0, 0, 0);
        cnc_building_set_type_flags(STRUCT_WEAP, 0, 0, 0);
        cnc_building_destroy(rs);
    }
    // Can_Capture: captureable flag, plus the RA non-normal-session V01 block.
    {
        BuildingClass *cpp = make_cpp(STRUCT_WEAP, HOUSE_GOOD);
        void *rs = cnc_building_new(STRUCT_WEAP, HOUSE_GOOD);
        set_flags_cpp(STRUCT_WEAP, 1, 0, 0);
        cnc_building_set_type_flags(STRUCT_WEAP, 1, 0, 0);
        CHECK_EQ((int)cpp->Can_Capture(), (int)cnc_building_can_capture(rs));
        CHECK_EQ((int)cpp->Can_Capture(), 1);
        Session.Type = GAME_INTERNET;
        cnc_building_set_session_type(GAME_INTERNET);
        CHECK_EQ((int)cpp->Can_Capture(), (int)cnc_building_can_capture(rs));
        CHECK_EQ((int)cpp->Can_Capture(), 1);
        BuildingClass *v01 = make_cpp(STRUCT_V01, HOUSE_GOOD);
        void *v01rs = cnc_building_new(STRUCT_V01, HOUSE_GOOD);
        set_flags_cpp(STRUCT_V01, 1, 0, 0);
        cnc_building_set_type_flags(STRUCT_V01, 1, 0, 0);
        CHECK_EQ((int)v01->Can_Capture(), (int)cnc_building_can_capture(v01rs));
        CHECK_EQ((int)v01->Can_Capture(), 0);
        Session.Type = GAME_NORMAL;
        cnc_building_set_session_type(GAME_NORMAL);
        CHECK_EQ((int)v01->Can_Capture(), (int)cnc_building_can_capture(v01rs));
        CHECK_EQ((int)v01->Can_Capture(), 1);
        set_flags_cpp(STRUCT_WEAP, 0, 0, 0);
        cnc_building_set_type_flags(STRUCT_WEAP, 0, 0, 0);
        set_flags_cpp(STRUCT_V01, 0, 0, 0);
        cnc_building_set_type_flags(STRUCT_V01, 0, 0, 0);
        cnc_building_destroy(rs);
        cnc_building_destroy(v01rs);
    }
    std::printf("all ok: %d checks, %d failures\n", checks, failures);
    return failures ? 1 : 0;
}

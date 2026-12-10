// Differential test: `InfantryClass` from REDALERT/INFANTRY.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/infantry/`; the Rust side is `rust/cnc_infantry`. Both are
// driven with the same fixture state (infantry-type table entries) and
// every observable -- constructor fields, type/RTTI answers, target
// identity, shape number, full name, mission-attack early-out,
// choreographed action refusal/acceptance, can-fire/fire-coord recorder
// answers, limbo and the empty Read_INI -- is compared field by field.
//
// What is worth pinning, read off the shipped functions:
//
//   * the constructor copies Ammo/IsCloakable/Strength from the type
//     entry, arms the second shot for non-two-shooters and starts
//     Doing at DO_NOTHING with Fear at FEAR_NONE;
//   * `Shape_Number` with zeroed DoControls answers 0 (Count 0 clamps
//     the modulus to 1, Jump/Frame are 0);
//   * `Full_Name` answers TXT_TECHNICIAN for a technician and the type
//     recorder (0) otherwise;
//   * `Mission_Attack` on a non-bomber/non-capture type defers to the
//     Foot recorder (0);
//   * `Do_Action` refuses every action while DoControls Count is 0 and
//     accepts DO_LIE_DOWN (setting IsProne) once Count is set;
//   * `Can_Fire` defers to the Techno recorder (FIRE_ILLEGAL) and
//     `Fire_Coord` answers the recorder coordinate (0);
//   * `Limbo` ends in limbo on both sides.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "infantry.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_infantry_new(int type_, int house);
void cnc_infantry_destroy(void *infantry);
int cnc_infantry_to_type(void *infantry);
int cnc_infantry_what_am_i(void *infantry);
int cnc_infantry_as_target(void *infantry);
void cnc_infantry_infantry_add(void *infantry);
void cnc_infantry_infantry_clear(void);
int cnc_infantry_infantry_count(void);
void cnc_infantry_set_coord(void *infantry, uint32_t value);
uint32_t cnc_infantry_get_coord(void *infantry);
uint32_t cnc_infantry_get_is_in_limbo(void *infantry);
int cnc_infantry_shape_number(void *infantry, int window);
int cnc_infantry_full_name(void *infantry);
int cnc_infantry_mission_attack(void *infantry);
bool cnc_infantry_limbo(void *infantry);
int cnc_infantry_can_fire(void *infantry, uint16_t target, int which);
uint32_t cnc_infantry_fire_coord(void *infantry, int which);
bool cnc_infantry_do_action(void *infantry, int todo, bool force);
bool cnc_infantry_is_ready_to_random_animate(void *infantry);
int cnc_infantry_get_ammo(void *infantry);
int cnc_infantry_get_strength(void *infantry);
uint32_t cnc_infantry_get_is_cloakable(void *infantry);
uint32_t cnc_infantry_get_is_second_shot(void *infantry);
int cnc_infantry_get_doing(void *infantry);
int cnc_infantry_get_fear(void *infantry);
uint32_t cnc_infantry_get_is_prone(void *infantry);
void cnc_infantry_set_is_technician(void *infantry, uint32_t value);
void cnc_infantry_read_ini(void);
void cnc_infantry_set_infantrytype_type(int index, int value);
void cnc_infantry_set_infantrytype_maxammo(int index, int value);
void cnc_infantry_set_infantrytype_max_strength(int index, int value);
void cnc_infantry_set_infantrytype_is_cloakable(int index, uint32_t value);
void cnc_infantry_set_infantrytype_is_two_shooter(int index, uint32_t value);
void cnc_infantry_set_do_controls_count(int index, int todo, int count);
}

static int checks = 0;
static int failures = 0;

#define CHECK_EQ(a, b) do { \
	checks++; \
	auto _a = (a); \
	auto _b = (b); \
	if (!(_a == _b)) { \
		failures++; \
		if (failures <= 40) std::printf("FAIL line %d: %s == %s (%lld vs %lld)\n", __LINE__, #a, #b, (long long)_a, (long long)_b); \
	} \
} while (0)

int main(void)
{
	// --- Constructor: fields copied from the type entry. ---
	const int tidx = 3;
	InfantryTypes.Ptr(tidx)->Type = INFANTRY_E1;
	InfantryTypes.Ptr(tidx)->MaxAmmo = 7;
	InfantryTypes.Ptr(tidx)->IsCloakable = 1;
	InfantryTypes.Ptr(tidx)->MaxStrength = 100;
	InfantryTypes.Ptr(tidx)->IsTwoShooter = 0;
	std::memset(InfantryTypes.Ptr(tidx)->DoControls, 0, sizeof(InfantryTypes.Ptr(tidx)->DoControls));
	cnc_infantry_set_infantrytype_type(tidx, INFANTRY_E1);
	cnc_infantry_set_infantrytype_maxammo(tidx, 7);
	cnc_infantry_set_infantrytype_is_cloakable(tidx, 1);
	cnc_infantry_set_infantrytype_max_strength(tidx, 100);
	cnc_infantry_set_infantrytype_is_two_shooter(tidx, 0);

	InfantryClass *cpp_inf = new InfantryClass((InfantryType)tidx, HOUSE_GOOD);
	void *rs_inf = cnc_infantry_new(tidx, HOUSE_GOOD);

	CHECK_EQ((int)cpp_inf->Ammo, cnc_infantry_get_ammo(rs_inf));
	CHECK_EQ(7, cnc_infantry_get_ammo(rs_inf));
	CHECK_EQ((int)cpp_inf->Strength, cnc_infantry_get_strength(rs_inf));
	CHECK_EQ(100, cnc_infantry_get_strength(rs_inf));
	CHECK_EQ((int)cpp_inf->IsCloakable, (int)cnc_infantry_get_is_cloakable(rs_inf));
	CHECK_EQ(1, (int)cnc_infantry_get_is_cloakable(rs_inf));
	CHECK_EQ((int)cpp_inf->IsSecondShot, (int)cnc_infantry_get_is_second_shot(rs_inf));
	CHECK_EQ(1, (int)cnc_infantry_get_is_second_shot(rs_inf));
	CHECK_EQ((int)(InfantryType)*cpp_inf, cnc_infantry_to_type(rs_inf));
	CHECK_EQ((int)INFANTRY_E1, cnc_infantry_to_type(rs_inf));
	CHECK_EQ((int)cpp_inf->What_Am_I(), cnc_infantry_what_am_i(rs_inf));
	CHECK_EQ((int)RTTI_INFANTRY, cnc_infantry_what_am_i(rs_inf));
	CHECK_EQ((int)cpp_inf->Doing, cnc_infantry_get_doing(rs_inf));
	CHECK_EQ((int)DO_NOTHING, cnc_infantry_get_doing(rs_inf));
	CHECK_EQ((int)cpp_inf->Fear, cnc_infantry_get_fear(rs_inf));
	CHECK_EQ((int)FEAR_NONE, cnc_infantry_get_fear(rs_inf));

	// --- As_Target through the Infantry vector fixture. ---
	Infantry.Clear();
	cnc_infantry_infantry_clear();
	CHECK_EQ((int)cpp_inf->As_Target(), cnc_infantry_as_target(rs_inf));
	Infantry.Add(cpp_inf);
	cnc_infantry_infantry_add(rs_inf);
	CHECK_EQ(Infantry.Count(), cnc_infantry_infantry_count());
	CHECK_EQ(1, cnc_infantry_infantry_count());

	cpp_inf->IsActive = 1;
	cpp_inf->Coord = 0x12345678UL;
	cnc_infantry_set_coord(rs_inf, 0x12345678U);
	CHECK_EQ((long long)cpp_inf->Coord, (long long)cnc_infantry_get_coord(rs_inf));

	// --- Shape_Number with zeroed DoControls. ---
	CHECK_EQ(cpp_inf->Shape_Number(WINDOW_MAIN), cnc_infantry_shape_number(rs_inf, (int)WINDOW_MAIN));
	CHECK_EQ(0, cnc_infantry_shape_number(rs_inf, (int)WINDOW_MAIN));

	// --- Full_Name: recorder fallthrough, then technician text. ---
	CHECK_EQ(cpp_inf->Full_Name(), cnc_infantry_full_name(rs_inf));
	CHECK_EQ(0, cnc_infantry_full_name(rs_inf));
	cpp_inf->IsTechnician = true;
	cnc_infantry_set_is_technician(rs_inf, 1);
	CHECK_EQ(cpp_inf->Full_Name(), cnc_infantry_full_name(rs_inf));
	CHECK_EQ(306, cnc_infantry_full_name(rs_inf));
	cpp_inf->IsTechnician = false;
	cnc_infantry_set_is_technician(rs_inf, 0);

	// --- Mission_Attack early-out. ---
	CHECK_EQ(cpp_inf->Mission_Attack(), cnc_infantry_mission_attack(rs_inf));
	CHECK_EQ(0, cnc_infantry_mission_attack(rs_inf));

	// --- Can_Fire / Fire_Coord recorder answers. ---
	CHECK_EQ((int)cpp_inf->Can_Fire(TARGET_NONE, 0), cnc_infantry_can_fire(rs_inf, (uint16_t)TARGET_NONE, 0));
	CHECK_EQ((int)FIRE_ILLEGAL, cnc_infantry_can_fire(rs_inf, (uint16_t)TARGET_NONE, 0));
	CHECK_EQ((long long)cpp_inf->Fire_Coord(0), (long long)cnc_infantry_fire_coord(rs_inf, 0));
	CHECK_EQ(0, (int)cnc_infantry_fire_coord(rs_inf, 0));

	// --- Do_Action: refused with zeroed controls, accepted once set. ---
	{
		int cpp_result = (int)cpp_inf->Do_Action(DO_LIE_DOWN, false);
		int rs_result = (int)cnc_infantry_do_action(rs_inf, (int)DO_LIE_DOWN, false);
		CHECK_EQ(cpp_result, rs_result);
		CHECK_EQ(0, rs_result);
	}
	InfantryTypes.Ptr(tidx)->DoControls[DO_LIE_DOWN].Count = 3;
	cnc_infantry_set_do_controls_count(tidx, (int)DO_LIE_DOWN, 3);
	{
		int cpp_result = (int)cpp_inf->Do_Action(DO_LIE_DOWN, false);
		int rs_result = (int)cnc_infantry_do_action(rs_inf, (int)DO_LIE_DOWN, false);
		CHECK_EQ(cpp_result, rs_result);
		CHECK_EQ(1, rs_result);
	}
	CHECK_EQ((int)cpp_inf->Doing, cnc_infantry_get_doing(rs_inf));
	CHECK_EQ((int)DO_LIE_DOWN, cnc_infantry_get_doing(rs_inf));
	CHECK_EQ((int)cpp_inf->IsProne, (int)cnc_infantry_get_is_prone(rs_inf));
	CHECK_EQ(1, (int)cnc_infantry_get_is_prone(rs_inf));

	// --- Limbo ends in limbo on both sides. ---
	CHECK_EQ((int)cpp_inf->Limbo(), (int)cnc_infantry_limbo(rs_inf));
	CHECK_EQ(1, (int)cnc_infantry_limbo(rs_inf));
	CHECK_EQ(1, (int)cpp_inf->IsInLimbo);
	CHECK_EQ((int)cpp_inf->IsInLimbo, (int)cnc_infantry_get_is_in_limbo(rs_inf));

	// --- Read_INI with an empty profile answer creates nothing. ---
	Infantry.Clear();
	cnc_infantry_infantry_clear();
	CCINIClass ini;
	InfantryClass::Read_INI(ini);
	cnc_infantry_read_ini();
	CHECK_EQ(Infantry.Count(), cnc_infantry_infantry_count());
	CHECK_EQ(0, cnc_infantry_infantry_count());

	delete cpp_inf;
	cnc_infantry_destroy(rs_inf);

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}

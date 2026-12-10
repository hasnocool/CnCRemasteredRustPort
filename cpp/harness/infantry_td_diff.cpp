// Differential test: `InfantryClass` from TIBERIANDAWN/INFANTRY.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/infantry_td/`; the Rust side is `rust/cnc_infantry_td`. Both
// are driven with the same fixture state (infantry-type table entries, map
// cells, GameToPlay) and every observable -- constructor fields, type/RTTI
// answers, validate/target identity, fire coordinate, can-fire/rearm/
// greatest-threat answers, the Do_Action interrupt state machine,
// stop-driver/limbo occupation bits, kill stoking, boxing-mission clear
// and the Read_INI empty-profile early-out -- is compared field by field.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "infantry.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_infantry_td_new(int type_, int house);
void cnc_infantry_td_destroy(void *inf);
int cnc_infantry_td_to_type(void *inf);
int cnc_infantry_td_what_am_i(void *inf);
int cnc_infantry_td_validate(void *inf);
int cnc_infantry_td_as_target(void *inf);
bool cnc_infantry_td_is_infantry(void *inf);
int cnc_infantry_td_full_name(void *inf);
void cnc_infantry_td_infantry_add(void *inf);
void cnc_infantry_td_infantry_clear(void);
int cnc_infantry_td_infantry_count(void);
void cnc_infantry_td_set_coord(void *inf, uint32_t value);
uint32_t cnc_infantry_td_get_coord(void *inf);
void cnc_infantry_td_set_is_in_limbo(void *inf, uint32_t value);
uint32_t cnc_infantry_td_get_is_in_limbo(void *inf);
void cnc_infantry_td_set_doing(void *inf, int value);
int cnc_infantry_td_get_doing(void *inf);
void cnc_infantry_td_set_is_technician(void *inf, uint32_t value);
void cnc_infantry_td_set_is_prone(void *inf, uint32_t value);
uint32_t cnc_infantry_td_get_is_prone(void *inf);
void cnc_infantry_td_set_is_boxing(void *inf, uint32_t value);
uint32_t cnc_infantry_td_get_is_boxing(void *inf);
int cnc_infantry_td_get_strength(void *inf);
int cnc_infantry_td_get_ammo(void *inf);
uint32_t cnc_infantry_td_get_is_second_shot(void *inf);
int cnc_infantry_td_get_kills(void *inf);
uint32_t cnc_infantry_td_fire_coord(void *inf, int which);
int cnc_infantry_td_can_fire(void *inf, uint16_t target, int which);
int cnc_infantry_td_rearm_delay(void *inf, bool second);
bool cnc_infantry_td_limbo(void *inf);
int cnc_infantry_td_mission_attack(void *inf);
int cnc_infantry_td_made_a_kill(void *inf);
bool cnc_infantry_td_do_action(void *inf, int todo, bool force);
void cnc_infantry_td_assign_mission(void *inf, int order);
bool cnc_infantry_td_stop_driver(void *inf);
uint16_t cnc_infantry_td_greatest_threat(void *inf, uint16_t threat);
void cnc_infantry_td_read_ini(char *buffer);
void cnc_infantry_td_set_infantrytype_type(int index, int value);
void cnc_infantry_td_set_infantrytype_max_strength(int index, int value);
void cnc_infantry_td_set_infantrytype_max_ammo(int index, int value);
void cnc_infantry_td_set_infantrytype_is_two_shooter(int index, uint32_t value);
void cnc_infantry_td_set_infantrytype_is_civilian(int index, uint32_t value);
void cnc_infantry_td_set_infantrytype_is_capture(int index, uint32_t value);
void cnc_infantry_td_set_infantrytype_primary(int index, int value);
void cnc_infantry_td_set_game_to_play(int value);
uint32_t cnc_infantry_td_get_is_stoked(void *inf);
int cnc_infantry_td_get_cell_flag_composite(int16_t cell);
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
	// --- Constructor: Strength/Ammo/IsSecondShot from the type entry. ---
	const int tidx = 3;
	InfantryTypes[tidx].Type = INFANTRY_E1;
	InfantryTypes[tidx].MaxStrength = 120;
	InfantryTypes[tidx].MaxAmmo = 7;
	InfantryTypes[tidx].IsTwoShooter = 0;
	InfantryTypes[tidx].IsCivilian = 0;
	InfantryTypes[tidx].IsCapture = 0;
	InfantryTypes[tidx].Primary = WEAPON_NONE;
	cnc_infantry_td_set_infantrytype_type(tidx, INFANTRY_E1);
	cnc_infantry_td_set_infantrytype_max_strength(tidx, 120);
	cnc_infantry_td_set_infantrytype_max_ammo(tidx, 7);
	cnc_infantry_td_set_infantrytype_is_two_shooter(tidx, 0);
	cnc_infantry_td_set_infantrytype_is_civilian(tidx, 0);
	cnc_infantry_td_set_infantrytype_is_capture(tidx, 0);
	cnc_infantry_td_set_infantrytype_primary(tidx, WEAPON_NONE);

	InfantryClass *cpp_inf = new InfantryClass((InfantryType)tidx, HOUSE_GOOD);
	void *rs_inf = cnc_infantry_td_new(tidx, HOUSE_GOOD);

	CHECK_EQ((int)cpp_inf->Strength, cnc_infantry_td_get_strength(rs_inf));
	CHECK_EQ(120, cnc_infantry_td_get_strength(rs_inf));
	CHECK_EQ((int)cpp_inf->Ammo, cnc_infantry_td_get_ammo(rs_inf));
	CHECK_EQ(7, cnc_infantry_td_get_ammo(rs_inf));
	CHECK_EQ((int)cpp_inf->IsSecondShot, (int)cnc_infantry_td_get_is_second_shot(rs_inf));
	CHECK_EQ(1, (int)cnc_infantry_td_get_is_second_shot(rs_inf));
	CHECK_EQ((int)(InfantryType)*cpp_inf, cnc_infantry_td_to_type(rs_inf));
	CHECK_EQ((int)INFANTRY_E1, cnc_infantry_td_to_type(rs_inf));
	CHECK_EQ((int)cpp_inf->What_Am_I(), cnc_infantry_td_what_am_i(rs_inf));
	CHECK_EQ((int)RTTI_INFANTRY, cnc_infantry_td_what_am_i(rs_inf));
	CHECK_EQ((int)cpp_inf->Is_Infantry(), (int)cnc_infantry_td_is_infantry(rs_inf));
	CHECK_EQ((int)cpp_inf->Doing, cnc_infantry_td_get_doing(rs_inf));
	CHECK_EQ((int)DO_NOTHING, cnc_infantry_td_get_doing(rs_inf));
	CHECK_EQ((int)cpp_inf->Fear, 0);
	CHECK_EQ((int)cpp_inf->Full_Name(), cnc_infantry_td_full_name(rs_inf));
	CHECK_EQ(0, cnc_infantry_td_full_name(rs_inf));

	cpp_inf->IsTechnician = 1;
	cnc_infantry_td_set_is_technician(rs_inf, 1);
	CHECK_EQ(cpp_inf->Full_Name(), cnc_infantry_td_full_name(rs_inf));
	CHECK_EQ(650, cnc_infantry_td_full_name(rs_inf));
	cpp_inf->IsTechnician = 0;
	cnc_infantry_td_set_is_technician(rs_inf, 0);

	// Two-shooter type entries clear IsSecondShot.
	InfantryTypes[tidx].IsTwoShooter = 1;
	cnc_infantry_td_set_infantrytype_is_two_shooter(tidx, 1);
	{
		InfantryClass *cpp2 = new InfantryClass((InfantryType)tidx, HOUSE_GOOD);
		void *rs2 = cnc_infantry_td_new(tidx, HOUSE_GOOD);
		CHECK_EQ((int)cpp2->IsSecondShot, (int)cnc_infantry_td_get_is_second_shot(rs2));
		CHECK_EQ(0, (int)cnc_infantry_td_get_is_second_shot(rs2));
		delete cpp2;
		cnc_infantry_td_destroy(rs2);
	}
	InfantryTypes[tidx].IsTwoShooter = 0;
	cnc_infantry_td_set_infantrytype_is_two_shooter(tidx, 0);

	// --- Validate / As_Target through the Infantry vector. ---
	Infantry.Clear();
	cnc_infantry_td_infantry_clear();
	CHECK_EQ(cpp_inf->Validate(), cnc_infantry_td_validate(rs_inf));
	CHECK_EQ((int)cpp_inf->As_Target(), cnc_infantry_td_as_target(rs_inf));
	Infantry.Add(cpp_inf);
	cnc_infantry_td_infantry_add(rs_inf);
	CHECK_EQ(Infantry.Count(), cnc_infantry_td_infantry_count());
	CHECK_EQ(1, cnc_infantry_td_infantry_count());
	CHECK_EQ(cpp_inf->Validate(), cnc_infantry_td_validate(rs_inf));
	CHECK_EQ((int)cpp_inf->As_Target(), cnc_infantry_td_as_target(rs_inf));

	// --- Fire_Coord: E4 answers Coord, others add XYP_COORD(0,-5). ---
	cpp_inf->Coord = 0x00100020UL;
	cnc_infantry_td_set_coord(rs_inf, 0x00100020U);
	CHECK_EQ((long long)cpp_inf->Fire_Coord(0), (long long)cnc_infantry_td_fire_coord(rs_inf, 0));
	CHECK_EQ((long long)(0x00100020UL + 0xFFFBUL), (long long)cnc_infantry_td_fire_coord(rs_inf, 0));
	InfantryTypes[tidx].Type = INFANTRY_E4;
	cnc_infantry_td_set_infantrytype_type(tidx, INFANTRY_E4);
	CHECK_EQ((long long)cpp_inf->Fire_Coord(0), (long long)cnc_infantry_td_fire_coord(rs_inf, 0));
	CHECK_EQ((long long)0x00100020UL, (long long)cnc_infantry_td_fire_coord(rs_inf, 0));
	InfantryTypes[tidx].Type = INFANTRY_E1;
	cnc_infantry_td_set_infantrytype_type(tidx, INFANTRY_E1);

	// --- Can_Fire / Rearm_Delay / Greatest_Threat. ---
	InfantryTypes[tidx].Primary = (WeaponType)0;
	cnc_infantry_td_set_infantrytype_primary(tidx, 0);
	CHECK_EQ((int)cpp_inf->Can_Fire(0, 0), cnc_infantry_td_can_fire(rs_inf, 0, 0));
	CHECK_EQ((int)FIRE_ILLEGAL, cnc_infantry_td_can_fire(rs_inf, 0, 0));
	InfantryTypes[tidx].Primary = WEAPON_NONE;
	cnc_infantry_td_set_infantrytype_primary(tidx, WEAPON_NONE);
	CHECK_EQ(cpp_inf->Rearm_Delay(false), cnc_infantry_td_rearm_delay(rs_inf, false));
	CHECK_EQ(cpp_inf->Rearm_Delay(true), cnc_infantry_td_rearm_delay(rs_inf, true));
	CHECK_EQ((int)cpp_inf->Greatest_Threat((ThreatType)0), (int)cnc_infantry_td_greatest_threat(rs_inf, 0));
	CHECK_EQ(0, (int)cnc_infantry_td_greatest_threat(rs_inf, 0));

	// --- Do_Action interrupt state machine. ---
	CHECK_EQ((int)cpp_inf->Do_Action(DO_STAND_READY, false), (int)cnc_infantry_td_do_action(rs_inf, DO_STAND_READY, false));
	CHECK_EQ((int)cpp_inf->Doing, cnc_infantry_td_get_doing(rs_inf));
	CHECK_EQ((int)cpp_inf->Do_Action(DO_PRONE, false), (int)cnc_infantry_td_do_action(rs_inf, DO_PRONE, false));
	CHECK_EQ((int)cpp_inf->Doing, cnc_infantry_td_get_doing(rs_inf));
	CHECK_EQ((int)cpp_inf->Do_Action(DO_LIE_DOWN, false), (int)cnc_infantry_td_do_action(rs_inf, DO_LIE_DOWN, false));
	CHECK_EQ((int)cpp_inf->Doing, cnc_infantry_td_get_doing(rs_inf));
	CHECK_EQ((int)cpp_inf->IsProne, (int)cnc_infantry_td_get_is_prone(rs_inf));
	CHECK_EQ(1, (int)cnc_infantry_td_get_is_prone(rs_inf));
	CHECK_EQ((int)cpp_inf->Do_Action(DO_GET_UP, false), (int)cnc_infantry_td_do_action(rs_inf, DO_GET_UP, false));
	CHECK_EQ((int)cpp_inf->Doing, cnc_infantry_td_get_doing(rs_inf));
	CHECK_EQ((int)cpp_inf->Do_Action(DO_GET_UP, true), (int)cnc_infantry_td_do_action(rs_inf, DO_GET_UP, true));
	CHECK_EQ((int)cpp_inf->Doing, cnc_infantry_td_get_doing(rs_inf));
	CHECK_EQ((int)cpp_inf->IsProne, (int)cnc_infantry_td_get_is_prone(rs_inf));
	CHECK_EQ(0, (int)cnc_infantry_td_get_is_prone(rs_inf));

	// --- Stop_Driver from DO_WALK (occupation bit + stand-ready). ---
	CHECK_EQ((int)cpp_inf->Do_Action(DO_WALK, true), (int)cnc_infantry_td_do_action(rs_inf, DO_WALK, true));
	cpp_inf->Coord = 0x000A000AUL;
	cnc_infantry_td_set_coord(rs_inf, 0x000A000AU);
	CHECK_EQ((int)cpp_inf->Stop_Driver(), (int)cnc_infantry_td_stop_driver(rs_inf));
	CHECK_EQ((int)cpp_inf->Doing, cnc_infantry_td_get_doing(rs_inf));
	CHECK_EQ((int)DO_STAND_READY, cnc_infantry_td_get_doing(rs_inf));
	CHECK_EQ((int)Map[0].Flag.Composite, cnc_infantry_td_get_cell_flag_composite(0));

	// --- Limbo (recorder answers true, clears occupation). ---
	CHECK_EQ((int)cpp_inf->Limbo(), (int)cnc_infantry_td_limbo(rs_inf));
	CHECK_EQ(1, (int)cnc_infantry_td_limbo(rs_inf));
	CHECK_EQ((int)cpp_inf->IsInLimbo, (int)cnc_infantry_td_get_is_in_limbo(rs_inf));
	CHECK_EQ((int)Map[0].Flag.Composite, cnc_infantry_td_get_cell_flag_composite(0));

	// --- Made_A_Kill stoking. ---
	CHECK_EQ(cpp_inf->Made_A_Kill(), cnc_infantry_td_made_a_kill(rs_inf));
	CHECK_EQ((int)cpp_inf->Kills, cnc_infantry_td_get_kills(rs_inf));
	CHECK_EQ(cpp_inf->Made_A_Kill(), cnc_infantry_td_made_a_kill(rs_inf));
	CHECK_EQ((int)cpp_inf->Kills, cnc_infantry_td_get_kills(rs_inf));
	CHECK_EQ((int)cpp_inf->IsStoked, (int)cnc_infantry_td_get_is_stoked(rs_inf));
	CHECK_EQ(1, (int)cnc_infantry_td_get_is_stoked(rs_inf));

	// --- Assign_Mission clears boxing; Mission_Attack defers to Foot. ---
	cpp_inf->IsBoxing = 1;
	cnc_infantry_td_set_is_boxing(rs_inf, 1);
	cpp_inf->Assign_Mission(MISSION_GUARD);
	cnc_infantry_td_assign_mission(rs_inf, MISSION_GUARD);
	CHECK_EQ((int)cpp_inf->IsBoxing, (int)cnc_infantry_td_get_is_boxing(rs_inf));
	CHECK_EQ(0, (int)cnc_infantry_td_get_is_boxing(rs_inf));
	CHECK_EQ(cpp_inf->Mission_Attack(), cnc_infantry_td_mission_attack(rs_inf));
	CHECK_EQ(0, cnc_infantry_td_mission_attack(rs_inf));

	// --- Read_INI with an empty profile answer creates nothing. ---
	Infantry.Clear();
	cnc_infantry_td_infantry_clear();
	char buf_cpp[8192];
	char buf_rs[8192];
	std::memset(buf_cpp, 0, sizeof(buf_cpp));
	std::memset(buf_rs, 0, sizeof(buf_rs));
	std::strcpy(buf_cpp, "INFANTRY");
	std::strcpy(buf_rs, "INFANTRY");
	InfantryClass::Read_INI(buf_cpp);
	cnc_infantry_td_read_ini(buf_rs);
	CHECK_EQ(Infantry.Count(), cnc_infantry_td_infantry_count());
	CHECK_EQ(0, cnc_infantry_td_infantry_count());

	delete cpp_inf;
	cnc_infantry_td_destroy(rs_inf);

	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}

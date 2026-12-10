// Differential test: `TechnoClass`/`TechnoTypeClass` from
// TIBERIANDAWN/TECHNO.CPP vs the cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/techno_td/`; the Rust side is `rust/cnc_techno_td`. Both
// are driven with the same fixture state (PlayerPtr house, Weapons table,
// Rule.Diff) and every observable -- type fields and cost tables, ctor
// defaults, risk/value/rearm, cloak and discovery masks -- is compared.
//
// What is worth pinning, read off the shipped functions:
//
//   * the type ctor stores Cost/Pre/Level/Scenario/SightRange/MaxAmmo and
//     derives Risk from the primary weapon (Attack * (Range>>4)) / ROF;
//   * Cost_Of/Raw_Cost return Cost, Repair_* return 0, Max_Passengers is
//     5 only for transporters, Time_To_Build scales by the power fraction
//     (the recorder answers 0, so inv_scale is 64: time = cost * 4);
//   * the house ctor defaults Ammo -1, Arm 0, TarCom/SuspendedTarCom/
//     ArchiveTarget TARGET_NONE, cloak stage 1, facing DIR_N, and (in
//     GAME_NORMAL) IsOwnedByPlayer from PlayerPtr's house;
//   * Risk is the type risk, Value is Risk + Reward, Rearm_Delay(second)
//     is ROF * ROFBias + 3;
//   * discovery is a per-house bitmask over `Class->House`.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include "techno.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_techno_td_new(int house);
void cnc_techno_td_destroy(void *techno);
void *cnc_techno_td_new_type(int name, const char *ininame, unsigned char level, long pre,
	bool is_leader, bool is_scanner, bool is_nominal, bool is_transporter, bool is_flammable,
	bool is_crushable, bool is_stealthy, bool is_selectable, bool is_legal_target,
	bool is_insignificant, bool is_immune, bool is_theater, bool is_twoshooter,
	bool is_turret_equipped, bool is_repairable, bool is_buildable, bool is_crew,
	int ammo, unsigned short strength, MPHType maxspeed, int sightrange, int cost,
	int scenario, int risk, int reward, int ownable, WeaponType primary,
	WeaponType secondary, ArmorType armor);
void cnc_techno_td_destroy_type(void *ty);
void cnc_techno_td_set_classof(void *techno, const void *ty);
void *cnc_techno_td_make_house(int houses);
void cnc_techno_td_destroy_house(void *house);
void cnc_techno_td_set_player_ptr(void *house);
void cnc_techno_td_set_game_to_play(int value);
void cnc_techno_td_set_weapon(int index, unsigned char attack, int range, unsigned char rof);
void cnc_techno_td_set_house_fields(void *house, unsigned is_human, unsigned is_active,
	int difficulty, int iq, float rof_bias, int power, int drain);
void cnc_techno_td_set_rule_diff(int index, unsigned slowdown);
int cnc_techno_td_get_ammo(const void *techno);
int cnc_techno_td_get_arm(const void *techno);
int cnc_techno_td_get_cloak(const void *techno);
int cnc_techno_td_get_tarcom(const void *techno);
int cnc_techno_td_get_suspended_tarcom(const void *techno);
int cnc_techno_td_get_archive_target(const void *techno);
int cnc_techno_td_get_house_nonnull(const void *techno);
unsigned cnc_techno_td_get_is_owned_by_player(const void *techno);
unsigned cnc_techno_td_get_is_lemon(const void *techno);
unsigned cnc_techno_td_get_is_discovered_by_player(const void *techno);
unsigned cnc_techno_td_get_mask(const void *techno);
int cnc_techno_td_get_line_count(const void *techno);
int cnc_techno_td_get_purchase_price(const void *techno);
int cnc_techno_td_get_cloak_stage(const void *techno);
int cnc_techno_td_get_primary_facing(const void *techno);
void cnc_techno_td_set_cloak(void *techno, int value);
int cnc_techno_td_owner(const void *techno);
bool cnc_techno_td_is_techno(const void *techno);
int cnc_techno_td_risk(const void *techno);
int cnc_techno_td_value(const void *techno);
int cnc_techno_td_rearm_delay(const void *techno, bool second);
int cnc_techno_td_get_ownable(const void *techno);
int cnc_techno_td_tiberium_load(const void *techno);
int cnc_techno_td_pip_count(const void *techno);
int cnc_techno_td_fire_direction(const void *techno);
bool cnc_techno_td_is_cloaked_houses(const void *techno, int house);
bool cnc_techno_td_is_discovered_by_player(const void *techno, void *player);
void cnc_techno_td_set_discovered_by_player(void *techno, void *player);
void cnc_techno_td_clear_discovered(void *techno);
bool cnc_techno_td_is_owned_by_player(const void *techno, void *player);
int cnc_techno_td_cost_of(const void *ty);
int cnc_techno_td_raw_cost(const void *ty);
int cnc_techno_td_repair_cost(const void *ty);
int cnc_techno_td_repair_step(const void *ty);
int cnc_techno_td_type_get_ownable(const void *ty);
int cnc_techno_td_max_passengers(const void *ty);
int cnc_techno_td_time_to_build(const void *ty, int house);
int cnc_techno_td_cameo_is_null(const void *ty);
int cnc_techno_td_legal_placement(const void *ty, int cell);
int cnc_techno_td_get_cost(const void *ty);
long cnc_techno_td_get_pre(const void *ty);
int cnc_techno_td_get_level(const void *ty);
int cnc_techno_td_get_scenario(const void *ty);
int cnc_techno_td_get_sightrange(const void *ty);
int cnc_techno_td_get_maxammo(const void *ty);
int cnc_techno_td_get_primary(const void *ty);
int cnc_techno_td_get_secondary(const void *ty);
int cnc_techno_td_get_risk_field(const void *ty);
int cnc_techno_td_get_reward(const void *ty);
int cnc_techno_td_get_ownable_field(const void *ty);
unsigned cnc_techno_td_get_is_transporter(const void *ty);
unsigned cnc_techno_td_get_is_buildable(const void *ty);
int cnc_techno_td_get_name(const void *ty);
int cnc_techno_td_get_maxstrength(const void *ty);
}

static int checks = 0;
static int failures = 0;

#define CHECK(cond) do { \
	checks++; \
	if (!(cond)) { \
		failures++; \
		if (failures <= 40) std::printf("FAIL line %d: %s\n", __LINE__, #cond); \
	} \
} while (0)

#define CHECK_EQ(a, b) do { \
	checks++; \
	auto _a = (a); \
	auto _b = (b); \
	if (!(_a == _b)) { \
		failures++; \
		if (failures <= 40) std::printf("FAIL line %d: %s == %s (%lld vs %lld)\n", __LINE__, #a, #b, (long long)_a, (long long)_b); \
	} \
} while (0)

static HouseClass *make_cpp_house(HousesType houses)
{
	HouseClass *house = new HouseClass();
	std::memset(house, 0, sizeof(*house));
	HouseTypeClass *htype = new HouseTypeClass();
	std::memset(htype, 0, sizeof(*htype));
	htype->House = houses;
	house->Class = htype;
	return house;
}

int main(void)
{
	// Fixtures, identical on both sides.
	HouseClass *cpp_player = make_cpp_house(HOUSE_GOOD);
	cpp_player->IsHuman = 1;
	cpp_player->IsActive = 1;
	cpp_player->Difficulty = DIFF_NORMAL;
	cpp_player->IQ = 3;
	cpp_player->ROFBias = 1.5f;
	cpp_player->Power = 100;
	cpp_player->Drain = 50;
	PlayerPtr = cpp_player;
	GameToPlay = GAME_NORMAL;
	const_cast<WeaponTypeClass *>(Weapons)[1].Attack = 10;
	const_cast<WeaponTypeClass *>(Weapons)[1].Range = 0x70;
	const_cast<WeaponTypeClass *>(Weapons)[1].ROF = 5;
	Rule.MaxIQ = 4;
	Rule.Diff[0].IsBuildSlowdown = 0;

	void *rs_player = cnc_techno_td_make_house(HOUSE_GOOD);
	cnc_techno_td_set_player_ptr(rs_player);
	cnc_techno_td_set_game_to_play(GAME_NORMAL);
	cnc_techno_td_set_weapon(1, 10, 0x70, 5);
	cnc_techno_td_set_house_fields(rs_player, 1, 1, DIFF_NORMAL, 3, 1.5f, 100, 50);
	cnc_techno_td_set_rule_diff(0, 0);

	// The type record: cost 600, primary weapon 1 (Risk derives to 14).
	TechnoTypeClass cpp_type(777, "TEST", 3, 9000, true, false, true, false,
		false, true, false, true, true, false, false, false, false, true,
		true, true, false, 12, 350, (MPHType)20, 7, 600, 2, 99, 25, 5,
		(WeaponType)1, WEAPON_NONE, ARMOR_ALUMINUM);
	void *rs_type = cnc_techno_td_new_type(777, "TEST", 3, 9000, true, false, true, false,
		false, true, false, true, true, false, false, false, false, true,
		true, true, false, 12, 350, (MPHType)20, 7, 600, 2, 99, 25, 5,
		(WeaponType)1, WEAPON_NONE, ARMOR_ALUMINUM);

	CHECK_EQ(cnc_techno_td_get_cost(rs_type), cpp_type.Cost);
	CHECK_EQ(cnc_techno_td_get_cost(rs_type), 600);
	CHECK_EQ(cnc_techno_td_get_pre(rs_type), (long)cpp_type.Pre);
	CHECK_EQ(cnc_techno_td_get_level(rs_type), cpp_type.Level);
	CHECK_EQ(cnc_techno_td_get_scenario(rs_type), cpp_type.Scenario);
	CHECK_EQ(cnc_techno_td_get_sightrange(rs_type), cpp_type.SightRange);
	CHECK_EQ(cnc_techno_td_get_maxammo(rs_type), cpp_type.MaxAmmo);
	CHECK_EQ(cnc_techno_td_get_primary(rs_type), (int)cpp_type.Primary);
	CHECK_EQ(cnc_techno_td_get_secondary(rs_type), (int)cpp_type.Secondary);
	CHECK_EQ(cnc_techno_td_get_risk_field(rs_type), cpp_type.Risk);
	CHECK_EQ(cnc_techno_td_get_risk_field(rs_type), 14);
	CHECK_EQ(cnc_techno_td_get_reward(rs_type), cpp_type.Reward);
	CHECK_EQ(cnc_techno_td_get_ownable_field(rs_type), cpp_type.Ownable);
	CHECK_EQ(cnc_techno_td_get_is_transporter(rs_type), cpp_type.IsTransporter ? 1u : 0u);
	CHECK_EQ(cnc_techno_td_get_is_buildable(rs_type), cpp_type.IsBuildable ? 1u : 0u);
	CHECK_EQ(cnc_techno_td_get_name(rs_type), cpp_type.Name);
	CHECK_EQ(cnc_techno_td_get_maxstrength(rs_type), cpp_type.MaxStrength);
	CHECK_EQ(cnc_techno_td_cost_of(rs_type), cpp_type.Cost_Of());
	CHECK_EQ(cnc_techno_td_raw_cost(rs_type), cpp_type.Raw_Cost());
	CHECK_EQ(cnc_techno_td_repair_cost(rs_type), cpp_type.Repair_Cost());
	CHECK_EQ(cnc_techno_td_repair_step(rs_type), cpp_type.Repair_Step());
	CHECK_EQ(cnc_techno_td_type_get_ownable(rs_type), cpp_type.Get_Ownable());
	CHECK_EQ(cnc_techno_td_max_passengers(rs_type), cpp_type.Max_Passengers());
	CHECK_EQ(cnc_techno_td_time_to_build(rs_type, HOUSE_GOOD), cpp_type.Time_To_Build(HOUSE_GOOD));
	CHECK_EQ(cnc_techno_td_time_to_build(rs_type, HOUSE_GOOD), 2400);
	CHECK_EQ(cnc_techno_td_cameo_is_null(rs_type), cpp_type.Get_Cameo_Data() == 0 ? 1 : 0);
	CHECK_EQ(cnc_techno_td_legal_placement(rs_type, -1), cpp_type.Legal_Placement((CELL)-1));

	// A transporter type answers 5 passengers.
	TechnoTypeClass cpp_tr(778, "TR", 1, 0, false, false, false, true,
		false, false, false, false, false, false, false, false, false, false,
		false, false, false, 0, 100, (MPHType)0, 0, 100, 0, 0, 0, 0,
		WEAPON_NONE, WEAPON_NONE, ARMOR_NONE);
	void *rs_tr = cnc_techno_td_new_type(778, "TR", 1, 0, false, false, false, true,
		false, false, false, false, false, false, false, false, false, false,
		false, false, false, 0, 100, (MPHType)0, 0, 100, 0, 0, 0, 0,
		WEAPON_NONE, WEAPON_NONE, ARMOR_NONE);
	CHECK_EQ(cnc_techno_td_max_passengers(rs_tr), cpp_tr.Max_Passengers());
	CHECK_EQ(cnc_techno_td_max_passengers(rs_tr), 5);
	CHECK_EQ(cnc_techno_td_get_risk_field(rs_tr), cpp_tr.Risk);

	// The techno record under the shipped house constructor.
	TechnoClass cpp_techno(HOUSE_GOOD);
	void *rs_techno = cnc_techno_td_new(HOUSE_GOOD);
	cpp_techno.ClassOf = &cpp_type;
	cnc_techno_td_set_classof(rs_techno, rs_type);

	CHECK_EQ(cnc_techno_td_get_ammo(rs_techno), cpp_techno.Ammo);
	CHECK_EQ(cnc_techno_td_get_ammo(rs_techno), -1);
	CHECK_EQ(cnc_techno_td_get_arm(rs_techno), cpp_techno.Arm);
	CHECK_EQ(cnc_techno_td_get_tarcom(rs_techno), cpp_techno.TarCom);
	CHECK_EQ(cnc_techno_td_get_suspended_tarcom(rs_techno), cpp_techno.SuspendedTarCom);
	CHECK_EQ(cnc_techno_td_get_archive_target(rs_techno), cpp_techno.ArchiveTarget);
	CHECK_EQ(cnc_techno_td_get_house_nonnull(rs_techno), cpp_techno.House != 0 ? 1 : 0);
	CHECK_EQ(cnc_techno_td_get_is_owned_by_player(rs_techno), cpp_techno.IsOwnedByPlayer ? 1u : 0u);
	CHECK_EQ(cnc_techno_td_get_is_owned_by_player(rs_techno), 1u);
	CHECK_EQ(cnc_techno_td_get_is_lemon(rs_techno), cpp_techno.IsALemon ? 1u : 0u);
	CHECK_EQ(cnc_techno_td_get_line_count(rs_techno), cpp_techno.LineCount);
	CHECK_EQ(cnc_techno_td_get_purchase_price(rs_techno), cpp_techno.PurchasePrice);
	CHECK_EQ(cnc_techno_td_get_cloak_stage(rs_techno), cpp_techno.CloakingDevice.Fetch_Stage());
	CHECK_EQ(cnc_techno_td_get_cloak_stage(rs_techno), 1);
	CHECK_EQ(cnc_techno_td_get_primary_facing(rs_techno), (int)cpp_techno.PrimaryFacing.Current());
	CHECK_EQ(cnc_techno_td_owner(rs_techno), (int)cpp_techno.Owner());
	CHECK_EQ(cnc_techno_td_is_techno(rs_techno), cpp_techno.Is_Techno());
	CHECK_EQ(cnc_techno_td_tiberium_load(rs_techno), cpp_techno.Tiberium_Load());
	CHECK_EQ(cnc_techno_td_pip_count(rs_techno), cpp_techno.Pip_Count());
	CHECK_EQ(cnc_techno_td_fire_direction(rs_techno), (int)cpp_techno.Fire_Direction());
	CHECK_EQ(cnc_techno_td_risk(rs_techno), cpp_techno.Risk());
	CHECK_EQ(cnc_techno_td_risk(rs_techno), 14);
	CHECK_EQ(cnc_techno_td_value(rs_techno), cpp_techno.Value());
	CHECK_EQ(cnc_techno_td_value(rs_techno), 39);
	CHECK_EQ(cnc_techno_td_rearm_delay(rs_techno, true), cpp_techno.Rearm_Delay(true));
	CHECK_EQ(cnc_techno_td_rearm_delay(rs_techno, true), 10);
	CHECK_EQ(cnc_techno_td_get_ownable(rs_techno), cpp_techno.Get_Ownable());

	// Cloak state drives Is_Cloaked (the ally recorder answers false).
	CHECK_EQ(cnc_techno_td_is_cloaked_houses(rs_techno, HOUSE_BAD), cpp_techno.Is_Cloaked(HOUSE_BAD));
	cpp_techno.Cloak = CLOAKED;
	cnc_techno_td_set_cloak(rs_techno, CLOAKED);
	CHECK_EQ(cnc_techno_td_get_cloak(rs_techno), cpp_techno.Cloak);
	CHECK_EQ(cnc_techno_td_is_cloaked_houses(rs_techno, HOUSE_BAD), cpp_techno.Is_Cloaked(HOUSE_BAD));
	CHECK_EQ(cnc_techno_td_is_cloaked_houses(rs_techno, HOUSE_BAD), true);

	// Discovery bitmask over Class->House.
	HouseClass *cpp_other = make_cpp_house((HousesType)2);
	void *rs_other = cnc_techno_td_make_house(2);
	cpp_techno.Set_Discovered_By_Player(cpp_other);
	cnc_techno_td_set_discovered_by_player(rs_techno, rs_other);
	CHECK_EQ(cnc_techno_td_get_mask(rs_techno), cpp_techno.IsDiscoveredByPlayerMask);
	CHECK_EQ(cnc_techno_td_get_mask(rs_techno), 4u);
	CHECK_EQ(cnc_techno_td_is_discovered_by_player(rs_techno, rs_other),
		cpp_techno.Is_Discovered_By_Player(cpp_other));
	CHECK_EQ(cnc_techno_td_is_discovered_by_player(rs_techno, NULL),
		cpp_techno.Is_Discovered_By_Player(NULL));
	CHECK_EQ(cnc_techno_td_is_owned_by_player(rs_techno, NULL), cpp_techno.Is_Owned_By_Player(NULL));
	cpp_techno.Clear_Discovered_By_Players();
	cnc_techno_td_clear_discovered(rs_techno);
	CHECK_EQ(cnc_techno_td_get_mask(rs_techno), cpp_techno.IsDiscoveredByPlayerMask);
	CHECK_EQ(cnc_techno_td_get_is_discovered_by_player(rs_techno),
		cpp_techno.IsDiscoveredByPlayer ? 1u : 0u);
	cpp_techno.Set_Discovered_By_Player(PlayerPtr);
	cnc_techno_td_set_discovered_by_player(rs_techno, rs_player);
	CHECK_EQ(cnc_techno_td_get_is_discovered_by_player(rs_techno),
		cpp_techno.IsDiscoveredByPlayer ? 1u : 0u);
	CHECK_EQ(cnc_techno_td_get_is_discovered_by_player(rs_techno), 1u);

	cnc_techno_td_destroy(rs_techno);
	cnc_techno_td_destroy_type(rs_type);
	cnc_techno_td_destroy_type(rs_tr);
	cnc_techno_td_destroy_house(rs_other);
	cnc_techno_td_destroy_house(rs_player);
	delete cpp_other;
	delete cpp_player;

	std::printf("techno_td_diff: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}

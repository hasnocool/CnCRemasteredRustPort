// Differential test: `HouseClass` from TIBERIANDAWN/HOUSE.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/house_td/`; the Rust side is `rust/cnc_house_td`. Both are
// driven with the same fixture state (type tables, Rule.Diff, BuildLevel,
// GameToPlay) and every observable -- money, capacity, allies, handicap
// biases, production gates, tracking counts and the Read_INI house slots --
// is compared field by field.
//
// What is worth pinning, read off the shipped functions:
//
//   * `Available_Money` is Tiberium + Credits; `Spend_Money` drains
//     Tiberium first, then Credits, and accrues the *reduced* amount;
//   * `Harvested` clamps at Capacity and raises `IsMaxedOut`;
//   * `Adjust_Capacity` refunds the excess to Credits (returning 0) unless
//     `inanger`, in which case it returns the excess;
//   * `Power_Fraction` is 0 / 0x0100 / Cardinal_To_Fixed(Drain, Power);
//   * `Assign_Handicap` in GAME_NORMAL copies Rule.Diff straight over the
//     house biases and returns the old difficulty;
//   * production with no factory assigned answers PROD_CANT (PROD_ILLEGAL
//     for an unlisted RTTI), and Factory_Counter reads the *Factories
//     counts;
//   * `Can_Build` for a computer house in GAME_NORMAL answers after the
//     IsBuildable/Ownable gates; the human path gates on Scenario <= level;
//   * `Read_INI` raises MaxUnit/MaxBuilding to the shipped 150 floor for
//     each of the ten house slots.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdint>
#include <cstdio>
#include <cstring>

#include "house.h"

// C ABI of the Rust translation.
extern "C" {
void *cnc_house_td_new(int house);
void cnc_house_td_destroy(void *house);
int cnc_house_td_to_house(const void *house);
void cnc_house_td_set_tiberium(void *house, int64_t value);
int64_t cnc_house_td_get_tiberium(const void *house);
void cnc_house_td_set_credits(void *house, int64_t value);
int64_t cnc_house_td_get_credits(const void *house);
void cnc_house_td_set_capacity(void *house, int64_t value);
int64_t cnc_house_td_get_capacity(const void *house);
void cnc_house_td_set_power(void *house, int value);
int cnc_house_td_get_power(const void *house);
void cnc_house_td_set_drain(void *house, int value);
void cnc_house_td_set_is_human(void *house, unsigned value);
int cnc_house_td_get_drain(const void *house);
void cnc_house_td_set_bquantity(void *house, int index, int value);
void cnc_house_td_set_aquantity(void *house, int index, int value);
unsigned cnc_house_td_get_allies(const void *house);
int cnc_house_td_get_difficulty(const void *house);
float cnc_house_td_get_bias(const void *house, int index);
unsigned cnc_house_td_get_is_to_win(const void *house);
int64_t cnc_house_td_get_borrowed_delay(const void *house);
int cnc_house_td_get_actlike(const void *house);
int cnc_house_td_get_remap_color(const void *house);
int64_t cnc_house_td_get_initial_credits(const void *house);
int64_t cnc_house_td_get_visible_current(const void *house);
int cnc_house_td_get_remap_table_nonnull(const void *house);
unsigned cnc_house_td_get_cur_buildings(const void *house);
uint64_t cnc_house_td_get_bscan(const void *house);
int64_t cnc_house_td_available_money(const void *house);
void cnc_house_td_spend_money(void *house, unsigned money);
void cnc_house_td_refund_money(void *house, unsigned money);
void cnc_house_td_harvested(void *house, unsigned tiberium);
int cnc_house_td_adjust_capacity(void *house, int adjust, bool inanger);
int cnc_house_td_power_fraction(const void *house);
int cnc_house_td_tiberium_fraction(void *house);
bool cnc_house_td_is_ally(const void *house, int other);
void cnc_house_td_make_ally(void *house, int other);
void cnc_house_td_make_enemy(void *house, int other);
int cnc_house_td_assign_handicap(void *house, int handicap);
bool cnc_house_td_flag_to_win(void *house);
bool cnc_house_td_flag_to_lose(void *house);
bool cnc_house_td_flag_to_die(void *house);
void cnc_house_td_init_data(void *house, int color, int which, int credits);
void cnc_house_td_factory_counter_set(void *house, int rtti, int value);
int cnc_house_td_factory_count(const void *house, int rtti);
int cnc_house_td_get_quantity_struct(void *house, int building);
int cnc_house_td_get_quantity_aircraft(void *house, int aircraft);
bool cnc_house_td_can_build_struct(const void *house, int structure, int which);
int cnc_house_td_begin_production(void *house, int rtti, int id);
int cnc_house_td_suspend_production(void *house, int rtti);
int cnc_house_td_abandon_production(void *house, int rtti);
void cnc_house_td_tracking_add(void *house, const void *techno);
void cnc_house_td_tracking_remove(void *house, const void *techno);
void *cnc_house_td_make_building(int struct_type);
void cnc_house_td_destroy_building(void *ptr);
void cnc_house_td_set_building_type(int struct_type, int level, int cost, int64_t pre, int buildable, int scenario, int ownable);
void cnc_house_td_set_build_level(unsigned value);
void cnc_house_td_set_game_to_play(int value);
void cnc_house_td_set_rule_diff(int index, float fp, float gs, float as_, float armor, float rof, float cost, float bs, float repair, float build);
void cnc_house_td_set_housetype_bias(int house, float fp, float gs, float as_, float armor, float rof, float cost, float bs);
void cnc_house_td_houses_add(void *house);
int cnc_house_td_houses_count(void);
unsigned cnc_house_td_house_slot_max_unit(int index);
unsigned cnc_house_td_house_slot_max_building(int index);
void cnc_house_td_read_ini(char *buffer);
int cnc_house_td_validate(const void *house);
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

static void set_building_fixture(int scenario, int buildable)
{
	BuildingTypes[STRUCT_REFINERY].Type = STRUCT_REFINERY;
	BuildingTypes[STRUCT_REFINERY].Level = 1;
	BuildingTypes[STRUCT_REFINERY].Cost = 2000;
	BuildingTypes[STRUCT_REFINERY].Pre = 0;
	BuildingTypes[STRUCT_REFINERY].IsBuildable = buildable ? 1 : 0;
	BuildingTypes[STRUCT_REFINERY].Scenario = (unsigned char)scenario;
	BuildingTypes[STRUCT_REFINERY].Ownable = (unsigned short)(1 << HOUSE_GOOD);
	cnc_house_td_set_building_type(STRUCT_REFINERY, 1, 2000, 0, buildable, scenario, 1 << HOUSE_GOOD);
}

int main(void)
{
	// Shared fixture state.
	BuildLevel = 5;
	cnc_house_td_set_build_level(5);
	GameToPlay = GAME_NORMAL;
	cnc_house_td_set_game_to_play(GAME_NORMAL);
	Frame = 0;

	// --- ctor defaults ---
	{
		HouseClass cpp(HOUSE_GOOD);
		void *rs = cnc_house_td_new(HOUSE_GOOD);
		CHECK_EQ((int)cpp, (int)cnc_house_td_to_house(rs));
		CHECK_EQ((int)cpp.Get_Allies(), (int)cnc_house_td_get_allies(rs));
		CHECK_EQ(cpp.UnitFactory, -1);
		CHECK_EQ((int)cpp.Difficulty, cnc_house_td_get_difficulty(rs));
		CHECK_EQ(cpp.Validate(), cnc_house_td_validate(rs));
		cnc_house_td_destroy(rs);
	}

	// --- money ---
	{
		HouseClass cpp(HOUSE_GOOD);
		void *rs = cnc_house_td_new(HOUSE_GOOD);
		cpp.Tiberium = 1000; cpp.Credits = 500; cpp.Capacity = 2000;
		cnc_house_td_set_tiberium(rs, 1000);
		cnc_house_td_set_credits(rs, 500);
		cnc_house_td_set_capacity(rs, 2000);
		CHECK_EQ(cpp.Available_Money(), cnc_house_td_available_money(rs));
		cpp.Spend_Money(300);
		cnc_house_td_spend_money(rs, 300);
		CHECK_EQ(cpp.Tiberium, cnc_house_td_get_tiberium(rs));
		CHECK_EQ(cpp.Credits, cnc_house_td_get_credits(rs));
		CHECK_EQ((int)cpp.CreditsSpent, 300);
		cpp.Spend_Money(1000);
		cnc_house_td_spend_money(rs, 1000);
		CHECK_EQ(cpp.Tiberium, cnc_house_td_get_tiberium(rs));
		CHECK_EQ(cpp.Credits, cnc_house_td_get_credits(rs));
		CHECK_EQ((int)cpp.CreditsSpent, 600);
		cpp.Refund_Money(250);
		cnc_house_td_refund_money(rs, 250);
		CHECK_EQ(cpp.Credits, cnc_house_td_get_credits(rs));
		CHECK_EQ(cpp.Available_Money(), cnc_house_td_available_money(rs));

		// Harvested clamps at Capacity.
		cpp.Tiberium = 500; cpp.Capacity = 1000;
		cnc_house_td_set_tiberium(rs, 500);
		cnc_house_td_set_capacity(rs, 1000);
		cpp.Harvested(700);
		cnc_house_td_harvested(rs, 700);
		CHECK_EQ(cpp.Tiberium, cnc_house_td_get_tiberium(rs));
		CHECK_EQ((int)cpp.IsMaxedOut, 1);
		CHECK_EQ((int)cpp.HarvestedCredits, 700);
		cnc_house_td_destroy(rs);
	}

	// --- capacity + fractions ---
	{
		HouseClass cpp(HOUSE_GOOD);
		void *rs = cnc_house_td_new(HOUSE_GOOD);
		cpp.Tiberium = 500; cpp.Capacity = 1000;
		cnc_house_td_set_tiberium(rs, 500);
		cnc_house_td_set_capacity(rs, 1000);
		int cret = cpp.Adjust_Capacity(-800, false);
		int rret = cnc_house_td_adjust_capacity(rs, -800, false);
		CHECK_EQ(cret, rret);
		CHECK_EQ(cpp.Capacity, cnc_house_td_get_capacity(rs));
		CHECK_EQ(cpp.Tiberium, cnc_house_td_get_tiberium(rs));
		CHECK_EQ(cpp.Credits, cnc_house_td_get_credits(rs));

		cpp.Power = 0; cpp.Drain = 100;
		cnc_house_td_set_power(rs, 0);
		cnc_house_td_set_drain(rs, 100);
		CHECK_EQ(cpp.Power_Fraction(), cnc_house_td_power_fraction(rs));
		cpp.Power = 100; cpp.Drain = 0;
		cnc_house_td_set_power(rs, 100);
		cnc_house_td_set_drain(rs, 0);
		CHECK_EQ(cpp.Power_Fraction(), cnc_house_td_power_fraction(rs));
		cpp.Power = 100; cpp.Drain = 200;
		cnc_house_td_set_power(rs, 100);
		cnc_house_td_set_drain(rs, 200);
		CHECK_EQ(cpp.Power_Fraction(), cnc_house_td_power_fraction(rs));

		cpp.Tiberium = 250; cpp.Capacity = 1000;
		cnc_house_td_set_tiberium(rs, 250);
		cnc_house_td_set_capacity(rs, 1000);
		CHECK_EQ(cpp.Tiberium_Fraction(), cnc_house_td_tiberium_fraction(rs));
		cpp.Tiberium = 0;
		cnc_house_td_set_tiberium(rs, 0);
		CHECK_EQ(cpp.Tiberium_Fraction(), cnc_house_td_tiberium_fraction(rs));
		cnc_house_td_destroy(rs);
	}

	// --- allies ---
	{
		HouseClass cpp(HOUSE_GOOD);
		void *rs = cnc_house_td_new(HOUSE_GOOD);
		CHECK_EQ((int)cpp.Get_Allies(), (int)cnc_house_td_get_allies(rs));
		CHECK(cpp.Is_Ally(HOUSE_BAD) == cnc_house_td_is_ally(rs, HOUSE_BAD));
		cpp.Make_Ally(HOUSE_BAD);
		cnc_house_td_make_ally(rs, HOUSE_BAD);
		CHECK_EQ((int)cpp.Get_Allies(), (int)cnc_house_td_get_allies(rs));
		CHECK(cpp.Is_Ally(HOUSE_BAD) == cnc_house_td_is_ally(rs, HOUSE_BAD));
		cpp.Make_Enemy(HOUSE_BAD);
		cnc_house_td_make_enemy(rs, HOUSE_BAD);
		CHECK_EQ((int)cpp.Get_Allies(), (int)cnc_house_td_get_allies(rs));
		CHECK(cpp.Is_Ally(HOUSE_BAD) == cnc_house_td_is_ally(rs, HOUSE_BAD));
		cnc_house_td_destroy(rs);
	}

	// --- handicap ---
	{
		Rule.Diff[DIFF_NORMAL].FirepowerBias = 1.5f;
		Rule.Diff[DIFF_NORMAL].GroundspeedBias = 0.5f;
		Rule.Diff[DIFF_NORMAL].AirspeedBias = 2.0f;
		Rule.Diff[DIFF_NORMAL].ArmorBias = 0.25f;
		Rule.Diff[DIFF_NORMAL].ROFBias = 3.0f;
		Rule.Diff[DIFF_NORMAL].CostBias = 0.75f;
		Rule.Diff[DIFF_NORMAL].BuildSpeedBias = 1.25f;
		Rule.Diff[DIFF_NORMAL].RepairDelay = 42.0f;
		Rule.Diff[DIFF_NORMAL].BuildDelay = 7.0f;
		cnc_house_td_set_rule_diff(DIFF_NORMAL, 1.5f, 0.5f, 2.0f, 0.25f, 3.0f, 0.75f, 1.25f, 42.0f, 7.0f);

		HouseClass cpp(HOUSE_GOOD);
		void *rs = cnc_house_td_new(HOUSE_GOOD);
		int cret = (int)cpp.Assign_Handicap(DIFF_NORMAL);
		int rret = cnc_house_td_assign_handicap(rs, DIFF_NORMAL);
		CHECK_EQ(cret, rret);
		CHECK_EQ((int)cpp.Difficulty, cnc_house_td_get_difficulty(rs));
		for (int i = 0; i < 9; i++) {
			float cv = (i == 0) ? cpp.FirepowerBias : (i == 1) ? cpp.GroundspeedBias :
				(i == 2) ? cpp.AirspeedBias : (i == 3) ? cpp.ArmorBias :
				(i == 4) ? cpp.ROFBias : (i == 5) ? cpp.CostBias :
				(i == 6) ? cpp.BuildSpeedBias : (i == 7) ? cpp.RepairDelay : cpp.BuildDelay;
			CHECK(cv == cnc_house_td_get_bias(rs, i));
		}
		cnc_house_td_destroy(rs);
	}

	// --- flag to win ---
	{
		HouseClass cpp(HOUSE_GOOD);
		void *rs = cnc_house_td_new(HOUSE_GOOD);
		bool cret = cpp.Flag_To_Win();
		bool rret = cnc_house_td_flag_to_win(rs);
		CHECK(cret == rret);
		CHECK_EQ((int)cpp.IsToWin, (int)cnc_house_td_get_is_to_win(rs));
		CHECK_EQ(cpp.BorrowedTime.Get_Delay(), cnc_house_td_get_borrowed_delay(rs));
		cnc_house_td_destroy(rs);
	}

	// --- init data ---
	{
		HouseClass cpp(HOUSE_GOOD);
		void *rs = cnc_house_td_new(HOUSE_GOOD);
		cpp.Init_Data(REMAP_RED, HOUSE_GOOD, 12345);
		cnc_house_td_init_data(rs, REMAP_RED, HOUSE_GOOD, 12345);
		CHECK_EQ((int)cpp.ActLike, cnc_house_td_get_actlike(rs));
		CHECK_EQ((int)cpp.RemapColor, cnc_house_td_get_remap_color(rs));
		CHECK_EQ(cpp.Credits, cnc_house_td_get_credits(rs));
		CHECK_EQ(cpp.InitialCredits, cnc_house_td_get_initial_credits(rs));
		CHECK_EQ(cpp.VisibleCredits.Current, cnc_house_td_get_visible_current(rs));
		CHECK_EQ(cpp.RemapTable != 0, cnc_house_td_get_remap_table_nonnull(rs) != 0);
		cnc_house_td_destroy(rs);
	}

	// --- production gates + factory counters ---
	{
		HouseClass cpp(HOUSE_GOOD);
		void *rs = cnc_house_td_new(HOUSE_GOOD);
		CHECK_EQ((int)cpp.Begin_Production(RTTI_UNIT, 0), cnc_house_td_begin_production(rs, RTTI_UNIT, 0));
		CHECK_EQ((int)cpp.Suspend_Production(RTTI_UNIT), cnc_house_td_suspend_production(rs, RTTI_UNIT));
		CHECK_EQ((int)cpp.Abandon_Production(RTTI_UNIT), cnc_house_td_abandon_production(rs, RTTI_UNIT));
		CHECK_EQ((int)cpp.Suspend_Production(RTTI_NONE), cnc_house_td_suspend_production(rs, RTTI_NONE));
		CHECK_EQ(cpp.UnitFactory, -1);
		*cpp.Factory_Counter(RTTI_UNIT) = 3;
		cnc_house_td_factory_counter_set(rs, RTTI_UNIT, 3);
		CHECK_EQ(cpp.Factory_Count(RTTI_UNIT), cnc_house_td_factory_count(rs, RTTI_UNIT));
		CHECK_EQ(cpp.Factory_Count(RTTI_BUILDING), cnc_house_td_factory_count(rs, RTTI_BUILDING));
		cnc_house_td_destroy(rs);
	}

	// --- quantities + tracking ---
	{
		set_building_fixture(0, 1);
		HouseClass cpp(HOUSE_GOOD);
		void *rs = cnc_house_td_new(HOUSE_GOOD);
		CHECK_EQ(cpp.Get_Quantity(STRUCT_REFINERY), cnc_house_td_get_quantity_struct(rs, STRUCT_REFINERY));
		CHECK_EQ(cpp.Get_Quantity(AIRCRAFT_ORCA), cnc_house_td_get_quantity_aircraft(rs, AIRCRAFT_ORCA));

		BuildingClass cb;
		cb.Class = &BuildingTypes[STRUCT_REFINERY];
		cb.ClassOf = (TechnoTypeClass const *)cb.Class;
		void *rb = cnc_house_td_make_building(STRUCT_REFINERY);
		cpp.Tracking_Add(&cb);
		cnc_house_td_tracking_add(rs, rb);
		CHECK_EQ((int)cpp.CurBuildings, (int)cnc_house_td_get_cur_buildings(rs));
		CHECK_EQ(cpp.Get_Quantity(STRUCT_REFINERY), cnc_house_td_get_quantity_struct(rs, STRUCT_REFINERY));
		CHECK_EQ(cpp.Get_Quantity(STRUCT_REFINERY), 1);
		CHECK_EQ((long long)cpp.BScan, (long long)cnc_house_td_get_bscan(rs));
		cpp.Tracking_Remove(&cb);
		cnc_house_td_tracking_remove(rs, rb);
		CHECK_EQ((int)cpp.CurBuildings, (int)cnc_house_td_get_cur_buildings(rs));
		CHECK_EQ(cpp.Get_Quantity(STRUCT_REFINERY), cnc_house_td_get_quantity_struct(rs, STRUCT_REFINERY));
		CHECK_EQ(cpp.Get_Quantity(STRUCT_REFINERY), 0);
		cnc_house_td_destroy_building(rb);
		cnc_house_td_destroy(rs);
	}

	// --- can build ---
	{
		set_building_fixture(0, 1);
		HouseClass cpp(HOUSE_GOOD);
		void *rs = cnc_house_td_new(HOUSE_GOOD);
		CHECK(cpp.Can_Build(STRUCT_REFINERY, HOUSE_GOOD) == cnc_house_td_can_build_struct(rs, STRUCT_REFINERY, HOUSE_GOOD));

		// Human house: the Scenario gate applies (level = BuildLevel = 5).
		set_building_fixture(9, 1);
		HouseClass human(HOUSE_GOOD);
		void *rhuman = cnc_house_td_new(HOUSE_GOOD);
		human.IsHuman = 1;
		cnc_house_td_set_is_human(rhuman, 1);
		CHECK(human.Can_Build(STRUCT_REFINERY, HOUSE_GOOD) == cnc_house_td_can_build_struct(rhuman, STRUCT_REFINERY, HOUSE_GOOD));
		CHECK(!human.Can_Build(STRUCT_REFINERY, HOUSE_GOOD));
		cnc_house_td_destroy(rhuman);

		set_building_fixture(0, 0);
		CHECK(cpp.Can_Build(STRUCT_REFINERY, HOUSE_GOOD) == cnc_house_td_can_build_struct(rs, STRUCT_REFINERY, HOUSE_GOOD));
		CHECK(!cpp.Can_Build(STRUCT_REFINERY, HOUSE_GOOD));
		cnc_house_td_destroy(rs);
	}

	// --- read ini ---
	{
		char buffer[16] = {0};
		int cbefore = Houses.Count();
		int rbefore = cnc_house_td_houses_count();
		HouseClass::Read_INI(buffer);
		cnc_house_td_read_ini(buffer);
		CHECK_EQ(Houses.Count() - cbefore, cnc_house_td_houses_count() - rbefore);
		CHECK_EQ(Houses.Count() - cbefore, 10);
		HouseClass *slot = Houses.Ptr(cbefore);
		CHECK_EQ((int)slot->MaxUnit, (int)cnc_house_td_house_slot_max_unit(rbefore));
		CHECK_EQ((int)slot->MaxBuilding, (int)cnc_house_td_house_slot_max_building(rbefore));
		CHECK_EQ((int)slot->MaxUnit, 150);
	}

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}

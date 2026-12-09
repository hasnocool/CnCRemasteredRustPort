// Differential test: `CarryoverClass` from REDALERT/CARRY.CPP vs the cpp2rust
// translation.
//
// The C++ side is the shipped constructor and `Create` over the closure stub
// (`cpp/extracted/carry/`); the Rust side is `rust/cnc_carry`. Both are driven
// with the same inputs and the observations are compared field by field.
//
// What is worth pinning, read off the shipped function:
//
//   * the constructor's initialiser is RTTI_NONE, cell 0, strength 0,
//     HOUSE_NONE; with a techno it copies What_Am_I, Class->Type, Owner,
//     Strength and Coord_Cell(Coord);
//   * the four recorded kinds are RTTI 5, 13, 28 and 30, and each one-byte type
//     number goes into the matching union member;
//   * Create builds the matching object, copies the strength, places it with
//     Unlimbo at Cell_Coord(Cell), and answers false on every path;
//   * only the infantry kind clears ScenarioInit around Unlimbo, restoring it
//     afterwards.
//
// Build/run via `cpp/harness/run.sh` from the repository root; this harness is
// compiled with -DCARRY_HARNESS so the stub records the placed object.
#include <cstdio>
#include <cstdlib>
#include <cstring>

#include "carry.h"

// The stub's recorder, defined in carrystub.cpp under CARRY_HARNESS.
extern TechnoClass *CNC_Carry_Last_Techno;
extern int CNC_Carry_Unlimbo_Scenario;

// C ABI of the Rust translation.
extern "C" {
void *cnc_carry_new(int rtti, int type_value, int house, int strength,
                    unsigned coord);
void *cnc_carry_from_record(int rtti, int type_value, int cell, int strength,
                            int house);
void cnc_carry_free(void *carry);
int cnc_carry_rtti(const void *carry);
int cnc_carry_type(const void *carry);
int cnc_carry_cell(const void *carry);
int cnc_carry_strength(const void *carry);
int cnc_carry_house(const void *carry);
long long cnc_carry_next(const void *carry);
long long cnc_carry_prev(const void *carry);
int cnc_carry_create(const void *carry);
void cnc_carry_reset(void);
void cnc_carry_set_scenario(int value);
int cnc_carry_scenario(void);
int cnc_carry_created_exists(void);
int cnc_carry_created_rtti(void);
int cnc_carry_created_type(void);
int cnc_carry_created_house(void);
int cnc_carry_created_strength(void);
unsigned cnc_carry_created_coord(void);
int cnc_carry_created_unlimbo_calls(void);
unsigned cnc_carry_created_last_unlimbo(void);
int cnc_carry_created_unlimbo_scenario(void);
}

namespace {

int checks = 0;
int failures = 0;

void check(bool ok, const char *what)
{
	checks++;
	if (!ok) {
		failures++;
		if (failures <= 20) {
			std::printf("FAIL: %s\n", what);
		}
	}
}

void check_eq(long long got, long long want, const char *what)
{
	checks++;
	if (got != want) {
		failures++;
		if (failures <= 20) {
			std::printf("FAIL: %s: got %lld, want %lld\n", what, got, want);
		}
	}
}

TechnoClass *make_techno(int rtti, int type_value, int house, int strength,
	unsigned coord)
{
	TechnoClass *techno = 0;
	switch (rtti) {
	case RTTI_UNIT:
		techno = new UnitClass((UnitType)type_value, (HousesType)house);
		break;
	case RTTI_INFANTRY:
		techno = new InfantryClass((InfantryType)type_value, (HousesType)house);
		break;
	case RTTI_BUILDING:
		techno = new BuildingClass((StructType)type_value, (HousesType)house);
		break;
	case RTTI_VESSEL:
		techno = new VesselClass((VesselType)type_value, (HousesType)house);
		break;
	default:
		techno = new TechnoClass((RTTIType)rtti, (HousesType)house);
		break;
	}
	techno->Strength = strength;
	techno->Coord = coord;
	return techno;
}

// The recorded type number, through the union member the RTTI selects.
int carry_type(const CarryoverClass &carry)
{
	switch (carry.RTTI) {
	case RTTI_UNIT:
		return carry.Type.Unit;
	case RTTI_INFANTRY:
		return carry.Type.Infantry;
	case RTTI_BUILDING:
		return carry.Type.Building;
	case RTTI_VESSEL:
		return carry.Type.Vessel;
	default:
		return 0;
	}
}

bool is_kind(int rtti)
{
	return rtti == RTTI_UNIT || rtti == RTTI_INFANTRY
		|| rtti == RTTI_BUILDING || rtti == RTTI_VESSEL;
}

int created_type(TechnoClass *techno)
{
	switch (techno->What_Am_I()) {
	case RTTI_UNIT:
		return ((UnitClass *)techno)->Class->Type;
	case RTTI_INFANTRY:
		return ((InfantryClass *)techno)->Class->Type;
	case RTTI_BUILDING:
		return ((BuildingClass *)techno)->Class->Type;
	case RTTI_VESSEL:
		return ((VesselClass *)techno)->Class->Type;
	default:
		return 0;
	}
}

struct Observation {
	bool exists;
	int rtti;
	int type;
	int house;
	int strength;
	unsigned coord;
	int unlimbo_calls;
	unsigned last_unlimbo;
	int unlimbo_scenario;
	int scenario_after;
};

Observation cpp_create(const CarryoverClass &carry)
{
	TechnoClass *techno = CNC_Carry_Last_Techno;
	Observation o;
	o.exists = techno != 0;
	o.rtti = o.exists ? (int)techno->What_Am_I() : 0;
	o.type = o.exists ? created_type(techno) : 0;
	o.house = o.exists ? (int)techno->Owner() : 0;
	o.strength = o.exists ? techno->Strength : 0;
	o.coord = o.exists ? techno->Coord : 0;
	o.unlimbo_calls = o.exists ? techno->UnlimboCalls : 0;
	o.last_unlimbo = o.exists ? techno->LastUnlimbo : 0;
	o.unlimbo_scenario = o.exists ? CNC_Carry_Unlimbo_Scenario : 0;
	o.scenario_after = ScenarioInit;
	(void)carry;
	return o;
}

Observation rust_create(void *carry)
{
	Observation o;
	cnc_carry_create(carry);
	o.exists = cnc_carry_created_exists() != 0;
	o.rtti = cnc_carry_created_rtti();
	o.type = cnc_carry_created_type();
	o.house = cnc_carry_created_house();
	o.strength = cnc_carry_created_strength();
	o.coord = cnc_carry_created_coord();
	o.unlimbo_calls = cnc_carry_created_unlimbo_calls();
	o.last_unlimbo = cnc_carry_created_last_unlimbo();
	o.unlimbo_scenario = cnc_carry_created_unlimbo_scenario();
	o.scenario_after = cnc_carry_scenario();
	return o;
}

const int RTTS[] = { RTTI_NONE, RTTI_BUILDING, RTTI_INFANTRY, RTTI_UNIT,
	RTTI_VESSEL, RTTI_BULLET, 255 };
const int TYPES[] = { -128, -1, 0, 7, 42, 127 };
const int HOUSES[] = { HOUSE_NONE, HOUSE_SPAIN, HOUSE_USSR, HOUSE_MULTI8, 42 };
const int STRENGTHS[] = { 0, 1, -1, 1000 };
const unsigned COORDS[] = { 0x00000000u, 0x00018080u, 0x12345678u,
	0xFFFFFFFFu };

const int CELLS[] = { 0, 1, 127, 643, 16383, -1, 32767, -32768 };
const int SCENARIOS[] = { 0, 1, 7 };

void test_constructor()
{
	std::printf("==> the constructor, both sides\n");
	for (unsigned r = 0; r < sizeof(RTTS) / sizeof(RTTS[0]); r++) {
		for (unsigned t = 0; t < sizeof(TYPES) / sizeof(TYPES[0]); t++) {
			for (unsigned h = 0; h < sizeof(HOUSES) / sizeof(HOUSES[0]); h++) {
				for (unsigned s = 0; s < sizeof(STRENGTHS) / sizeof(STRENGTHS[0]); s++) {
					for (unsigned c = 0; c < sizeof(COORDS) / sizeof(COORDS[0]); c++) {
						int rtti = RTTS[r];
						int type_value = TYPES[t];
						int house = HOUSES[h];
						int strength = STRENGTHS[s];
						unsigned coord = COORDS[c];

						TechnoClass *techno = make_techno(
							rtti, type_value, house, strength, coord);
						CarryoverClass cpp(techno);
						void *rust = cnc_carry_new(
							rtti, type_value, house, strength, coord);

						check_eq(cpp.RTTI, cnc_carry_rtti(rust),
							"the recorded RTTI");
						check_eq((long long)cpp.Cell, cnc_carry_cell(rust),
							"the recorded cell");
						check_eq(cpp.Strength, cnc_carry_strength(rust),
							"the recorded strength");
						check_eq((int)cpp.House, cnc_carry_house(rust),
							"the recorded house");
						check(cpp.Next == 0 && cpp.Prev == 0,
							"the flattened base pointers are null");
						check(cnc_carry_next(rust) == 0 && cnc_carry_prev(rust) == 0,
							"the Rust flattened base pointers are null");
						if (is_kind(rtti)) {
							check_eq(carry_type(cpp), cnc_carry_type(rust),
								"the recorded type number");
						}

						// The shipped arithmetic: the RTTI tag is What_Am_I,
						// and the cell is the high byte of each lepton masked
						// to seven bits.
						check_eq(cpp.RTTI, rtti, "What_Am_I is the tag");
						check_eq(cpp.Cell,
							(int)(((coord >> 8) & 0x7fu)
								| (((coord >> 24) & 0x7fu) << 7)),
							"Coord_Cell(coord)");
						check_eq(cpp.Strength, strength, "Strength is copied");
						check_eq((int)cpp.House, house, "Owner is copied");

						delete techno;
						cnc_carry_free(rust);
					}
				}
			}
		}
	}
}

void test_create()
{
	std::printf("==> Create, both sides\n");
	for (unsigned r = 0; r < sizeof(RTTS) / sizeof(RTTS[0]); r++) {
		for (unsigned t = 0; t < sizeof(TYPES) / sizeof(TYPES[0]); t++) {
			for (unsigned h = 0; h < sizeof(HOUSES) / sizeof(HOUSES[0]); h++) {
				for (unsigned c = 0; c < sizeof(CELLS) / sizeof(CELLS[0]); c++) {
					for (unsigned sc = 0; sc < sizeof(SCENARIOS) / sizeof(SCENARIOS[0]); sc++) {
						int rtti = RTTS[r];
						int type_value = TYPES[t];
						int house = HOUSES[h];
						int cell = CELLS[c];
						int scenario = SCENARIOS[sc];

						// The C++ record, with the shipped members written
						// directly (the constructor is tested above).
						CarryoverClass cpp((TechnoClass *)0);
						cpp.RTTI = (RTTIType)rtti;
						cpp.Type.Unit = (char)type_value;
						cpp.Cell = (CELL)cell;
						cpp.Strength = 1000;
						cpp.House = (HousesType)house;

						ScenarioInit = scenario;
						CNC_Carry_Last_Techno = 0;
						CNC_Carry_Unlimbo_Scenario = 0;
						bool cpp_answer = cpp.Create();

						void *rust = cnc_carry_from_record(
							rtti, type_value, cell, 1000, house);
						cnc_carry_reset();
						cnc_carry_set_scenario(scenario);
						int rust_answer = cnc_carry_create(rust);

						Observation a = cpp_create(cpp);
						Observation b = rust_create(rust);

						check_eq(cpp_answer, 0, "the shipped answer is false");
						check_eq(rust_answer, 0, "the Rust answer is false");
						check_eq(a.exists, b.exists, "created or not");
						check_eq(a.rtti, b.rtti, "the created kind");
						check_eq(a.type, b.type, "the created type number");
						check_eq(a.house, b.house, "the created house");
						check_eq(a.strength, b.strength, "the created strength");
						check_eq(a.coord, b.coord, "the created coordinate");
						check_eq(a.unlimbo_calls, b.unlimbo_calls,
							"Unlimbo call count");
						check_eq(a.last_unlimbo, b.last_unlimbo,
							"the placed coordinate");
						if (a.exists) {
							check_eq(a.unlimbo_scenario, b.unlimbo_scenario,
								"ScenarioInit at Unlimbo");
							check_eq(a.scenario_after, b.scenario_after,
								"ScenarioInit after Create");
						}

						// Pinned: the placed coordinate is Cell_Coord(cell),
						// the centre of the cell.
						unsigned want_coord =
							((((unsigned)cell & 0x7fu) << 8) | 128)
							| ((((((unsigned)cell >> 7) & 0x7fu) << 8) | 128) << 16);
						if (is_kind(rtti)) {
							check_eq(a.exists, 1, "a kind is constructed");
							check_eq(a.last_unlimbo, want_coord,
								"Unlimbo was given Cell_Coord(cell)");
							check_eq(a.coord, 0,
								"the object's Coord field is never assigned");
							check_eq(a.unlimbo_calls, 1, "placed once");
							check_eq(a.strength, 1000,
								"the recorded strength is copied");
							check_eq(a.type, type_value,
								"the type number is constructed");
						} else {
							check_eq(a.exists, 0, "an unknown kind constructs nothing");
							check_eq(a.scenario_after, scenario,
								"and leaves the loader's flag alone");
						}
						if (rtti == RTTI_INFANTRY) {
							check_eq(a.unlimbo_scenario, 0,
								"infantry clears ScenarioInit at Unlimbo");
							// The shipped save is `bool oldscen = ScenarioInit`,
							// so the restore writes the bool, not the integer:
							// a loader value of 7 comes back as 1.
							check_eq(a.scenario_after, scenario != 0 ? 1 : 0,
								"restores the saved bool, not the integer");
						}

						ScenarioInit = 0;
						cnc_carry_free(rust);
					}
				}
			}
		}
	}
}

} // namespace

int main()
{
	std::printf("==> CarryoverClass (Red Alert) differential test\n");
	test_constructor();
	test_create();
	std::printf("all ok: %d checks, %d failures\n", checks, failures);
	return failures == 0 ? 0 : 1;
}

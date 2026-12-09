// Differential test: `TARGET.CPP` from TIBERIANDAWN/TARGET.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/target_td/`; the Rust side is `rust/cnc_target_td`. Both are
// driven with the same target words, the same fixture slots and the same
// active/techno flags, and every observable -- the resolved slot, the null
// filter, the coordinate answer and the recorder call counts -- is compared
// field by field.
//
// What is worth pinning, read off the shipped functions:
//
//   * the target word: a four-bit kind in the top nibble over twelve value
//     bits (`TARGET.H:48-53`), `Build_Target`/`As_Target` and the twelve
//     kind predicates;
//   * `As_Object`'s seven object-kind arms and its `check_active` filter;
//   * `As_Techno`'s `Is_Techno` gate, and `As_Trigger`/`As_Team`'s active
//     filter (the team type has none);
//   * `Target_Legal`: `TARGET_NONE` is illegal, an object answers its
//     `IsActive`, anything else is legal;
//   * `As_Coord`/`As_Movement_Coord`: the cell special case, the
//     `IsBadReadPtr || !IsActive` guard and the recorded object query;
//   * `As_Cell` is `Coord_Cell(As_Coord(target))`, and `Coord_Cell`
//     inverts `Cell_Coord`.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>

#include "target.h"

// C ABI of the Rust translation.
extern "C" {
void cnc_target_td_reset(void);
void cnc_target_td_set_slot(int kind, int index, int active, int techno,
                            unsigned target_coord, unsigned docking_coord);
void cnc_target_td_counts(int kind, int index, int *out);
int cnc_target_td_as_trigger(unsigned short target, int check_active);
int cnc_target_td_as_team(unsigned short target, int check_active);
int cnc_target_td_as_teamtype(unsigned short target);
int cnc_target_td_as_animation(unsigned short target, int check_active);
int cnc_target_td_as_bullet(unsigned short target, int check_active);
int cnc_target_td_as_aircraft(unsigned short target, int check_active);
int cnc_target_td_as_techno(unsigned short target, int check_active);
int cnc_target_td_as_object(unsigned short target, int check_active);
int cnc_target_td_as_unit(unsigned short target, int check_active);
int cnc_target_td_as_infantry(unsigned short target, int check_active);
int cnc_target_td_as_building(unsigned short target, int check_active);
int cnc_target_td_target_legal(unsigned short target);
int cnc_target_td_as_cell(unsigned short target);
unsigned cnc_target_td_as_coord(unsigned short target);
unsigned cnc_target_td_as_movement_coord(unsigned short target);
int cnc_target_td_coord_cell(unsigned coord);
unsigned cnc_target_td_cell_coord(int cell);
unsigned short cnc_target_td_build_target(int kind, int value);
unsigned short cnc_target_td_as_target(int cell);
int cnc_target_td_target_kind(unsigned short target);
int cnc_target_td_target_value(unsigned short target);
int cnc_target_td_is_target(unsigned short target, int kind);
}

namespace {

int checks = 0;
int failures = 0;
int case_index = 0;

void check_eq(long long want, long long got, const char *what)
{
	checks++;
	if (got != want) {
		failures++;
		if (failures <= 40) {
			std::printf("FAIL [case %d] %s: got %lld, want %lld\n",
			            case_index, what, got, want);
		}
	}
}

void check_same(long long cpp, long long rust, const char *what)
{
	checks++;
	if (cpp != rust) {
		failures++;
		if (failures <= 40) {
			std::printf("FAIL [case %d] %s: cpp %lld, rust %lld\n",
			            case_index, what, cpp, rust);
		}
	}
}

} // namespace

// ---------------------------------------------------------------------------
// The C++ side's slot observations, mirroring the Rust `object_code` helpers.
// ---------------------------------------------------------------------------

static int object_code(ObjectClass * pointer)
{
	if (pointer == NULL) return -1;
	for (int i = 0; i < 64; i++) {
		if ((ObjectClass *)&Units.Slots[i] == pointer) return KIND_UNIT * 1000 + i;
		if ((ObjectClass *)&Infantry.Slots[i] == pointer) return KIND_INFANTRY * 1000 + i;
		if ((ObjectClass *)&Buildings.Slots[i] == pointer) return KIND_BUILDING * 1000 + i;
		if ((ObjectClass *)&Aircraft.Slots[i] == pointer) return KIND_AIRCRAFT * 1000 + i;
		if ((ObjectClass *)&Terrains.Slots[i] == pointer) return KIND_TERRAIN * 1000 + i;
		if ((ObjectClass *)&Bullets.Slots[i] == pointer) return KIND_BULLET * 1000 + i;
		if ((ObjectClass *)&Anims.Slots[i] == pointer) return KIND_ANIMATION * 1000 + i;
	}
	return -2;
}

static int trigger_code(TriggerClass * pointer)
{
	if (pointer == NULL) return -1;
	for (int i = 0; i < 64; i++) {
		if (&Triggers.Slots[i] == pointer) return i;
	}
	return -2;
}

static int team_code(TeamClass * pointer)
{
	if (pointer == NULL) return -1;
	for (int i = 0; i < 64; i++) {
		if (&Teams.Slots[i] == pointer) return i;
	}
	return -2;
}

static int teamtype_code(TeamTypeClass * pointer)
{
	if (pointer == NULL) return -1;
	for (int i = 0; i < 64; i++) {
		if (&TeamTypes.Slots[i] == pointer) return i;
	}
	return -2;
}

static void cpp_reset(void)
{
	std::memset(&Units, 0, sizeof(Units));
	std::memset(&Terrains, 0, sizeof(Terrains));
	std::memset(&Infantry, 0, sizeof(Infantry));
	std::memset(&Bullets, 0, sizeof(Bullets));
	std::memset(&Buildings, 0, sizeof(Buildings));
	std::memset(&Anims, 0, sizeof(Anims));
	std::memset(&Aircraft, 0, sizeof(Aircraft));
	std::memset(&Triggers, 0, sizeof(Triggers));
	std::memset(&TeamTypes, 0, sizeof(TeamTypes));
	std::memset(&Teams, 0, sizeof(Teams));
}

static void cpp_set_slot(int kind, int index, bool active, bool techno,
                         unsigned target_coord, unsigned docking_coord)
{
	if (index < 0 || index >= 64) return;
	ObjectClass * slot = NULL;
	switch (kind) {
		case KIND_UNIT: slot = &Units.Slots[index]; break;
		case KIND_INFANTRY: slot = &Infantry.Slots[index]; break;
		case KIND_BUILDING: slot = &Buildings.Slots[index]; break;
		case KIND_AIRCRAFT: slot = &Aircraft.Slots[index]; break;
		case KIND_TERRAIN: slot = &Terrains.Slots[index]; break;
		case KIND_BULLET: slot = &Bullets.Slots[index]; break;
		case KIND_ANIMATION: slot = &Anims.Slots[index]; break;
		default: break;
	}
	if (slot != NULL) {
		slot->IsActive = active;
		slot->IsTechno = techno;
		slot->TargetCoord = target_coord;
		slot->DockingCoord = docking_coord;
		return;
	}
	if (kind == KIND_TRIGGER) Triggers.Slots[index].IsActive = active;
	if (kind == KIND_TEAM) Teams.Slots[index].IsActive = active;
}

static int cpp_is_target(TARGET target, int kind)
{
	switch (kind) {
		case KIND_TEAM: return Is_Target_Team(target);
		case KIND_TEAMTYPE: return Is_Target_TeamType(target);
		case KIND_TRIGGER: return Is_Target_Trigger(target);
		case KIND_INFANTRY: return Is_Target_Infantry(target);
		case KIND_BULLET: return Is_Target_Bullet(target);
		case KIND_TERRAIN: return Is_Target_Terrain(target);
		case KIND_CELL: return Is_Target_Cell(target);
		case KIND_UNIT: return Is_Target_Unit(target);
		case KIND_BUILDING: return Is_Target_Building(target);
		case KIND_TEMPLATE: return Is_Target_Template(target);
		case KIND_AIRCRAFT: return Is_Target_Aircraft(target);
		case KIND_ANIMATION: return Is_Target_Animation(target);
		default: return 0;
	}
}

static void reset_both(void)
{
	cpp_reset();
	cnc_target_td_reset();
}

static void set_both(int kind, int index, bool active, bool techno,
                     unsigned target_coord, unsigned docking_coord)
{
	cpp_set_slot(kind, index, active, techno, target_coord, docking_coord);
	cnc_target_td_set_slot(kind, index, active, techno, target_coord, docking_coord);
}

// ---------------------------------------------------------------------------
// Cases.
// ---------------------------------------------------------------------------

static void case_encoding()
{
	case_index++;
	static const int kinds[] = {
		KIND_NONE, KIND_CELL, KIND_UNIT, KIND_INFANTRY, KIND_BUILDING,
		KIND_TERRAIN, KIND_AIRCRAFT, KIND_TEMPLATE, KIND_BULLET,
		KIND_ANIMATION, KIND_TRIGGER, KIND_TEAM, KIND_TEAMTYPE,
	};
	static const int values[] = {0, 1, 7, 0x0ABC, 0x0FFF, -1};

	for (unsigned k = 0; k < sizeof(kinds) / sizeof(kinds[0]); k++) {
		for (unsigned v = 0; v < sizeof(values) / sizeof(values[0]); v++) {
			int kind = kinds[k];
			int value = values[v];
			check_same((int)Build_Target((KindType)kind, value),
			           cnc_target_td_build_target(kind, value),
			           "Build_Target");
			TARGET target = Build_Target((KindType)kind, value);
			check_same((int)Target_Kind(target),
			           cnc_target_td_target_kind(target), "Target_Kind");
			check_same((int)Target_Value(target),
			           cnc_target_td_target_value(target), "Target_Value");
			for (unsigned j = 0; j < sizeof(kinds) / sizeof(kinds[0]); j++) {
				check_same(cpp_is_target(target, kinds[j]),
				           cnc_target_td_is_target(target, kinds[j]),
				           "Is_Target_*");
			}
		}
	}

	static const int cells[] = {-32768, -1, 0, 1, 63, 64, 4095, 32767};
	for (unsigned i = 0; i < sizeof(cells) / sizeof(cells[0]); i++) {
		check_same((int)As_Target((CELL)cells[i]),
		           cnc_target_td_as_target(cells[i]), "As_Target");
	}
}

static void case_coordinates()
{
	case_index++;
	static const unsigned coords[] = {
		0x00000000U, 0x00800080U, 0x01800080U, 0x3F803F80U,
		0x12345678U, 0xFFFFFFFFU,
	};
	for (unsigned i = 0; i < sizeof(coords) / sizeof(coords[0]); i++) {
		check_same((int)Coord_Cell(coords[i]),
		           cnc_target_td_coord_cell(coords[i]), "Coord_Cell");
	}

	for (int cell = 0; cell < 4096; cell++) {
		check_same((int)Cell_Coord((CELL)cell),
		           cnc_target_td_cell_coord(cell), "Cell_Coord");
		check_eq(cell, (int)Coord_Cell(Cell_Coord((CELL)cell)),
		         "Coord_Cell(Cell_Coord)");
		check_eq(cell, cnc_target_td_coord_cell(cnc_target_td_cell_coord(cell)),
		         "rust Coord_Cell(Cell_Coord)");
	}
}

static void case_resolution()
{
	case_index++;
	reset_both();

	static const int kinds[] = {
		KIND_UNIT, KIND_INFANTRY, KIND_BUILDING, KIND_AIRCRAFT,
		KIND_TERRAIN, KIND_BULLET, KIND_ANIMATION,
	};
	static const int indexes[] = {0, 1, 2, 3, 63};

	for (unsigned k = 0; k < sizeof(kinds) / sizeof(kinds[0]); k++) {
		for (unsigned i = 0; i < sizeof(indexes) / sizeof(indexes[0]); i++) {
			int kind = kinds[k];
			int index = indexes[i];
			bool active = (index % 2) == 0;
			bool techno = kind == KIND_BUILDING;
			unsigned target_coord = 0x01000000U + (unsigned)kind * 0x1000U + (unsigned)index;
			unsigned docking_coord = 0x02000000U + (unsigned)kind * 0x1000U + (unsigned)index;
			set_both(kind, index, active, techno, target_coord, docking_coord);
		}
	}
	set_both(KIND_TRIGGER, 5, true, false, 0, 0);
	set_both(KIND_TRIGGER, 6, false, false, 0, 0);
	set_both(KIND_TEAM, 7, true, false, 0, 0);
	set_both(KIND_TEAM, 8, false, false, 0, 0);

	for (int kind = 0; kind <= KIND_TEAMTYPE; kind++) {
		for (int value = 0; value <= 70; value++) {
			TARGET target = Build_Target((KindType)kind, value);
			for (int check_active = 0; check_active <= 1; check_active++) {
				check_same(trigger_code(As_Trigger(target, check_active != 0)),
				           cnc_target_td_as_trigger(target, check_active),
				           "As_Trigger");
				check_same(team_code(As_Team(target, check_active != 0)),
				           cnc_target_td_as_team(target, check_active),
				           "As_Team");
				check_same(teamtype_code(As_TeamType(target)),
				           cnc_target_td_as_teamtype(target),
				           "As_TeamType");
				check_same(object_code(As_Animation(target, check_active != 0)),
				           cnc_target_td_as_animation(target, check_active),
				           "As_Animation");
				check_same(object_code(As_Bullet(target, check_active != 0)),
				           cnc_target_td_as_bullet(target, check_active),
				           "As_Bullet");
				check_same(object_code(As_Aircraft(target, check_active != 0)),
				           cnc_target_td_as_aircraft(target, check_active),
				           "As_Aircraft");
				check_same(object_code(As_Techno(target, check_active != 0)),
				           cnc_target_td_as_techno(target, check_active),
				           "As_Techno");
				check_same(object_code(As_Object(target, check_active != 0)),
				           cnc_target_td_as_object(target, check_active),
				           "As_Object");
				check_same(object_code(As_Unit(target, check_active != 0)),
				           cnc_target_td_as_unit(target, check_active),
				           "As_Unit");
				check_same(object_code(As_Infantry(target, check_active != 0)),
				           cnc_target_td_as_infantry(target, check_active),
				           "As_Infantry");
				check_same(object_code(As_Building(target, check_active != 0)),
				           cnc_target_td_as_building(target, check_active),
				           "As_Building");
			}

			check_same(Target_Legal(target),
			           cnc_target_td_target_legal(target), "Target_Legal");
			check_same((int)As_Cell(target),
			           cnc_target_td_as_cell(target), "As_Cell");
			check_same((int)As_Coord(target),
			           (int)cnc_target_td_as_coord(target), "As_Coord");
			check_same((int)As_Movement_Coord(target),
			           (int)cnc_target_td_as_movement_coord(target),
			           "As_Movement_Coord");
		}
	}

	// The recorder counters must match after the same call sequence.
	for (unsigned k = 0; k < sizeof(kinds) / sizeof(kinds[0]); k++) {
		for (unsigned i = 0; i < sizeof(indexes) / sizeof(indexes[0]); i++) {
			int kind = kinds[k];
			int index = indexes[i];
			int rust[3] = {0, 0, 0};
			cnc_target_td_counts(kind, index, rust);
			ObjectClass * slot = NULL;
			switch (kind) {
				case KIND_UNIT: slot = &Units.Slots[index]; break;
				case KIND_INFANTRY: slot = &Infantry.Slots[index]; break;
				case KIND_BUILDING: slot = &Buildings.Slots[index]; break;
				case KIND_AIRCRAFT: slot = &Aircraft.Slots[index]; break;
				case KIND_TERRAIN: slot = &Terrains.Slots[index]; break;
				case KIND_BULLET: slot = &Bullets.Slots[index]; break;
				case KIND_ANIMATION: slot = &Anims.Slots[index]; break;
				default: break;
			}
			check_same(slot->IsTechnoCalls, rust[0], "Is_Techno calls");
			check_same(slot->TargetCoordCalls, rust[1], "Target_Coord calls");
			check_same(slot->DockingCoordCalls, rust[2], "Docking_Coord calls");
		}
	}
}

static void case_recorders()
{
	case_index++;
	reset_both();
	set_both(KIND_BUILDING, 1, true, true, 0x11223344U, 0x55667788U);
	set_both(KIND_UNIT, 1, true, false, 0x99AABBCCU, 0xDDEEFF00U);

	TARGET building = Build_Target(KIND_BUILDING, 1);
	TARGET unit = Build_Target(KIND_UNIT, 1);

	check_same(object_code(As_Techno(building, true)),
	           cnc_target_td_as_techno(building, 1), "techno building");
	check_same(object_code(As_Techno(unit, true)),
	           cnc_target_td_as_techno(unit, 1), "techno unit");
	check_same((int)As_Coord(building),
	           (int)cnc_target_td_as_coord(building), "building coord");
	check_same((int)As_Movement_Coord(building),
	           (int)cnc_target_td_as_movement_coord(building),
	           "building docking coord");

	int rust[3] = {0, 0, 0};
	cnc_target_td_counts(KIND_BUILDING, 1, rust);
	check_same(Buildings.Slots[1].IsTechnoCalls, rust[0], "building techno calls");
	check_same(Buildings.Slots[1].TargetCoordCalls, rust[1], "building target calls");
	check_same(Buildings.Slots[1].DockingCoordCalls, rust[2], "building docking calls");
	check_eq(1, Buildings.Slots[1].IsTechnoCalls, "one techno test");
	check_eq(1, Buildings.Slots[1].TargetCoordCalls, "one target query");
	check_eq(1, Buildings.Slots[1].DockingCoordCalls, "one docking query");

	cnc_target_td_counts(KIND_UNIT, 1, rust);
	check_same(Units.Slots[1].IsTechnoCalls, rust[0], "unit techno calls");
	check_eq(1, Units.Slots[1].IsTechnoCalls, "unit techno test");

	// Inactive objects are filtered before the coordinate query.
	set_both(KIND_BUILDING, 1, false, true, 0x11223344U, 0x55667788U);
	check_same((int)As_Coord(building),
	           (int)cnc_target_td_as_coord(building), "inactive coord");
	check_eq(0, (int)As_Coord(building), "inactive coord is zero");
	check_same((int)As_Movement_Coord(building),
	           (int)cnc_target_td_as_movement_coord(building),
	           "inactive docking coord");
	cnc_target_td_counts(KIND_BUILDING, 1, rust);
	check_same(Buildings.Slots[1].TargetCoordCalls, rust[1], "no extra target query");
	check_eq(1, Buildings.Slots[1].TargetCoordCalls, "query did not run");
}

int main()
{
	case_encoding();
	case_coordinates();
	case_resolution();
	case_recorders();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}

// Differential test: `TARGET.CPP` from REDALERT/TARGET.CPP vs the
// cpp2rust translation.
//
// The C++ side is the shipped bodies over the de-virtualised closure in
// `cpp/extracted/target/`; the Rust side is `rust/cnc_target`. Both are
// driven with the same target words, the same fixture slots and the same
// active flags, and every observable -- the resolved slot, the null
// filter, the coordinate answer and the recorder call counts -- is
// compared field by field.
//
// What is worth pinning, read off the shipped functions:
//
//   * the target word: an 8-bit RTTI kind over a 24-bit value
//     (`DEFINES.H:587-602`, `TARGET.H:41-46`), `Build_Target`, the two
//     `As_Target` packers and the kind predicates;
//   * the four `TargetClass` constructors and the default invalidate;
//   * the `xTargetClass` conversions (`As_Abstract`, `As_TypeClass`,
//     `As_Techno`, `As_Object`, `As_Cell`) over every RTTI kind;
//   * the free `As_*` conversions, `As_Object`'s eight object-kind arms
//     and its `check_active` filter, `As_Techno`'s `Is_Techno` gate;
//   * `As_TechnoType`/`As_TriggerType`/`As_TeamType`;
//   * `Target_Legal`: `TARGET_NONE` is illegal, an object answers its
//     `IsActive`, anything else is legal;
//   * `As_Coord`/`As_Movement_Coord`: the cell special case and the
//     recorded object query; `As_Cell` is `Coord_Cell(As_Coord(target))`,
//     and `Coord_Cell` inverts `Cell_Coord`.
//
// Build/run via `cpp/harness/run.sh` from the repository root.
#include <cstdio>
#include <cstring>

#include "target.h"

// C ABI of the Rust translation.
extern "C" {
void cnc_target_reset(void);
void cnc_target_set_slot(int kind, int index, int active,
                         unsigned target_coord, unsigned docking_coord);
void cnc_target_set_type(int kind, int index, int marker);
void cnc_target_set_cell(int index, int id);
void cnc_target_counts(int kind, int index, int *out);
int cnc_target_as_trigger(int target, int check_active);
int cnc_target_as_team(int target, int check_active);
int cnc_target_as_teamtype(int target);
int cnc_target_as_animation(int target, int check_active);
int cnc_target_as_bullet(int target, int check_active);
int cnc_target_as_aircraft(int target, int check_active);
int cnc_target_as_techno(int target, int check_active);
int cnc_target_as_object(int target, int check_active);
int cnc_target_as_unit(int target, int check_active);
int cnc_target_as_vessel(int target, int check_active);
int cnc_target_as_infantry(int target, int check_active);
int cnc_target_as_building(int target, int check_active);
int cnc_target_target_legal(int target);
int cnc_target_as_cell(int target);
unsigned cnc_target_as_coord(int target);
unsigned cnc_target_as_movement_coord(int target);
int cnc_target_coord_cell(unsigned coord);
unsigned cnc_target_cell_coord(int cell);
unsigned cnc_target_xy_coord(int x, int y);
int cnc_target_coord_x(unsigned coord);
int cnc_target_coord_y(unsigned coord);
int cnc_target_cell_x(int cell);
int cnc_target_cell_y(int cell);
int cnc_target_build_target(int kind, int value);
int cnc_target_as_target_cell(int cell);
int cnc_target_as_target_coord(unsigned coord);
int cnc_target_as_technotype(int target);
int cnc_target_as_triggertype(int target);
int cnc_target_target_kind(int target);
int cnc_target_target_value(int target);
int cnc_target_is_target(int target, int kind);
int cnc_target_ctor_bits(int bits);
int cnc_target_ctor_rtti(int kind, int id);
int cnc_target_ctor_cell(int cell);
int cnc_target_ctor_abstract(int rtti, int id, int present);
int cnc_target_ctor_type(int rtti, int id, int present);
int cnc_target_ctor_cellptr(int id, int present);
int cnc_target_ctor_default(void);
int cnc_target_xt_kind(int bits);
int cnc_target_xt_value(int bits);
int cnc_target_xt_valid(int bits);
int cnc_target_xt_as_abstract(int bits, int check_active);
int cnc_target_xt_as_object(int bits, int check_active);
int cnc_target_xt_as_techno(int bits, int check_active);
int cnc_target_xt_as_typeclass(int bits);
int cnc_target_xt_as_cell(int bits);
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
// The C++ side's slot observations, mirroring the Rust helpers in lib.rs.
// ---------------------------------------------------------------------------

static AbstractClass * cpp_slot(int kind, int index)
{
	if (index < 0 || index >= 64) return NULL;
	switch (kind) {
		case RTTI_AIRCRAFT: return &Aircraft.Slots[index];
		case RTTI_ANIM: return &Anims.Slots[index];
		case RTTI_BUILDING: return &Buildings.Slots[index];
		case RTTI_BULLET: return &Bullets.Slots[index];
		case RTTI_INFANTRY: return &Infantry.Slots[index];
		case RTTI_OVERLAY: return &Overlays.Slots[index];
		case RTTI_SMUDGE: return &Smudges.Slots[index];
		case RTTI_TEAM: return &Teams.Slots[index];
		case RTTI_TERRAIN: return &Terrains.Slots[index];
		case RTTI_TRIGGER: return &Triggers.Slots[index];
		case RTTI_UNIT: return &Units.Slots[index];
		case RTTI_VESSEL: return &Vessels.Slots[index];
		default: return NULL;
	}
}

static int object_code(AbstractClass * pointer)
{
	if (pointer == NULL) return -1;
	static const int kinds[] = {
		RTTI_AIRCRAFT, RTTI_ANIM, RTTI_BUILDING, RTTI_BULLET, RTTI_INFANTRY,
		RTTI_OVERLAY, RTTI_SMUDGE, RTTI_TEAM, RTTI_TERRAIN, RTTI_TRIGGER,
		RTTI_UNIT, RTTI_VESSEL,
	};
	for (unsigned k = 0; k < sizeof(kinds) / sizeof(kinds[0]); k++) {
		for (int i = 0; i < 64; i++) {
			if (cpp_slot(kinds[k], i) == pointer) return kinds[k] * 1000 + i;
		}
	}
	return -2;
}

static int pool_index_code(AbstractTypeClass * pointer, int kind)
{
	if (pointer == NULL) return -1;
	for (int i = 0; i < 64; i++) {
		AbstractTypeClass * slot = NULL;
		if (kind == RTTI_TEAMTYPE) slot = &TeamTypes.Slots[i];
		else slot = &TriggerTypes.Slots[i];
		if (slot == pointer) return i;
	}
	return -2;
}

static int type_code(AbstractTypeClass * pointer)
{
	if (pointer == NULL) return -1;
	for (int i = 0; i < 64; i++) {
		if ((AbstractTypeClass *)&InfantryTypeClass::Slots[i] == pointer) return InfantryTypeClass::Slots[i].ID;
		if ((AbstractTypeClass *)&UnitTypeClass::Slots[i] == pointer) return UnitTypeClass::Slots[i].ID;
		if ((AbstractTypeClass *)&VesselTypeClass::Slots[i] == pointer) return VesselTypeClass::Slots[i].ID;
		if ((AbstractTypeClass *)&AircraftTypeClass::Slots[i] == pointer) return AircraftTypeClass::Slots[i].ID;
		if ((AbstractTypeClass *)&BuildingTypeClass::Slots[i] == pointer) return BuildingTypeClass::Slots[i].ID;
		if ((AbstractTypeClass *)&BulletTypeClass::Slots[i] == pointer) return BulletTypeClass::Slots[i].ID;
		if ((AbstractTypeClass *)&OverlayTypeClass::Slots[i] == pointer) return OverlayTypeClass::Slots[i].ID;
		if ((AbstractTypeClass *)&SmudgeTypeClass::Slots[i] == pointer) return SmudgeTypeClass::Slots[i].ID;
		if ((AbstractTypeClass *)&TerrainTypeClass::Slots[i] == pointer) return TerrainTypeClass::Slots[i].ID;
		if ((AbstractTypeClass *)&AnimTypeClass::Slots[i] == pointer) return AnimTypeClass::Slots[i].ID;
		if ((AbstractTypeClass *)&TeamTypes.Slots[i] == pointer) return TeamTypes.Slots[i].ID;
		if ((AbstractTypeClass *)&TriggerTypes.Slots[i] == pointer) return TriggerTypes.Slots[i].ID;
	}
	return -2;
}

static void cpp_reset(void)
{
	std::memset(&Aircraft, 0, sizeof(Aircraft));
	std::memset(&Anims, 0, sizeof(Anims));
	std::memset(&Buildings, 0, sizeof(Buildings));
	std::memset(&Bullets, 0, sizeof(Bullets));
	std::memset(&Infantry, 0, sizeof(Infantry));
	std::memset(&Overlays, 0, sizeof(Overlays));
	std::memset(&Smudges, 0, sizeof(Smudges));
	std::memset(&Teams, 0, sizeof(Teams));
	std::memset(&TeamTypes, 0, sizeof(TeamTypes));
	std::memset(&Terrains, 0, sizeof(Terrains));
	std::memset(&Triggers, 0, sizeof(Triggers));
	std::memset(&Units, 0, sizeof(Units));
	std::memset(&Vessels, 0, sizeof(Vessels));
	std::memset(&TriggerTypes, 0, sizeof(TriggerTypes));
	std::memset(&Map, 0, sizeof(Map));
	std::memset(InfantryTypeClass::Slots, 0, sizeof(InfantryTypeClass::Slots));
	std::memset(UnitTypeClass::Slots, 0, sizeof(UnitTypeClass::Slots));
	std::memset(VesselTypeClass::Slots, 0, sizeof(VesselTypeClass::Slots));
	std::memset(AircraftTypeClass::Slots, 0, sizeof(AircraftTypeClass::Slots));
	std::memset(BuildingTypeClass::Slots, 0, sizeof(BuildingTypeClass::Slots));
	std::memset(BulletTypeClass::Slots, 0, sizeof(BulletTypeClass::Slots));
	std::memset(OverlayTypeClass::Slots, 0, sizeof(OverlayTypeClass::Slots));
	std::memset(SmudgeTypeClass::Slots, 0, sizeof(SmudgeTypeClass::Slots));
	std::memset(TerrainTypeClass::Slots, 0, sizeof(TerrainTypeClass::Slots));
	std::memset(AnimTypeClass::Slots, 0, sizeof(AnimTypeClass::Slots));
}

static void cpp_set_slot(int kind, int index, bool active,
                         unsigned target_coord, unsigned docking_coord)
{
	AbstractClass * slot = cpp_slot(kind, index);
	if (slot == NULL) return;
	slot->RTTI = (RTTIType)kind;
	slot->ID = index;
	slot->IsActive = active;
	slot->TargetCoord = target_coord;
	slot->DockingCoord = docking_coord;
}

static void cpp_set_type(int kind, int index, int marker)
{
	if (index < 0 || index >= 64) return;
	AbstractTypeClass * slot = NULL;
	switch (kind) {
		case RTTI_TEAMTYPE: slot = &TeamTypes.Slots[index]; break;
		case RTTI_TRIGGERTYPE: slot = &TriggerTypes.Slots[index]; break;
		case RTTI_INFANTRYTYPE: slot = &InfantryTypeClass::Slots[index]; break;
		case RTTI_UNITTYPE: slot = &UnitTypeClass::Slots[index]; break;
		case RTTI_VESSELTYPE: slot = &VesselTypeClass::Slots[index]; break;
		case RTTI_AIRCRAFTTYPE: slot = &AircraftTypeClass::Slots[index]; break;
		case RTTI_BUILDINGTYPE: slot = &BuildingTypeClass::Slots[index]; break;
		case RTTI_BULLETTYPE: slot = &BulletTypeClass::Slots[index]; break;
		case RTTI_OVERLAYTYPE: slot = &OverlayTypeClass::Slots[index]; break;
		case RTTI_SMUDGETYPE: slot = &SmudgeTypeClass::Slots[index]; break;
		case RTTI_TERRAINTYPE: slot = &TerrainTypeClass::Slots[index]; break;
		case RTTI_ANIMTYPE: slot = &AnimTypeClass::Slots[index]; break;
		default: break;
	}
	if (slot != NULL) {
		slot->RTTI = (RTTIType)kind;
		slot->ID = marker;
	}
}

static int cpp_is_target(TARGET target, int kind)
{
	switch (kind) {
		case RTTI_TEAM: return Is_Target_Team(target);
		case RTTI_TEAMTYPE: return Is_Target_TeamType(target);
		case RTTI_TRIGGER: return Is_Target_Trigger(target);
		case RTTI_TRIGGERTYPE: return Is_Target_TriggerType(target);
		case RTTI_INFANTRY: return Is_Target_Infantry(target);
		case RTTI_BULLET: return Is_Target_Bullet(target);
		case RTTI_TERRAIN: return Is_Target_Terrain(target);
		case RTTI_CELL: return Is_Target_Cell(target);
		case RTTI_UNIT: return Is_Target_Unit(target);
		case RTTI_VESSEL: return Is_Target_Vessel(target);
		case RTTI_BUILDING: return Is_Target_Building(target);
		case RTTI_TEMPLATE: return Is_Target_Template(target);
		case RTTI_AIRCRAFT: return Is_Target_Aircraft(target);
		case RTTI_ANIM: return Is_Target_Animation(target);
		case RTTI_NONE: return Target_Kind(target) == RTTI_NONE;
		default: return 0;
	}
}

static void reset_both(void)
{
	cpp_reset();
	cnc_target_reset();
}

static void set_both(int kind, int index, bool active,
                     unsigned target_coord, unsigned docking_coord)
{
	cpp_set_slot(kind, index, active, target_coord, docking_coord);
	cnc_target_set_slot(kind, index, active, target_coord, docking_coord);
}

static void set_type_both(int kind, int index, int marker)
{
	cpp_set_type(kind, index, marker);
	cnc_target_set_type(kind, index, marker);
}

// ---------------------------------------------------------------------------
// Cases.
// ---------------------------------------------------------------------------

static void case_encoding()
{
	case_index++;
	static const int values[] = {0, 1, 7, 0xABCDEF, 0xFFFFFF, -1};

	for (int kind = 0; kind < RTTI_COUNT; kind++) {
		for (unsigned v = 0; v < sizeof(values) / sizeof(values[0]); v++) {
			int value = values[v];
			check_same((int)Build_Target((RTTIType)kind, value),
			           cnc_target_build_target(kind, value),
			           "Build_Target");
			TARGET target = Build_Target((RTTIType)kind, value);
			check_same((int)Target_Kind(target),
			           cnc_target_target_kind(target), "Target_Kind");
			check_same((int)Target_Value(target),
			           cnc_target_target_value(target), "Target_Value");
			for (int j = 0; j < RTTI_COUNT; j++) {
				check_same(cpp_is_target(target, j),
				           cnc_target_is_target(target, j),
				           "Is_Target_*");
			}
		}
	}

	static const int cells[] = {-32768, -1, 0, 1, 63, 64, 4095, 16383, 32767};
	for (unsigned i = 0; i < sizeof(cells) / sizeof(cells[0]); i++) {
		check_same((int)As_Target((CELL)cells[i]),
		           cnc_target_as_target_cell(cells[i]), "As_Target(CELL)");
	}

	static const unsigned coords[] = {
		0x00000000U, 0x00800080U, 0x01800080U, 0x3F803F80U,
		0x12345678U, 0xFFFFFFFFU,
	};
	for (unsigned i = 0; i < sizeof(coords) / sizeof(coords[0]); i++) {
		check_same((int)As_Target(coords[i]),
		           cnc_target_as_target_coord(coords[i]),
		           "As_Target(COORDINATE)");
	}
}

static void case_coordinates()
{
	case_index++;
	static const unsigned coords[] = {
		0x00000000U, 0x00800080U, 0x01800080U, 0x3F803F80U,
		0x12345678U, 0xFFFFFFFFU, 0x7F807F80U,
	};
	for (unsigned i = 0; i < sizeof(coords) / sizeof(coords[0]); i++) {
		check_same((int)Coord_Cell(coords[i]),
		           cnc_target_coord_cell(coords[i]), "Coord_Cell");
		check_same((int)Coord_X(coords[i]),
		           cnc_target_coord_x(coords[i]), "Coord_X");
		check_same((int)Coord_Y(coords[i]),
		           cnc_target_coord_y(coords[i]), "Coord_Y");
		check_same((int)XY_Coord((LEPTON)Coord_X(coords[i]), (LEPTON)Coord_Y(coords[i])),
		           (int)cnc_target_xy_coord(Coord_X(coords[i]), Coord_Y(coords[i])),
		           "XY_Coord");
	}

	for (int cell = 0; cell < 16384; cell++) {
		check_same((int)Cell_Coord((CELL)cell),
		           cnc_target_cell_coord(cell), "Cell_Coord");
		check_eq(cell, (int)Coord_Cell(Cell_Coord((CELL)cell)),
		         "Coord_Cell(Cell_Coord)");
		check_eq(cell, cnc_target_coord_cell(cnc_target_cell_coord(cell)),
		         "rust Coord_Cell(Cell_Coord)");
		check_same(Cell_X((CELL)cell), cnc_target_cell_x(cell), "Cell_X");
		check_same(Cell_Y((CELL)cell), cnc_target_cell_y(cell), "Cell_Y");
	}
}

static void case_ctors()
{
	case_index++;

	static const int values[] = {0, 1, 7, 0xABCDEF, 0xFFFFFF, -1};
	for (int kind = 0; kind < RTTI_COUNT; kind++) {
		for (unsigned v = 0; v < sizeof(values) / sizeof(values[0]); v++) {
			int value = values[v];
			TARGET target = Build_Target((RTTIType)kind, value);
			check_same((int)target, cnc_target_ctor_bits(target),
			           "TargetClass(TARGET)");
			check_same((int)target, cnc_target_ctor_rtti(kind, value),
			           "TargetClass(RTTIType,int)");
		}
	}

	static const int cells[] = {-32768, -1, 0, 1, 16383, 32767};
	for (unsigned i = 0; i < sizeof(cells) / sizeof(cells[0]); i++) {
		TargetClass from_cell((CELL)cells[i]);
		check_same((int)from_cell.As_TARGET(),
		           cnc_target_ctor_cell(cells[i]), "TargetClass(CELL)");
	}

	// Pointer constructors: present packs RTTI/ID exactly; null packs only
	// the kind (the shipped mantissa is uninitialised there).
	static const int ptr_kinds[] = {RTTI_UNIT, RTTI_INFANTRYTYPE, RTTI_CELL, RTTI_NONE};
	for (unsigned k = 0; k < sizeof(ptr_kinds) / sizeof(ptr_kinds[0]); k++) {
		int kind = ptr_kinds[k];
		AbstractClass object;
		std::memset(&object, 0, sizeof(object));
		object.RTTI = (RTTIType)kind;
		object.ID = 12345;
		TargetClass from_object(&object);
		check_same((int)from_object.As_TARGET(),
		           cnc_target_ctor_abstract(kind, 12345, 1),
		           "TargetClass(AbstractClass*)");
		AbstractTypeClass type;
		std::memset(&type, 0, sizeof(type));
		type.RTTI = (RTTIType)kind;
		type.ID = 678;
		TargetClass from_type(&type);
		check_same((int)from_type.As_TARGET(),
		           cnc_target_ctor_type(kind, 678, 1),
		           "TargetClass(AbstractTypeClass*)");
		CellClass cell;
		cell.ID = 4242;
		TargetClass from_cellptr(&cell);
		check_same((int)from_cellptr.As_TARGET(),
		           cnc_target_ctor_cellptr(4242, 1),
		           "TargetClass(CellClass*)");

		TargetClass null_object((AbstractClass *)NULL);
		check_eq(RTTI_NONE, (int)Target_Kind(null_object.As_TARGET()),
		         "null abstract kind");
		check_eq(RTTI_NONE, cnc_target_target_kind(cnc_target_ctor_abstract(kind, 1, 0)),
		         "rust null abstract kind");
		TargetClass null_type((AbstractTypeClass *)NULL);
		check_eq(RTTI_NONE, (int)Target_Kind(null_type.As_TARGET()),
		         "null type kind");
		check_eq(RTTI_NONE, cnc_target_target_kind(cnc_target_ctor_type(kind, 1, 0)),
		         "rust null type kind");
		TargetClass null_cell((CellClass *)NULL);
		check_eq(RTTI_NONE, (int)Target_Kind(null_cell.As_TARGET()),
		         "null cell kind");
		check_eq(RTTI_NONE, cnc_target_target_kind(cnc_target_ctor_cellptr(1, 0)),
		         "rust null cell kind");
	}

	TargetClass fallback;
	check_same((int)fallback.As_TARGET(), cnc_target_ctor_default(),
	           "TargetClass()");
	check_eq(0, fallback.Is_Valid(), "default invalid");
}

static void case_resolution()
{
	case_index++;
	reset_both();

	static const int kinds[] = {
		RTTI_UNIT, RTTI_INFANTRY, RTTI_BUILDING, RTTI_AIRCRAFT, RTTI_TERRAIN,
		RTTI_BULLET, RTTI_ANIM, RTTI_VESSEL, RTTI_OVERLAY, RTTI_SMUDGE,
		RTTI_TRIGGER, RTTI_TEAM,
	};
	static const int indexes[] = {0, 1, 2, 3, 63};

	for (unsigned k = 0; k < sizeof(kinds) / sizeof(kinds[0]); k++) {
		for (unsigned i = 0; i < sizeof(indexes) / sizeof(indexes[0]); i++) {
			int kind = kinds[k];
			int index = indexes[i];
			bool active = (index % 2) == 0;
			unsigned target_coord = 0x01000000U + (unsigned)kind * 0x1000U + (unsigned)index;
			unsigned docking_coord = 0x02000000U + (unsigned)kind * 0x1000U + (unsigned)index;
			set_both(kind, index, active, target_coord, docking_coord);
		}
	}
	set_both(RTTI_TRIGGER, 5, true, 0, 0);
	set_both(RTTI_TRIGGER, 6, false, 0, 0);
	set_both(RTTI_TEAM, 7, true, 0, 0);
	set_both(RTTI_TEAM, 8, false, 0, 0);

	for (int kind = 0; kind < RTTI_COUNT; kind++) {
		for (int value = 0; value <= 70; value++) {
			TARGET target = Build_Target((RTTIType)kind, value);
			for (int check_active = 0; check_active <= 1; check_active++) {
				check_same(object_code(As_Trigger(target, check_active != 0)),
				           cnc_target_as_trigger(target, check_active),
				           "As_Trigger");
				check_same(object_code(As_Team(target, check_active != 0)),
				           cnc_target_as_team(target, check_active),
				           "As_Team");
				check_same(pool_index_code(As_TeamType(target), RTTI_TEAMTYPE),
				           cnc_target_as_teamtype(target),
				           "As_TeamType");
				check_same(object_code(As_Animation(target, check_active != 0)),
				           cnc_target_as_animation(target, check_active),
				           "As_Animation");
				check_same(object_code(As_Bullet(target, check_active != 0)),
				           cnc_target_as_bullet(target, check_active),
				           "As_Bullet");
				check_same(object_code(As_Aircraft(target, check_active != 0)),
				           cnc_target_as_aircraft(target, check_active),
				           "As_Aircraft");
				check_same(object_code(As_Techno(target, check_active != 0)),
				           cnc_target_as_techno(target, check_active),
				           "As_Techno");
				check_same(object_code(As_Object(target, check_active != 0)),
				           cnc_target_as_object(target, check_active),
				           "As_Object");
				check_same(object_code(As_Unit(target, check_active != 0)),
				           cnc_target_as_unit(target, check_active),
				           "As_Unit");
				check_same(object_code(As_Vessel(target, check_active != 0)),
				           cnc_target_as_vessel(target, check_active),
				           "As_Vessel");
				check_same(object_code(As_Infantry(target, check_active != 0)),
				           cnc_target_as_infantry(target, check_active),
				           "As_Infantry");
				check_same(object_code(As_Building(target, check_active != 0)),
				           cnc_target_as_building(target, check_active),
				           "As_Building");
			}

			check_same(Target_Legal(target),
			           cnc_target_target_legal(target), "Target_Legal");
			check_same((int)As_Cell(target),
			           cnc_target_as_cell(target), "As_Cell");
			check_same((int)As_Coord(target),
			           (int)cnc_target_as_coord(target), "As_Coord");
			check_same((int)As_Movement_Coord(target),
			           (int)cnc_target_as_movement_coord(target),
			           "As_Movement_Coord");
		}
	}

	// The recorder counters must match after the same call sequence.
	for (unsigned k = 0; k < sizeof(kinds) / sizeof(kinds[0]); k++) {
		for (unsigned i = 0; i < sizeof(indexes) / sizeof(indexes[0]); i++) {
			int kind = kinds[k];
			int index = indexes[i];
			int rust[2] = {0, 0};
			cnc_target_counts(kind, index, rust);
			AbstractClass * slot = cpp_slot(kind, index);
			check_same(slot->TargetCoordCalls, rust[0], "Target_Coord calls");
			check_same(slot->DockingCoordCalls, rust[1], "Docking_Coord calls");
		}
	}
}

static void case_xtarget()
{
	case_index++;
	reset_both();

	static const int kinds[] = {
		RTTI_UNIT, RTTI_INFANTRY, RTTI_BUILDING, RTTI_AIRCRAFT, RTTI_TERRAIN,
		RTTI_BULLET, RTTI_ANIM, RTTI_VESSEL, RTTI_OVERLAY, RTTI_SMUDGE,
		RTTI_TRIGGER, RTTI_TEAM,
	};
	static const int indexes[] = {0, 1, 2, 3, 63};
	for (unsigned k = 0; k < sizeof(kinds) / sizeof(kinds[0]); k++) {
		for (unsigned i = 0; i < sizeof(indexes) / sizeof(indexes[0]); i++) {
			int kind = kinds[k];
			int index = indexes[i];
			bool active = (index % 2) == 0;
			set_both(kind, index, active,
			         0x01000000U + (unsigned)kind * 0x1000U + (unsigned)index,
			         0x02000000U + (unsigned)kind * 0x1000U + (unsigned)index);
		}
	}

	// Type fixtures: marker = kind*1000 + index in every table and pool.
	static const int type_kinds[] = {
		RTTI_TEAMTYPE, RTTI_TRIGGERTYPE, RTTI_INFANTRYTYPE, RTTI_UNITTYPE,
		RTTI_VESSELTYPE, RTTI_AIRCRAFTTYPE, RTTI_BUILDINGTYPE, RTTI_BULLETTYPE,
		RTTI_OVERLAYTYPE, RTTI_SMUDGETYPE, RTTI_TERRAINTYPE, RTTI_ANIMTYPE,
	};
	for (unsigned k = 0; k < sizeof(type_kinds) / sizeof(type_kinds[0]); k++) {
		for (unsigned i = 0; i < sizeof(indexes) / sizeof(indexes[0]); i++) {
			int kind = type_kinds[k];
			int index = indexes[i];
			set_type_both(kind, index, kind * 1000 + index);
		}
	}

	// Map cells carry recognisable IDs.
	for (int i = 0; i < 128; i++) {
		Map.Cells[i].ID = (short)(7000 + i);
		cnc_target_set_cell(i, 7000 + i);
	}

	static const int values[] = {0, 2, 3, 63, 64, 70};
	for (int kind = 0; kind < RTTI_COUNT; kind++) {
		for (unsigned v = 0; v < sizeof(values) / sizeof(values[0]); v++) {
			int value = values[v];
			TARGET target = Build_Target((RTTIType)kind, value);
			TargetClass probe(target);
			check_same((int)probe.As_TARGET(), cnc_target_ctor_bits(target),
			           "xt ctor bits");
			check_same((int)Target_Kind(target),
			           cnc_target_xt_kind(target), "xt kind");
			check_same((int)Target_Value(target),
			           cnc_target_xt_value(target), "xt value");
			check_same(probe.Is_Valid(), cnc_target_xt_valid(target),
			           "xt valid");
			for (int check_active = 0; check_active <= 1; check_active++) {
				check_same(object_code(probe.As_Abstract(check_active != 0)),
				           cnc_target_xt_as_abstract(target, check_active),
				           "xt As_Abstract");
				check_same(object_code(probe.As_Object(check_active != 0)),
				           cnc_target_xt_as_object(target, check_active),
				           "xt As_Object");
				check_same(object_code(probe.As_Techno(check_active != 0)),
				           cnc_target_xt_as_techno(target, check_active),
				           "xt As_Techno");
			}
			check_same(type_code(probe.As_TypeClass()),
			           cnc_target_xt_as_typeclass(target),
			           "xt As_TypeClass");
			CellClass * cell = probe.As_Cell();
			check_same(cell == NULL ? -1 : (int)cell->ID,
			           cnc_target_xt_as_cell(target), "xt As_Cell");

			check_same(type_code((AbstractTypeClass *)As_TechnoType(target)),
			           cnc_target_as_technotype(target), "As_TechnoType");
			check_same(pool_index_code(As_TriggerType(target), RTTI_TRIGGERTYPE),
			           cnc_target_as_triggertype(target), "As_TriggerType");
		}
	}
}

static void case_recorders()
{
	case_index++;
	reset_both();
	set_both(RTTI_BUILDING, 1, true, 0x11223344U, 0x55667788U);
	set_both(RTTI_UNIT, 1, true, 0x99AABBCCU, 0xDDEEFF00U);
	set_both(RTTI_TERRAIN, 1, true, 0x01010101U, 0x02020202U);

	TARGET building = Build_Target(RTTI_BUILDING, 1);
	TARGET unit = Build_Target(RTTI_UNIT, 1);
	TARGET terrain = Build_Target(RTTI_TERRAIN, 1);

	check_same(object_code(As_Techno(building, true)),
	           cnc_target_as_techno(building, 1), "techno building");
	check_same(object_code(As_Techno(unit, true)),
	           cnc_target_as_techno(unit, 1), "techno unit");
	check_same(object_code(As_Techno(terrain, true)),
	           cnc_target_as_techno(terrain, 1), "terrain not techno");
	check_same((int)As_Coord(building),
	           (int)cnc_target_as_coord(building), "building coord");
	check_same((int)As_Movement_Coord(building),
	           (int)cnc_target_as_movement_coord(building),
	           "building docking coord");

	int rust[2] = {0, 0};
	cnc_target_counts(RTTI_BUILDING, 1, rust);
	check_same(Buildings.Slots[1].TargetCoordCalls, rust[0], "building target calls");
	check_same(Buildings.Slots[1].DockingCoordCalls, rust[1], "building docking calls");
	check_eq(1, Buildings.Slots[1].TargetCoordCalls, "one target query");
	check_eq(1, Buildings.Slots[1].DockingCoordCalls, "one docking query");

	// Inactive objects are filtered before the coordinate query.
	set_both(RTTI_BUILDING, 1, false, 0x11223344U, 0x55667788U);
	check_same((int)As_Coord(building),
	           (int)cnc_target_as_coord(building), "inactive coord");
	check_eq(0, (int)As_Coord(building), "inactive coord is zero");
	check_same((int)As_Movement_Coord(building),
	           (int)cnc_target_as_movement_coord(building),
	           "inactive docking coord");
	cnc_target_counts(RTTI_BUILDING, 1, rust);
	check_same(Buildings.Slots[1].TargetCoordCalls, rust[0], "no extra target query");
	check_eq(1, Buildings.Slots[1].TargetCoordCalls, "query did not run");
}

int main()
{
	case_encoding();
	case_coordinates();
	case_ctors();
	case_resolution();
	case_xtarget();
	case_recorders();

	if (failures == 0) {
		std::printf("all ok: %d checks, 0 failures\n", checks);
		return 0;
	}
	std::printf("FAILURES: %d checks, %d failures\n", checks, failures);
	return 1;
}

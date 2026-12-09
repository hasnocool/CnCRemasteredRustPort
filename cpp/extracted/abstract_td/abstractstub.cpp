// The behaviour the abstract unit's closure carries -- fixture lookups, not
// the object model.
//
// `ABSTRACT.CPP`'s own bodies are `AbstractClass::Distance(TARGET)`, the
// `AbstractTypeClass` constructor and four one-line virtuals, and
// `AbstractClass::Delete_This`. Everything this translation unit supplies is a
// name those bodies reach from the umbrella:
//
//   * `BuildingTypeClass::Width`/`Height` are the shipped bodies
//     (`BDATA.CPP:4702-4717`, `BDATA.CPP:4733-4748`).
//   * `As_Building`/`As_Coord` stand in for `TARGET.CPP:372-378` and
//     `TARGET.CPP:448-482`, which walk the game's object arrays. The harness
//     registers targets here; both halves of the differential read the same
//     register, and `As_Building` keeps the shipped `check_active` rule so an
//     inactive building is not returned.
//   * `CNC_Abstract_Destruct` is the de-virtualised `delete this` of
//     `Delete_This`. The shipped hack exists because MSVC's destructor chain
//     overwrites the vtable pointer; the object here is not allocated with
//     `new`, so the hook records the deletion and overwrites the first word
//     with a sentinel, leaving the module's read and restore to prove itself.
//   * `Direction` answers `DIR_N`: WWLIB's `Desired_Facing8/256` is not in the
//     tree, and the unit's own bodies never call it -- only the inline wrappers
//     in `ABSTRACT.H` do.
#include "abstract.h"

/* `BDATA.CPP:4702-4717`, body verbatim. */
int BuildingTypeClass::Width(void) const
{
	static int width[BSIZE_COUNT] = {
		1,
		2,
		1,
		2,
		2,
		3,
		3,
		4,
		5
	};
	return(width[Size]);
}

/* `BDATA.CPP:4733-4748`, body verbatim. */
int BuildingTypeClass::Height(void) const
{
	static int height[BSIZE_COUNT] = {
		1,
		1,
		2,
		2,
		3,
		2,
		3,
		2,
		5
	};
	return(height[Size]);
}

namespace {

const int SLOTS = 4;

struct Fixture {
	TARGET Target[SLOTS];
	COORDINATE Coord[SLOTS];
	int Kind[SLOTS];		/* 0 none, 1 coordinate, 2 building */
	int BuildingActive[SLOTS];
	int BuildingSize[SLOTS];
	BuildingTypeClass Types[SLOTS];
	BuildingClass Buildings[SLOTS];
};

Fixture World;
int DestructCalls;

void Clear_World(void)
{
	for (int i = 0; i < SLOTS; i++) {
		World.Target[i] = 0;
		World.Coord[i] = 0;
		World.Kind[i] = 0;
		World.BuildingActive[i] = 0;
		World.BuildingSize[i] = 0;
		World.Buildings[i].IsActive = 0;
		World.Buildings[i].Class = &World.Types[i];
		World.Types[i].Size = 0;
	}
}

} // namespace

/* `TARGET.CPP:372-378`, with the object-array walk replaced by the fixture
** register and the shipped `check_active` rule kept. */
BuildingClass * As_Building(TARGET target, bool check_active)
{
	for (int i = 0; i < SLOTS; i++) {
		if (World.Kind[i] == 2 && World.Target[i] == target) {
			BuildingClass * building = &World.Buildings[i];
			if (check_active && !building->IsActive) {
				building = 0;
			}
			return(building);
		}
	}
	return(0);
}

/* `TARGET.CPP:448-482`, with the object lookup replaced by the fixture
** register; an unregistered target reads as coordinate zero, the shipped
** answer for an inactive or invalid object. */
COORDINATE As_Coord(TARGET target)
{
	for (int i = 0; i < SLOTS; i++) {
		if (World.Target[i] == target && World.Kind[i] != 0) {
			return(World.Coord[i]);
		}
	}
	return(0);
}

/* The inline wrappers in `ABSTRACT.H:92-96` call these; WWLIB's facing maths is
** not in the tree, so they answer north deterministically. */
DirType Direction(COORDINATE, COORDINATE)
{
	return(DIR_N);
}

DirType Direction(CELL, CELL)
{
	return(DIR_N);
}

/* The de-virtualised `delete this`. The first word of the object is what the
** shipped hack restores; overwriting it here makes the restore observable. */
void CNC_Abstract_Destruct(void * object)
{
	DestructCalls++;
	*((uint32_t *)object) = 0x5A5A5A5Au;
}

extern "C" void CNC_AbstractCpp_World_Reset(void)
{
	Clear_World();
}

extern "C" void CNC_AbstractCpp_Set_Coord_Target(int slot, TARGET target, COORDINATE coord)
{
	if (slot < 0 || slot >= SLOTS) return;
	World.Target[slot] = target;
	World.Coord[slot] = coord;
	World.Kind[slot] = 1;
}

extern "C" void CNC_AbstractCpp_Set_Building_Target(int slot, TARGET target, int active, int size, COORDINATE coord)
{
	if (slot < 0 || slot >= SLOTS) return;
	World.Target[slot] = target;
	World.Coord[slot] = coord;
	World.Kind[slot] = 2;
	World.BuildingActive[slot] = active;
	World.BuildingSize[slot] = size;
	World.Types[slot].Size = size;
	World.Buildings[slot].IsActive = active ? 1u : 0u;
	World.Buildings[slot].Class = &World.Types[slot];
}

extern "C" int CNC_AbstractCpp_Destruct_Calls(void)
{
	return(DestructCalls);
}

extern "C" void CNC_AbstractCpp_Destruct_Reset(void)
{
	DestructCalls = 0;
}

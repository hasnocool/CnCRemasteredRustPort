// The state and recorders the `trigger_td` closure keeps out of the
// translation.
//
// `TIBERIANDAWN/TRIGGER.CPP` reaches the frame clock, the trigger pool, the
// per-house trigger lists, the object collections, the map, the house heap,
// the play-as house and the scenario-init guard through `function.h`/`EXTERNS.H`.
// They are defined here so the shipped `trigger.cpp` translation unit and the
// differential harness share one instance in the C++ build; the Rust side
// carries the equivalent state in `rust/cnc_trigger_td/src/lib.rs`.
#include "trigger.h"

cnc_long Frame = 0;
int ScenarioInit = 0;
HouseClass *PlayerPtr = 0;
bool GameActive = false;

int ShapeBufferSize = 0;

CELL Waypoint[26];

TriggerHeap Triggers;
TriggerClass *CellTriggers[MAP_CELL_TOTAL];
TriggerList HouseTriggers[HOUSE_COUNT];
HouseHeap Houses;
MapClass Map;

ObjectCollection<UnitClass, 64> Units;
ObjectCollection<InfantryClass, 64> Infantry;
ObjectCollection<BuildingClass, 64> Buildings;
ObjectCollection<TerrainClass, 64> Terrains;

int AnimClass::Created = 0;

bool HouseClass::Flag_To_Win(void)
{
	IsToWin = 1;
	return(true);
}

bool HouseClass::Flag_To_Lose(void)
{
	IsToLose = 1;
	return(true);
}

void HouseClass::Begin_Production(void)
{
}

HouseClass * HouseClass::As_Pointer(HousesType house)
{
	return(Houses.Ptr(house));
}

TeamClass * TeamTypeClass::Create_One_Of(void) const
{
	return(0);
}

void TeamTypeClass::Destroy_All_Of(void) const
{
}

TeamTypeClass * TeamTypeClass::As_Pointer(char const *name)
{
	(void)name;
	return(0);
}

void TeamClass::Remove(UnitClass *unit)
{
	(void)unit;
	Removed++;
}

void TeamClass::Remove(InfantryClass *infantry)
{
	(void)infantry;
	Removed++;
}

COORDINATE Cell_Coord(CELL cell)
{
	return((COORDINATE)(uint16_t)cell);
}

bool Do_Reinforcements(TeamTypeClass *team)
{
	(void)team;
	return(true);
}

int WWGetPrivateProfileString(char const *section, char const *entry,
                              char const *def, char *buffer, int size,
                              char *file)
{
	(void)section; (void)entry; (void)file;
	if (size <= 0) return(0);
	if (def) {
		strncpy(buffer, def, (size_t)size);
		buffer[size - 1] = '\0';
		return((int)strlen(buffer));
	}
	buffer[0] = '\0';
	return(0);
}

bool WWWritePrivateProfileString(char const *section, char const *entry,
                                 char const *value, char *file)
{
	(void)section; (void)entry; (void)value; (void)file;
	return(true);
}

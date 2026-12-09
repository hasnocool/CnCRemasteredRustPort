// The state and collaborators `REDALERT/BDATA.CPP` reaches.
//
// The building types themselves are the unit's statics; this file carries the
// deterministic archive token, the fixed frame count, the INI database, the
// theatre defaults, the two `Cost` values `Raw_Cost` subtracts, the placement
// map, the concrete-object recorders and the building heap.
#include "bdatastub.h"

#include <ctype.h>

CNC_BDataRecord CNC_BData_Record = {
	0, 0, 0, 0, 0, 0, 0, 0
};

void const * MFCD::Retrieve(char const * filename)
{
	CNC_BData_Record.RetrieveCalls++;
	unsigned int hash = 2166136261U;
	while (filename && *filename) {
		hash ^= (unsigned char)*filename++;
		hash *= 16777619U;
	}
	return (void const *)(size_t)(hash | 1U);
}

int Get_Build_Frame_Count(void const * shape)
{
	(void)shape;
	return(5);
}

int stricmp(char const * a, char const * b)
{
	while (*a && *b) {
		int ca = tolower((unsigned char)*a);
		int cb = tolower((unsigned char)*b);
		if (ca != cb) return(ca - cb);
		a++;
		b++;
	}
	return(tolower((unsigned char)*a) - tolower((unsigned char)*b));
}

TheaterDataType const Theaters[THEATER_COUNT] = {
	{"TEMPERATE", "TEMPERAT", "TEM"},
	{"SNOW", "SNOW", "SNO"},
	{"INTERIOR", "INTERIOR", "INT"},
};

TheaterType LastTheater = THEATER_NONE;
bool IsTheaterShape = false;
bool Debug_Map = false;

RulesClass Rule;

WeaponTypeClass WeaponTypeClass::Stub = {WEAPON_NONE, 0, 0};

WeaponTypeClass * WeaponTypeClass::As_Pointer(WeaponType type)
{
	return(type == WEAPON_NONE) ? NULL : &Stub;
}

short const CNC_SmudgeList[] = {0, REFRESH_EOL};
SmudgeTypeClass SmudgeTypeClass::Stub;

SmudgeTypeClass const & SmudgeTypeClass::As_Reference(SmudgeType type)
{
	(void)type;
	return(Stub);
}

AircraftTypeClass AircraftTypeClass::Stub = {2000};

AircraftTypeClass const & AircraftTypeClass::As_Reference(AircraftType type)
{
	(void)type;
	return(Stub);
}

UnitTypeClass UnitTypeClass::Stub = {1400};

UnitTypeClass const & UnitTypeClass::As_Reference(UnitType type)
{
	(void)type;
	return(Stub);
}

HouseTypeClass CNC_DefaultHouseType = {HOUSE_NEUTRAL};
HouseClass CNC_DefaultHouse = {&CNC_DefaultHouseType};
FootClass CNC_Occupier;
MapClass Map;

TechnoClass * CellClass::Cell_Techno() const
{
	return((TechnoClass *)&CNC_Occupier);
}

void CellClass::Incoming(TechnoClass *, bool) const
{
	CNC_BData_Record.IncomingCalls++;
}

BuildingClass::BuildingClass(StructType type, HousesType house) :
	ObjectClass(),
	Type(type),
	House(house)
{
	CNC_BData_Record.Constructed++;
	CNC_BData_Record.ConstructType = (int)type;
	CNC_BData_Record.ConstructHouse = (int)house;
}

bool BuildingClass::Unlimbo(COORDINATE coord, DirType dir)
{
	CNC_BData_Record.UnlimboCalls++;
	CNC_BData_Record.UnlimboCoord = coord;
	CNC_BData_Record.UnlimboDir = (int)dir;
	return(true);
}

TFixedIHeapClass BuildingTypes;

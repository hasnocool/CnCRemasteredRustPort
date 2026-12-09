// The state behind `bdatastub.h` for the Tiberian Dawn building table.
#include "bdata.h"

/* `CONST.CPP:282-287`, the shipped theater suffixes. */
TheaterDataType const Theaters[THEATER_COUNT] = {
	{"DESERT","DESERT","DES"},
	{"JUNGLE","JUNGLE","JUN"},
	{"TEMPERATE","TEMPERAT","TEM"},
	{"WINTER","WINTER","WIN"}
};

TheaterType LastTheater = THEATER_NONE;

/* The shipped harvester and Orca costs (`UDATA.CPP:681`, `AADATA.CPP:220`). */
static UnitTypeClass const UnitCosts = {1400};
static AircraftTypeClass const AircraftCosts = {1200};

UnitTypeClass const & UnitTypeClass::As_Reference(UnitType)
{
	return UnitCosts;
}

AircraftTypeClass const & AircraftTypeClass::As_Reference(AircraftType)
{
	return AircraftCosts;
}

/* A deterministic one-cell bib (`SMUDGE.CPP` owns the shipped lists). */
static SmudgeTypeClass const BibType;
static short const BibOccupy[] = {0, REFRESH_EOL};

SmudgeTypeClass const & SmudgeTypeClass::As_Reference(SmudgeType)
{
	return BibType;
}

short const * SmudgeTypeClass::Occupy_List(void) const
{
	return BibOccupy;
}

bool HouseClass::Can_Build(StructType, HousesType) const
{
	return true;
}

BuildingClass::BuildingClass(void) :
	IsInLimbo(0), IsLeader(0), Radio(0), ActLike(HOUSE_NONE),
	Mission(MISSION_NONE), House(0), Class(0)
{
}

BuildingClass::BuildingClass(StructType type, HousesType house) :
	IsInLimbo(0), IsLeader(0), Radio(0), ActLike(house),
	Mission(MISSION_NONE), House(0), Class(&BuildingTypeClass::As_Reference(type))
{
	if (BdataCreateCalls < 32) {
		BdataCreateType[BdataCreateCalls] = (int)type;
		BdataCreateHouse[BdataCreateCalls] = (int)house;
	}
	BdataCreateCalls++;
}

bool BuildingClass::Unlimbo(COORDINATE pos, DirType dir)
{
	if (BdataUnlimboCalls < 32) {
		BdataUnlimboType[BdataUnlimboCalls] = (int)ActLike;
		BdataUnlimboCoord[BdataUnlimboCalls] = (unsigned)pos;
		BdataUnlimboDir[BdataUnlimboCalls] = (int)dir;
	}
	BdataUnlimboCalls++;
	return true;
}

BuildingHeap Buildings;

HouseTypeClass BdataHouseType = {HOUSE_GOOD};
HouseClass BdataHouse = {&BdataHouseType};

BuildingClass * BuildingHeap::Add(void)
{
	if (ActiveCount < BUILDINGS_CAPACITY) {
		BuildingClass * building = (BuildingClass *)&Storage[ActiveCount];
		building->Class = &BuildingTypeClass::As_Reference(STRUCT_CONST);
		building->House = &BdataHouse;
		building->ActLike = HOUSE_GOOD;
		building->Mission = MISSION_NONE;
		building->IsInLimbo = 0;
		building->Radio = 0;
		ActiveCount++;
		return(building);
	}
	return(0);
}

SpecialClass Special = {0, 0, 0};

int Scenario = 0;
bool Debug_Map = false;

static CellClass ClearCell;

CellClass & MapClass::operator[](CELL) const
{
	return ClearCell;
}

MapClass Map;

int BdataCreateCalls = 0;
int BdataCreateType[32];
int BdataCreateHouse[32];
int BdataUnlimboCalls = 0;
int BdataUnlimboType[32];
unsigned int BdataUnlimboCoord[32];
int BdataUnlimboDir[32];

/* `stricmp`'s shipped behaviour: ASCII case-insensitive compare. */
int stricmp(char const *a, char const *b)
{
	for (;;) {
		unsigned char ca = (unsigned char)*a++;
		unsigned char cb = (unsigned char)*b++;
		if (ca >= 'A' && ca <= 'Z') ca = (unsigned char)(ca + ('a' - 'A'));
		if (cb >= 'A' && cb <= 'Z') cb = (unsigned char)(cb + ('a' - 'A'));
		if (ca != cb) return (int)ca - (int)cb;
		if (ca == 0) return 0;
	}
}

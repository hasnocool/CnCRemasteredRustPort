// The fixture state the `base` closure keeps out of the translation.
//
// `BASE.CPP` reaches the map (`Map`, `EXTERNS.H:187-191`), the local player
// (`PlayerPtr`, `EXTERNS.H:316`), the building/house type tables
// (`BDATA.CPP`, `HDATA.CPP`), the mono clear (`MONOC.H:228`) and the INI
// database (`CCINI.CPP` / `INI.CPP`). Those are runtime state, not this unit's
// arithmetic, so they live here and the differential harness fills them
// through the C entry points at the bottom.
//
// The two type tables are the fixture: `CNC_BaseCpp_Set_Building_Type`
// registers the shipped short name for a `StructType`, exactly as
// `BDATA.CPP`'s static constructors do at game start. The house table is the
// shipped `HDATA.CPP` name set.
//
// The INI readers keep the shipped semantics:
//   * `Clear` (`INI.CPP:130-159`) clears all, a section, or one entry;
//   * `Get_String` (`INI.CPP:978-1020`) is the entry lookup, the default
//     fallback, the `size-1` forced terminator and the space/tab trim;
//   * `Get_Int` (`INI.CPP:808-829`) is the `$`/`h`/decimal switch;
//   * `Put_Int` (`INI.CPP:765-784`) is the three formats;
//   * `Put_String` (`INI.CPP:915-952`) replaces an existing entry and drops
//     empty strings;
//   * `Get_HousesType`/`Put_HousesType` (`CCINI.CPP:906-937`) are the
//     `HouseTypeClass` name round trip.
#include "base.h"

MapClass Map;
HouseClass *PlayerPtr = NULL;

static CellClass MapCells[16384];

namespace {

const int INI_SLOTS = 64;

struct INIEntry {
	char Section[32];
	char Entry[32];
	char Value[128];
};

INIEntry IniEntries[INI_SLOTS];
int IniCount = 0;
int MonoCount = 0;

HouseTypeClass Houses[HOUSE_COUNT];
BuildingTypeClass Types[STRUCT_COUNT];

char const * const HouseNames[HOUSE_COUNT] = {
	"Spain", "Greece", "USSR", "England", "Ukraine", "Germany", "France",
	"Turkey", "GoodGuy", "BadGuy", "Neutral", "Special", "Multi1",
	"Multi2", "Multi3", "Multi4", "Multi5", "Multi6", "Multi7", "Multi8"
};

int stricmp(char const *a, char const *b)
{
	unsigned char const * left = (unsigned char const *)a;
	unsigned char const * right = (unsigned char const *)b;

	while (*left != 0 && *right != 0) {
		int l = *left;
		int r = *right;
		if (l >= 'A' && l <= 'Z') l += 'a' - 'A';
		if (r >= 'A' && r <= 'Z') r += 'a' - 'A';
		if (l != r) return (l - r);
		left++;
		right++;
	}
	return ((int)*left - (int)*right);
}

void trim(char * buffer)
{
	if (buffer == NULL) return;
	char * source = buffer;
	while (*source == ' ' || *source == '\t') source++;
	if (source != buffer) {
		memmove(buffer, source, strlen(source) + 1);
	}
	int index = (int)strlen(buffer) - 1;
	while (index >= 0 && (buffer[index] == ' ' || buffer[index] == '\t')) {
		buffer[index--] = '\0';
	}
}

INIEntry const * Find(char const * section, char const * entry)
{
	if (section == NULL || entry == NULL) return(NULL);
	for (int i = 0; i < IniCount; i++) {
		if (strcmp(IniEntries[i].Section, section) == 0 &&
		    strcmp(IniEntries[i].Entry, entry) == 0) {
			return(&IniEntries[i]);
		}
	}
	return(NULL);
}

void Remove(int index)
{
	IniEntries[index] = IniEntries[--IniCount];
}

void InitTables(void)
{
	for (int i = 0; i < HOUSE_COUNT; i++) {
		Houses[i].House = (HousesType)i;
		strncpy(Houses[i].IniName, HouseNames[i], sizeof(Houses[i].IniName));
		Houses[i].IniName[sizeof(Houses[i].IniName)-1] = '\0';
	}
	for (int i = 0; i < STRUCT_COUNT; i++) {
		Types[i].Type = (StructType)i;
		Types[i].IniName[0] = '\0';
	}
}

struct TablesInit {
	TablesInit(void) { InitTables(); }
} TablesInitInstance;

HouseClass PlayerHouse;
HouseTypeClass PlayerType;

BuildingClass FixtureBuildings[64];
BuildingTypeClass FixtureTypes[64];
int FixtureCount = 0;

BuildingClass * MakeBuilding(RTTIType rtti, StructType type, COORDINATE coord)
{
	if (FixtureCount >= 64) return(NULL);
	BuildingClass * building = &FixtureBuildings[FixtureCount];
	BuildingTypeClass * btype = &FixtureTypes[FixtureCount];
	FixtureCount++;
	btype->Type = type;
	btype->IniName[0] = '\0';
	if (type >= 0 && type < STRUCT_COUNT) {
		*btype = Types[type];
	}
	building->RTTI = rtti;
	building->Coord = coord;
	building->Class = btype;
	return(building);
}

} // namespace

HouseTypeClass & HouseTypeClass::As_Reference(HousesType house)
{
	if (house < 0 || house >= HOUSE_COUNT) {
		return(Houses[HOUSE_SPAIN]);
	}
	return(Houses[house]);
}

HousesType HouseTypeClass::From_Name(char const * name)
{
	if (name != NULL) {
		for (HousesType house = HOUSE_FIRST; house < HOUSE_COUNT; house++) {
			if (stricmp(As_Reference(house).IniName, name) == 0) {
				return(house);
			}
		}
	}
	return(HOUSE_NONE);
}

BuildingTypeClass & BuildingTypeClass::As_Reference(StructType type)
{
	if (type < 0 || type >= STRUCT_COUNT) {
		return(Types[0]);
	}
	return(Types[type]);
}

StructType BuildingTypeClass::From_Name(char const * name)
{
	if (name != NULL) {
		for (StructType type = STRUCT_FIRST; type < STRUCT_COUNT; type++) {
			if (stricmp(Types[type].IniName, name) == 0) {
				return(type);
			}
		}
	}
	return(STRUCT_NONE);
}

void Mono_Clear_Screen(void)
{
	MonoCount++;
}

void CCINIClass::Clear(char const * section, char const * entry)
{
	if (section == NULL) {
		IniCount = 0;
		return;
	}
	for (int i = 0; i < IniCount; i++) {
		if (strcmp(IniEntries[i].Section, section) != 0) continue;
		if (entry != NULL && strcmp(IniEntries[i].Entry, entry) != 0) continue;
		Remove(i);
		return;
	}
}

int CCINIClass::Get_String(char const * section, char const * entry,
                           char const * defvalue, char * buffer, int size) const
{
	if (section == NULL || entry == NULL) {
		if (buffer != NULL && size > 0) buffer[0] = '\0';
		return(0);
	}

	INIEntry const * found = Find(section, entry);
	if (found != NULL) defvalue = found->Value;

	if (buffer == NULL || size == 0) {
		return(0);
	} else if (defvalue == NULL) {
		buffer[0] = '\0';
		return(0);
	} else if (buffer == defvalue) {
		return((int)strlen(buffer));
	} else {
		strncpy(buffer, defvalue, size);
		buffer[size-1] = '\0';
		trim(buffer);
		return((int)strlen(buffer));
	}
}

int CCINIClass::Get_Int(char const * section, char const * entry, int defvalue) const
{
	if (section == NULL || entry == NULL) return(defvalue);

	INIEntry const * found = Find(section, entry);
	if (found != NULL) {
		char const * value = found->Value;
		if (value[0] == '$') {
			defvalue = (int)strtol(value + 1, NULL, 16);
		} else {
			int len = (int)strlen(value);
			if (len > 0 && (value[len-1] == 'h' || value[len-1] == 'H')) {
				char buffer[128];
				strncpy(buffer, value, sizeof(buffer));
				buffer[sizeof(buffer)-1] = '\0';
				buffer[len-1] = '\0';
				defvalue = (int)strtol(buffer, NULL, 16);
			} else {
				defvalue = atoi(value);
			}
		}
	}
	return(defvalue);
}

bool CCINIClass::Put_String(char const * section, char const * entry,
                            char const * string)
{
	if (section == NULL || entry == NULL) return(false);

	for (int i = 0; i < IniCount; i++) {
		if (strcmp(IniEntries[i].Section, section) == 0 &&
		    strcmp(IniEntries[i].Entry, entry) == 0) {
			Remove(i);
			break;
		}
	}

	if (string == NULL || strlen(string) == 0) return(true);
	if (IniCount >= INI_SLOTS) return(false);

	INIEntry & target = IniEntries[IniCount++];
	strncpy(target.Section, section, sizeof(target.Section));
	target.Section[sizeof(target.Section)-1] = '\0';
	strncpy(target.Entry, entry, sizeof(target.Entry));
	target.Entry[sizeof(target.Entry)-1] = '\0';
	strncpy(target.Value, string, sizeof(target.Value));
	target.Value[sizeof(target.Value)-1] = '\0';
	return(true);
}

bool CCINIClass::Put_Int(char const * section, char const * entry, int number,
                         int format)
{
	char buffer[128];

	switch (format) {
		default:
		case 0:
			sprintf(buffer, "%d", number);
			break;

		case 1:
			sprintf(buffer, "%Xh", number);
			break;

		case 2:
			sprintf(buffer, "$%X", number);
			break;
	}
	return(Put_String(section, entry, buffer));
}

HousesType CCINIClass::Get_HousesType(char const * section, char const * entry,
                                      HousesType defvalue) const
{
	char buffer[128];

	if (Get_String(section, entry, "", buffer, sizeof(buffer))) {
		return(HouseTypeClass::From_Name(buffer));
	}
	return(defvalue);
}

bool CCINIClass::Put_HousesType(char const * section, char const * entry,
                                HousesType value)
{
	return(Put_String(section, entry, HouseTypeClass::As_Reference(value).Name()));
}

extern "C" void CNC_BaseCpp_Reset(void)
{
	IniCount = 0;
	MonoCount = 0;
	FixtureCount = 0;
	Map.Array = MapCells;
	memset(MapCells, 0, sizeof(MapCells));
	PlayerType.House = HOUSE_NONE;
	strncpy(PlayerType.IniName, "Spain", sizeof(PlayerType.IniName));
	PlayerHouse.Class = &PlayerType;
	PlayerPtr = &PlayerHouse;
	InitTables();
}

extern "C" void CNC_BaseCpp_Ini_Set(char const * section, char const * entry,
                                    char const * value)
{
	CCINIClass ini;
	ini.Put_String(section, entry, value);
}

extern "C" int CNC_BaseCpp_Ini_Get_Int(char const * section, char const * entry,
                                       int defvalue)
{
	CCINIClass ini;
	return(ini.Get_Int(section, entry, defvalue));
}

extern "C" int CNC_BaseCpp_Ini_Get_String(char const * section,
                                          char const * entry, char * buffer,
                                          int size)
{
	CCINIClass ini;
	return(ini.Get_String(section, entry, "", buffer, size));
}

extern "C" int CNC_BaseCpp_Ini_Get_Houses(char const * section,
                                          char const * entry, int defvalue)
{
	CCINIClass ini;
	return((int)ini.Get_HousesType(section, entry, (HousesType)defvalue));
}

extern "C" void CNC_BaseCpp_Set_Player_House(int house)
{
	PlayerType.House = (HousesType)house;
}

extern "C" int CNC_BaseCpp_Get_Player_House(void)
{
	return((int)PlayerType.House);
}

extern "C" void CNC_BaseCpp_Set_Building_Type(int type, char const * name)
{
	if (type < 0 || type >= STRUCT_COUNT) return;
	Types[type].Type = (StructType)type;
	if (name == NULL) name = "";
	strncpy(Types[type].IniName, name, sizeof(Types[type].IniName));
	Types[type].IniName[sizeof(Types[type].IniName)-1] = '\0';
}

extern "C" int CNC_BaseCpp_Building_From_Name(char const * name)
{
	return((int)BuildingTypeClass::From_Name(name));
}

extern "C" int CNC_BaseCpp_Mono_Count(void)
{
	return(MonoCount);
}

extern "C" void CNC_BaseCpp_Set_Occupier(int cell, int rtti, int type,
                                         unsigned coord)
{
	if (cell < 0 || cell >= 16384) return;
	Map.Array[cell].OccupierPtr =
		(ObjectClass *)MakeBuilding((RTTIType)rtti, (StructType)type, (COORDINATE)coord);
}

extern "C" void CNC_BaseCpp_Set_Overlapper(int cell, int slot, int rtti,
                                           int type, unsigned coord)
{
	if (cell < 0 || cell >= 16384 || slot < 0 || slot >= 6) return;
	Map.Array[cell].Overlapper[slot] =
		(ObjectClass *)MakeBuilding((RTTIType)rtti, (StructType)type, (COORDINATE)coord);
}

extern "C" void CNC_BaseCpp_Clear_Map(void)
{
	memset(MapCells, 0, sizeof(MapCells));
	FixtureCount = 0;
}

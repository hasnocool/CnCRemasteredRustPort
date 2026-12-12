#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Closure TIBERIANDAWN/TEAMTYPE.CPP needs. Measured (shipped): 364 own live
// lines; classes AbstractTypeClass, AircraftTypeClass, HouseClass,
// HouseTypeClass, InfantryTypeClass, TeamClass, TeamTypeClass, TechnoTypeClass,
// TriggerClass, UnitTypeClass.
#ifndef TEAMTYPESTUB_H
#define TEAMTYPESTUB_H
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#define TEAMTYPE_MAX 60
inline int stricmp(char const * a, char const * b) {
	if (!a || !b) return (a == b) ? 0 : (a ? 1 : -1);
	while (*a && *b) {
		int ca = tolower((unsigned char)*a);
		int cb = tolower((unsigned char)*b);
		if (ca != cb) return(ca - cb);
		a++; b++;
	}
	return(tolower((unsigned char)*a) - tolower((unsigned char)*b));
}
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0, RTTI_INFANTRY, RTTI_INFANTRYTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_BUILDING, RTTI_BUILDINGTYPE,
	RTTI_TERRAIN, RTTI_ABSTRACTTYPE, RTTI_ANIM, RTTI_ANIMTYPE, RTTI_BULLET,
	RTTI_BULLETTYPE, RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE,
	RTTI_TEAM, RTTI_TEMPLATE, RTTI_TEMPLATETYPE, RTTI_TERRAINTYPE, RTTI_OBJECT,
	RTTI_SPECIAL
} RTTIType;
typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5, HOUSE_MULTI6,
	HOUSE_COUNT, HOUSE_FIRST=HOUSE_GOOD
} HousesType;
typedef enum InfantryType : char {
	INFANTRY_NONE=-1, INFANTRY_E1, INFANTRY_E2, INFANTRY_E3, INFANTRY_E4, INFANTRY_E5,
	INFANTRY_E7, INFANTRY_RAMBO, INFANTRY_C1, INFANTRY_C2, INFANTRY_C3, INFANTRY_C4,
	INFANTRY_C5, INFANTRY_C6, INFANTRY_C7, INFANTRY_C8, INFANTRY_C9, INFANTRY_C10,
	INFANTRY_MOEBIUS, INFANTRY_DELPHI, INFANTRY_CHAN,
	INFANTRY_COUNT, INFANTRY_FIRST=0
} InfantryType;
typedef enum UnitType : char {
	UNIT_NONE=-1, UNIT_HTANK, UNIT_MTANK, UNIT_LTANK, UNIT_STANK, UNIT_FTANK,
	UNIT_VICE, UNIT_APC, UNIT_MLRS, UNIT_JEEP, UNIT_BUGGY, UNIT_HARVESTER,
	UNIT_ARTY, UNIT_MSAM, UNIT_HOVER, UNIT_MHQ, UNIT_GUNBOAT, UNIT_MCV,
	UNIT_BIKE, UNIT_TRIC, UNIT_TREX, UNIT_RAPT, UNIT_STEG,
	UNIT_COUNT, UNIT_FIRST=0
} UnitType;
typedef enum AircraftType : char {
	AIRCRAFT_TRANSPORT, AIRCRAFT_A10, AIRCRAFT_HELICOPTER, AIRCRAFT_CARGO, AIRCRAFT_ORCA,
	AIRCRAFT_COUNT, AIRCRAFT_NONE=-1, AIRCRAFT_FIRST=0
} AircraftType;
typedef uint16_t TARGET;
typedef enum KindType : unsigned char {
	KIND_NONE, KIND_CELL, KIND_UNIT, KIND_INFANTRY, KIND_BUILDING, KIND_TERRAIN,
	KIND_AIRCRAFT, KIND_TEMPLATE, KIND_BULLET, KIND_ANIMATION, KIND_TRIGGER,
	KIND_TEAM, KIND_TEAMTYPE
} KindType;
inline TARGET Build_Target(KindType kind, int value) { return (TARGET)((((unsigned)kind) << 12) | (unsigned)value); }
class TechnoTypeClass {
	public:
		char IniName[9];
		RTTIType IRTTI;
		int IType;
		TechnoTypeClass(void) : IRTTI(RTTI_NONE), IType(0) { IniName[0] = '\0'; }
		RTTIType What_Am_I(void) const { return IRTTI; }
};
class InfantryTypeClass : public TechnoTypeClass {
	public:
		InfantryType Type;
		InfantryTypeClass(void) : Type(INFANTRY_NONE) {}
		static InfantryType From_Name(char const *name);
		static InfantryTypeClass const & As_Reference(InfantryType t);
};
class UnitTypeClass : public TechnoTypeClass {
	public:
		UnitType Type;
		UnitTypeClass(void) : Type(UNIT_NONE) {}
		static UnitType From_Name(char const *name);
		static UnitTypeClass const & As_Reference(UnitType t);
};
class AircraftTypeClass : public TechnoTypeClass {
	public:
		AircraftType Type;
		AircraftTypeClass(void) : Type(AIRCRAFT_NONE) {}
		static AircraftType From_Name(char const *name);
		static AircraftTypeClass const & As_Reference(AircraftType t);
};
class HouseTypeClass {
	public:
		HousesType House;
		char const *IniName;
		int FullName;
		char Suffix[4];
		HouseTypeClass(void) : House(HOUSE_NONE), IniName(""), FullName(0) { Suffix[0]='\0'; }
		HouseTypeClass(HousesType h, char const *ini) : House(h), IniName(ini), FullName(0) { Suffix[0]='\0'; }
		static HousesType From_Name(char const *name);
		static HouseTypeClass const & As_Reference(HousesType h);
};
class HouseClass {
	public:
		HouseTypeClass const *Class;
		HouseClass(void) : Class(0) {}
		static HouseClass * As_Pointer(HousesType h);
};
class FileClass;
class TeamTypeClass;
class TeamClass {
	public:
		TeamTypeClass const *Class;
		HouseClass *House;
		TeamClass(void) : Class(0), House(0) {}
		TeamClass(TeamTypeClass const *cls, HouseClass *house);
		static unsigned char Number[TEAMTYPE_MAX];
};
class TriggerClass {
	public:
		TeamTypeClass *Team;
		TriggerClass(void) : Team(0) {}
};
/* INI profile store (FUNCTION.H:607-608 signatures). */
bool WWWritePrivateProfileString(char const *section, char const *entry, char const *string, char *profile);
char * WWGetPrivateProfileString(char const *section, char const *entry, char const *def, char *retbuffer, int retlen, char *profile);
extern cnc_long ShapeBufferSize;
extern int ScenarioInit;
void CNC_INI_Set(const char *section, const char *entry, const char *value);
void CNC_INI_ClearAll(void);
int CNC_INI_Count(void);
const char *CNC_INI_Section(int i);
const char *CNC_INI_Entry(int i);
const char *CNC_INI_Value(int i);
void CNC_Team_Record(int kind, void *a, void *b);
int CNC_Team_Record_Count(void);
void *CNC_Team_Record_A(int i);
void *CNC_Team_Record_B(int i);
inline InfantryType operator++(InfantryType &e, int) { return e = (InfantryType)((int)e + 1); }
inline UnitType operator++(UnitType &e, int) { return e = (UnitType)((int)e + 1); }
inline AircraftType operator++(AircraftType &e, int) { return e = (AircraftType)((int)e + 1); }
inline HousesType operator++(HousesType &e, int) { return e = (HousesType)((int)e + 1); }
#endif

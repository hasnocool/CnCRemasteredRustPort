#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Closure REDALERT/TEAMTYPE.CPP needs. Measured (shipped): 327 own live
// lines; classes AbstractTypeClass, AircraftTypeClass, HouseClass,
// InfantryTypeClass, TeamClass, TeamTypeClass, TechnoTypeClass,
// UnitTypeClass, VesselTypeClass.
#ifndef TEAMTYPESTUB_H
#define TEAMTYPESTUB_H
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#include <assert.h>
inline int min(int a, int b) { return a < b ? a : b; }
#define TEAMTYPE_MAX 60
#ifndef ARRAY_SIZE
#define ARRAY_SIZE(a) (sizeof(a)/sizeof(a[0]))
#endif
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
	RTTI_NONE=0, RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_ANIM, RTTI_ANIMTYPE,
	RTTI_BUILDING, RTTI_BUILDINGTYPE, RTTI_BULLET, RTTI_BULLETTYPE, RTTI_CELL,
	RTTI_FACTORY, RTTI_HOUSE, RTTI_HOUSETYPE, RTTI_INFANTRY, RTTI_INFANTRYTYPE,
	RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE, RTTI_SPECIAL,
	RTTI_TEAM, RTTI_TEAMTYPE, RTTI_TEMPLATE, RTTI_TEMPLATETYPE, RTTI_TERRAIN,
	RTTI_TERRAINTYPE, RTTI_TRIGGER, RTTI_TRIGGERTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_VESSEL, RTTI_VESSELTYPE, RTTI_COUNT
} RTTIType;
typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_SPAIN, HOUSE_GREECE, HOUSE_USSR, HOUSE_ENGLAND,
	HOUSE_UKRAINE, HOUSE_GERMANY, HOUSE_FRANCE, HOUSE_TURKEY, HOUSE_GOOD,
	HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP, HOUSE_MULTI1, HOUSE_MULTI2,
	HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5, HOUSE_MULTI6, HOUSE_MULTI7,
	HOUSE_MULTI8, HOUSE_COUNT, HOUSE_FIRST=0
} HousesType;
typedef enum InfantryType : char {
	INFANTRY_NONE=-1, INFANTRY_E1, INFANTRY_E2, INFANTRY_E3, INFANTRY_E4,
	INFANTRY_RENOVATOR, INFANTRY_TANYA, INFANTRY_SPY, INFANTRY_THIEF,
	INFANTRY_MEDIC, INFANTRY_GENERAL, INFANTRY_DOG, INFANTRY_C1, INFANTRY_C2,
	INFANTRY_C3, INFANTRY_C4, INFANTRY_C5, INFANTRY_C6, INFANTRY_C7,
	INFANTRY_C8, INFANTRY_C9, INFANTRY_C10, INFANTRY_EINSTEIN,
	INFANTRY_DELPHI, INFANTRY_CHAN, INFANTRY_COUNT, INFANTRY_FIRST=0
} InfantryType;
typedef enum UnitType : char {
	UNIT_NONE=-1, UNIT_HTANK, UNIT_MTANK, UNIT_MTANK2, UNIT_LTANK, UNIT_APC,
	UNIT_MINELAYER, UNIT_JEEP, UNIT_HARVESTER, UNIT_ARTY, UNIT_MRJ, UNIT_MGG,
	UNIT_MCV, UNIT_V2_LAUNCHER, UNIT_TRUCK, UNIT_COUNT, UNIT_FIRST=0
} UnitType;
typedef enum VesselType : char {
	VESSEL_NONE=-1, VESSEL_SS, VESSEL_DD, VESSEL_CA, VESSEL_TRANSPORT,
	VESSEL_PT, VESSEL_COUNT, VESSEL_FIRST=0
} VesselType;
typedef enum AircraftType : char {
	AIRCRAFT_TRANSPORT, AIRCRAFT_BADGER, AIRCRAFT_U2, AIRCRAFT_MIG,
	AIRCRAFT_YAK, AIRCRAFT_LONGBOW, AIRCRAFT_HIND, AIRCRAFT_COUNT,
	AIRCRAFT_NONE=-1, AIRCRAFT_FIRST=0
} AircraftType;
typedef enum NeedType : unsigned char {
	NEED_NONE, NEED_THEME, NEED_MOVIE, NEED_SOUND, NEED_SPEECH, NEED_INFANTRY,
	NEED_UNIT, NEED_AIRCRAFT, NEED_STRUCTURE, NEED_WAYPOINT, NEED_NUMBER,
	NEED_TRIGGER, NEED_TEAM, NEED_HOUSE, NEED_TIME, NEED_QUARRY,
	NEED_FORMATION, NEED_BOOL, NEED_SPECIAL, NEED_MISSION, NEED_HEX_NUMBER
} NeedType;
typedef enum FormationType : unsigned char {
	FORMATION_NONE, FORMATION_TIGHT, FORMATION_LOOSE, FORMATION_WEDGE_N,
	FORMATION_WEDGE_E, FORMATION_WEDGE_S, FORMATION_WEDGE_W,
	FORMATION_LINE_NS, FORMATION_LINE_EW, FORMATION_COUNT, FORMATION_FIRST=0
} FormationType;
typedef enum QuarryType : unsigned char {
	QUARRY_NONE, QUARRY_ANYTHING, QUARRY_BUILDINGS, QUARRY_HARVESTERS,
	QUARRY_INFANTRY, QUARRY_VEHICLES, QUARRY_VESSELS, QUARRY_FACTORIES,
	QUARRY_DEFENSE, QUARRY_THREAT, QUARRY_POWER, QUARRY_FAKES,
	QUARRY_COUNT, QUARRY_FIRST=0
} QuarryType;
typedef enum MissionType : char {
	MISSION_NONE=-1, MISSION_SLEEP, MISSION_ATTACK, MISSION_MOVE, MISSION_QMOVE,
	MISSION_RETREAT, MISSION_GUARD, MISSION_STICKY, MISSION_ENTER,
	MISSION_CAPTURE, MISSION_HARVEST, MISSION_GUARD_AREA, MISSION_RETURN,
	MISSION_STOP, MISSION_AMBUSH, MISSION_HUNT, MISSION_UNLOAD,
	MISSION_SABOTAGE, MISSION_CONSTRUCTION, MISSION_DECONSTRUCTION,
	MISSION_REPAIR, MISSION_RESCUE, MISSION_MISSILE, MISSION_HARMLESS,
	MISSION_COUNT, MISSION_FIRST=0
} MissionType;
typedef int WAYPOINT;
typedef cnc_long TARGET;
#define TXT_NONE 0
inline TARGET Build_Target(RTTIType kind, int value) { return (TARGET)(((unsigned)kind << 24) | (unsigned)value); }
inline RTTIType Target_Kind(TARGET a) { return (RTTIType)((a >> 24) & 0xFF); }
inline unsigned Target_Value(TARGET a) { return ((unsigned)a & 0xFFFFFF); }
extern int NewINIFormat;
extern int ScenarioInit;
int Random_Pick(int low, int high);
void CNC_RandomPick_Set(int v);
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
class VesselTypeClass : public TechnoTypeClass {
	public:
		VesselType Type;
		VesselTypeClass(void) : Type(VESSEL_NONE) {}
		static VesselType From_Name(char const *name);
		static VesselTypeClass const & As_Reference(VesselType t);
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
class TriggerTypeClass {
	public:
		int IType;
		TriggerTypeClass(void) : IType(0) {}
};
inline bool Is_Target_TriggerType(TARGET a) { return (Target_Kind(a) == RTTI_TRIGGERTYPE); }
TriggerTypeClass * As_TriggerType(TARGET a);
int CNC_TriggerType_ID(TriggerTypeClass const *p);
/* CCPtr<TriggerTypeClass> narrowed to ID form (CCPTR.H shipped semantics). */
class TriggerCCPtr {
	public:
		int ID;
		TriggerCCPtr(void) : ID(-1) {}
		TriggerCCPtr(TriggerTypeClass * ptr) : ID(ptr ? CNC_TriggerType_ID(ptr) : -1) {}
		bool Is_Valid(void) const { return ID != -1; }
		cnc_long Raw(void) const { return ID; }
		void Set_Raw(cnc_long value) { ID = (int)value; }
		TriggerCCPtr & operator = (TriggerTypeClass * ptr) { ID = ptr ? CNC_TriggerType_ID(ptr) : -1; return (*this); }
		bool operator == (TriggerTypeClass const * ptr) const { return ID == (ptr ? CNC_TriggerType_ID(ptr) : -1); }
		bool operator != (TriggerTypeClass const * ptr) const { return !(*this == ptr); }
};
class FileClass;
class TeamTypeClass;
class TeamClass {
	public:
		TeamTypeClass const *Class;
		HouseClass *House;
		TeamClass(void) : Class(0), House(0) {}
		TeamClass(TeamTypeClass const *cls, HouseClass *house);
		~TeamClass(void);
};
/* CCINIClass narrowed to the surface TEAMTYPE.CPP reaches. */
class CCINIClass {
	public:
		CCINIClass(void) {}
		int Entry_Count(char const *section);
		char const * Get_Entry(char const *section, int index);
		bool Get_String(char const *section, char const *entry, char const *def, char *buf, int len);
		void Clear(char const *section);
		bool Put_String(char const *section, char const *entry, char const *value);
};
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
inline VesselType operator++(VesselType &e, int) { return e = (VesselType)((int)e + 1); }
inline AircraftType operator++(AircraftType &e, int) { return e = (AircraftType)((int)e + 1); }
inline HousesType operator++(HousesType &e, int) { return e = (HousesType)((int)e + 1); }
#endif

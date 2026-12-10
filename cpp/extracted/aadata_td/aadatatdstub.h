// The closure TIBERIANDAWN/AADATA.CPP needs from the object model.
//
// AADATA.CPP includes function.h, the umbrella. Measured (shipped defines):
// 419 own live lines; classes AircraftClass, AircraftTypeClass, BuildingClass,
// HouseClass, MixFileClass, ObjectClass, TechnoTypeClass. The chain is
// de-virtualised here and in aadata_td.h with the shipped TD widths and the
// shipped constructor bodies (ABSTRACT.CPP:96, OBJECT.CPP:113, TECHNO.CPP:149).
#ifndef AADATATDSTUB_H
#define AADATATDSTUB_H
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define _MAX_PATH 260
#define MAP_CELL_W 128
#define REFRESH_EOL 32767
class NoInitClass {};
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0, RTTI_INFANTRY, RTTI_INFANTRYTYPE, RTTI_UNIT, RTTI_UNITTYPE,
	RTTI_AIRCRAFT, RTTI_AIRCRAFTTYPE, RTTI_BUILDING, RTTI_BUILDINGTYPE,
	RTTI_TERRAIN, RTTI_ABSTRACTTYPE, RTTI_ANIM, RTTI_ANIMTYPE, RTTI_BULLET,
	RTTI_BULLETTYPE, RTTI_OVERLAY, RTTI_OVERLAYTYPE, RTTI_SMUDGE, RTTI_SMUDGETYPE,
	RTTI_TEAM, RTTI_TEMPLATE, RTTI_TEMPLATETYPE, RTTI_TERRAINTYPE, RTTI_OBJECT,
	RTTI_SPECIAL
} RTTIType;
typedef enum ArmorType : unsigned char {
	ARMOR_NONE, ARMOR_WOOD, ARMOR_ALUMINUM, ARMOR_STEEL, ARMOR_CONCRETE, ARMOR_COUNT
} ArmorType;
typedef enum AircraftType : char {
	AIRCRAFT_TRANSPORT, AIRCRAFT_A10, AIRCRAFT_HELICOPTER, AIRCRAFT_CARGO, AIRCRAFT_ORCA,
	AIRCRAFT_COUNT, AIRCRAFT_NONE=-1, AIRCRAFT_FIRST=0
} AircraftType;
typedef enum MissionType : char {
	MISSION_NONE=-1, MISSION_SLEEP, MISSION_ATTACK, MISSION_MOVE, MISSION_RETREAT,
	MISSION_GUARD, MISSION_STICKY, MISSION_ENTER, MISSION_CAPTURE, MISSION_HARVEST,
	MISSION_GUARD_AREA, MISSION_RETURN, MISSION_STOP, MISSION_AMBUSH, MISSION_HUNT,
	MISSION_TIMED_HUNT, MISSION_UNLOAD, MISSION_SABOTAGE, MISSION_CONSTRUCTION,
	MISSION_DECONSTRUCTION, MISSION_REPAIR, MISSION_RESCUE, MISSION_MISSILE,
	MISSION_COUNT, MISSION_FIRST=0
} MissionType;
typedef enum WeaponType : char {
	WEAPON_NONE=-1, WEAPON_RIFLE, WEAPON_CHAIN_GUN, WEAPON_PISTOL, WEAPON_M16,
	WEAPON_DRAGON, WEAPON_FLAMETHROWER, WEAPON_FLAME_TONGUE, WEAPON_CHEMSPRAY,
	WEAPON_GRENADE, WEAPON_75MM, WEAPON_105MM, WEAPON_120MM, WEAPON_TURRET_GUN,
	WEAPON_MAMMOTH_TUSK, WEAPON_MLRS, WEAPON_155MM, WEAPON_M60MG, WEAPON_TOMAHAWK,
	WEAPON_TOW_TWO, WEAPON_NAPALM, WEAPON_OBELISK_LASER, WEAPON_NIKE,
	WEAPON_HONEST_JOHN, WEAPON_STEG, WEAPON_TREX, WEAPON_COUNT
} WeaponType;
typedef enum MPHType : unsigned char {
	MPH_IMMOBILE=0, MPH_VERY_SLOW=5, MPH_KINDA_SLOW=6, MPH_SLOW=8, MPH_SLOW_ISH=10,
	MPH_MEDIUM_SLOW=12, MPH_MEDIUM=18, MPH_MEDIUM_FAST=30, MPH_MEDIUM_FASTER=35,
	MPH_FAST=40, MPH_ROCKET=60, MPH_VERY_FAST=100, MPH_LIGHT_SPEED=255
} MPHType;
typedef enum HousesType : char {
	HOUSE_NONE=-1, HOUSE_GOOD, HOUSE_BAD, HOUSE_NEUTRAL, HOUSE_JP,
	HOUSE_MULTI1, HOUSE_MULTI2, HOUSE_MULTI3, HOUSE_MULTI4, HOUSE_MULTI5, HOUSE_MULTI6,
	HOUSE_COUNT, HOUSE_FIRST=HOUSE_GOOD
} HousesType;
#define HOUSEF_GOOD (1<<HOUSE_GOOD)
#define HOUSEF_BAD (1<<HOUSE_BAD)
#define HOUSEF_NEUTRAL (1<<HOUSE_NEUTRAL)
#define HOUSEF_JP (1<<HOUSE_JP)
#define HOUSEF_MULTI1 (1<<HOUSE_MULTI1)
#define HOUSEF_MULTI2 (1<<HOUSE_MULTI2)
#define HOUSEF_MULTI3 (1<<HOUSE_MULTI3)
#define HOUSEF_MULTI4 (1<<HOUSE_MULTI4)
#define HOUSEF_MULTI5 (1<<HOUSE_MULTI5)
#define HOUSEF_MULTI6 (1<<HOUSE_MULTI6)
typedef enum TheaterType : char {
	THEATER_NONE=-1, THEATER_DESERT, THEATER_JUNGLE, THEATER_TEMPERATE, THEATER_WINTER,
	THEATER_COUNT, THEATER_FIRST=0
} TheaterType;
typedef struct { char Name[16]; char Root[10]; char Suffix[4]; } TheaterDataType;
typedef enum StructType : char {
	STRUCT_NONE=-1, STRUCT_WEAP, STRUCT_GTOWER, STRUCT_ATOWER, STRUCT_OBELISK,
	STRUCT_RADAR, STRUCT_TURRET, STRUCT_CONST, STRUCT_REFINERY, STRUCT_STORAGE,
	STRUCT_HELIPAD, STRUCT_SAM, STRUCT_AIRSTRIP, STRUCT_POWER, STRUCT_ADVANCED_POWER,
	STRUCT_HOSPITAL, STRUCT_BARRACKS, STRUCT_TANKER, STRUCT_REPAIR, STRUCT_BIO_LAB,
	STRUCT_HAND, STRUCT_TEMPLE, STRUCT_EYE, STRUCT_MISSION,
	STRUCT_V01, STRUCT_V02, STRUCT_V03, STRUCT_V04, STRUCT_V05, STRUCT_V06, STRUCT_V07,
	STRUCT_V08, STRUCT_V09, STRUCT_V10, STRUCT_V11, STRUCT_V12, STRUCT_V13, STRUCT_V14,
	STRUCT_V15, STRUCT_V16, STRUCT_V17, STRUCT_V18, STRUCT_PUMP, STRUCT_V20, STRUCT_V21,
	STRUCT_V22, STRUCT_V23, STRUCT_V24, STRUCT_V25, STRUCT_V26, STRUCT_V27, STRUCT_V28,
	STRUCT_V29, STRUCT_V30, STRUCT_V31, STRUCT_V32, STRUCT_V33, STRUCT_V34, STRUCT_V35,
	STRUCT_V36, STRUCT_V37, STRUCT_SANDBAG_WALL, STRUCT_CYCLONE_WALL, STRUCT_BRICK_WALL,
	STRUCT_BARBWIRE_WALL, STRUCT_WOOD_WALL,
	STRUCT_COUNT, STRUCT_FIRST=0
} StructType;
#define STRUCTF_NONE 0L
#define STRUCTF_HELIPAD (1L << STRUCT_HELIPAD)
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef int16_t LEPTON;
#define TXT_TRANS 95
#define TXT_A10 96
#define TXT_C17 97
#define TXT_HELI 108
#define TXT_ORCA 109
inline int stricmp(char const * a, char const * b) {
	while (*a && *b) {
		int ca = tolower((unsigned char)*a);
		int cb = tolower((unsigned char)*b);
		if (ca != cb) return(ca - cb);
		a++; b++;
	}
	return(tolower((unsigned char)*a) - tolower((unsigned char)*b));
}
inline void _makepath(char * path, char const *, char const *, char const * name, char const * ext) {
	path[0] = '\0';
	strncat(path, name, _MAX_PATH - 1);
	if (ext && ext[0]) strncat(path, ext, _MAX_PATH - strlen(path) - 1);
}
inline unsigned Fixed_To_Cardinal(unsigned base, unsigned fixed) {
	uint32_t product = (uint32_t)base * (uint32_t)fixed;
	product += 0x80u;
	if (product & 0xFF000000u) return (0xFFFFu);
	return ((unsigned)(product >> 8));
}
void CNC_Record_Aircraft_TD(int type, int house);
int CNC_Resolution_Factor_TD(void);
inline int Get_Resolution_Factor(void) { return CNC_Resolution_Factor_TD(); }
extern TheaterDataType const Theaters[THEATER_COUNT];
extern TheaterType LastTheater;
class MixFileClass {
	public:
		static void const * Retrieve(char const * filename) {
			unsigned int hash = 2166136261U;
			while (*filename) { hash ^= (unsigned char)*filename; hash *= 16777619U; filename++; }
			return (void const *)(size_t)(hash | 1U);
		}
};
class ObjectClass {};
class HouseTypeClass { public: HousesType House; };
class HouseClass {
	public:
		HouseTypeClass * Class;
		bool Can_Build(AircraftType, HousesType) const;
};
class AircraftClass : public ObjectClass {
	public:
		AircraftClass(AircraftType type, HousesType house) { CNC_Record_Aircraft_TD((int)type, (int)house); }
};
class BuildingTypeClass { public: RTTIType ToBuild; };
class BuildingClass {
	public:
		BuildingTypeClass const * Class;
		bool IsInLimbo;
		HouseClass * House;
		MissionType Mission;
		HousesType ActLike;
		unsigned IsLeader:1;
		BuildingClass(void) : Class(0), IsInLimbo(false), House(0), Mission(MISSION_NONE), ActLike(HOUSE_NONE), IsLeader(0) {}
};
class BuildingHeap {
	public:
		BuildingHeap(void) : ActiveCount(0) { for (int i=0;i<64;i++) ActivePointers[i]=0; }
		int Count(void) const { return ActiveCount; }
		BuildingClass * Ptr(int index) const { return ActivePointers[index]; }
		BuildingClass * ActivePointers[64];
		int ActiveCount;
};
extern BuildingHeap Buildings;
class WeaponTypeClass {
	public:
		int Fires;
		unsigned char Attack;
		unsigned char ROF;
		int Range;
		int Sound;
		int Anim;
};
extern WeaponTypeClass const Weapons[WEAPON_COUNT];
inline AircraftType operator++(AircraftType &e, int) { return e = (AircraftType)((int)e + 1); }
#endif

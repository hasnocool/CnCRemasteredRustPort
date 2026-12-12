#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The closure `REDALERT/BDATA.CPP` needs from the object model.
//
// BDATA.CPP includes `function.h`, the umbrella that pulls in the whole object
// model. Measured: 2998 own live lines, class set `['AircraftTypeClass',
// 'BuildingClass', 'BuildingTypeClass', 'CCINIClass', 'FootClass',
// 'HouseClass', 'ObjectClass', 'SmudgeTypeClass', 'TechnoClass',
// 'TechnoTypeClass', 'UnitTypeClass']`.
//
// `BuildingTypeClass` is the module; `AbstractTypeClass`, `ObjectTypeClass`
// and `TechnoTypeClass` are its bases (flattened in `bdata.h`). The remaining
// names are reached collaborators, stubbed deterministically:
//
//   * the enumerations, copied from `DEFINES.H` / `FACE.H` (the `FIXIT_*`
//     optional blocks are not in the shipped build);
//   * the `TXT_*` text ids, copied from `CONQUER.H`;
//   * `MFCD::Retrieve` -- asset I/O, flattened to the FNV-1a name token;
//   * `Get_Build_Frame_Count` -- a fixed five-frame count;
//   * `CCINIClass` -- a deterministic hash-driven database, so `Read_INI`
//     exercises its own assignments without an external file;
//   * `BuildingClass` -- a constructor/unlimbo recorder (its body is
//     `BUILDING.CPP`, not this unit);
//   * `Map`/`CellClass`/`TechnoClass`/`FootClass`/`HouseClass` -- the
//     placement probe `Flush_For_Placement` reads, with a deterministic
//     occupier;
//   * `AircraftTypeClass` / `UnitTypeClass` -- the two `Cost` values
//     `Raw_Cost` subtracts;
//   * `Rule` / `Theaters` / `LastTheater` -- the shipped defaults;
//   * `TFixedIHeapClass<BuildingTypeClass>` -- the bounded heap `Init_Heap`
//     copies the 89 records onto.
#ifndef BDataSTUB_H
#define BDataSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define _MAX_FNAME 256
#define _MAX_EXT 256
#define _MAX_PATH 260

/* `DEFINES.H:514`, `:518`, `DISPLAY.H:42-47`. */
#define MAP_CELL_W 128
#define REFRESH_EOL 32767
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
#define CELL_LEPTON_W 256
#define CELL_LEPTON_H 256
#define CELL_PIXEL_W 24
#define CELL_PIXEL_H 24

/* `DEFINES.H:3113-3115`. */
#define TICKS_PER_SECOND 15
#define TICKS_PER_MINUTE (TICKS_PER_SECOND * 60)

/* `DEFINES.H:529-587`, the shipped 32-bit map types. */
typedef int16_t CELL;
typedef uint16_t LEPTON;
typedef uint32_t COORDINATE;
typedef int32_t TARGET;

typedef union {
	LEPTON Raw;
	struct {
		unsigned char Lepton;
		unsigned char Cell;
	} Sub;
} LEPTON_COMPOSITE;

typedef union {
	COORDINATE Coord;
	struct {
		LEPTON_COMPOSITE X;
		LEPTON_COMPOSITE Y;
	} Sub;
} COORD_COMPOSITE;

typedef union {
	CELL Cell;
	struct {
		unsigned X:7;
		unsigned Y:7;
	} Sub;
} CELL_COMPOSITE;

#define STRUCTF_NONE 0L

class NoInitClass {
};

class Rect;

typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_CELL,
	RTTI_FACTORY,
	RTTI_HOUSE,
	RTTI_HOUSETYPE,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_SPECIAL,
	RTTI_TEAM,
	RTTI_TEAMTYPE,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_TERRAIN,
	RTTI_TERRAINTYPE,
	RTTI_TRIGGER,
	RTTI_TRIGGERTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_VESSEL,
	RTTI_VESSELTYPE,
	RTTI_COUNT
} RTTIType;

typedef enum ArmorType : unsigned char {
	ARMOR_NONE,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,
	ARMOR_COUNT,
	ARMOR_FIRST=0
} ArmorType;

typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_TEMPERATE,
	THEATER_SNOW,
	THEATER_INTERIOR,
	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

typedef enum StructType : char {
	STRUCT_NONE=-1,
	STRUCT_ADVANCED_TECH,
	STRUCT_IRON_CURTAIN,
	STRUCT_WEAP,
	STRUCT_CHRONOSPHERE,
	STRUCT_PILLBOX,
	STRUCT_CAMOPILLBOX,
	STRUCT_RADAR,
	STRUCT_GAP,
	STRUCT_TURRET,
	STRUCT_AAGUN,
	STRUCT_FLAME_TURRET,
	STRUCT_CONST,
	STRUCT_REFINERY,
	STRUCT_STORAGE,
	STRUCT_HELIPAD,
	STRUCT_SAM,
	STRUCT_AIRSTRIP,
	STRUCT_POWER,
	STRUCT_ADVANCED_POWER,
	STRUCT_SOVIET_TECH,
	STRUCT_HOSPITAL,
	STRUCT_BARRACKS,
	STRUCT_TENT,
	STRUCT_KENNEL,
	STRUCT_REPAIR,
	STRUCT_BIO_LAB,
	STRUCT_MISSION,
	STRUCT_SHIP_YARD,
	STRUCT_SUB_PEN,
	STRUCT_MSLO,
	STRUCT_FORWARD_COM,
	STRUCT_TESLA,
	STRUCT_FAKEWEAP,
	STRUCT_FAKECONST,
	STRUCT_FAKE_YARD,
	STRUCT_FAKE_PEN,
	STRUCT_FAKE_RADAR,
	STRUCT_SANDBAG_WALL,
	STRUCT_CYCLONE_WALL,
	STRUCT_BRICK_WALL,
	STRUCT_BARBWIRE_WALL,
	STRUCT_WOOD_WALL,
	STRUCT_FENCE,
	STRUCT_AVMINE,
	STRUCT_APMINE,
	STRUCT_V01,
	STRUCT_V02,
	STRUCT_V03,
	STRUCT_V04,
	STRUCT_V05,
	STRUCT_V06,
	STRUCT_V07,
	STRUCT_V08,
	STRUCT_V09,
	STRUCT_V10,
	STRUCT_V11,
	STRUCT_V12,
	STRUCT_V13,
	STRUCT_V14,
	STRUCT_V15,
	STRUCT_V16,
	STRUCT_V17,
	STRUCT_V18,
	STRUCT_PUMP,
	STRUCT_V20,
	STRUCT_V21,
	STRUCT_V22,
	STRUCT_V23,
	STRUCT_V24,
	STRUCT_V25,
	STRUCT_V26,
	STRUCT_V27,
	STRUCT_V28,
	STRUCT_V29,
	STRUCT_V30,
	STRUCT_V31,
	STRUCT_V32,
	STRUCT_V33,
	STRUCT_V34,
	STRUCT_V35,
	STRUCT_V36,
	STRUCT_V37,
	STRUCT_BARREL,
	STRUCT_BARREL3,
	STRUCT_COUNT,
	STRUCT_FIRST=0
} StructType;

typedef enum BStateType : char {
	BSTATE_NONE=-1,
	BSTATE_CONSTRUCTION,
	BSTATE_IDLE,
	BSTATE_ACTIVE,
	BSTATE_FULL,
	BSTATE_AUX1,
	BSTATE_AUX2,
	BSTATE_COUNT
} BStateType;

typedef enum BSizeType : char {
	BSIZE_NONE=-1,
	BSIZE_11=0,
	BSIZE_21,
	BSIZE_12,
	BSIZE_22,
	BSIZE_23,
	BSIZE_32,
	BSIZE_33,
	BSIZE_42,
	BSIZE_55,
	BSIZE_COUNT
} BSizeType;

typedef enum FacingType : char {
	FACING_NONE=-1,
	FACING_N,
	FACING_NE,
	FACING_E,
	FACING_SE,
	FACING_S,
	FACING_SW,
	FACING_W,
	FACING_NW,
	FACING_COUNT,
	FACING_FIRST=0
} FacingType;

typedef enum RemapType : unsigned char {
	REMAP_NONE,
	REMAP_NORMAL,
	REMAP_ALTERNATE
} RemapType;

typedef enum SpeedType : char {
	SPEED_NONE=-1,
	SPEED_FOOT,
	SPEED_TRACK,
	SPEED_WHEEL,
	SPEED_WINGED,
	SPEED_FLOAT,
	SPEED_COUNT,
	SPEED_FIRST=SPEED_FOOT
} SpeedType;

typedef enum MZoneType : unsigned char {
	MZONE_NORMAL,
	MZONE_CRUSHER,
	MZONE_DESTROYER,
	MZONE_WATER,
	MZONE_COUNT,
	MZONE_FIRST=0
} MZoneType;

typedef enum MPHType : unsigned char {
	MPH_IMMOBILE=0,
	MPH_VERY_SLOW=5,
	MPH_KINDA_SLOW=6,
	MPH_SLOW=8,
	MPH_SLOW_ISH=10,
	MPH_MEDIUM_SLOW=12,
	MPH_MEDIUM=18,
	MPH_MEDIUM_FAST=30,
	MPH_MEDIUM_FASTER=35,
	MPH_FAST=40,
	MPH_ROCKET=60,
	MPH_VERY_FAST=100,
	MPH_LIGHT_SPEED=255
} MPHType;

typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_SPAIN,
	HOUSE_GREECE,
	HOUSE_USSR,
	HOUSE_ENGLAND,
	HOUSE_UKRAINE,
	HOUSE_GERMANY,
	HOUSE_FRANCE,
	HOUSE_TURKEY,
	HOUSE_GOOD,
	HOUSE_BAD,
	HOUSE_NEUTRAL,
	HOUSE_JP,
	HOUSE_MULTI1,
	HOUSE_MULTI2,
	HOUSE_MULTI3,
	HOUSE_MULTI4,
	HOUSE_MULTI5,
	HOUSE_MULTI6,
	HOUSE_MULTI7,
	HOUSE_MULTI8,
	HOUSE_COUNT,
	HOUSE_FIRST=0
} HousesType;

typedef enum WeaponType : char {
	WEAPON_NONE=-1,
	WEAPON_COLT45,
	WEAPON_ACK_ACK,
	WEAPON_VULCAN,
	WEAPON_MAVERICK,
	WEAPON_CAMERA,
	WEAPON_FIREBALL,
	WEAPON_RIFLE,
	WEAPON_CHAIN_GUN,
	WEAPON_PISTOL,
	WEAPON_M16,
	WEAPON_DRAGON,
	WEAPON_HELLFIRE,
	WEAPON_GRENADE,
	WEAPON_75MM,
	WEAPON_90MM,
	WEAPON_105MM,
	WEAPON_120MM,
	WEAPON_TURRET_GUN,
	WEAPON_MAMMOTH_TUSK,
	WEAPON_155MM,
	WEAPON_M60MG,
	WEAPON_NAPALM,
	WEAPON_TESLA_ZAP,
	WEAPON_NIKE,
	WEAPON_8INCH,
	WEAPON_STINGER,
	WEAPON_TORPEDO,
	WEAPON_2INCH,
	WEAPON_DEPTH_CHARGE,
	WEAPON_PARA_BOMB,
	WEAPON_DOGJAW,
	WEAPON_HEAL,
	WEAPON_SCUD,
	WEAPON_FLAMER,
	WEAPON_REDEYE,
	WEAPON_COUNT,
	WEAPON_FIRST=0
} WeaponType;

typedef enum AircraftType : char {
	AIRCRAFT_TRANSPORT,
	AIRCRAFT_BADGER,
	AIRCRAFT_U2,
	AIRCRAFT_MIG,
	AIRCRAFT_YAK,
	AIRCRAFT_LONGBOW,
	AIRCRAFT_HIND,
	AIRCRAFT_COUNT,
	AIRCRAFT_NONE=-1,
	AIRCRAFT_FIRST=0
} AircraftType;

typedef enum UnitType : char {
	UNIT_NONE=-1,
	UNIT_HTANK,
	UNIT_MTANK,
	UNIT_MTANK2,
	UNIT_LTANK,
	UNIT_APC,
	UNIT_MINELAYER,
	UNIT_JEEP,
	UNIT_HARVESTER,
	UNIT_ARTY,
	UNIT_MRJ,
	UNIT_MGG,
	UNIT_MCV,
	UNIT_V2_LAUNCHER,
	UNIT_TRUCK,
	UNIT_COUNT,
	UNIT_FIRST=0
} UnitType;

typedef enum SmudgeType : char {
	SMUDGE_NONE=-1,
	SMUDGE_CRATER1,
	SMUDGE_CRATER2,
	SMUDGE_CRATER3,
	SMUDGE_CRATER4,
	SMUDGE_CRATER5,
	SMUDGE_CRATER6,
	SMUDGE_SCORCH1,
	SMUDGE_SCORCH2,
	SMUDGE_SCORCH3,
	SMUDGE_SCORCH4,
	SMUDGE_SCORCH5,
	SMUDGE_SCORCH6,
	SMUDGE_BIB1,
	SMUDGE_BIB2,
	SMUDGE_BIB3,
	SMUDGE_COUNT,
	SMUDGE_FIRST=0
} SmudgeType;

typedef enum DirType : unsigned char {
	DIR_MIN=0,
	DIR_N=0,
	DIR_NE=1<<5,
	DIR_E=2<<5,
	DIR_SE=3<<5,
	DIR_S=4<<5,
	DIR_SW=5<<5,
	DIR_W=6<<5,
	DIR_NW=7<<5,
	DIR_MAX=255
} DirType;


#define TXT_NONE 0
#define TXT_SAM 67
#define TXT_COMMAND 80
#define TXT_HELIPAD 81
#define TXT_AIRSTRIP 82
#define TXT_STORAGE 83
#define TXT_CONST_YARD 84
#define TXT_REFINERY 85
#define TXT_CIV1 86
#define TXT_CIV2 87
#define TXT_CIV3 88
#define TXT_CIV4 89
#define TXT_CIV5 90
#define TXT_CIV6 91
#define TXT_CIV7 92
#define TXT_CIV8 93
#define TXT_CIV9 94
#define TXT_CIV10 95
#define TXT_CIV11 96
#define TXT_CIV12 97
#define TXT_CIV13 98
#define TXT_CIV14 99
#define TXT_CIV15 100
#define TXT_CIV16 101
#define TXT_CIV17 102
#define TXT_CIV18 103
#define TXT_CIV20 104
#define TXT_CIV21 105
#define TXT_CIV22 106
#define TXT_CIV23 107
#define TXT_CIV24 108
#define TXT_CIV25 109
#define TXT_CIV26 110
#define TXT_CIV27 111
#define TXT_CIV28 112
#define TXT_CIV29 113
#define TXT_CIV30 114
#define TXT_CIV31 115
#define TXT_CIV32 116
#define TXT_CIV33 117
#define TXT_CIV34 118
#define TXT_CIV35 119
#define TXT_CIV36 120
#define TXT_CIV37 121
#define TXT_CIVMISS 122
#define TXT_TURRET 123
#define TXT_POWER 126
#define TXT_ADVANCED_POWER 127
#define TXT_HOSPITAL 128
#define TXT_BARRACKS 129
#define TXT_PUMP 130
#define TXT_SANDBAG_WALL 132
#define TXT_CYCLONE_WALL 133
#define TXT_BRICK_WALL 134
#define TXT_BARBWIRE_WALL 135
#define TXT_WOOD_WALL 136
#define TXT_WEAPON_FACTORY 137
#define TXT_BIO_LAB 139
#define TXT_FIX_IT 140
#define TXT_CIVILIAN_BUILDING 305
#define TXT_AVMINE 360
#define TXT_APMINE 361
#define TXT_GAP_GENERATOR 365
#define TXT_PILLBOX 366
#define TXT_CAMOPILLBOX 367
#define TXT_CHRONOSPHERE 368
#define TXT_TESLA 394
#define TXT_FLAME_TURRET 396
#define TXT_AAGUN 397
#define TXT_KENNEL 398
#define TXT_SOVIET_TECH 399
#define TXT_FENCE 403
#define TXT_SHIP_YARD 411
#define TXT_SUB_PEN 412
#define TXT_IRON_CURTAIN 424
#define TXT_ADVANCED_TECH 425
#define TXT_FORWARD_COM 427
#define TXT_FAKE_CONST 430
#define TXT_FAKE_WEAP 431
#define TXT_FAKE_YARD 432
#define TXT_FAKE_PEN 433
#define TXT_FAKE_RADAR 434
#define TXT_BARREL 457
#define TXT_MSLO 466

/* `FIXED.H:81-97`, narrowed to the constructors and integer multiply the unit
** reaches. */
class fixed
{
	static const unsigned int PRECISION = 1 << 16;

	public:
		unsigned int Raw;

		fixed(void) {}
		fixed(int value) {Raw = (unsigned int)value << 16;}
		fixed(unsigned int value) {Raw = value << 16;}
		fixed(int numerator, int denominator) {
			if (denominator == 0) {
				Raw = 0U;
			} else {
				Raw = (unsigned int)(((unsigned long long)numerator * PRECISION)
					/ denominator);
			}
		}

		int operator * (int rvalue) const {
			unsigned int raw = Raw * (unsigned int)rvalue;
			return (int)(((unsigned long long)raw + (PRECISION >> 1))
				/ PRECISION);
		}
};

inline int cnc_min(int a, int b) { return (a < b) ? a : b; }
inline int cnc_max(int a, int b) { return (a > b) ? a : b; }

/* `TECHNO.CPP:6706-6714`, the shipped speed scaler. */
inline int _Scale_To_256(int val)
{
	val = cnc_min(val, 100);
	val = cnc_max(val, 0);
	val = ((val * 256) / 100);
	val = cnc_min(val, 255);
	return(val);
}

/* `INLINE.H:116-121`, `:137-143`, `:162-165`, `:450-458`, `:525-530`. */
inline LEPTON Pixel_To_Lepton(int pixel)
{
	return (LEPTON)(((pixel * ICON_LEPTON_W) + (ICON_PIXEL_W / 2)
		- ((pixel < 0) ? (ICON_PIXEL_W - 1) : 0)) / ICON_PIXEL_W);
}

inline COORDINATE XY_Coord(LEPTON x, LEPTON y)
{
	return((COORDINATE)(((COORDINATE)y << 16) | (COORDINATE)x));
}

inline COORDINATE XYP_COORD(int x, int y)
{
	return(XY_Coord(Pixel_To_Lepton(x), Pixel_To_Lepton(y)));
}

inline COORDINATE Cell_Coord(CELL cell)
{
	unsigned int raw = (unsigned short)cell;
	unsigned int x = (raw & 0x7FU);
	unsigned int y = ((raw >> 7) & 0x7FU);
	unsigned int xword = (x << 8) | (CELL_LEPTON_W / 2);
	unsigned int yword = (y << 8) | (CELL_LEPTON_H / 2);
	return((COORDINATE)((yword << 16) | xword));
}

inline COORDINATE Coord_Whole(COORDINATE coord)
{
	return(coord & 0xFF00FF00U);
}

inline int Bound(int value, int low, int high)
{
	if (value < low) return low;
	if (value > high) return high;
	return value;
}

/* The CRT's `_makepath` for the shipped call sites (drive and directory
** NULL): join the name and extension into the caller's buffer. */
inline void _makepath(char * path, char const *, char const *,
		char const * name, char const * ext)
{
	path[0] = '\0';
	strncat(path, name, _MAX_PATH - 1);
	if (ext && ext[0]) {
		strncat(path, ext, _MAX_PATH - strlen(path) - 1);
	}
}

/* `EXTERNS.H:62`'s `MFCD`, narrowed to the static lookup. The returned token
** is the FNV-1a hash of the filename, forced odd. */
class MFCD
{
	public:
		static void const * Retrieve(char const * filename);
};

int Get_Build_Frame_Count(void const * shape);
int stricmp(char const * a, char const * b);

struct TheaterDataType {
	char Name[16];
	char Root[10];
	char Suffix[4];
};

extern TheaterDataType const Theaters[THEATER_COUNT];
extern TheaterType LastTheater;
extern bool IsTheaterShape;

class RulesClass
{
	public:
		fixed BuildupTime;
		unsigned IsSeparate:1;
		unsigned IsNamed:1;

		RulesClass() : BuildupTime(1, 10), IsSeparate(0), IsNamed(0) {}
};

extern RulesClass Rule;

/* `CCINI.H:49-85`, deterministic. Every accessor derives its result from the
** section and entry names, so both sides read the same database without a
** file. */
inline unsigned int CNC_Hash(char const * a, char const * b)
{
	unsigned int hash = 2166136261U;
	while (a && *a) { hash ^= (unsigned char)*a++; hash *= 16777619U; }
	hash ^= (unsigned char)':'; hash *= 16777619U;
	while (b && *b) { hash ^= (unsigned char)*b++; hash *= 16777619U; }
	return(hash);
}

class CCINIClass
{
	public:
		bool Is_Present(char const * section) const {
			return section != NULL;
		}
		bool Get_Bool(char const * section, char const * entry, bool) const {
			return (CNC_Hash(section, entry) & 1U) != 0U;
		}
		int Get_Int(char const * section, char const * entry, int) const {
			return (int)(CNC_Hash(section, entry) % 1000U);
		}
		LEPTON Get_Lepton(char const * section, char const * entry, LEPTON) const {
			return (LEPTON)(CNC_Hash(section, entry) % 1000U);
		}
		ArmorType Get_ArmorType(char const * section, char const * entry,
				ArmorType) const {
			return (ArmorType)(CNC_Hash(section, entry) % ARMOR_COUNT);
		}
		WeaponType Get_WeaponType(char const * section, char const * entry,
				WeaponType defvalue) const {
			(void)section; (void)entry;
			return defvalue;
		}
		cnc_long Get_Buildings(char const * section, char const * entry, cnc_long) const {
			return (cnc_long)(CNC_Hash(section, entry) & 0xFFFFU);
		}
		cnc_long Get_Owners(char const * section, char const * entry, cnc_long) const {
			return (cnc_long)(CNC_Hash(section, entry) & 0xFFFFU);
		}
		char const * Get_String(char const * section, char const * entry,
				char const *, char * buffer, int size) const {
			unsigned int hash = CNC_Hash(section, entry);
			if (size > 0) {
				buffer[0] = 'I';
				if (size > 1) buffer[1] = 'M';
				if (size > 2) buffer[2] = 'G';
				if (size > 3) buffer[3] = (char)('A' + (hash % 26U));
				buffer[(size > 4) ? 4 : (size - 1)] = '\0';
			}
			return buffer;
		}
};

class WarheadTypeClass
{
	public:
		int IsWallDestroyer;
};

class WeaponTypeClass
{
	public:
		WeaponType ID;
		int Attack;
		WarheadTypeClass * WarheadPtr;

		static WeaponTypeClass * As_Pointer(WeaponType type);
		static WeaponTypeClass Stub;
};

extern short const CNC_SmudgeList[];

class SmudgeTypeClass
{
	public:
		short const * Occupy_List(void) const { return CNC_SmudgeList; }
		static SmudgeTypeClass const & As_Reference(SmudgeType type);
		static SmudgeTypeClass Stub;
};

class AircraftTypeClass
{
	public:
		int Cost;
		static AircraftTypeClass const & As_Reference(AircraftType type);
		static AircraftTypeClass Stub;
};

class UnitTypeClass
{
	public:
		int Cost;
		static UnitTypeClass const & As_Reference(UnitType type);
		static UnitTypeClass Stub;
};

class HouseTypeClass
{
	public:
		HousesType House;
};

class HouseClass
{
	public:
		HouseTypeClass * Class;
		bool Is_Ally(HouseClass * house) const {
			(void)house;
			return true;
		}
};

extern HouseTypeClass CNC_DefaultHouseType;
extern HouseClass CNC_DefaultHouse;

class ObjectClass
{
	public:
		ObjectClass() {}
};

class TechnoClass
{
	public:
		HouseClass * House;
		TechnoClass() : House(0) {}
		bool Is_Foot() const { return true; }
};

class FootClass : public TechnoClass
{
	public:
		TARGET NavCom;
		FootClass() : TechnoClass(), NavCom(0) { House = &CNC_DefaultHouse; }
};

struct CNC_BDataRecord {
	int Constructed;
	int ConstructType;
	int ConstructHouse;
	int UnlimboCalls;
	unsigned int UnlimboCoord;
	int UnlimboDir;
	int IncomingCalls;
	int RetrieveCalls;
};

extern CNC_BDataRecord CNC_BData_Record;

class CellClass
{
	public:
		TechnoClass * Techno;
		CellClass() : Techno(0) {}
		TechnoClass * Cell_Techno() const;
		void Incoming(TechnoClass *, bool) const;
};

class MapClass
{
	public:
		CellClass Cells[MAP_CELL_W * MAP_CELL_W];
		bool In_Radar(CELL cell) const {
			return cell >= 0 && cell < MAP_CELL_W;
		}
		CellClass & operator[](CELL cell) {
			return Cells[(unsigned short)cell % (MAP_CELL_W * MAP_CELL_W)];
		}
		const CellClass & operator[](CELL cell) const {
			return Cells[(unsigned short)cell % (MAP_CELL_W * MAP_CELL_W)];
		}
};

extern MapClass Map;
extern FootClass CNC_Occupier;

inline bool Target_Legal(TARGET) { return false; }

class BuildingClass : public ObjectClass
{
	public:
		StructType Type;
		HousesType House;
		BuildingClass(StructType type, HousesType house);
		bool Unlimbo(COORDINATE coord, DirType dir);
};

/* `HEAP.H:171-193`'s `TFixedIHeapClass<BuildingTypeClass>`, spelled
** non-template and narrowed to `Alloc`, `Free` and `Ptr`. */
enum {
	BUILDING_HEAP_CAPACITY = 128,
	BUILDING_HEAP_SLOT = 1024
};

union BuildingHeapStorage {
	unsigned char Bytes[BUILDING_HEAP_CAPACITY * BUILDING_HEAP_SLOT];
	void * Alignment;
};

class BuildingTypeClass;

class TFixedIHeapClass
{
	public:
		TFixedIHeapClass(void) : ActiveCount(0) {
			for (int index = 0; index < BUILDING_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}

		/* Defined in `bdata.h` after `BuildingTypeClass` is complete. */
		BuildingTypeClass * Alloc(void);
		int Free(BuildingTypeClass * pointer);

		BuildingTypeClass * Ptr(int index) const {
			return((BuildingTypeClass *)ActivePointers[index]);
		}

		int Count(void) const { return(ActiveCount); }

		void Set_Heap(int) {
			ActiveCount = 0;
			for (int index = 0; index < BUILDING_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}

	private:
		BuildingHeapStorage Storage;
		bool FreeFlag[BUILDING_HEAP_CAPACITY];
		BuildingTypeClass * ActivePointers[BUILDING_HEAP_CAPACITY];
		int ActiveCount;
};

extern TFixedIHeapClass BuildingTypes;

extern bool Debug_Map;
extern void const * LightningShapes;

#endif

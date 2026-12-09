// The closure `base.cpp` needs -- the Red Alert copy.
//
// `REDALERT/BASE.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured with
// `tools/measure_units.py --defines shipped REDALERT/BASE.CPP`: the unit is
// **158 own live lines**, and the class set its own lines spell is
// `['BaseClass', 'BaseNodeClass', 'BuildingClass', 'BuildingTypeClass',
// 'CCINIClass', 'ObjectClass']`.
//
// `BaseClass` and `BaseNodeClass` are the module's own classes, declared by
// `base.h`. The other four are foreign collaborators, de-virtualised here to
// exactly the members the live lines reach:
//
//   * `BuildingClass` (`BUILDING.H:55`) -- only `Class` and, through
//     `ObjectClass`/`AbstractClass`, `Coord` and `What_Am_I`. The type
//     pointer is flattened to a plain `BuildingTypeClass *`.
//   * `BuildingTypeClass` (`TYPE.H:593`) -- `Type`, `IniName`, `From_Name`
//     (`BDATA.CPP`) and `As_Reference` (`BDATA.CPP`).
//   * `ObjectClass` (`OBJECT.H:55`, over `ABSTRACT.H:42`) -- `Coord` and
//     `What_Am_I`; `RTTI` is the only field `What_Am_I` reads.
//   * `CCINIClass` (`CCINI.H:49`, over `INIClass`) -- the six reached
//     readers/writers: `Clear`, `Get_String`, `Get_Int`, `Put_String`,
//     `Put_Int`, `Get_HousesType` and `Put_HousesType`. The table is the
//     fixture; the implementations keep the shipped semantics (present-entry
//     test, decimal/hex integer parse, trimmed string copy, house-name
//     lookup).
//
// The rest of the closure:
//
//   * `StructType` (`DEFINES.H:1370-1476`), verbatim, including
//     `STRUCT_NONE=-1`, `STRUCT_COUNT` and `STRUCT_FIRST=0`;
//   * `HousesType` (`DEFINES.H:1171-1195`), verbatim;
//   * `RTTIType` (`DEFINES.H:421-456`), verbatim;
//   * `CELL` (`DEFINES.H:557`) and `COORDINATE` (`DEFINES.H:543`), pinned to
//     the Win32 widths;
//   * `Coord_Cell` (`COORD.CPP:66-77`), the composite spelling;
//   * `DynamicVectorClass<BaseNodeClass>` (`VECTOR.H:129-181`) -- the reached
//     surface: `Add`, `Clear`, `Count` and `operator[]`;
//   * `MapClass` (`MAP.H:41,120-123`) -- the `CELL` subscript only;
//   * `CellClass` (`CELL.H:46,175,229`) -- `Cell_Building` and the
//     `Overlapper` array;
//   * `PlayerPtr` (`EXTERNS.H:316`) and `HouseClass` (`HOUSE.H:109`) --
//     only `Class->House`;
//   * `Mono_Clear_Screen` (`MONOC.H:228`) -- a recorder.
#ifndef BASESTUB_H
#define BASESTUB_H

#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* `DEFINES.H:543`, `:557`. The Win32 `unsigned long` is four bytes. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef int32_t cnc_long;
typedef uint32_t cnc_ulong;

/* `MP.H:71`. */
#define ARRAY_SIZE(a)	((int)(sizeof(a)/sizeof((a)[0])))

/* `DEFINES.H:421-456`, verbatim. */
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

/* `DEFINES.H:1171-1195`, verbatim. */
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

inline HousesType operator++(HousesType &ht) { ht = (HousesType)(((int)ht)+1); return ht; }
inline HousesType operator++(HousesType &ht, int) { HousesType old = ht; ht = (HousesType)(((int)ht)+1); return old; }

/* `DEFINES.H:1370-1476`, verbatim, in the shipped order. */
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

inline StructType operator++(StructType &n) { n = (StructType)(((int)n) + 1); return n; }
inline StructType operator++(StructType &n, int) { StructType old = n; n = (StructType)(((int)n) + 1); return old; }

class BaseNodeClass;
class BuildingClass;
class BuildingTypeClass;
class HouseTypeClass;
class HouseClass;
class ObjectClass;
class CellClass;
class MapClass;
class CCINIClass;
/* `STRAW.H`/`PIPE.H`'s reached surface: the byte stream `Load`/`Save` use.
** The buffer is the fixture; `Get`/`Put` keep the shipped short-read and
** short-write accounting. */
class Straw {
	public:
		unsigned char * Buffer;
		int Length;
		int Offset;

		int Get(void * dest, int size)
		{
			int avail = Length - Offset;
			int count = (size < avail) ? size : avail;
			if (count > 0) {
				memcpy(dest, Buffer + Offset, count);
				Offset += count;
			}
			return(count);
		}
};

class Pipe {
	public:
		unsigned char * Buffer;
		int Capacity;
		int Length;

		int Put(void const * source, int size)
		{
			int avail = Capacity - Length;
			int count = (size < avail) ? size : avail;
			if (count > 0) {
				memcpy(Buffer + Length, source, count);
				Length += count;
			}
			return(count);
		}
};

/* `VECTOR.H:129-181`'s reached surface. The shipped default grows by ten and
** the unit never reaches `Resize`, so a fixed backing store preserves every
** observable (`Add` success, `Count`, `Clear`, `operator[]`). */
template<class T>
class DynamicVectorClass {
	public:
		DynamicVectorClass(void) { ActiveCount = 0; }

		int Add(T const & object)
		{
			if (ActiveCount >= 64) {
				return(false);
			}
			Items[ActiveCount++] = object;
			return(true);
		}

		void Clear(void) { ActiveCount = 0; }
		int Count(void) const { return(ActiveCount); }

		T & operator[](int index) { return(Items[index]); }
		T const & operator[](int index) const { return(Items[index]); }

	private:
		T Items[64];
		int ActiveCount;
};

/* `TYPE.H:102-...`'s reached surface. */
class HouseTypeClass {
	public:
		HousesType House;
		char IniName[24];

		char const * Name(void) const { return(IniName); }

		static HouseTypeClass & As_Reference(HousesType house);
		static HousesType From_Name(char const * name);
};

/* `TYPE.H:593`'s reached surface. */
class BuildingTypeClass {
	public:
		StructType Type;
		char IniName[24];

		char const * Name(void) const { return(IniName); }

		static BuildingTypeClass & As_Reference(StructType type);
		static StructType From_Name(char const * name);
};

/* `ABSTRACT.H:42-99`'s reached surface. */
class ObjectClass {
	public:
		COORDINATE Coord;
		RTTIType RTTI;

		RTTIType What_Am_I(void) const { return(RTTI); }
};

/* `BUILDING.H:55-62`'s reached surface. The shipped class derives from
** `TechnoClass` over `ObjectClass`; the unit only ever reads the leading
** coordinate/rtti pair through an `ObjectClass *` and the `Class` pointer
** through the cast, so the two reached members are flattened here in the
** shipped order. */
class BuildingClass {
	public:
		COORDINATE Coord;
		RTTIType RTTI;
		BuildingTypeClass * Class;

		RTTIType What_Am_I(void) const { return(RTTI); }
};

/* `HOUSE.H:109-118`'s reached surface. */
class HouseClass {
	public:
		HouseTypeClass * Class;
};

/* `CELL.H:46,175,229`'s reached surface. */
class CellClass {
	public:
		ObjectClass * Cell_Building(void) const
		{
			if (OccupierPtr != NULL && OccupierPtr->What_Am_I() == RTTI_BUILDING) {
				return(OccupierPtr);
			}
			return(NULL);
		}

		ObjectClass * OccupierPtr;
		ObjectClass * Overlapper[6];
};

/* `MAP.H:41,120-123`'s reached surface. */
class MapClass {
	public:
		CellClass & operator [] (CELL cell) { return(Array[cell]); }
		CellClass const & operator [] (CELL cell) const { return(Array[cell]); }

		CellClass * Array;
};

/* `CCINI.H:49` over `INI.H:91-106`'s reached surface. */
class CCINIClass {
	public:
		void Clear(char const * section, char const * entry = 0);
		int Get_String(char const * section, char const * entry, char const * defvalue, char * buffer, int size) const;
		int Get_Int(char const * section, char const * entry, int defvalue=0) const;
		bool Put_String(char const * section, char const * entry, char const * string);
		bool Put_Int(char const * section, char const * entry, int number, int format=0);
		HousesType Get_HousesType(char const * section, char const * entry, HousesType defvalue) const;
		bool Put_HousesType(char const * section, char const * entry, HousesType value);
};

/* `COORD.CPP:66-77`, the composite spelling. */
inline CELL Coord_Cell(COORDINATE coord)
{
	unsigned char x = (unsigned char)((coord >> 8) & 0xFF);
	unsigned char y = (unsigned char)((coord >> 24) & 0xFF);
	return((CELL)(((y & 0x7F) << 7) | (x & 0x7F)));
}

/* `EXTERNS.H:187-191,316`. */
extern MapClass Map;
extern HouseClass *PlayerPtr;

/* `MONOC.H:228`. */
extern void Mono_Clear_Screen(void);

#endif

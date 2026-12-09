// The closure `base.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/BASE.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured with `tools/measure_units.py --defines
// shipped TIBERIANDAWN/BASE.CPP`: the unit is **156 own live lines**, and the
// class set its own lines spell is `['BaseClass', 'BaseNodeClass',
// 'BuildingClass', 'BuildingTypeClass', 'FileClass', 'HouseTypeClass',
// 'ObjectClass']`. `BaseClass` and `BaseNodeClass` are the module; the rest
// are de-virtualised here:
//
//   * `ObjectClass` (`OBJECT.H:58` through `ABSTRACT.H:46`), narrowed to the
//     coordinate and the rtti answer `Get_Building` reads. The shipped
//     `What_Am_I` is virtual; the de-virtualised base answers the stored
//     `RTTI`, which is what the shipped dispatch does for the two concrete
//     kinds this unit can meet.
//   * `BuildingClass` (`BUILDING.H:55`), narrowed to the `Class` pointer the
//     lookup compares. `Id` is the differential harness's observation of
//     which building the lookup returned, the way `missionstub.h` records the
//     base `AI` call in `AICalls`.
//   * `BuildingTypeClass` (`TYPE.H:587`), narrowed to the `Type` and `IniName`
//     the unit reads. The shipped type database is loaded from the rules at
//     run time; here it is the `BuildingTypes` fixture, seeded by the harness
//     and by `basestub.cpp` with the shipped `BDATA.CPP` short names.
//   * `HouseTypeClass` (`TYPE.H:137`), narrowed to `From_Name` and `IniName`.
//     The shipped house table is `HDATA.CPP:43-...`; `HouseTypes` carries its
//     shipped `IniName` strings.
//   * `CellClass`/`MapClass` (`CELL.H:46`, `MAP.H:43`), narrowed to the cell
//     building and the three overlappers `Get_Building` inspects. The shipped
//     `MapClass` reaches `operator[]` through `GScreenClass : VectorClass<
//     CellClass>`; the flattened `MapClass` spells the same index directly.
//   * `FileClass` (`WWFILE.H:47`), de-virtualised to the in-memory stream the
//     `Load`/`Save` bodies read and write. The shipped class is abstract and
//     backed by the disk; the fixture is the differential harness's stream.
//   * `DynamicVectorClass<T>` (`VECTOR.H:125`), narrowed to `Add`, `Count`,
//     `Clear` and `operator[]`, which are the whole surface `BaseClass` uses.
//     The shipped vector grows from the heap; the fixture is a fixed 64-slot
//     inline array, the same narrowing `chekliststub.h` uses.
//
// The rest of the closure is the INI runtime and the C library:
//
//   * `WWGetPrivateProfileString`/`Int` and `WWWritePrivateProfileString`/
//     `Int` (`FUNCTION.H:605-608`, defined in `PROFILE.CPP`) are declared
//     here and linked from `cpp/extracted/profile_td/profile.cpp`; the Rust
//     side routes the same four calls to `cnc_profile_td`, so both sides run
//     the shipped INI parser over the same buffer.
//   * `strtok`, `atol` and `sprintf` are the MSVC CRT calls the bodies spell;
//     the Rust patch routes them to the `cnc_support` shims.
//
// The shipped values are pinned:
//
//   * `StructType` (`DEFINES.H:812-892`): `STRUCT_NONE` -1,
//     `STRUCT_WEAP` 0, `STRUCT_POWER` 12, `STRUCT_COUNT` and `STRUCT_FIRST` 0.
//   * `HousesType` (`DEFINES.H:655-670`): `HOUSE_NONE` -1, `HOUSE_GOOD` 0,
//     `HOUSE_BAD` 1, `HOUSE_COUNT` 10, `HOUSE_FIRST` = `HOUSE_GOOD`.
//   * `RTTIType` (`DEFINES.H:193-220`): `RTTI_NONE` 0, `RTTI_BUILDING` 7.
//   * `COORDINATE` (`DEFINES.H:1648`) is the Win32 four-byte `unsigned long`;
//     `CELL` (`DEFINES.H:1649`) is the two-byte `signed short`.
//   * `Coord_Cell` (`MiscAsm.cpp:875-884`) is the shipped assembly:
//     `((coord >> 8) & 0xFF) | ((coord >> 26) & 0x3F)`.
#ifndef BASESTUB_H
#define BASESTUB_H

#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <stdlib.h>
#include <stdio.h>

/* `DEFINES.H:1648-1649`, the Win32 widths. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;

/* `DEFINES.H:193-220`, verbatim. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE=0,
	RTTI_INFANTRY,
	RTTI_INFANTRYTYPE,
	RTTI_UNIT,
	RTTI_UNITTYPE,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,

	RTTI_TERRAIN,
	RTTI_ABSTRACTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE,
	RTTI_OVERLAY,
	RTTI_OVERLAYTYPE,
	RTTI_SMUDGE,
	RTTI_SMUDGETYPE,
	RTTI_TEAM,
	RTTI_TEMPLATE,
	RTTI_TEMPLATETYPE,
	RTTI_TERRAINTYPE,
	RTTI_OBJECT,
	RTTI_SPECIAL
} RTTIType;

/* `DEFINES.H:655-670`, verbatim. */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
	HOUSE_GOOD,					// Global Defense Initiative
	HOUSE_BAD,					// Brotherhood of Nod
	HOUSE_NEUTRAL,				// Civilians
	HOUSE_JP,					// Disaster Containment Team
	HOUSE_MULTI1,				// Multi-Player house #1
	HOUSE_MULTI2,				// Multi-Player house #2
	HOUSE_MULTI3,				// Multi-Player house #3
	HOUSE_MULTI4,				// Multi-Player house #4
	HOUSE_MULTI5,				// Multi-Player house #5
	HOUSE_MULTI6,				// Multi-Player house #6

	HOUSE_COUNT,
	HOUSE_FIRST=HOUSE_GOOD
} HousesType;

/* `DEFINES.H:812-892`, verbatim. */
typedef enum StructType : char {
	STRUCT_NONE=-1,
	STRUCT_WEAP,
	STRUCT_GTOWER,
	STRUCT_ATOWER,
	STRUCT_OBELISK,
	STRUCT_RADAR,
	STRUCT_TURRET,
	STRUCT_CONST,
	STRUCT_REFINERY,
	STRUCT_STORAGE,
	STRUCT_HELIPAD,
	STRUCT_SAM,
	STRUCT_AIRSTRIP,
	STRUCT_POWER,
	STRUCT_ADVANCED_POWER,
	STRUCT_HOSPITAL,
	STRUCT_BARRACKS,
	STRUCT_TANKER,
	STRUCT_REPAIR,
	STRUCT_BIO_LAB,
	STRUCT_HAND,
	STRUCT_TEMPLE,
	STRUCT_EYE,
	STRUCT_MISSION,

	/*
	**	All buildings that are never used as a prerequisite
	**	for construction, follow this point. Typically, this is
	**	limited to civilian structures.
	*/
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
#ifdef OBSOLETE
	STRUCT_ROAD,
#endif
	STRUCT_SANDBAG_WALL,
	STRUCT_CYCLONE_WALL,
	STRUCT_BRICK_WALL,
	STRUCT_BARBWIRE_WALL,
	STRUCT_WOOD_WALL,

	STRUCT_COUNT,
	STRUCT_FIRST=0
} StructType;

/* `WWFILE.H:47`, de-virtualised to the in-memory stream the two save/load
** bodies use. `Data` is the caller's buffer; `DataSize` its capacity and
** `Length` the bytes currently present. The shipped disk class answers the
** same short-read/short-write contract. */
class FileClass {
	public:
		unsigned char * Data;
		int32_t DataSize;
		int32_t Length;
		int32_t Position;

		FileClass(void) : Data(0), DataSize(0), Length(0), Position(0) {};

		int32_t Read(void * buffer, int32_t size) {
			int32_t avail = Length - Position;
			if (avail < 0) avail = 0;
			if (size > avail) size = avail;
			if (size > 0 && Data) {
				memcpy(buffer, Data + Position, (size_t)size);
			}
			Position += size;
			return(size);
		};

		int32_t Write(void const * buffer, int32_t size) {
			if (!Data || size < 0 || Position < 0) {
				return(0);
			}
			if (Position + size > DataSize) {
				return(0);
			}
			if (size > 0) {
				memcpy(Data + Position, buffer, (size_t)size);
			}
			Position += size;
			if (Position > Length) {
				Length = Position;
			}
			return(size);
		};
};

/* `TYPE.H:587`'s `BuildingTypeClass`, narrowed to the two members `BaseClass`
** reads. The shipped database is loaded from the rules; `BuildingTypes` is
** the fixture, seeded with the shipped `BDATA.CPP` short names. */
class BuildingTypeClass {
	public:
		static StructType From_Name(char const * name);
		static BuildingTypeClass const & As_Reference(StructType type);

		StructType Type;
		char const * IniName;
};

/* `TYPE.H:137`'s `HouseTypeClass`, narrowed to `From_Name` and the name it
** matches. The shipped table is `HDATA.CPP:43-...`; `HouseTypes` carries its
** shipped `IniName` strings. */
class HouseTypeClass {
	public:
		static HousesType From_Name(char const * name);

		char const * IniName;
};

extern BuildingTypeClass BuildingTypes[STRUCT_COUNT];
extern HouseTypeClass HouseTypes[HOUSE_COUNT];

/* `OBJECT.H:58`'s `ObjectClass`, de-virtualised to the two members
** `Get_Building` reads. `Coord` is `ABSTRACT.H:54`; `RTTI` is the answer the
** shipped virtual `What_Am_I` gives. */
class ObjectClass {
	public:
		ObjectClass(void) : Coord(0), RTTI(RTTI_NONE) {};

		RTTIType What_Am_I(void) const { return(RTTI); };

		COORDINATE Coord;
		RTTIType RTTI;
};

/* `BUILDING.H:55`'s `BuildingClass`, narrowed to the type pointer the lookup
** compares. `Id` is the harness's observation of the returned object. */
class BuildingClass : public ObjectClass {
	public:
		BuildingClass(void) : ObjectClass(), Class(0), Id(0) { RTTI = RTTI_BUILDING; };

		BuildingTypeClass const * Class;
		int Id;
};

/* `CELL.H:46`'s `CellClass`, narrowed to the four object pointers
** `Get_Building` inspects. */
class CellClass {
	public:
		CellClass(void) : Building(0) {
			Overlapper[0] = 0;
			Overlapper[1] = 0;
			Overlapper[2] = 0;
		};

		BuildingClass * Cell_Building(void) const { return(Building); };

		ObjectClass * Overlapper[3];
		BuildingClass * Building;
};

/* `MAP.H:43`'s `MapClass`, narrowed to the cell array and its index. */
class MapClass {
	public:
		CellClass & operator[](CELL cell) { return(Cells[cell]); };
		CellClass const & operator[](CELL cell) const { return(Cells[cell]); };

		CellClass Cells[4096];
};

extern MapClass Map;

/* `MiscAsm.cpp:875-884`, the shipped assembly:
**   mov eax, coord; mov ebx, eax; shr eax, 16; xor al, al; shr eax, 2; or al, bh
** -- the low byte of the result is `coord` bits 8-15, the high bits are
** `coord` bits 26-31. */
inline CELL Coord_Cell(COORDINATE coord)
{
	uint32_t value = coord;
	return((CELL)(((value >> 8) & 0xFF) | ((value >> 26) & 0x3F)));
}

/* `VECTOR.H:125`'s `DynamicVectorClass<T>`, narrowed to the surface
** `BaseClass` uses. The shipped vector grows from the heap; the fixture is a
** fixed 64-slot inline array. */
template<class T> class DynamicVectorClass {
	public:
		DynamicVectorClass(void) : ActiveCount(0) {};

		int Add(T const & object) {
			if (ActiveCount >= 64) {
				return(-1);
			}
			Items[ActiveCount] = object;
			return(ActiveCount++);
		};

		int Count(void) const { return(ActiveCount); };
		void Clear(void) { ActiveCount = 0; };

		T & operator[](int index) { return(Items[index]); };
		T const & operator[](int index) const { return(Items[index]); };

	private:
		T Items[64];
		int ActiveCount;
};

/* The four INI entry points `Read_INI`/`Write_INI` call; `PROFILE.CPP`
** defines them. */
int WWGetPrivateProfileInt(char const * section, char const * entry, int def, char * profile);
char * WWGetPrivateProfileString(char const * section, char const * entry, char const * def, char * retbuffer, int retlen, char * profile);
bool WWWritePrivateProfileInt(char const * section, char const * entry, int value, char * profile);
bool WWWritePrivateProfileString(char const * section, char const * entry, char const * string, char * profile);

/* The MSVC CRT `char` case-insensitive compare both `From_Name` bodies use. */
int stricmp(char const * a, char const * b);

/* The `From_Name` bodies, `BDATA.CPP:4203-4213` and `HDATA.CPP:266-276`. */
inline StructType BuildingTypeClass::From_Name(char const * name)
{
	if (name) {
		for (int classid = STRUCT_FIRST; classid < STRUCT_COUNT; classid++) {
			char const * ini = BuildingTypes[classid].IniName;
			if (ini && stricmp(ini, name) == 0) {
				return((StructType)classid);
			}
		}
	}
	return(STRUCT_NONE);
}

/* `BDATA.CPP:4578-4581`: the type pointer table's slot. */
inline BuildingTypeClass const & BuildingTypeClass::As_Reference(StructType type)
{
	return(BuildingTypes[(int)type]);
}

/* `HDATA.CPP:266-276`. */
inline HousesType HouseTypeClass::From_Name(char const * name)
{
	if (name) {
		for (int house = HOUSE_FIRST; house < HOUSE_COUNT; house++) {
			char const * ini = HouseTypes[house].IniName;
			if (ini && stricmp(ini, name) == 0) {
				return((HousesType)house);
			}
		}
	}
	return(HOUSE_NONE);
}

#endif

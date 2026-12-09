// The closure `REDALERT/TDATA.CPP` needs from the object model.
//
// TDATA.CPP includes `function.h`, the umbrella that pulls in the whole object
// model. Measured with `tools/measure_units.py --defines shipped
// REDALERT/TDATA.CPP`: 550 own live lines and the class set
// `['Clump1Class', ..., 'HouseClass', 'ObjectClass', 'ObjectTypeClass',
// 'TerrainClass', 'TerrainTypeClass', 'Tree1Class', ...]`. `TerrainTypeClass`
// is the module; the other names are reached collaborators, flattened here to
// the surface the unit actually reads or calls:
//
//   * `AbstractTypeClass` (`TYPE.H:44-107`) and `ObjectTypeClass`
//     (`TYPE.H:180-267`) are its base classes; their shipped bodies are in
//     `tdata.h` (`ABSTRACT.CPP:131-138`, `OBJECT.CPP:2173-2204`).
//   * `RTTIType` (`DEFINES.H:421-456`), `ArmorType` (`:2758-2767`),
//     `TerrainType` (`:2163-2206`), `HousesType` (`:1171-1195`) and
//     `TheaterType` (`:2946-2954`) with the `THEATERF_*` masks (`:2960-2962`),
//     verbatim.
//   * `TheaterDataType` / `Theaters` / `LastTheater` (`DEFINES.H:2964-2968`,
//     `CONST.CPP:649-653`, `EXTERNS.H:403`): the shipped theater suffixes
//     `Init` builds its file names from.
//   * `MFCD::Retrieve` (`EXTERNS.H:62`): asset I/O, flattened to a
//     deterministic name token (FNV-1a, forced odd) that both halves compute.
//   * `Get_Radar_Icon` (`FUNCTION.H:545`): the radar-icon renderer. The icon
//     is imagery, not this unit's arithmetic, so the flattened body records
//     its arguments and answers NULL; the shipped `delete[]` of the previous
//     icon is then never reached. The recorder still pins the exact shape,
//     frame and zoom the unit asks for.
//   * `TFixedIHeapClass<TerrainTypeClass>` (`HEAP.H:171-193`): the surface the
//     unit reaches -- `Alloc`, `Free` and `Ptr`. `Init_Heap` copy-constructs
//     the thirty-seven static records onto it.
//   * `TerrainClass` (`TERRAIN.H:46`) and `ObjectClass`: `Create_And_Place`
//     and `Create_One_Of` construct a transitory terrain object. The shipped
//     constructor's map placement is `TERRAIN.CPP`, not this unit, so the
//     stub records the type and cell it was handed and returns a stable
//     object.
//   * `IsTheaterShape` (`EXTERNS.H:452`), `XYP_COORD` / `Pixel_To_Lepton` /
//     `XY_Coord` (`INLINE.H:120-169`), `Coord_Whole` (`:523-528`),
//     `_makepath` / `_MAX_FNAME` / `_MAX_EXT` / `_MAX_PATH` (the MSVC CRT path
//     helper) and `stricmp`, the MSVC CRT case-insensitive compare
//     `From_Name` uses.
//
// Declared reductions (both halves compile this same file):
//
//   1. `MFCD::Retrieve` returns the FNV-1a name token, not an image.
//   2. `Get_Radar_Icon` records its arguments and returns NULL, so the
//      theater `Init` stores a null icon instead of rendering one.
#ifndef TDATASTUB_H
#define TDATASTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

/* MSVC's `<stdlib.h>` path limits; the shipped `fullname` is their sum. */
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define _MAX_PATH 260

/* `DEFINES.H:514-518`: the Red Alert map is 128 by 128 cells, and the
** occupation list ends with `REFRESH_EOL`. */
#define MAP_CELL_W 128
#define MAP_CELL_H 128
#define REFRESH_EOL 32767

/* `DISPLAY.H:42-52`: the pixel/lepton ratios the coordinate helpers divide by. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256

/* `CONQUER.H:20,24,220,480,505`: the table's translated names. */
#define TXT_ROCK 20
#define TXT_TREE 24
#define TXT_CRATES 220
#define TXT_ICE 480
#define TXT_ORE_MINE 505

/* `DEFINES.H:543,557`: the shipped `unsigned long` is four bytes on the
** game's 32-bit targets; it is pinned here so the coordinate union's two
** 16-bit halves are the shipped ones. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t LEPTON;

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

/* `DEFINES.H:2758-2767`, verbatim. */
typedef enum ArmorType : unsigned char {
	ARMOR_NONE,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,

	ARMOR_COUNT,
	ARMOR_FIRST=0
} ArmorType;

/* `DEFINES.H:2163-2206`, verbatim. */
typedef enum TerrainType : char {
	TERRAIN_NONE=-1,
	TERRAIN_TREE1,
	TERRAIN_TREE2,
	TERRAIN_TREE3,
	TERRAIN_TREE5,
	TERRAIN_TREE6,
	TERRAIN_TREE7,
	TERRAIN_TREE8,
	TERRAIN_TREE10,
	TERRAIN_TREE11,
	TERRAIN_TREE12,
	TERRAIN_TREE13,
	TERRAIN_TREE14,
	TERRAIN_TREE15,
	TERRAIN_TREE16,
	TERRAIN_TREE17,
	TERRAIN_CLUMP1,
	TERRAIN_CLUMP2,
	TERRAIN_CLUMP3,
	TERRAIN_CLUMP4,
	TERRAIN_CLUMP5,

	TERRAIN_ICE01,
	TERRAIN_ICE02,
	TERRAIN_ICE03,
	TERRAIN_ICE04,
	TERRAIN_ICE05,

	TERRAIN_BOXES01,
	TERRAIN_BOXES02,
	TERRAIN_BOXES03,
	TERRAIN_BOXES04,
	TERRAIN_BOXES05,
	TERRAIN_BOXES06,
	TERRAIN_BOXES07,
	TERRAIN_BOXES08,
	TERRAIN_BOXES09,

	TERRAIN_MINE,

	TERRAIN_COUNT,
	TERRAIN_FIRST=0
} TerrainType;

inline TerrainType operator++(TerrainType &n) { n = (TerrainType)(((int)n)+1); return n; }
inline TerrainType operator++(TerrainType &n, int) { TerrainType old = n; n = (TerrainType)(((int)n)+1); return old; }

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

/* `DEFINES.H:2946-2954`, verbatim. */
typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_TEMPERATE,
	THEATER_SNOW,
	THEATER_INTERIOR,

	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

/* `DEFINES.H:2960-2962`. */
#define THEATERF_TEMPERATE (1<<THEATER_TEMPERATE)
#define THEATERF_SNOW (1<<THEATER_SNOW)
#define THEATERF_INTERIOR (1<<THEATER_INTERIOR)

/* `DEFINES.H:2964-2968`. */
typedef struct TheaterDataType {
	char Name[16];
	char Root[10];
	char Suffix[4];
} TheaterDataType;

/* `EXTERNS.H:403`; `CONST.CPP:649-653` carries the shipped values. */
extern TheaterDataType const Theaters[THEATER_COUNT];
extern TheaterType LastTheater;

/* `EXTERNS.H:452`. */
extern bool IsTheaterShape;

/* `FUNCTION.H:545`, the four-argument Red Alert spelling. */
void const *Get_Radar_Icon(void const * shapefile, int shapenum, int frames, int zoomfactor);

/* `INLINE.H:96-101`: the shipped `Pixel_To_Lepton`. */
inline LEPTON Pixel_To_Lepton(int pixel)
{
	return (LEPTON)(((pixel * ICON_LEPTON_W) + (ICON_PIXEL_W / 2)
		- ((pixel < 0) ? (ICON_PIXEL_W - 1) : 0)) / ICON_PIXEL_W);
}

/* `INLINE.H:143-150`: the shipped `XY_Coord` (two 16-bit lepton halves). */
inline COORDINATE XY_Coord(LEPTON x, LEPTON y)
{
	return (COORDINATE)(((uint32_t)y << 16) | (uint32_t)x);
}

/* `INLINE.H:162-165`: the shipped `XYP_COORD`. */
inline COORDINATE XYP_COORD(int x, int y)
{
	return(XY_Coord(Pixel_To_Lepton(x), Pixel_To_Lepton(y)));
}

/* `INLINE.H:523-528`: discard the sub-cell components. */
inline COORDINATE Coord_Whole(COORDINATE coord)
{
	return (COORDINATE)(coord & 0xFF00FF00U);
}

/* The CRT's `_makepath` for the one shipped call site (drive and directory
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

/* `EXTERNS.H:62`'s `MixFileClass<CCFileClass>`, narrowed to the static
** lookup; the token is the FNV-1a hash of the filename, forced odd. */
class MFCD
{
	public:
		static void const * Retrieve(char const * filename) {
			unsigned int hash = 2166136261U;
			while (*filename) {
				hash ^= (unsigned char)*filename;
				hash *= 16777619U;
				filename++;
			}
			return (void const *)(size_t)(hash | 1U);
		};
};

/* The reached base of `TerrainClass`. The unit only returns the pointer it is
** handed, so the base carries no state. */
class ObjectClass
{
	public:
		ObjectClass(void) {}
};

/* `TERRAIN.H:46`'s transitory object, de-virtualised to the constructor the
** two creation routines call. `tdatastub.cpp` carries the recorder body. */
class TerrainClass : public ObjectClass
{
	public:
		TerrainType Type;
		CELL Cell;

		TerrainClass(TerrainType type, CELL cell);
};

/* The bounded heap storage. The shipped heap is a free-store block sized by
** `Set_Heap(TERRAIN_COUNT)`; here it is fixed storage so the closure needs no
** allocator. */
enum {
	TERRAIN_HEAP_CAPACITY = 64,
	TERRAIN_HEAP_SLOT = 512
};

union TerrainHeapStorage {
	unsigned char Bytes[TERRAIN_HEAP_CAPACITY * TERRAIN_HEAP_SLOT];
	void * Alignment;
};

class TerrainTypeClass;

/* `HEAP.H:171-193`'s `TFixedIHeapClass<TerrainTypeClass>`, spelled
** non-template and narrowed to `Alloc`, `Free` and `Ptr`. */
class TFixedIHeapClass
{
	public:
		TFixedIHeapClass(void) : ActiveCount(0) {
			for (int index = 0; index < TERRAIN_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}

		/* Defined in `tdata.h` after `TerrainTypeClass` is complete. */
		TerrainTypeClass * Alloc(void);
		int Free(TerrainTypeClass * pointer);

		/* `HEAP.H:188`, body verbatim. */
		TerrainTypeClass * Ptr(int index) const {return((TerrainTypeClass *)ActivePointers[index]);}

		int Count(void) const {return(ActiveCount);}

	private:
		TerrainHeapStorage Storage;
		bool FreeFlag[TERRAIN_HEAP_CAPACITY];
		TerrainTypeClass * ActivePointers[TERRAIN_HEAP_CAPACITY];
		int ActiveCount;
};

/* `EXTERNS.H` (`TerrainTypes`). */
extern TFixedIHeapClass TerrainTypes;

/* The recorder state the harness reads (`tdatastub.cpp`). */
extern int TdataRadarCalls;
extern int TdataRadarShape[32];
extern int TdataRadarNum[32];
extern int TdataRadarFrames[32];
extern int TdataRadarZoom[32];
extern int TdataCreateCalls;
extern int TdataCreateType[32];
extern int TdataCreateCell[32];

/* The MSVC CRT `char` case-insensitive compare `From_Name` calls. */
int stricmp(char const *a, char const *b);

#endif

#include <stdint.h>
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The closure `TIBERIANDAWN/TDATA.CPP` needs from the object model.
//
// TDATA.CPP includes `function.h`, the umbrella that pulls in the whole object
// model. Measured with `tools/measure_units.py --defines shipped
// TIBERIANDAWN/TDATA.CPP`: 784 own live lines and the class set
// `['Clump1Class', ..., 'HouseClass', 'MixFileClass', 'ObjectClass',
// 'ObjectTypeClass', 'Rock1Class', ..., 'TerrainClass', 'TerrainTypeClass',
// 'Tree1Class', ...]`. `TerrainTypeClass` is the module; the other names are
// reached collaborators, flattened here to the surface the unit actually reads
// or calls:
//
//   * `AbstractTypeClass` (`TYPE.H:232-270`) and `ObjectTypeClass`
//     (`TYPE.H:272-365`) are its base classes; their shipped bodies are in
//     `tdata.h` (`ABSTRACT.CPP:96-102`, `OBJECT.CPP:113-139`).
//   * `TerrainType` (`DEFINES.H:1338-1375`) and `ArmorType`
//     (`DEFINES.H:2044-2055`), verbatim.
//   * `TheaterType` / `TheaterDataType` / `Theaters` / `LastTheater`
//     (`DEFINES.H:1987-2008`, `CONST.CPP:282-287`, `EXTERNS.H:403`): the
//     shipped theater suffixes `Init` builds its file names from, and the
//     `THEATERF_*` masks the table entries spell.
//   * `MixFileClass::Retrieve` (`MIXFILE.H:56`): asset I/O, flattened to a
//     deterministic name token (FNV-1a, forced odd) that both halves compute.
//   * `Get_Radar_Icon` (`FUNCTION.H:359`): the radar-icon renderer. The icon
//     is imagery, not this unit's arithmetic, so the flattened body records
//     its arguments and answers NULL; the shipped `delete[]` of the previous
//     icon is then never reached. The recorder still pins the exact shape,
//     frame and zoom the unit asks for.
//   * `TerrainClass` (`TERRAIN.H:46`) and `ObjectClass`: `Create_And_Place`
//     and `Create_One_Of` construct a transitory terrain object. The shipped
//     constructor's map placement is `TERRAIN.CPP`, not this unit, so the
//     stub records the type and cell it was handed and returns a stable
//     object.
//   * `IsTheaterShape` (`EXTERNS.H:399`), `_makepath` / `_MAX_FNAME` /
//     `_MAX_EXT` / `_MAX_PATH` (the MSVC CRT path helper), `XYP_COORD`
//     (`FUNCTION.H:738`, the shipped pixel-to-coordinate composition) and
//     `stricmp`, the MSVC CRT case-insensitive compare `From_Name` uses.
//
// Declared reductions (both halves compile this same file):
//
//   1. `MixFileClass::Retrieve` returns the FNV-1a name token, not an image.
//   2. `Get_Radar_Icon` records its arguments and returns NULL, so the
//      theater `Init` stores a null icon instead of rendering one.
#ifndef TDATASTUB_TD_H
#define TDATASTUB_TD_H

#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

/* MSVC's `<stdlib.h>` path limits; the shipped `fullname` is their sum. */
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define _MAX_PATH 260

/* `DEFINES.H:269-279`: the Tiberian Dawn map is 64 by 64 cells, and the
** occupation list ends with `REFRESH_EOL`. */
#define MAP_CELL_W 64
#define MAP_CELL_H 64
#define REFRESH_EOL 32767

/* `DISPLAY.H:42-52`: the pixel/lepton ratios `XYP_COORD` divides by. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24
#define ICON_LEPTON_W 256
#define ICON_LEPTON_H 256
#define CELL_PIXEL_W ICON_PIXEL_W
#define CELL_PIXEL_H ICON_PIXEL_H

/* `CONQUER.H:28`, `:38`: the table's translated names. */
#define TXT_ROCK 28
#define TXT_TREE 38
#define TXT_BLOSSOM_TREE 635

/* `FUNCTION.H:738`, verbatim: the pixel components become the coordinate's
** two lepton halves with the shipped truncating division. */
#define XYP_COORD(x,y)	(cnc_ulong)(((x)*ICON_LEPTON_W)/CELL_PIXEL_W + ((((y)*ICON_LEPTON_H)/CELL_PIXEL_H)<<16))

/* `DEFINES.H:543,557`: the shipped `unsigned long` is four bytes on the
** game's 32-bit targets; it is pinned here so the coordinate union's two
** 16-bit halves are the shipped ones. */
typedef uint32_t COORDINATE;
typedef int16_t CELL;
typedef uint16_t LEPTON;

/* `DEFINES.H:2044-2055`, verbatim. */
typedef enum ArmorType : unsigned char {
	ARMOR_NONE,
	ARMOR_WOOD,
	ARMOR_ALUMINUM,
	ARMOR_STEEL,
	ARMOR_CONCRETE,

	ARMOR_COUNT
} ArmorType;

/* `DEFINES.H:1338-1375`, verbatim. */
typedef enum TerrainType : char {
	TERRAIN_NONE=-1,
	TERRAIN_TREE1,
	TERRAIN_TREE2,
	TERRAIN_TREE3,
	TERRAIN_TREE4,
	TERRAIN_TREE5,
	TERRAIN_TREE6,
	TERRAIN_TREE7,
	TERRAIN_TREE8,
	TERRAIN_TREE9,
	TERRAIN_TREE10,
	TERRAIN_TREE11,
	TERRAIN_TREE12,
	TERRAIN_TREE13,
	TERRAIN_TREE14,
	TERRAIN_TREE15,
	TERRAIN_TREE16,
	TERRAIN_TREE17,
	TERRAIN_TREE18,
	TERRAIN_BLOSSOMTREE1,
	TERRAIN_BLOSSOMTREE2,
	TERRAIN_CLUMP1,
	TERRAIN_CLUMP2,
	TERRAIN_CLUMP3,
	TERRAIN_CLUMP4,
	TERRAIN_CLUMP5,
	TERRAIN_ROCK1,
	TERRAIN_ROCK2,
	TERRAIN_ROCK3,
	TERRAIN_ROCK4,
	TERRAIN_ROCK5,
	TERRAIN_ROCK6,
	TERRAIN_ROCK7,

	TERRAIN_COUNT,
	TERRAIN_FIRST=0
} TerrainType;

inline TerrainType operator++(TerrainType &n) { n = (TerrainType)(((int)n)+1); return n; }
inline TerrainType operator++(TerrainType &n, int) { TerrainType old = n; n = (TerrainType)(((int)n)+1); return old; }

/* `DEFINES.H:655-670`, verbatim. */
typedef enum HousesType : char {
	HOUSE_NONE=-1,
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

	HOUSE_COUNT,
	HOUSE_FIRST=HOUSE_GOOD
} HousesType;

/* `DEFINES.H:1987-1996`, verbatim. */
typedef enum TheaterType : char {
	THEATER_NONE=-1,
	THEATER_DESERT,
	THEATER_JUNGLE,
	THEATER_TEMPERATE,
	THEATER_WINTER,

	THEATER_COUNT,
	THEATER_FIRST=0
} TheaterType;

/* `DEFINES.H:2000-2003`. */
#define THEATERF_DESERT (1<<THEATER_DESERT)
#define THEATERF_JUNGLE (1<<THEATER_JUNGLE)
#define THEATERF_TEMPERATE (1<<THEATER_TEMPERATE)
#define THEATERF_WINTER (1<<THEATER_WINTER)

/* `DEFINES.H:2006-2008`. */
typedef struct TheaterDataType {
	char Name[16];
	char Root[10];
	char Suffix[4];
} TheaterDataType;

/* `EXTERNS.H:387`, `:403`; `CONST.CPP:282-287` carries the shipped values. */
extern TheaterDataType const Theaters[THEATER_COUNT];
extern TheaterType LastTheater;

/* `EXTERNS.H:399`. */
extern bool IsTheaterShape;

/* `FUNCTION.H:359`, the four-argument Tiberian Dawn spelling. */
void const *Get_Radar_Icon(void const *shapefile, int shapenum, int frames, int zoomfactor);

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

/* `MIXFILE.H:56`'s static `Retrieve`, flattened. The returned token is the
** FNV-1a hash of the filename, forced odd so it can never be null; it is not
** a real image and is never dereferenced. */
class MixFileClass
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

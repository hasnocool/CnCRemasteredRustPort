// The closure `TIBERIANDAWN/SDATA.CPP` needs from the object model.
//
// SDATA.CPP includes `function.h`, the umbrella that pulls in the whole object
// model. Measured with `tools/measure_units.py --defines shipped
// TIBERIANDAWN/SDATA.CPP`: 203 own live lines and the class set
// `['HouseClass', 'MixFileClass', 'ObjectClass', 'ObjectTypeClass',
// 'SmudgeClass', 'SmudgeTypeClass']`. `SmudgeTypeClass` is the module; the
// other names are reached collaborators, flattened here to the surface the
// unit actually reads or calls:
//
//   * `AbstractTypeClass` (`TYPE.H:232-270`) and `ObjectTypeClass`
//     (`TYPE.H:272-365`) are its base classes; their shipped bodies are in
//     `sdata.h` (`ABSTRACT.CPP:96-102`, `OBJECT.CPP:113-139`).
//   * `SmudgeType` (`DEFINES.H:1386-1404`) and `ArmorType`
//     (`DEFINES.H:2044-2055`), verbatim.
//   * `TheaterType` / `TheaterDataType` / `Theaters` / `LastTheater`
//     (`DEFINES.H:1987-2008`, `CONST.CPP:282-287`, `EXTERNS.H:403`): the
//     shipped theater suffixes `Init` builds its file names from.
//   * `MixFileClass::Retrieve` (`MIXFILE.H:56`): asset I/O, flattened to a
//     deterministic name token (FNV-1a, forced odd) that both halves compute.
//   * `SmudgeClass` (`SMUDGE.H`) and `ObjectClass`: `Create_And_Place` and
//     `Create_One_Of` construct a transitory smudge. The constructor's map
//     marking is not this unit's arithmetic, so the stub records the type and
//     coordinate it was handed and returns a stable object.
//   * `CC_Draw_Shape` / `IsTheaterShape` (`FUNCTION.H:547`, `EXTERNS.H:452`)
//     and `WindowNumberType` / `SHAPE_WIN_REL` (`DEFINES.H:2056-2067`,
//     `WIN32LIB/SHAPE.H:71`): the draw recorder.
//   * `Cell_Coord` (`INLINE.H:449-459`) and `COORDINATE`/`CELL`/`LEPTON`
//     (`DEFINES.H:529-557`): the coordinate helpers.
//   * `_makepath` / `_MAX_FNAME` / `_MAX_EXT` / `_MAX_PATH`: the MSVC CRT path
//     helper.
//   * `stricmp`, the MSVC CRT case-insensitive compare `From_Name` uses.
#ifndef SDATASTUB_TD_H
#define SDATASTUB_TD_H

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

/* `DISPLAY.H:42-43`. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24

/* `CONQUER.H:86-87`, `:244`; the table's translated names. */
#define TXT_CRATER 70
#define TXT_SCORCH 71
#define TXT_BIB 228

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

/* `DEFINES.H:1386-1404`, verbatim. */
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

inline SmudgeType operator++(SmudgeType &n) { n = (SmudgeType)(((int)n)+1); return n; }
inline SmudgeType operator++(SmudgeType &n, int) { SmudgeType old = n; n = (SmudgeType)(((int)n)+1); return old; }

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

/* `DEFINES.H:2006-2008`. */
typedef struct TheaterDataType {
	char Name[16];
	char Root[10];
	char Suffix[4];
} TheaterDataType;

/* `EXTERNS.H:387`, `:403`; `CONST.CPP:282-287` carries the shipped values. */
extern TheaterDataType const Theaters[THEATER_COUNT];
extern TheaterType LastTheater;

/* `DEFINES.H:2056-2067`, verbatim. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN,
	WINDOW_ERROR,
	WINDOW_TACTICAL,
	WINDOW_MENU,
	WINDOW_SIDEBAR,
	WINDOW_EDITOR,
	WINDOW_CUSTOM,
	WINDOW_VIRTUAL
} WindowNumberType;

/* `WIN32LIB/SHAPE.H:71`. */
enum {
	SHAPE_WIN_REL = 0x0010
};

/* `EXTERNS.H:452`. */
extern bool IsTheaterShape;

/* `FUNCTION.H:547`, the six-argument Tiberian Dawn spelling. */
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, int flags);

/* `INLINE.H:449-459`: the shipped `Cell_Coord` composition, reduced to the
** two 16-bit halves of the coordinate union (`DEFINES.H:543-557`). */
inline COORDINATE Cell_Coord(CELL cell)
{
	return (COORDINATE)((((cell & 0x0FC0) << 2) | 0x80) << 16)
		| (COORDINATE)(((((cell & 0x003F) << 1) + 1) << 7) & 0xFFFF);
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

/* The reached base of `SmudgeClass`. The unit only returns the pointer it is
** handed, so the base carries no state. */
class ObjectClass
{
	public:
		ObjectClass(void) {}
};

/* `SMUDGE.H`'s transitory object, de-virtualised to the constructor the two
** creation routines call. `sdatastub.cpp` carries the recorder body. */
class SmudgeClass : public ObjectClass
{
	public:
		SmudgeType Type;
		COORDINATE Pos;

		SmudgeClass(SmudgeType type, COORDINATE pos=0xFFFFFFFFUL);
};

/* The recorder state the harness reads (`sdatastub.cpp`). */
extern int SdataDrawCalls;
extern int SdataDrawShape[32];
extern int SdataDrawNum[32];
extern int SdataDrawX[32];
extern int SdataDrawY[32];
extern int SdataDrawWindow[32];
extern int SdataDrawFlags[32];
extern int SdataDrawTheater[32];
extern int SdataCreateCalls;
extern int SdataCreateType[32];
extern unsigned int SdataCreateCoord[32];

/* The MSVC CRT `char` case-insensitive compare `From_Name` calls. */
int stricmp(char const *a, char const *b);

#endif

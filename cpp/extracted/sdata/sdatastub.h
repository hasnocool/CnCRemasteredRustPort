// The closure `REDALERT/SDATA.CPP` needs from the object model.
//
// SDATA.CPP includes `function.h`, the umbrella that pulls in the whole object
// model. Measured with `tools/measure_units.py --defines shipped
// REDALERT/SDATA.CPP`: 234 own live lines and the class set
// `['HouseClass', 'ObjectClass', 'ObjectTypeClass', 'SmudgeClass',
// 'SmudgeTypeClass']`. `SmudgeTypeClass` is the module; the other names are
// reached collaborators, flattened here to the surface the unit actually reads
// or calls:
//
//   * `AbstractTypeClass` (`TYPE.H:44-107`) and `ObjectTypeClass`
//     (`TYPE.H:180-267`) are its base classes; their shipped bodies are in
//     `sdata.h` (`ABSTRACT.CPP:131-138`, `OBJECT.CPP:2173-2204`).
//   * `RTTIType` (`DEFINES.H:421-456`), `SmudgeType` (`DEFINES.H:2216-2236`),
//     `ArmorType` (`DEFINES.H:2758-2767`) and `HousesType`
//     (`DEFINES.H:655-680`), verbatim.
//   * `TheaterType` / `TheaterDataType` / `Theaters` / `LastTheater`
//     (`DEFINES.H:2946-2969`, `CONST.CPP:649-653`, `EXTERNS.H:387`, `:438`):
//     the shipped theater suffixes `Init` builds its file names from.
//   * `TFixedIHeapClass<SmudgeTypeClass>` (`HEAP.H:171-193`,
//     `HEAP.CPP:222-293`, `:446-478`): the surface the unit reaches -- the
//     default constructor, `Alloc`, `Free` and `Ptr`. `Init_Heap` copies the
//     fifteen static records onto it.
//   * `MFCD::Retrieve` (`EXTERNS.H:62`, `MIXFILE.H:56`): asset I/O, flattened
//     to a deterministic name token (FNV-1a, forced odd).
//   * `SmudgeClass` (`SMUDGE.H`) and `ObjectClass`: the transitory object the
//     two creation routines construct; the stub records the type and
//     coordinate and returns a stable object.
//   * `CC_Draw_Shape` / `IsTheaterShape` (`FUNCTION.H:547`, `EXTERNS.H:452`)
//     and `WindowNumberType` / `SHAPE_WIN_REL` (`DEFINES.H:3015-3027`,
//     `WIN32LIB/SHAPE.H:70`): the draw recorder.
//   * `Cell_Coord` (`INLINE.H:449-459`) and `COORDINATE`/`CELL`/`LEPTON`
//     (`DEFINES.H:529-557`): the coordinate helpers.
//   * `_makepath` / `_MAX_FNAME` / `_MAX_EXT` / `_MAX_PATH`: the MSVC CRT path
//     helper.
//   * `stricmp`, the MSVC CRT case-insensitive compare `From_Name` uses.
#ifndef SDATASTUB_H
#define SDATASTUB_H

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

/* `DISPLAY.H:42-43`. */
#define ICON_PIXEL_W 24
#define ICON_PIXEL_H 24

/* `CONQUER.H:65-66`, `:187`; the table's translated names. */
#define TXT_CRATER 49
#define TXT_SCORCH 50
#define TXT_BIB 171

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

/* `DEFINES.H:2216-2236`, verbatim. */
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

/* `DEFINES.H:655-680`, verbatim. */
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

/* `DEFINES.H:2964-2969`. */
typedef struct TheaterDataType {
	char Name[16];
	char Root[10];
	char Suffix[4];
} TheaterDataType;

/* `EXTERNS.H:387`, `:438`; `CONST.CPP:649-653` carries the shipped values. */
extern TheaterDataType const Theaters[THEATER_COUNT];
extern TheaterType LastTheater;

/* `DEFINES.H:3015-3027`, verbatim. */
typedef enum WindowNumberType : unsigned char {
	WINDOW_MAIN,
	WINDOW_ERROR,
	WINDOW_TACTICAL,
	WINDOW_MENU,
	WINDOW_SIDEBAR,
	WINDOW_EDITOR,
	WINDOW_PARTIAL,
	WINDOW_CUSTOM,
	WINDOW_VIRTUAL
} WindowNumberType;

/* `WIN32LIB/SHAPE.H:70`. */
enum {
	SHAPE_WIN_REL = 0x0010
};

/* `EXTERNS.H:452`. */
extern bool IsTheaterShape;

/* `FUNCTION.H:547`, the seven-argument Red Alert spelling; the shipped call
** site omits the fading remap. */
void CC_Draw_Shape(void const * shapefile, int shapenum, int x, int y,
	WindowNumberType window, int flags, void const * fadingdata = 0);

/* `INLINE.H:449-459`: the shipped `Cell_Coord` composition. `CELL_COMPOSITE`
** packs `X:7` then `Y:7`; the coordinate union puts `X` low and `Y` high on
** the little-endian targets, each a `(cell << 8) | 128` lepton word. */
inline COORDINATE Cell_Coord(CELL cell)
{
	unsigned int x = (unsigned int)cell & 0x7F;
	unsigned int y = ((unsigned int)cell >> 7) & 0x7F;
	return (((y << 8) | 0x80) << 16) | ((x << 8) | 0x80);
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
** lookup. The returned token is the FNV-1a hash of the filename, forced odd
** so it can never be null; it is not a real image and is never dereferenced. */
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

		SmudgeClass(SmudgeType type, COORDINATE pos=0xFFFFFFFFUL,
			HousesType house=HOUSE_NONE);
};

class SmudgeTypeClass;

/* `HEAP.H:171-193`'s `TFixedIHeapClass<SmudgeTypeClass>`, spelled
** non-template and narrowed to `Alloc`, `Free` and `Ptr`. The shipped block
** is sized by `Set_Heap(SMUDGE_COUNT)`; the bounded slots below replace the
** free-store block and keep the shipped allocation order. */
enum {
	SMUDGE_HEAP_CAPACITY = 32,
	SMUDGE_HEAP_SLOT = 512
};

union SmudgeHeapStorage {
	unsigned char Bytes[SMUDGE_HEAP_CAPACITY * SMUDGE_HEAP_SLOT];
	void * Alignment;
};

class TFixedIHeapClass
{
	public:
		TFixedIHeapClass(void) : ActiveCount(0) {
			for (int index = 0; index < SMUDGE_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}

		/* Defined in `sdata.h` after `SmudgeTypeClass` is complete. */
		SmudgeTypeClass * Alloc(void);
		int Free(SmudgeTypeClass * pointer);

		/* `HEAP.H:188`, body verbatim. */
		SmudgeTypeClass * Ptr(int index) const {return((SmudgeTypeClass *)ActivePointers[index]);}

		int Count(void) const {return(ActiveCount);}

	private:
		SmudgeHeapStorage Storage;
		bool FreeFlag[SMUDGE_HEAP_CAPACITY];
		SmudgeTypeClass * ActivePointers[SMUDGE_HEAP_CAPACITY];
		int ActiveCount;
};

/* `EXTERNS.H:234` (`SmudgeTypes`). */
extern TFixedIHeapClass SmudgeTypes;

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

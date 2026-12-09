// The closure `hdata.cpp` needs from the object model -- the Tiberian Dawn
// copy.
//
// `TIBERIANDAWN/HDATA.CPP` includes `function.h`, the umbrella that pulls in
// the whole object model. Measured: the unit is 188 own live lines, its class
// set is `['HouseTypeClass']`, and its own bodies are the ten house type
// constructors' single constructor, `From_Name`, `One_Time` and
// `As_Reference` (plus the ten static house objects and the `Pointers` table).
//
// `HouseTypeClass` has no base class: `TYPE.H:137-225` is the whole
// declaration, carried verbatim in `hdata.h`. What the unit reaches from the
// umbrella is only the two enumerations its members and calls spell, the four
// text ids its static objects pass, and the seven remap tables it points at:
//
//   * `HousesType` (`DEFINES.H:655-670`), verbatim: `HOUSE_NONE` is -1,
//     `HOUSE_GOOD`..`HOUSE_MULTI6` are 0..9, `HOUSE_COUNT` is 10 and
//     `HOUSE_FIRST` is `HOUSE_GOOD`.
//   * `PlayerColorType` (`DEFINES.H:685-697`), verbatim: `REMAP_NONE` is -1
//     and `REMAP_GOLD`..`REMAP_BLUE` are 0..5.
//   * `TXT_GDI` = 33, `TXT_NOD` = 34, `TXT_CIVILIAN` = 35 and `TXT_JP` = 36
//     (`CONQUER.H:49-52`).
//   * `RemapGold`..`RemapNone` are the seven 256-byte tables of
//     `CONST.CPP:294-427`; the unit only stores their addresses, and
//     `hdatastub.cpp` carries the shipped bytes so the harness can compare the
//     selected table exactly.
//   * `stricmp` is the MSVC CRT case-insensitive compare `From_Name` uses;
//     `hdatastub.cpp` supplies the shipped semantics.
#ifndef HDATASTUB_H
#define HDATASTUB_H

#include <stdint.h>
#include <string.h>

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

/* `DEFINES.H:685-697`, verbatim. */
typedef enum PlayerColorType : char {
	REMAP_NONE = -1,
	REMAP_GOLD,
	REMAP_FIRST=REMAP_GOLD,
	REMAP_LTBLUE,
	REMAP_RED,
	REMAP_GREEN,
	REMAP_ORANGE,
	REMAP_BLUE,
	REMAP_LAST=REMAP_BLUE,

	REMAP_COUNT
} PlayerColorType;

/* `CONQUER.H:49-52`. */
#define TXT_GDI                  	33 	// Global Defense Initiative
#define TXT_NOD                  	34 	// Brotherhood of Nod
#define TXT_CIVILIAN             	35 	// Civilian
#define TXT_JP                   	36 	// Containment Team

/* `EXTERNS.H:338-344`; the shipped definitions are `CONST.CPP:294-427`. */
extern unsigned char const RemapGreen[256];
extern unsigned char const RemapBlue[256];
extern unsigned char const RemapOrange[256];
extern unsigned char const RemapNone[256];
extern unsigned char const RemapGold[256];
extern unsigned char const RemapRed[256];
extern unsigned char const RemapLtBlue[256];

/* The MSVC CRT `char` case-insensitive compare `From_Name` calls. */
int stricmp(char const *a, char const *b);

#endif

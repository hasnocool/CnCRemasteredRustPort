// The closure `REDALERT/HDATA.CPP` needs from the object model.
//
// HDATA.CPP includes `function.h`, the umbrella that pulls in the whole object
// model. Measured with `tools/measure_units.py --defines shipped
// REDALERT/HDATA.CPP`: 271 own live lines and the `*Class` set
// `['AbstractTypeClass', 'CCINIClass', 'HouseTypeClass']`. `HouseTypeClass`
// derives from `AbstractTypeClass`, whose shipped constructor and fields are
// carried in `hdata.h`. What the umbrella supplied is:
//
//   * `RTTIType` (`DEFINES.H:420-445`); `RTTI_HOUSETYPE` is 12.
//   * `HousesType` (`DEFINES.H:655-680`), verbatim: `HOUSE_SPAIN`..`MULTI8`
//     are 0..19 and `HOUSE_COUNT` is 20.
//   * `PlayerColorType` (`DEFINES.H:1227-1242`), verbatim.
//   * `TXT_*` (`CONQUER.H:37-38`, `:385-392`, `:474-475`).
//   * `fixed` (`FIXED.H`): a 16.16 signed 32-bit value.
//   * `RemapControlType`/`ColorRemaps` (`DEFINES.H:3498-3512`,
//     `EXTERNS.H:165`). The unit only stores the selected `RemapTable`
//     address, so the stub's table pointer stands in for the 256-byte array
//     the real `GLOBALS.CPP` fills from the palette.
//   * `TFixedIHeapClass<HouseTypeClass>` (`HEAP.H:171-190`): the reached
//     surface is `Alloc`, `Free` and `Ptr`. `hdatastub.cpp` carries the
//     bounded storage (the shipped block is sized by `Set_Heap(HOUSE_COUNT)`).
//   * `CCINIClass` (`CCINI.H:49`): `Is_Present` (`INI.H:73`) and `Get_Fixed`
//     (`INI.CPP:736-765`). The database is a flat section/entry/value table;
//     the INI file parser is not this unit's body.
//   * `stricmp`, the MSVC CRT case-insensitive compare `From_Name` uses.
#ifndef HDATASTUB_H
#define HDATASTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

/* MSVC's `<stdlib.h>` path limits. Red Alert's `HouseTypeClass::Suffix` is
** `char[_MAX_EXT]`, so the shipped field is 256 bytes on the Win32 build. */
#define _MAX_EXT 256

/* `DEFINES.H:420-445`, up to the one constant the unit passes. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE = 0,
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
	RTTI_HOUSETYPE
} RTTIType;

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

/* `DEFINES.H:1227-1242`, verbatim. */
typedef enum PlayerColorType : char {
	PCOLOR_NONE = -1,
	PCOLOR_GOLD,
	PCOLOR_LTBLUE,
	PCOLOR_RED,
	PCOLOR_GREEN,
	PCOLOR_ORANGE,
	PCOLOR_BLUE,
	PCOLOR_GREY,
	PCOLOR_BROWN,
	PCOLOR_TYPE,
	PCOLOR_REALLY_BLUE,
	PCOLOR_DIALOG_BLUE,

	PCOLOR_COUNT,
	PCOLOR_FIRST=0,
	PCOLOR_LAST=PCOLOR_COUNT-1
} PlayerColorType;

/* `CONQUER.H`. */
#define TXT_CIVILIAN 21
#define TXT_JP 22
#define TXT_ENGLAND 369
#define TXT_GERMANY 370
#define TXT_SPAIN 371
#define TXT_USSR 372
#define TXT_UKRAINE 373
#define TXT_GREECE 374
#define TXT_FRANCE 375
#define TXT_TURKEY 376
#define TXT_GOODGUY 458
#define TXT_BADGUY 459

/* `FIXED.H`: a signed 16.16 fixed-point value. */
typedef int32_t fixed;

/* `DEFINES.H:3498-3512`. `RemapTable` is the address the unit stores; the
** real 256-byte array is filled by `GLOBALS.CPP`, which is not this unit. */
typedef struct RemapControlType {
	unsigned char BrightColor;
	unsigned char Color;
	unsigned char const * RemapTable;
	unsigned char FontRemap[16];
	unsigned char Shadow;
	unsigned char Background;
	unsigned char Corners;
	unsigned char Highlight;
	unsigned char Box;
	unsigned char Bright;
	unsigned char Underline;
	unsigned char Bar;
} RemapControlType;

/* `EXTERNS.H:165`. */
extern RemapControlType ColorRemaps[PCOLOR_COUNT];

/* `CCINI.H:49`'s `CCINIClass`, narrowed to the readers `Read_INI` reaches.
** The flat table is the harness's INI database; the shipped file parser is
** not this unit's body. */
class CCINIClass
{
	public:
		struct Entry {
			char Section[32];
			char Name[32];
			fixed Value;
		};

		Entry Entries[64];
		int Count;

		CCINIClass(void) : Count(0) {}

		/* Harness setup, replacing a matching entry or appending. */
		bool Put_Fixed(char const * section, char const * entry, fixed value) {
			for (int index = 0; index < Count; index++) {
				if (strcmp(Entries[index].Section, section) == 0
					&& strcmp(Entries[index].Name, entry) == 0) {
					Entries[index].Value = value;
					return(true);
				}
			}
			if (Count >= 64) return(false);
			strncpy(Entries[Count].Section, section, sizeof(Entries[0].Section)-1);
			Entries[Count].Section[sizeof(Entries[0].Section)-1] = '\0';
			strncpy(Entries[Count].Name, entry, sizeof(Entries[0].Name)-1);
			Entries[Count].Name[sizeof(Entries[0].Name)-1] = '\0';
			Entries[Count].Value = value;
			Count++;
			return(true);
		}

		Entry const * Find_Entry(char const * section, char const * entry) const {
			for (int index = 0; index < Count; index++) {
				if (strcmp(Entries[index].Section, section) == 0) {
					if (entry == NULL || strcmp(Entries[index].Name, entry) == 0) {
						return(&Entries[index]);
					}
				}
			}
			return(NULL);
		}

		/* `INI.H:73`, body verbatim. */
		bool Is_Present(char const * section, char const * entry = 0) const {
			if (entry == 0) return(Find_Entry(section, 0) != 0);
			return(Find_Entry(section, entry) != 0);
		}

		/* `INI.CPP:736-765`: an absent entry keeps the default. The stored
		** value is already a fixed word, the INI parse being a seam. */
		fixed Get_Fixed(char const * section, char const * entry, fixed defvalue) const {
			Entry const * found = Find_Entry(section, entry);
			if (found) return(found->Value);
			return(defvalue);
		}
};

class HouseTypeClass;

/* `HEAP.H:171-190`'s `TFixedIHeapClass<HouseTypeClass>`, spelled
** non-template and narrowed to `Alloc`, `Free`, `Ptr`. The shipped block is
** sized by `Set_Heap(HOUSE_COUNT)`; the bounded slots below replace the
** free-store block and keep the shipped allocation order. */
enum {
	HOUSE_HEAP_CAPACITY = 32,
	HOUSE_HEAP_SLOT = 512
};

union HouseHeapStorage {
	unsigned char Bytes[HOUSE_HEAP_CAPACITY * HOUSE_HEAP_SLOT];
	void * Alignment;
};

class TFixedIHeapClass
{
	public:
		TFixedIHeapClass(void) : ActiveCount(0) {
			for (int index = 0; index < HOUSE_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}

		/* Defined in `hdata.h` after `HouseTypeClass` is complete. */
		HouseTypeClass * Alloc(void);
		int Free(HouseTypeClass * pointer);

		/* `HEAP.H:188`, body verbatim. */
		HouseTypeClass * Ptr(int index) const {return((HouseTypeClass *)ActivePointers[index]);}

		int Count(void) const {return(ActiveCount);}

	private:
		HouseHeapStorage Storage;
		bool FreeFlag[HOUSE_HEAP_CAPACITY];
		HouseTypeClass * ActivePointers[HOUSE_HEAP_CAPACITY];
		int ActiveCount;
};

/* `EXTERNS.H:224`. */
extern TFixedIHeapClass HouseTypes;

/* The MSVC CRT `char` case-insensitive compare `From_Name` calls. */
int stricmp(char const *a, char const *b);

#endif

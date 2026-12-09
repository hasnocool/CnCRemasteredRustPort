// The closure `bbdata.cpp` needs -- the Red Alert copy.
//
// `REDALERT/BBDATA.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: 110 own live lines, and the class set is
// `['BulletTypeClass', 'CCINIClass', 'ObjectTypeClass']`. `BulletTypeClass`
// is the module; the other two are foreign collaborators whose reached members
// are flattened here, de-virtualised the way `warheadstub.h` flattens
// `TFixedIHeapClass` and `CCINIClass`:
//
//   * `ObjectTypeClass` (`TYPE.H:180-267`) -- `BulletTypeClass`'s base. Only
//     the members the unit reaches are carried: the shipped constructor
//     (`OBJECT.CPP:2173-2204`, which itself calls `AbstractTypeClass`
//     (`ABSTRACT.CPP:131-138`)), the `AbstractTypeClass` fields and `Name()`
//     (`TYPE.H:44-107`), and the `ObjectTypeClass` fields up to `RadarIcon`
//     (`TYPE.H:180-260`). The base's virtuals (`Max_Pips`, `Dimensions`,
//     `Create_And_Place`, ...) are not reached by this unit and are gone.
//     The eight one-bit flags and the derived nineteen are spelled exactly as
//     the shipped `unsigned :1` fields so the declaration order, and the
//     constructor's write order, stay the shipped ones.
//   * `RTTIType` (`DEFINES.H:420-445`): the shipped enumeration up to the one
//     constant this unit passes, `RTTI_BULLETTYPE`; `BULLETTYPE` is the ninth
//     enumerator (index 8) in the shipped order.
//   * `BulletType` (`DEFINES.H:1334-1360`), verbatim: `BULLET_NONE=-1` and
//     `BULLET_COUNT` 18.
//   * `ArmorType` (`DEFINES.H:2758-2767`): `ARMOR_NONE` is the constructor's
//     base default and `MaxStrength`/`Armor` are part of the layout.
//   * `TFixedIHeapClass<BulletTypeClass>` (`HEAP.H:171-193`, `HEAP.CPP:222-293`,
//     `:446-478`): the surface `BBDATA.CPP` reaches -- the default
//     constructor, `ID`, `Alloc`, `Free` and `Ptr`. The shipped heap is a
//     free-store block sized by `Set_Heap(BULLET_COUNT)` (`INIT.CPP:255`);
//     here it is bounded storage of `BULLET_HEAP_CAPACITY` slots of
//     `BULLET_HEAP_SLOT` bytes (the block is allocation machinery, not this
//     unit's arithmetic). `Allocate`'s first-false-flag scan is
//     `BooleanVectorClass::First_False` (`VECTOR.H:371-382`) and `Free`'s tail
//     shift is `DynamicVectorClass::Delete` (`VECTOR.H:663-684`); the shipped
//     `FixedIHeapClass::Free` returning `false` after a successful free
//     (`HEAP.CPP:471-478`) is kept.
//   * `CCINIClass` (`CCINI.H:49`): the four inherited readers `Read_INI`
//     reaches -- `Is_Present` (`INI.H:73`), `Get_Int` (`INI.CPP:808-829`,
//     with the `$`/`h` hexadecimal forms), `Get_Bool` (`:1075-1097`) and
//     `Get_String` (`:981-1021`, including the forced terminator and the
//     `strtrim` of `MISCASM.CPP`). The database is a flat section/entry/value
//     table; the INI file parser is not this unit's body.
//   * `MFCD::Retrieve` (`EXTERNS.H:62`: `typedef MixFileClass<CCFileClass>
//     MFCD`, `MIXFILE.H:56`): in the shipped build this reads a shape from
//     the MIX archive. That is asset I/O, not this unit's arithmetic, so the
//     flattened `Retrieve` returns a non-null, name-derived token instead of
//     a real image (FNV-1a of the requested filename, forced odd). The token
//     is deterministic and identical in both languages, so the harness can
//     verify the exact `_makepath` name without a filesystem.
//   * `_makepath`/`_MAX_FNAME`/`_MAX_EXT`/`_MAX_PATH`: the MSVC CRT path
//     helper and its macros; `_makepath` keeps only the name+extension
//     assembly the shipped call uses.
//
// `One_Time` compiles the shipped `NDEBUG` branch (`SHIPPED_DEFINES` in
// `tools/measure_units.py` carries `NDEBUG`), which assigns `ImageData` from
// `MFCD::Retrieve(fullname)`; the debug `RawFileClass` branch is not part of
// the shipped build.
#ifndef BBDATASTUB_H
#define BBDATASTUB_H

#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

/* The MSVC CRT limits (`<stdlib.h>`): the shipped `GraphicName` is 256 bytes
** and the `_makepath` buffer 260. */
#define _MAX_FNAME 256
#define _MAX_EXT 256
#define _MAX_PATH 260

/* `CONQUER.H:16`; the base constructor's `fullname` argument. */
#define TXT_NONE 0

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

/* `DEFINES.H:420-445`, up to the constant this unit passes. `RTTI_BULLETTYPE`
** is the ninth enumerator in the shipped order, so its value is 8. */
typedef enum RTTIType : unsigned char {
	RTTI_NONE = 0,
	RTTI_AIRCRAFT,
	RTTI_AIRCRAFTTYPE,
	RTTI_ANIM,
	RTTI_ANIMTYPE,
	RTTI_BUILDING,
	RTTI_BUILDINGTYPE,
	RTTI_BULLET,
	RTTI_BULLETTYPE
} RTTIType;

/* `DEFINES.H:2758-2767`, verbatim. */
typedef enum ArmorType : unsigned char {
	ARMOR_NONE,			// Vulnerable to SA and HE.
	ARMOR_WOOD,			// Vulnerable to HE and Fire.
	ARMOR_ALUMINUM,	// Vulnerable to AP and SA.
	ARMOR_STEEL,		// Vulnerable to AP.
	ARMOR_CONCRETE,	// Vulnerable to HE and AP.

	ARMOR_COUNT,
	ARMOR_FIRST=0
} ArmorType;

/* `DEFINES.H:1334-1360`, verbatim. */
typedef enum BulletType : char {
	BULLET_NONE=-1,

	BULLET_INVISIBLE,
	BULLET_CANNON,
	BULLET_ACK,
	BULLET_TORPEDO,
	BULLET_FROG,
	BULLET_HEAT_SEEKER,
	BULLET_LASER_GUIDED,
	BULLET_LOBBED,
	BULLET_BOMBLET,
	BULLET_BALLISTIC,
	BULLET_PARACHUTE,
	BULLET_FIREBALL,
	BULLET_DOG,
	BULLET_CATAPULT,
	BULLET_AAMISSILE,
	BULLET_GPS_SATELLITE,
	BULLET_NUKE_UP,
	BULLET_NUKE_DOWN,

	BULLET_COUNT,
	BULLET_FIRST=0
} BulletType;

/* `MIXFILE.H:56`'s `Retrieve`, flattened. The returned token is the FNV-1a
** hash of the filename, forced odd so it can never be null; it is not a real
** image and is never dereferenced. */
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
		}
};

class CCINIClass;
class NoInitClass;

/* `TYPE.H:44-107`'s `AbstractTypeClass` flattened together with
** `TYPE.H:180-267`'s `ObjectTypeClass`: `BulletTypeClass` derives from the
** latter, which derives from the former. Only the reached fields and the
** shipped constructor bodies are kept.
**
** Shipped declaration order (and therefore the constructor's write order):
** `RTTI`, `ID`, `IniName[24]`, `FullName` (`TYPE.H:50-86`), then
** `GraphicName[256]`, the eight flags, `Armor`, `MaxStrength`, `ImageData`,
** `DimensionData`, `RadarIcon` (`TYPE.H:186-260`). */
class ObjectTypeClass
{
	public:
		RTTIType RTTI;
		int ID;
		char IniName[24];
		int FullName;

		char GraphicName[_MAX_FNAME];

		unsigned IsCrushable:1;
		unsigned IsStealthy:1;
		unsigned IsSelectable:1;
		unsigned IsLegalTarget:1;
		unsigned IsInsignificant:1;
		unsigned IsImmune:1;
		unsigned IsSentient:1;
		unsigned IsFootprint:1;

		ArmorType Armor;
		unsigned short MaxStrength;
		void const * ImageData;
		struct Rect * DimensionData;
		void const * RadarIcon;

		ObjectTypeClass(NoInitClass const &) {}

		ObjectTypeClass(	RTTIType rtti,
								int id,
								bool is_sentient,
								bool is_stealthy,
								bool is_selectable,
								bool is_legal_target,
								bool is_insignificant,
								bool is_immune,
								bool is_footprint,
								int fullname,
								char const * name
								);

		/* `TYPE.H:72`, body verbatim. */
		char const * Name(void) const {return(IniName);}
};

/* `TYPE.H:50-86` + `TYPE.H:186-260` + `OBJECT.CPP:2173-2204`: the two shipped
** constructor bodies in one, because the flattened base carries both. The
** `AbstractTypeClass` half is `ABSTRACT.CPP:131-138`; the `ObjectTypeClass`
** half is the shipped initialiser list and its `DimensionData = NULL`. */
inline ObjectTypeClass::ObjectTypeClass(
						RTTIType rtti,
						int id,
						bool is_sentient,
						bool is_stealthy,
						bool is_selectable,
						bool is_legal_target,
						bool is_insignificant,
						bool is_immune,
						bool is_footprint,
						int fullname,
						char const * name) :
	RTTI(rtti),
	ID(id),
	FullName(fullname),
	IsCrushable(false),
	IsStealthy(is_stealthy),
	IsSelectable(is_selectable),
	IsLegalTarget(is_legal_target),
	IsInsignificant(is_insignificant),
	IsImmune(is_immune),
	IsSentient(is_sentient),
	IsFootprint(is_footprint),
	Armor(ARMOR_NONE),
	MaxStrength(0),
	ImageData(0),
	DimensionData(0),
	RadarIcon(0)
{
	strncpy(IniName, name, sizeof(IniName));
	IniName[sizeof(IniName)-1] = '\0';
}

/* `CCINI.H:49`'s `CCINIClass`, flattened to the four readers `Read_INI`
** reaches. The database is a flat section/entry/value table; the shipped
** `INIClass` file parser is not this unit's body. */
class CCINIClass
{
	public:
		enum {MAX_BULLET_INI_ENTRIES = 32};

		struct BulletIniEntry {
			char const * Section;
			char const * Name;
			char const * Value;
		};

		BulletIniEntry Entries[MAX_BULLET_INI_ENTRIES];
		int Count;

		CCINIClass(void) : Count(0) {}

		/* Harness setup: `Put_String` replaces a matching entry and appends
		** otherwise, as the shipped database does. */
		bool Put_String(char const * section, char const * entry, char const * value) {
			for (int index = 0; index < Count; index++) {
				if (strcmp(Entries[index].Section, section) == 0
					&& strcmp(Entries[index].Name, entry) == 0) {
					Entries[index].Value = value;
					return true;
				}
			}
			if (Count >= MAX_BULLET_INI_ENTRIES) return false;
			Entries[Count].Section = section;
			Entries[Count].Name = entry;
			Entries[Count].Value = value;
			Count++;
			return true;
		}

		BulletIniEntry const * Find_Entry(char const * section, char const * entry) const {
			for (int index = 0; index < Count; index++) {
				if (strcmp(Entries[index].Section, section) == 0) {
					if (entry == NULL || strcmp(Entries[index].Name, entry) == 0) {
						return &Entries[index];
					}
				}
			}
			return NULL;
		}

		/* `INI.H:73`, body verbatim. */
		bool Is_Present(char const * section, char const * entry = 0) const {
			if (entry == 0) return(Find_Entry(section, 0) != 0);
			return(Find_Entry(section, entry) != 0);
		}

		/* `INI.CPP:808-829`. The shipped reader accepts `$`-prefixed and
		** `h`-suffixed hexadecimal as well as decimal; the format switch is
		** spelled here without `sscanf`. */
		int Get_Int(char const * section, char const * entry, int defvalue=0) const {
			if (section == NULL || entry == NULL) return(defvalue);
			BulletIniEntry const * entryptr = Find_Entry(section, entry);
			if (entryptr && entryptr->Value != NULL) {
				defvalue = Parse_Int(entryptr->Value);
			}
			return(defvalue);
		}

		static int Parse_Hex(char const * text, int count) {
			int value = 0;
			for (int index = 0; index < count && text[index]; index++) {
				char digit = text[index];
				int number;
				if (digit >= '0' && digit <= '9') number = digit - '0';
				else if (digit >= 'a' && digit <= 'f') number = digit - 'a' + 10;
				else if (digit >= 'A' && digit <= 'F') number = digit - 'A' + 10;
				else break;
				value = value * 16 + number;
			}
			return(value);
		}

		static int Parse_Int(char const * text) {
			if (*text == '$') {
				return(Parse_Hex(text + 1, 64));
			}
			int length = (int)strlen(text);
			if (length > 0 && (text[length-1] == 'h' || text[length-1] == 'H')) {
				return(Parse_Hex(text, length - 1));
			}
			return(atoi(text));
		}

		/* `INI.CPP:1075-1097`, body verbatim apart from the explicit
		** upper-case spelling of `toupper`. */
		bool Get_Bool(char const * section, char const * entry, bool defvalue=false) const {
			if (section == NULL || entry == NULL) return(defvalue);
			BulletIniEntry const * entryptr = Find_Entry(section, entry);
			if (entryptr && entryptr->Value != NULL) {
				switch (*entryptr->Value) {
					case 'Y': case 'y':
					case 'T': case 't':
					case '1':
						return(true);

					case 'N': case 'n':
					case 'F': case 'f':
					case '0':
						return(false);
				}
			}
			return(defvalue);
		}

		/* `INI.CPP:981-1021`, the present-entry path and the forced
		** terminator. The trailing `strtrim` is `MISCASM.CPP`'s; the trimmed
		** set is `isspace`. */
		int Get_String(char const * section, char const * entry, char const * defvalue, char * buffer, int size) const {
			if (section == NULL || entry == NULL) {
				if (buffer != NULL && size > 0) buffer[0] = '\0';
				return(0);
			}

			BulletIniEntry const * entryptr = Find_Entry(section, entry);
			if (entryptr) {
				if (entryptr->Value) {
					defvalue = entryptr->Value;
				}
			}

			if (buffer == NULL || !size) {
				return(0);
			} else if (defvalue == NULL) {
				buffer[0] = '\0';
				return(0);
			} else if (buffer == defvalue) {
				return((int)strlen(buffer));
			} else {
				strncpy(buffer, defvalue, (size_t)size);
				buffer[size-1] = '\0';

				int first = 0;
				while (buffer[first] && isspace(buffer[first])) first++;
				if (first) {
					int index = 0;
					while (buffer[first+index]) {
						buffer[index] = buffer[first+index];
						index++;
					}
					buffer[index] = '\0';
				}
				int last = (int)strlen(buffer) - 1;
				while (last >= 0 && isspace(buffer[last])) {
					buffer[last] = '\0';
					last--;
				}
				return((int)strlen(buffer));
			}
		}
};

/* The bounded heap storage. The shipped heap is a free-store block sized by
** `Set_Heap(BULLET_COUNT)`; here it is fixed storage so the closure needs no
** allocator. `BULLET_HEAP_SLOT` must be at least `sizeof(BulletTypeClass)`;
** the Rust test pins the translated layout against it. */
enum {
	BULLET_HEAP_CAPACITY = 18,
	BULLET_HEAP_SLOT = 512
};

union BulletHeapStorage {
	unsigned char Bytes[BULLET_HEAP_CAPACITY * BULLET_HEAP_SLOT];
	void * Alignment;
};

class BulletTypeClass;

/* `HEAP.H:171-193`'s `TFixedIHeapClass<BulletTypeClass>`, spelled
** non-template and narrowed to the reached surface. */
class TFixedIHeapClass
{
	public:
		TFixedIHeapClass(void) : ActiveCount(0), Size(BULLET_HEAP_SLOT) {
			for (int index = 0; index < BULLET_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}
		~TFixedIHeapClass(void) {}

		/* `HEAP.CPP:287-293`, body verbatim. */
		int ID(BulletTypeClass const * pointer) const {
			if (pointer && Size) {
				return((int)(((char const *)pointer - (char const *)Storage.Bytes) / Size));
			}
			return(-1);
		}

		/* `HEAP.CPP:222-234` + `:446-455`; the bounded slot replaces the
		** free-store block, and the first-false-flag scan is
		** `BooleanVectorClass::First_False` (`VECTOR.H:371-382`). */
		BulletTypeClass * Alloc(void) {
			if (ActiveCount < BULLET_HEAP_CAPACITY) {
				int index = -1;
				for (int scan = 0; scan < BULLET_HEAP_CAPACITY; scan++) {
					if (!FreeFlag[scan]) {
						index = scan;
						break;
					}
				}
				if (index != -1) {
					ActiveCount++;
					FreeFlag[index] = true;
					BulletTypeClass * pointer = (BulletTypeClass *)(Storage.Bytes + index * Size);
					ActivePointers[ActiveCount-1] = pointer;
					memset(pointer, 0, (size_t)Size);
					return(pointer);
				}
			}
			return(0);
		}

		/* `HEAP.CPP:253-267` + `:471-478`: the tail is shifted down as
		** `DynamicVectorClass::Delete` does (`VECTOR.H:663-684`), and the
		** shipped `return(false)` quirk is kept. */
		int Free(BulletTypeClass * pointer) {
			if (pointer && ActiveCount) {
				int index = ID(pointer);
				if (index >= 0 && index < BULLET_HEAP_CAPACITY) {
					if (FreeFlag[index]) {
						int oldcount = ActiveCount;
						ActiveCount--;
						FreeFlag[index] = false;
						for (int slot = 0; slot < oldcount; slot++) {
							if (ActivePointers[slot] == pointer) {
								for (int shift = slot; shift < ActiveCount; shift++) {
									ActivePointers[shift] = ActivePointers[shift+1];
								}
								break;
							}
						}
					}
				}
			}
			return(false);
		}

		/* `HEAP.H:189`, body verbatim. */
		BulletTypeClass * Ptr(int index) const {return (BulletTypeClass *)ActivePointers[index];}

		/* The heap state the harness reads. */
		int Count(void) const {return ActiveCount;}
		int Capacity(void) const {return BULLET_HEAP_CAPACITY;}

	private:
		BulletHeapStorage Storage;
		bool FreeFlag[BULLET_HEAP_CAPACITY];
		BulletTypeClass * ActivePointers[BULLET_HEAP_CAPACITY];
		int ActiveCount;
		int Size;
};

/* `TYPE.H:180`'s inert constructor argument. */
class NoInitClass {
	public:
		NoInitClass(void) {}
};

#endif

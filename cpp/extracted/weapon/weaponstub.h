// The closure `weapon.cpp` needs -- the Red Alert weapon table.
//
// `REDALERT/WEAPON.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: 109 own live lines, and the class set is
// `['BulletTypeClass', 'CCINIClass', 'TFixedIHeapClass', 'WarheadTypeClass',
// 'WeaponTypeClass']`. `WeaponTypeClass` is the module; the other four are
// foreign collaborators whose reached members are flattened here,
// de-virtualised the way `warheadstub.h` flattens `TFixedIHeapClass` and
// `CCINIClass`:
//
//   * `TFixedIHeapClass<WeaponTypeClass>` (`HEAP.H:171-193`): only the
//     surface `WEAPON.CPP` reaches -- `ID` (`HEAP.CPP:287-293`), `Alloc`
//     (`HEAP.CPP:222-234`, `:446-455`), `Free` (`HEAP.CPP:253-267`,
//     `:471-478`), `Ptr` (`HEAP.H:189`) and `Count` (`HEAP.H:55`). The
//     storage is bounded at `WEAPON_HEAP_CAPACITY` slots of
//     `WEAPON_HEAP_SLOT` bytes; the shipped free-store block is allocation
//     machinery, not this unit's arithmetic. `Allocate`'s first-false-flag
//     scan is `BooleanVectorClass::First_False` (`VECTOR.H:371-382`) over a
//     plain `bool[]`; `ActivePointers` is a plain pointer array whose
//     `Delete` shifts the tail down (`VECTOR.H:663-684`). The shipped
//     `FixedIHeapClass::Free` returns `false` after a successful free
//     (`HEAP.CPP:471-478`); that quirk is kept.
//   * `WarheadTypeClass` (`WARHEAD.H:43-114`) and `BulletTypeClass`
//     (`TYPE.H:1366-1524`) appear only through a pointer: the unit reads
//     `ID`, `Name()` and the two flags, and calls the two static lookups
//     whose bodies are `WARHEAD.CPP:140-146` and `BBDATA.CPP:248-251`. Their
//     reached fields and the bounded heaps that back the lookups are spelled
//     here; the rest of the two classes is not this unit's arithmetic.
//   * `fixed` (`FIXED.H:81-206`): only the 32-bit value, the integer and
//     numerator/denominator constructors, the ASCII constructor
//     (`FIXED.CPP:56-148`) and the integer multiply/conversion that
//     `Get_Lepton` reaches.
//   * `CCINIClass` (`CCINI.H:49`): `WeaponTypeClass::Read_INI` reads through
//     `Is_Present` (`INI.H:73`), `Get_Bool` (`INI.CPP:1075-1097`),
//     `Get_Int` (`INI.CPP:808-829`) and the typed readers
//     `Get_MPHType` (`CCINI.CPP:331-335`), `Get_Lepton`
//     (`CCINI.CPP:279-283`), `Get_VocType` (`CCINI.CPP:531-536`),
//     `Get_AnimType` (`CCINI.CPP:588-593`), `Get_WarheadType`
//     (`CCINI.CPP:725-737`) and `Get_BulletType` (`CCINI.CPP:842-854`).
//     They read a flat section/entry/value table with the shipped reader
//     semantics for a present entry; the INI file parser is not this unit's
//     body.
//
// The voc name table is a reached slice: `Voc_From_Name` scans
// `SoundEffectName` (`AUDIO.CPP:316-326`) and `Voc_Name` reads it
// (`AUDIO.CPP:345-349`). The six entries carried here are the shipped
// `VOC_GIRL_OKAY`..`VOC_ACKNOWL` prefix. `Anim_From_Name` is compiled out
// without `VIC` (`ANIM.CPP:74-83`), so it returns `ANIM_NONE` for every
// input; `Anim_Name` therefore only needs `ANIM_NONE`'s empty spelling.
//
// Widths are pinned: `ArmorType`/`WarheadType`/`WeaponType`/`BulletType`
// are `DEFINES.H:2758-2767`, `:2667-2683`, `:2691-2749`, `:1336-1364`;
// `MPHType` is `:1150-1164`, `ThreatType` is `:922-937`, `LEPTON` is
// `:529`; `fixed` is the 32-bit little-endian word (`FIXED.H:190-205`).
#ifndef WEAPONSTUB_H
#define WEAPONSTUB_H

#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

class WeaponTypeClass;
class WarheadTypeClass;
class BulletTypeClass;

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

/* `DEFINES.H:2667-2683`, verbatim. The shipped build has `FIXIT_CSII`
** off, so `WARHEAD_MECHANICAL` is absent and `WARHEAD_COUNT` is 8. */
typedef enum WarheadType : char {
	WARHEAD_NONE=-1,

	WARHEAD_SA,					// Small arms -- good against infantry.
	WARHEAD_HE,					//	High explosive -- good against buildings & infantry.
	WARHEAD_AP,					// Armor piercing -- good against armor.
	WARHEAD_FIRE,				// Incendiary -- Good against flammables.
	WARHEAD_HOLLOW_POINT,	// Sniper bullet type.
	WARHEAD_TESLA,				// Electrocution warhead for infantrymen
	WARHEAD_DOG,				// Slavering attack beast mauling infantryman
	WARHEAD_NUKE,				// Nuclear missile
	WARHEAD_COUNT,
	WARHEAD_FIRST=0
} WarheadType;

/* `DEFINES.H:2691-2749`, with the three `FIXIT_*` blocks off as shipped. */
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

/* `DEFINES.H:1336-1364`, verbatim. */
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

/* `DEFINES.H:1150-1164`, verbatim. */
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

/* `DEFINES.H:922-937`, verbatim, with the shipped `operator|`. */
typedef enum ThreatType : unsigned short {
	THREAT_NORMAL=0x0000,
	THREAT_RANGE=0x0001,
	THREAT_AREA=0x0002,
	THREAT_AIR=0x0004,
	THREAT_INFANTRY=0x0008,
	THREAT_VEHICLES=0x0010,
	THREAT_BUILDINGS=0x0020,
	THREAT_TIBERIUM=0x0040,
	THREAT_BOATS=0x0080,
	THREAT_CIVILIANS=0x0100,
	THREAT_CAPTURE=0x0200,
	THREAT_FAKES=0x0400,
	THREAT_POWER=0x0800,
	THREAT_FACTORIES=0x1000,
	THREAT_BASE_DEFENSE=0x2000
} ThreatType;

inline ThreatType operator|(ThreatType a, ThreatType b)
{return static_cast<ThreatType>(static_cast<int>(a) | static_cast<int>(b));}

/* `DEFINES.H:3152-...`; the shipped prefix this unit's `Read_INI` can
** reach through `Voc_Name`/`Voc_From_Name`. */
typedef enum VocType : short {
	VOC_NONE=-1,

	VOC_GIRL_OKAY,
	VOC_GIRL_YEAH,
	VOC_GUY_OKAY,
	VOC_GUY_YEAH,
	VOC_MINELAY1,
	VOC_ACKNOWL
} VocType;

/* `DEFINES.H:2245-2343`. Without `VIC`, `Anim_From_Name` returns
** `ANIM_NONE` and `Anim_Name` only needs that spelling. */
typedef enum AnimType : char {
	ANIM_NONE=-1
} AnimType;

typedef unsigned short LEPTON;
#define CELL_LEPTON_W 256

/* `FIXED.H:81-206`, narrowed to the reached value and operators. The union is
** flattened to the little-endian word: `Fraction` is the low half, `Whole`
** the high half (`FIXED.H:190-205` without `BIG_ENDIAN`). */
class fixed
{
	public:
		static constexpr unsigned int PRECISION = 1 << 16;

		fixed(void) {}
		/* `FIXED.H:90`, body verbatim. */
		fixed(fixed const & rvalue) {Raw = rvalue.Raw;}
		/* `FIXED.CPP:56-63`, body verbatim. */
		fixed(int numerator, int denominator) {
			if (denominator == 0) {
				Raw = 0U;
			} else {
				Raw = (unsigned int)(((unsigned long long)numerator * PRECISION) / denominator);
			}
		}
		fixed(int value) {Raw = (unsigned int)(unsigned short)value << 16;}
		fixed(unsigned int value) {Raw = (unsigned int)(unsigned short)value << 16;}

		/* `FIXED.CPP:85-148`, body verbatim apart from the explicit `Raw`
		** spelling of the little-endian union. */
		fixed(char const * ascii) {
			if (ascii == NULL) {
				Raw = 0U;
				return;
			}

			char const * wholepart = ascii;

			while (isspace(*ascii)) {
				ascii++;
			}

			char const * tptr = ascii;
			while (isdigit(*tptr)) {
				tptr++;
			}

			if (*tptr == '%') {
				Raw = (unsigned int)(((unsigned long long)atoi(ascii) * PRECISION) / 100ULL);
			} else {
				Raw = 0U;
				if (wholepart && *wholepart != '.') {
					Raw = (unsigned int)(unsigned short)atoi(wholepart) << 16;
				}

				const char * fracpart = strchr(ascii, '.');
				if (fracpart) fracpart++;
				if (fracpart) {
					unsigned int frac = (unsigned int)atoi(fracpart);

					int len = 0;
					unsigned int base = 1;
					char const * fptr = fracpart;
					while (isdigit(*fptr)) {
						fptr++;
						len++;
						base *= 10U;
					}

					(void)len;
					Raw |= (unsigned int)(((unsigned long long)frac * PRECISION) / base);
				}
			}
		}

		fixed & operator = (fixed const & rvalue) {Raw = rvalue.Raw;return(*this);}

		/* `FIXED.H:106`, `:112-113`, `:123`, `:155`, body verbatim. */
		operator unsigned (void) const {return(unsigned)(((unsigned long long)Raw+(PRECISION>>1)) / PRECISION);}
		fixed & operator *= (int rvalue) {Raw *= (unsigned int)rvalue;return(*this);}
		int operator * (int rvalue) const {
			fixed temp = *this;
			temp *= rvalue;
			return(unsigned)temp;
		}
		bool operator == (int rvalue) const {return(Raw == ((unsigned int)rvalue*PRECISION));}

		/* The stored word, for the differential harness. */
		unsigned int Raw_Bits(void) const {return Raw;}

		unsigned int Raw;
};

/* The C-library `stricmp` contract (`MISC.CPP`/`STRING.CPP`'s
** case-insensitive compare): differ by the first lower-cased byte. */
inline int stricmp(char const * first, char const * second)
{
	while (*first && *second) {
		int a = tolower((unsigned char)*first);
		int b = tolower((unsigned char)*second);
		if (a != b) return(a - b);
		first++;
		second++;
	}
	return(tolower((unsigned char)*first) - tolower((unsigned char)*second));
}

/* `WARHEAD.H:43-114` and `TYPE.H:1366-1524`, narrowed to the members the
** unit reaches and the two lookup bodies. */
class WarheadTypeClass
{
	public:
		int ID;
		char const * IniName;
		bool IsWallDestroyer:1;

		char const * Name(void) const {return(IniName);}

		/* `WARHEAD.CPP:140-146`, body verbatim. */
		static WarheadTypeClass * As_Pointer(WarheadType weapon);
};

class BulletTypeClass
{
	public:
		int ID;
		char const * IniName;
		unsigned IsAntiAircraft:1;
		unsigned IsAntiGround:1;

		char const * Name(void) const {return(IniName);}

		/* `BBDATA.CPP:248-251`, body verbatim. */
		static BulletTypeClass & As_Reference(BulletType type);
};

/* The bounded storage the two foreign lookups index. The shipped heaps are
** free-store blocks (`HEAP.H:171-193`); here they are fixed slots, with the
** same allocation order and pointer mapping. */
enum {
	WARHEAD_HEAP_CAPACITY = 16,
	WARHEAD_HEAP_SLOT = 64,
	BULLET_HEAP_CAPACITY = 32,
	BULLET_HEAP_SLOT = 64
};

union WarheadHeapStorage {
	unsigned char Bytes[WARHEAD_HEAP_CAPACITY * WARHEAD_HEAP_SLOT];
	void * Alignment;
};

union BulletHeapStorage {
	unsigned char Bytes[BULLET_HEAP_CAPACITY * BULLET_HEAP_SLOT];
	void * Alignment;
};

class WarheadHeap
{
	public:
		WarheadHeap(void) : ActiveCount(0) {
			for (int index = 0; index < WARHEAD_HEAP_CAPACITY; index++) {
				ActivePointers[index] = 0;
			}
		}

		WarheadTypeClass * Alloc(void) {
			if (ActiveCount < WARHEAD_HEAP_CAPACITY) {
				WarheadTypeClass * pointer =
					(WarheadTypeClass *)(Storage.Bytes + ActiveCount * WARHEAD_HEAP_SLOT);
				ActivePointers[ActiveCount] = pointer;
				ActiveCount++;
				memset(pointer, 0, WARHEAD_HEAP_SLOT);
				return(pointer);
			}
			return(0);
		}

		WarheadTypeClass * Ptr(int index) const {return (WarheadTypeClass *)ActivePointers[index];}

		int Count(void) const {return ActiveCount;}

	private:
		WarheadHeapStorage Storage;
		WarheadTypeClass * ActivePointers[WARHEAD_HEAP_CAPACITY];
		int ActiveCount;
};

class BulletHeap
{
	public:
		BulletHeap(void) : ActiveCount(0) {
			for (int index = 0; index < BULLET_HEAP_CAPACITY; index++) {
				ActivePointers[index] = 0;
			}
		}

		BulletTypeClass * Alloc(void) {
			if (ActiveCount < BULLET_HEAP_CAPACITY) {
				BulletTypeClass * pointer =
					(BulletTypeClass *)(Storage.Bytes + ActiveCount * BULLET_HEAP_SLOT);
				ActivePointers[ActiveCount] = pointer;
				ActiveCount++;
				memset(pointer, 0, BULLET_HEAP_SLOT);
				return(pointer);
			}
			return(0);
		}

		BulletTypeClass * Ptr(int index) const {return (BulletTypeClass *)ActivePointers[index];}

		int Count(void) const {return ActiveCount;}

	private:
		BulletHeapStorage Storage;
		BulletTypeClass * ActivePointers[BULLET_HEAP_CAPACITY];
		int ActiveCount;
};

/* The two foreign heaps (`WARHEAD.CPP:47`, `BBDATA.CPP`'s `BulletTypes`).
** Their shipped definitions live in other units; here they are function-local
** statics with external inline accessors, so the header can be included by the
** extraction TU and the harness TU without a duplicate-symbol clash. */
inline WarheadHeap & WarheadTable(void) {
	static WarheadHeap table;
	return table;
}

inline BulletHeap & BulletTable(void) {
	static BulletHeap table;
	return table;
}

/* `HEAP.H:171-193`'s `TFixedIHeapClass<WeaponTypeClass>`, spelled
** non-template and narrowed to the reached surface. */
enum {
	WEAPON_HEAP_CAPACITY = 64,
	WEAPON_HEAP_SLOT = 128
};

union WeaponHeapStorage {
	unsigned char Bytes[WEAPON_HEAP_CAPACITY * WEAPON_HEAP_SLOT];
	void * Alignment;
};

class WeaponHeap
{
	public:
		WeaponHeap(void) : ActiveCount(0), Size(WEAPON_HEAP_SLOT) {
			for (int index = 0; index < WEAPON_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}
		~WeaponHeap(void) {}

		/* `HEAP.CPP:287-293`, body verbatim. */
		int ID(WeaponTypeClass const * pointer) const {
			if (pointer && Size) {
				return((int)(((char const *)pointer - (char const *)Storage.Bytes) / Size));
			}
			return(-1);
		}

		/* `HEAP.CPP:222-234` + `:446-455`; the bounded slot replaces the
		** free-store block, and the first-false-flag scan is
		** `BooleanVectorClass::First_False` (`VECTOR.H:371-382`). */
		WeaponTypeClass * Alloc(void) {
			if (ActiveCount < WEAPON_HEAP_CAPACITY) {
				int index = -1;
				for (int scan = 0; scan < WEAPON_HEAP_CAPACITY; scan++) {
					if (!FreeFlag[scan]) {
						index = scan;
						break;
					}
				}
				if (index != -1) {
					ActiveCount++;
					FreeFlag[index] = true;
					WeaponTypeClass * pointer = (WeaponTypeClass *)(Storage.Bytes + index * Size);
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
		int Free(WeaponTypeClass * pointer) {
			if (pointer && ActiveCount) {
				int index = ID(pointer);
				if (index >= 0 && index < WEAPON_HEAP_CAPACITY) {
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
		WeaponTypeClass * Ptr(int index) const {return (WeaponTypeClass *)ActivePointers[index];}

		/* `HEAP.H:55` and the heap state the harness reads. */
		int Count(void) const {return ActiveCount;}
		int Capacity(void) const {return WEAPON_HEAP_CAPACITY;}

	private:
		WeaponHeapStorage Storage;
		bool FreeFlag[WEAPON_HEAP_CAPACITY];
		WeaponTypeClass * ActivePointers[WEAPON_HEAP_CAPACITY];
		int ActiveCount;
		int Size;
};

/* `CONST.CPP:197-203`, verbatim. */
static char const * const ArmorName[ARMOR_COUNT] = {
	"none",
	"wood",
	"light",
	"heavy",
	"concrete"
};

/* `CCINI.H:49`'s `CCINIClass`, flattened to the readers `Read_INI`
** reaches. The database is a flat section/entry/value table; the shipped
** `INIClass` file parser is not this unit's body. */
class CCINIClass
{
	public:
		enum {MAX_WEAPON_ENTRIES = 16};

		struct WeaponIniEntry {
			char const * Section;
			char const * Name;
			char const * Value;
		};

		WeaponIniEntry Entries[MAX_WEAPON_ENTRIES];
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
			if (Count >= MAX_WEAPON_ENTRIES) return false;
			Entries[Count].Section = section;
			Entries[Count].Name = entry;
			Entries[Count].Value = value;
			Count++;
			return true;
		}

		WeaponIniEntry const * Find_Entry(char const * section, char const * entry) const {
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
			WeaponIniEntry const * entryptr = Find_Entry(section, entry);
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
			WeaponIniEntry const * entryptr = Find_Entry(section, entry);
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

			WeaponIniEntry const * entryptr = Find_Entry(section, entry);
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

		/* `INI.CPP:1225-1234`, body verbatim. */
		fixed Get_Fixed(char const * section, char const * entry, fixed defvalue) const {
			char buffer[128];
			fixed retval = defvalue;

			if (Get_String(section, entry, "", buffer, sizeof(buffer))) {
				retval = fixed(buffer);
			}
			return(retval);
		}

		/* `CCINI.CPP:248-255`, body verbatim. */
		static int _Scale_To_256(int val) {
			val = val < 100 ? val : 100;
			val = val > 0 ? val : 0;
			val = ((val * 256) / 100);
			val = val < 255 ? val : 255;
			return(val);
		}

		/* `CCINI.CPP:331-335`, body verbatim. */
		MPHType Get_MPHType(char const * section, char const * entry, MPHType defvalue) const {
			int val = Get_Int(section, entry, ((int)defvalue * 100) / 256);
			return (MPHType(_Scale_To_256(val)));
		}

		/* `CCINI.CPP:279-283`, body verbatim. */
		LEPTON Get_Lepton(char const * section, char const * entry, LEPTON defvalue) const {
			fixed result = Get_Fixed(section, entry, fixed(defvalue, CELL_LEPTON_W));
			return(result * CELL_LEPTON_W);
		}

		/* `AUDIO.CPP:316-326`, over the carried `SoundEffectName` prefix. */
		static VocType Voc_From_Name(char const * name) {
			static char const * const Names[] = {
				"GIRLOKAY", "GIRLYEAH", "GUYOKAY1", "GUYYEAH1", "MINELAY1",
				"ACKNO"
			};
			if (name == NULL) return(VOC_NONE);
			for (int voc = 0; voc < 6; voc++) {
				if (stricmp(name, Names[voc]) == 0) {
					return((VocType)voc);
				}
			}
			return(VOC_NONE);
		}

		/* `AUDIO.CPP:345-349`, over the carried `SoundEffectName` prefix. */
		static char const * Voc_Name(VocType voc) {
			static char const * const Names[] = {
				"GIRLOKAY", "GIRLYEAH", "GUYOKAY1", "GUYYEAH1", "MINELAY1",
				"ACKNO"
			};
			if (voc == VOC_NONE) return("none");
			return(Names[(int)voc]);
		}

		/* `ANIM.CPP:74-83` compiles out without `VIC`, so the result is
		** always `ANIM_NONE`; `Anim_Name` only needs `ANIM_NONE`'s spelling
		** (`ADATA.CPP:2610-2616`). */
		static char const * Anim_Name(AnimType anim) {
			if (anim == ANIM_NONE) return("");
			return("");
		}

		static AnimType Anim_From_Name(char const * name) {
			(void)name;
			return(ANIM_NONE);
		}

		/* `CCINI.CPP:531-536`, body verbatim. */
		VocType Get_VocType(char const * section, char const * entry, VocType defvalue) const {
			char buffer[128];

			Get_String(section, entry, Voc_Name(defvalue), buffer, sizeof(buffer));
			return(Voc_From_Name(buffer));
		}

		/* `CCINI.CPP:588-593`, body verbatim. */
		AnimType Get_AnimType(char const * section, char const * entry, AnimType defvalue) const {
			char buffer[128];

			Get_String(section, entry, Anim_Name(defvalue), buffer, sizeof(buffer));
			return(Anim_From_Name(buffer));
		}

		/* `CCINI.CPP:725-737`, body verbatim. */
		WarheadType Get_WarheadType(char const * section, char const * entry, WarheadType defvalue) const {
			char buffer[128];

			if (Get_String(section, entry, "", buffer, sizeof(buffer))) {
				for (WarheadType wh = WARHEAD_FIRST; wh < WARHEAD_COUNT; wh = (WarheadType)(wh + 1)) {
					if (stricmp(WarheadTypeClass::As_Pointer(wh)->Name(), buffer) == 0) {
						return(wh);
					}
				}
			}
			return(defvalue);
		}

		/* `CCINI.CPP:842-854`, body verbatim. */
		BulletType Get_BulletType(char const * section, char const * entry, BulletType defvalue) const {
			char buffer[128];

			if (Get_String(section, entry, "", buffer, sizeof(buffer))) {
				for (BulletType proj = BULLET_FIRST; proj < BULLET_COUNT; proj = (BulletType)(proj + 1)) {
					if (stricmp(BulletTypeClass::As_Reference(proj).Name(), buffer) == 0) {
						return(proj);
					}
				}
			}
			return(defvalue);
		}
};

/* `WARHEAD.CPP:140-146`, body verbatim. */
inline WarheadTypeClass * WarheadTypeClass::As_Pointer(WarheadType weapon)
{
	if (weapon != WARHEAD_NONE) {
		return(WarheadTable().Ptr(weapon));
	}
	return(NULL);
}

/* `BBDATA.CPP:248-251`, body verbatim. */
inline BulletTypeClass & BulletTypeClass::As_Reference(BulletType type)
{
	return(*BulletTable().Ptr(type));
}

/* `FUNCTION.H:...`'s two name lookup declarations; the bodies are
** `WEAPON.CPP:255-329`. */
WeaponType Weapon_From_Name(char const * name);
ArmorType Armor_From_Name(char const * name);

/* `WEAPON.H:34`'s inert constructor argument. */
class NoInitClass {
	public:
		NoInitClass(void) {}
};

#endif

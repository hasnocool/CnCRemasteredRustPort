// The closure `warhead.cpp` needs -- the Red Alert copy.
//
// `REDALERT/WARHEAD.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: 53 own live lines, and the class set is
// `['CCINIClass', 'TFixedIHeapClass', 'WarheadTypeClass']`. `WarheadTypeClass`
// is the module; the other two are foreign collaborators whose reached members
// are flattened here, de-virtualised the way `layerstub.h` flattens
// `DynamicVectorClass` and `chekliststub.h` flattens `ListClass`:
//
//   * `TFixedIHeapClass<WarheadTypeClass>` (`HEAP.H:171-193`): only the
//     surface `WARHEAD.CPP` reaches -- the default constructor, `ID`
//     (`HEAP.CPP:287-293`), `Alloc` -> `Allocate` (`HEAP.CPP:222-234`,
//     `:446-455`), `Free` (`HEAP.CPP:253-267`, `:471-478`) and `Ptr`
//     (`HEAP.H:189`). The heap's fixed storage is bounded at
//     `WARHEAD_HEAP_CAPACITY` slots of `WARHEAD_HEAP_SLOT` bytes; the shipped
//     free-store block is allocation machinery, not this unit's arithmetic.
//     `Allocate`'s "first false flag" scan is `BooleanVectorClass::First_False`
//     (`VECTOR.H:371-382`) over a plain `bool[]`; `ActivePointers` is a plain
//     pointer array whose `Delete` shifts the tail down (`VECTOR.H:663-684`).
//     The shipped `FixedIHeapClass::Free` returns `false` even after a
//     successful free (`HEAP.CPP:471-478`); that quirk is kept.
//   * `fixed` (`FIXED.H:81-206`): only the 32-bit value, the integer
//     constructor, the ASCII constructor (`FIXED.CPP:85-148`) and the
//     `== 0` comparison (`FIXED.H:155`) that `WarheadTypeClass` reaches. The
//     union is spelled as its little-endian `Raw` word so the arithmetic is
//     explicit.
//   * `CCINIClass` (`CCINI.H:49`): `WarheadTypeClass::Read_INI` reads through
//     four inherited `INIClass` members -- `Is_Present` (`INI.H:73`),
//     `Get_Int` (`INI.CPP:808-829`), `Get_Bool` (`INI.CPP:1075-1097`) and
//     `Get_String` (`INI.CPP:981-1021`). They are flattened to a small
//     section/entry/value table with the shipped reader semantics for a
//     present entry: decimal `atoi`, the `Y/T/1` / `N/F/0` boolean switches,
//     and the default-value copy with the forced terminator. The INI file
//     parser itself is not this unit's body.
//
// `strtok` has no `cnc_support::libcshim` entry, so `Read_INI`'s tokenizer is
// the C-library strtok contract spelled inline; the shipped call sites are
// unchanged.
//
// Widths are pinned: `ArmorType`/`WarheadType` are `DEFINES.H:2758-2767` and
// `:2667-2683`; `fixed` is the 32-bit little-endian word (`FIXED.H:190-205`).
#ifndef WARHEADSTUB_H
#define WARHEADSTUB_H

#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>

class WarheadTypeClass;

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
** off, so `WARHEAD_MECHANICAL` is absent and `WARHEAD_COUNT` is 9. */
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

/* `FIXED.H:81-206`, narrowed to the reached value and operators. The union is
** flattened to the little-endian word: `Fraction` is the low half, `Whole`
** the high half (`FIXED.H:190-205` without `BIG_ENDIAN`). */
class fixed
{
	public:
		static constexpr unsigned int PRECISION = 1 << 16;

		fixed(void) {}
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

		/* `FIXED.H:147` and `FIXED.H:155`, body verbatim. */
		bool operator == (fixed const & rvalue) const {return(Raw == rvalue.Raw);}
		bool operator == (int rvalue) const {return(Raw == ((unsigned int)rvalue*PRECISION));}

		/* The stored word, for the differential harness. */
		unsigned int Raw_Bits(void) const {return Raw;}

		unsigned int Raw;
};

/* The C-library `strtok` contract, spelled inline because `libcshim` has no
** entry for it: `string == NULL` continues the previous scan; leading
** delimiters are skipped; the token is terminated in place. */
inline char * warhead_strtok(char * string, char const * delimiters)
{
	static char * next = 0;

	if (string) {
		next = string;
	}
	if (!next) {
		return 0;
	}

	string = next;
	while (*string && strchr(delimiters, *string)) {
		string++;
	}
	if (!*string) {
		next = 0;
		return 0;
	}

	next = string;
	while (*next && !strchr(delimiters, *next)) {
		next++;
	}
	if (*next) {
		*next = '\0';
		next++;
	} else {
		next = 0;
	}
	return string;
}

/* `CCINI.H:49`'s `CCINIClass`, flattened to the four readers `Read_INI`
** reaches. The database is a flat section/entry/value table; the shipped
** `INIClass` file parser is not this unit's body. */
class CCINIClass
{
	public:
		enum {MAX_WARHEAD_ENTRIES = 16};

		struct WarheadIniEntry {
			char const * Section;
			char const * Name;
			char const * Value;
		};

		WarheadIniEntry Entries[MAX_WARHEAD_ENTRIES];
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
			if (Count >= MAX_WARHEAD_ENTRIES) return false;
			Entries[Count].Section = section;
			Entries[Count].Name = entry;
			Entries[Count].Value = value;
			Count++;
			return true;
		}

		WarheadIniEntry const * Find_Entry(char const * section, char const * entry) const {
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
			WarheadIniEntry const * entryptr = Find_Entry(section, entry);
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
			WarheadIniEntry const * entryptr = Find_Entry(section, entry);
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

			WarheadIniEntry const * entryptr = Find_Entry(section, entry);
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

/* The bounded heap storage. The shipped heap is a free-store block; here it is
** a fixed union so the closure needs no allocator. `WARHEAD_HEAP_SLOT` must be
** at least `sizeof(WarheadTypeClass)`; the Rust test pins the translated
** layout against it. */
enum {
	WARHEAD_HEAP_CAPACITY = 16,
	WARHEAD_HEAP_SLOT = 128
};

union WarheadHeapStorage {
	unsigned char Bytes[WARHEAD_HEAP_CAPACITY * WARHEAD_HEAP_SLOT];
	void * Alignment;
};

/* `HEAP.H:171-193`'s `TFixedIHeapClass<WarheadTypeClass>`, spelled
** non-template and narrowed to the reached surface. */
class TFixedIHeapClass
{
	public:
		TFixedIHeapClass(void) : ActiveCount(0), Size(WARHEAD_HEAP_SLOT) {
			for (int index = 0; index < WARHEAD_HEAP_CAPACITY; index++) {
				FreeFlag[index] = false;
				ActivePointers[index] = 0;
			}
		}
		~TFixedIHeapClass(void) {}

		/* `HEAP.CPP:287-293`, body verbatim. */
		int ID(WarheadTypeClass const * pointer) const {
			if (pointer && Size) {
				return((int)(((char const *)pointer - (char const *)Storage.Bytes) / Size));
			}
			return(-1);
		}

		/* `HEAP.CPP:222-234` + `:446-455`; the bounded slot replaces the
		** free-store block, and the first-false-flag scan is
		** `BooleanVectorClass::First_False` (`VECTOR.H:371-382`). */
		WarheadTypeClass * Alloc(void) {
			if (ActiveCount < WARHEAD_HEAP_CAPACITY) {
				int index = -1;
				for (int scan = 0; scan < WARHEAD_HEAP_CAPACITY; scan++) {
					if (!FreeFlag[scan]) {
						index = scan;
						break;
					}
				}
				if (index != -1) {
					ActiveCount++;
					FreeFlag[index] = true;
					WarheadTypeClass * pointer = (WarheadTypeClass *)(Storage.Bytes + index * Size);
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
		int Free(WarheadTypeClass * pointer) {
			if (pointer && ActiveCount) {
				int index = ID(pointer);
				if (index >= 0 && index < WARHEAD_HEAP_CAPACITY) {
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
		WarheadTypeClass * Ptr(int index) const {return (WarheadTypeClass *)ActivePointers[index];}

		/* The heap state the harness reads. */
		int Count(void) const {return ActiveCount;}
		int Capacity(void) const {return WARHEAD_HEAP_CAPACITY;}

	private:
		WarheadHeapStorage Storage;
		bool FreeFlag[WARHEAD_HEAP_CAPACITY];
		WarheadTypeClass * ActivePointers[WARHEAD_HEAP_CAPACITY];
		int ActiveCount;
		int Size;
};

/* `WARHEAD.H:34`'s inert constructor argument. */
class NoInitClass {
	public:
		NoInitClass(void) {}
};

#endif

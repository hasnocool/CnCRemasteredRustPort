// The closure `TIBERIANDAWN/MIXFILE.CPP` reached through `function.h` and the
// `CCFileClass` file layer, supplied locally so the module translates.
//
// Measured (umbrella stripped, `clang++ -E -DTRUE_FALSE_DEFINED`): the unit's
// own live lines reach `MixFileClass` (the module itself) and `CCFileClass` (the
// concrete file object it opens archives with). `CCFileClass` is the top of a
// concrete-inheritance chain whose `Open`/`Read`/`Seek` are the Win32 file API;
// this stub supplies the six members the module actually uses over POSIX --
// the same substitution the Red Alert `mixfile` crate makes, where its file
// object is the template parameter.
//
// The globals `function.h` supplied are here too: `Force_CD_Available`,
// `RequiredCD`, `RunningAsDLL`, `Prog_End`, `Fatal` and `Add_Long_To_Pointer`.
// None of their decision points is reachable from a differential harness (they
// are the CD-not-present and corrupt-archive exits the game takes once at
// startup), so they are the no-op/true forms the shim already uses elsewhere.
//
// `Calculate_CRC` is the one closure member that carries behaviour: the shipped
// `TIBERIANDAWN/MiscAsm.cpp` defines it as inline assembly (a 32-bit
// rotate-and-add hash), so it is spelled as the equivalent C in
// `mixfilestub.cpp` -- a second translation unit, which is the recipe's rule for
// a closure member with a body. Both halves of the differential harness compile
// that same definition, and `patch_mixfile_td_output.py` pins the TD header
// layout that makes the on-disk parse work.
#ifndef MIXFILESTUB_H
#define MIXFILESTUB_H

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <ctype.h>

/*
**	Win32 `long` is 32 bits in the shipped target and 64 here. Every offset,
**	size and CRC in the MIX header is one of these, so the pin is what keeps
**	the 6-byte file header and the 12-byte index entries the width the archives
**	on disk actually use.
*/
typedef int32_t cnc_long;

/* The path length the dropped DOS headers declared. */
#define _MAX_PATH 260

/* MSVC's case-insensitive compare, which `Finder` uses. */
#define stricmp strcasecmp

/* MSVC's in-place upper-case, whose *pointer result* `Offset` feeds to the CRC. */
inline char * strupr(char * s) {
	for (char * p = s; *p; p++) *p = (char)toupper((unsigned char)*p);
	return s;
}

/* `Fatal` never returns in the game; a harness never reaches it, and spelling it
** as a no-op keeps the varargs out of the translation. */
#define Fatal(...) ((void)0)

/*
**	The six members of `CCFileClass` the module uses, over POSIX. The original's
**	`Seek(pos, dir)` default is `SEEK_CUR`; `Cache` seeks from the freshly
**	opened file's position 0, so a relative POSIX seek is the shipped behaviour.
*/
class FileStub {
	public:
		FileStub(void) : Handle(0), Name(0) {}
		explicit FileStub(char const * filename) : Handle(0), Name(0) {
			Set_Name(filename);
		}
		~FileStub(void) { Close(); free(Name); }

		char const * Set_Name(char const * filename) {
			free(Name);
			Name = filename ? strdup(filename) : 0;
			return Name;
		}
		char const * File_Name(void) const { return Name; }
		int Is_Available(int forced = 0) {
			(void)forced;
			void * probe = Name ? fopen(Name, "rb") : 0;
			if (!probe) return 0;
			fclose((FILE *)probe);
			return 1;
		}
		int Is_Open(void) const { return Handle != 0; }
		int Open(void) {
			Close();
			Handle = Name ? fopen(Name, "rb") : 0;
			return Handle != 0;
		}
		int Open(char const * filename, int) {
			Set_Name(filename);
			return Open();
		}
		cnc_long Read(void * buffer, cnc_long size) {
			if (!Handle || !buffer || size < 1) return 0;
			return (cnc_long)fread(buffer, 1, (size_t)size, (FILE *)Handle);
		}
		cnc_long Seek(cnc_long pos, int dir = SEEK_CUR) {
			if (!Handle) return -1;
			if (fseek((FILE *)Handle, (cnc_long)pos, dir) != 0) return -1;
			return (cnc_long)ftell((FILE *)Handle);
		}
		void Close(void) {
			if (Handle) { fclose((FILE *)Handle); Handle = 0; }
		}
	private:
		void * Handle;
		char * Name;
		FileStub(FileStub const &);
		FileStub & operator = (FileStub const &);
};

/*
**	The globals `function.h` supplied. `RequiredCD` is the value the module
**	passes to the CD check; `RunningAsDLL` is the branch the exit takes.
*/
extern int RequiredCD;
extern bool RunningAsDLL;

inline bool Force_CD_Available(int) { return true; }
inline void Prog_End(char const *, bool) {}

/* `Add_Long_To_Pointer` from FUNCTION.H: the module's own byte arithmetic. */
inline void * Add_Long_To_Pointer(void * ptr, cnc_long add) {
	return (void *)((char *)ptr + add);
}

/*
**	`Calculate_CRC` -- the hash `Offset` keys every index entry by. Defined in
**	`mixfilestub.cpp` as the exact 32-bit rotate-and-add the shipped assembly
**	performs.
*/
extern "C" cnc_long Calculate_CRC(void const * buffer, cnc_long length);

#endif // MIXFILESTUB_H

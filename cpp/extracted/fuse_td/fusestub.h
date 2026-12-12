// The closure `fuse.cpp` needs from the object model -- the Tiberian Dawn copy.
//
// `TIBERIANDAWN/FUSE.CPP` includes `function.h`, the umbrella that pulls in the
// whole object model. Measured: the unit is 46 own live lines, and its only
// external names are `COORDINATE`, `Distance`, `MAX`, `MIN`, `ICON_LEPTON_W`,
// `Coord_X`, `Coord_Y` and `FileClass`; the two `*Class` names it reaches are
// `FuseClass` (the module) and `FileClass` (the save-game file layer). Every one
// is supplied here, and all but one come from shipped source:
//
//   * `COORDINATE` is `DEFINES.H:1648`'s `unsigned long`, pinned to 32 bits --
//     the Win32 width. Unpinned it is 64-bit on this host, and `HeadTo` would
//     then disagree with the C++ side of the differential.
//   * `Coord_X`/`Coord_Y` are `FUNCTION.H`'s one-liners over `LOW_WORD`/
//     `HIGH_WORD`, with the Win32 `long`/`unsigned long` those macros spell
//     pinned to 32 bits.
//   * `MAX`/`MIN` are `WIN32LIB/WWSTD.H`'s templates, verbatim -- note the
//     upper-case spelling. The Red Alert twin uses `JSHELL.H`'s lower-case
//     `max`/`min`; this file passes the arguments to the upper-case pair.
//   * `ICON_LEPTON_W` is `DISPLAY.H`'s 256.
//   * `Distance(COORDINATE, COORDINATE)` is `COORD.CPP`'s live body, the
//     near-metric -- the larger axis plus half the smaller. The shipped TD
//     `FUNCTION.H` spells the same algorithm as the `#ifdef NEVER` fallback
//     around an inline-assembly `Distance_Coord`; the arithmetic is identical,
//     and this translation keeps the portable body (declared here, defined in
//     `fusestub.cpp`).
//
// `FileClass` is the tenth closure member: the pure abstract base `wwfile.h`
// declares, spelled here non-virtual and inline over stdio exactly as
// `cpp/extracted/fuse/fusestub.h` declares it for the Red Alert twin. That is
// what lets `Fuse_Write`/`Fuse_Read`'s calls through the reference resolve, and
// it is the E0038 blocker's POSIX spelling.
#ifndef FUSESTUB_H
#define FUSESTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* The coordinate type, from `DEFINES.H` -- the Win32 `unsigned long`, pinned to
** 32 bits. */
typedef unsigned short LEPTON;
typedef uint32_t       COORDINATE;

/* The Win32 widths `LOW_WORD`/`HIGH_WORD` spell, pinned. `cnc_long` is also the
** `FileClass` size type below. */
typedef int32_t cnc_long;
typedef uint32_t cnc_ulong;

/* `LOW_WORD`, `HIGH_WORD`, `Coord_X` and `Coord_Y`, from `WIN32LIB/WWSTD.H`
** and `FUNCTION.H`. */
#define	LOW_WORD(a)		((unsigned short)((cnc_long)(a) & 0x0000FFFFL))
#define	HIGH_WORD(a)	((cnc_ulong)(a) >> 16)

inline int Coord_X(COORDINATE coord) {return (short)(LOW_WORD(coord));}
inline int Coord_Y(COORDINATE coord) {return (short)(HIGH_WORD(coord));}

/* `MAX` and `MIN`, from `WIN32LIB/WWSTD.H` (case-sensitive: upper-case). */
template<class T> T MIN(T a, T b)
{
	return (b < a) ? b : a;
}

template<class T> T MAX(T a, T b)
{
	return (b > a) ? b : a;
}

/* `ICON_LEPTON_W`, from `DISPLAY.H` (`ICON_LEPTON_W / ICON_PIXEL_W` == 256/24). */
#define ICON_LEPTON_W 256

/* `Distance(COORDINATE, COORDINATE)`, from `COORD.CPP`'s live body -- declared
** here and defined in `fusestub.cpp`, because it is an out-of-line member of the
** closure rather than an inline one. */
int Distance(COORDINATE coord1, COORDINATE coord2);

/* ------------------------------------------------------------------ */
/* The file layer, over stdio -- `FileClass` is the E0038 blocker.      */
/* ------------------------------------------------------------------ */

typedef FILE * HANDLE_TYPE;
#define	NULL_HANDLE		((FILE *)NULL)

#define READ  1
#define WRITE 2

class FileClass
{
	public:
		int Rights;

		FileClass(char const *filename);
		FileClass(void);

		// Every member is non-virtual and inline, for the reason `xstub.h`'s
		// preamble gives: a virtual base member declared without a body makes
		// cpp2rust emit nothing for it, which leaves the module's calls through
		// the reference dangling.
		char const * File_Name(void) const { return (Filename); }
		char const * Set_Name(char const *filename) {
			if (Filename != NULL && Allocated) {
				free((char *)Filename);
				Filename = NULL;
				Allocated = false;
			}
			if (filename == NULL) return (NULL);
			Filename = strdup(filename);
			Allocated = true;
			return (Filename);
		}
		int Is_Available(int forced=false) {
			if (Filename == NULL) return (false);
			if (Is_Open()) return (true);
			if (forced) { Open(READ); Close(); return (true); }
			FILE * probe = fopen(Filename, "rb");
			if (probe == NULL) return (false);
			fclose(probe);
			return (true);
		}
		int Is_Open(void) const { return (Handle != NULL_HANDLE); }
		int Open(char const *filename, int rights=READ) {
			Set_Name(filename);
			return (Open(rights));
		}
		int Open(int rights=READ) {
			Close();
			if (Filename == NULL) return (false);
			Rights = rights;
			const char * mode = NULL;
			switch (rights) {
				default: return (false);
				case READ: mode = "rb"; break;
				case WRITE: mode = "wb"; break;
				case READ|WRITE: mode = "rb+"; break;
			}
			Handle = fopen(Filename, mode);
			return (Handle != NULL_HANDLE);
		}
		cnc_long Read(void *buffer, cnc_long size) {
			cnc_long got = 0;
			int opened = false;
			if (!Is_Open()) {
				if (!Open(READ)) return (0);
				opened = true;
			}
			got = (cnc_long)fread(buffer, 1, (size_t)size, Handle);
			fflush(Handle);
			if (opened) Close();
			return (got);
		}
		cnc_long Write(void const *buffer, cnc_long size) {
			cnc_long got = 0;
			int opened = false;
			if (!Is_Open()) {
				if (!Open(WRITE)) return (0);
				opened = true;
			}
			got = (cnc_long)fwrite(buffer, 1, (size_t)size, Handle);
			fflush(Handle);
			if (opened) Close();
			return (got);
		}
		cnc_long Seek(cnc_long pos, int dir=SEEK_CUR) {
			if (!Is_Open()) return (-1);
			if (fseek(Handle, (cnc_long)pos, dir) != 0) return (-1);
			return ((cnc_long)ftell(Handle));
		}
		cnc_long Size(void) {
			if (!Is_Open()) {
				if (Filename == NULL) return (0);
				FILE * probe = fopen(Filename, "rb");
				if (probe == NULL) return (0);
				fseek(probe, 0, SEEK_END);
				cnc_long size = (cnc_long)ftell(probe);
				fclose(probe);
				return (size);
			}
			cnc_long pos = Seek(0, SEEK_CUR);
			cnc_long end = Seek(0, SEEK_END);
			Seek(pos, SEEK_SET);
			return (end);
		}
		void Close(void) {
			if (Is_Open()) { fclose(Handle); Handle = NULL_HANDLE; }
		}
		void Error(int, int = false, char const * = NULL) {}

	private:
		HANDLE_TYPE Handle;
		char const * Filename;
		bool Allocated;
};

inline FileClass::FileClass(void) :
	Rights(READ),
	Handle(NULL_HANDLE),
	Filename(0),
	Allocated(false)
{
}

inline FileClass::FileClass(char const * filename) :
	Rights(READ),
	Handle(NULL_HANDLE),
	Filename(0),
	Allocated(false)
{
	Set_Name(filename);
}

#endif

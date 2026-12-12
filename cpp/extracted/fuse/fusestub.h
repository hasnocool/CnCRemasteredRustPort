// The closure `fuse.cpp` needs from the object model.
//
// `REDALERT/FUSE.CPP` includes `function.h`, the umbrella that pulls in the whole
// object model. Measured: after `clang++ -E -DTRUE_FALSE_DEFINED` over the shipped
// file, the unit is 46 live lines whose only external names are `COORDINATE`,
// `Distance`, `max`, `min`, `ICON_LEPTON_W`, `Coord_X`, `Coord_Y`, `NoInitClass`,
// `FileClass` and the `LEPTON`/`COORD_COMPOSITE` type spellings. Every one is
// supplied here, and six of them come from headers that *are* in the tree:
//
//   * `COORDINATE`, `LEPTON`, `LEPTON_COMPOSITE` and `COORD_COMPOSITE` are
//     `DEFINES.H`'s, verbatim -- and `COORDINATE` is pinned to 32 bits, which is
//     what the Win32 `unsigned long` it stands for is. Unpinned it is 64-bit on
//     this host, and the union offsets then disagree with the shipped ones, so
//     `Coord_X` would read the other half of the coordinate.
//   * `Coord_X` and `Coord_Y` are `INLINE.H`'s one-liners, verbatim.
//   * `Distance(COORDINATE, COORDINATE)` is `COORD.CPP`'s live body, verbatim --
//     the other overload of that name is behind a dead guard, and the rest of the
//     file (`Move_Point`, `calcx`, `calcy`) is MSVC inline assembly that no
//     compiler on this host parses, which is why it is not brought along.
//   * `max` and `min` are `JSHELL.H`'s templates, verbatim.
//   * `ICON_LEPTON_W` is `DISPLAY.H`'s, verbatim.
//   * `NoInitClass` is `FTIMER.H`'s, verbatim.
//
// `FileClass` is the pure abstract base `wwfile.h` declares -- the E0038 blocker.
// It is spelled here non-virtual and inline over stdio, the same shape
// `xstub.h` spells it for the `xstraw` slice, which is what lets
// `Fuse_Write`/`Fuse_Read`'s calls through the reference resolve.
#ifndef FUSESTUB_H
#define FUSESTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* `NoInitClass`, from `FTIMER.H`. */
struct NoInitClass {
	public:
		void operator () (void) const {};
};

/* The coordinate types, from `DEFINES.H`. `COORDINATE` is the Win32
** `unsigned long`, pinned to 32 bits -- see the preamble. */
typedef unsigned short LEPTON;
typedef uint32_t       COORDINATE;

typedef union {
	LEPTON Raw;
	struct {
		unsigned char Lepton;
		unsigned char Cell;
	} Sub;
} LEPTON_COMPOSITE;

typedef union {
	COORDINATE Coord;
	struct {
		LEPTON_COMPOSITE X;
		LEPTON_COMPOSITE Y;
	} Sub;
}	COORD_COMPOSITE;

/* `Coord_X` and `Coord_Y`, from `INLINE.H`. */
inline LEPTON Coord_X(COORDINATE coord)
{
	return(((COORD_COMPOSITE &)coord).Sub.X.Raw);
}

inline LEPTON Coord_Y(COORDINATE coord)
{
	return(((COORD_COMPOSITE &)coord).Sub.Y.Raw);
}

/* `max` and `min`, from `JSHELL.H`. */
template<class T> inline T max(T value1, T value2)
{
	if (value1 > value2) {
		return(value1);
	}
	return(value2);
}
template<class T> inline T min(T value1, T value2)
{
	if (value1 < value2) {
		return(value1);
	}
	return(value2);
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
typedef int32_t cnc_long;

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

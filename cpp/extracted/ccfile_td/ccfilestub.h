// The closure `TIBERIANDAWN/CCFILE.CPP` needs from the object model.
//
// `CCFileClass` is the Tiberian Dawn mixfile-aware file object. It derives
// from `CDFileClass`, which derives from `BufferIOFileClass` and
// `RawFileClass`. The module's own logic is the mixfile routing: a resident
// member is a `Pointer`/`Length` pair copied out of RAM, a member of an
// archive on disk is a `Start`/`Length` pair read through a seek into the
// archive file, and anything else falls through to the ordinary file. This TD
// copy keeps the four fields explicit (`FromDisk`, `Pointer`, `Start`,
// `Position`, `Length`) where the Red Alert copy holds a `::Buffer`.
//
// The base is spelled here directly, over stdio, member for member from
// `RAWFILE.CPP`'s and `CDFILE.CPP`'s non-Win32 branches: the same substitution
// `bfiostub.h` makes for `BufferIOFileClass`. The buffered layer is folded into
// the raw one because the module never observes it.
//
// Every base member is non-virtual and inline for the reason `bfiostub.h`
// records: a virtual base member declared without a body is not emitted, and
// the module's qualified calls (`CDFileClass::Open`, `Read`, `Seek`, `Write`,
// `Close`, `Is_Available`, `Is_Open`, `Size`, `File_Name`, `Set_Name`,
// `Searching`) would point at nothing.
//
// `MixFileClass::Offset` is the one closure member whose behaviour the unit is
// *about*, so it is not a real archive reader here. It is a synthetic probe
// driven by a filename convention, identical on the C++ and Rust sides:
//
//   * a name beginning ``MIX!`` reports a resident member: `realptr` is a
//     fixed 16-byte payload, `mixfile` a `MixFileClass` named ``ARCHIVE.MIX``,
//     `offset` 4 and `size` 8;
//   * a name beginning ``MIXDISK!`` reports a member of an archive on disk:
//     `realptr` is null, `offset` 4 and `size` 8, and the rest of the name is
//     the archive path;
//   * any other name, including the recursive archive lookup the date/time
//     routines make, is not in a mixfile.
//
// That is the one deliberate shape change: the real `Offset` searches the
// loaded archives, which are not in the closure, and the differential harness
// compares the module's routing against the same probe on both sides.
#ifndef CCFILESTUB_H
#define CCFILESTUB_H

#include <errno.h>
#include <limits.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define	READ		1
#define	WRITE		2
#define	SEEK_CUR	1
#define	SEEK_END	2
#define	SEEK_SET	0
#define	WW_ERROR	-1
#define	ARRAY_SIZE(x)	(int)(sizeof(x) / sizeof((x)[0]))
#ifndef MIN
#define	MIN(a,b)	((a) < (b) ? (a) : (b))
#endif

/* Win32 `long` is 32 bits in the shipped target and 64 here. */
typedef int32_t cnc_long;

/* `WIN32LIB/WWSTD.H`'s spellings, which `function.h` supplied. */
typedef void VOID;
typedef int32_t LONG;
typedef uint32_t ULONG;
typedef unsigned char BYTE;
#define __cdecl

/* `FUNCTION.H`'s byte helpers. */
inline void * Add_Long_To_Pointer(void * ptr, cnc_long add)
{
	return (void *)((char *)ptr + add);
}

inline void Mem_Copy(void const * source, void * dest, unsigned int length)
{
	if (length) {
		memmove(dest, source, (size_t)length);
	}
}

/* The archive reader, narrowed to the members the module reaches. */
class MixFileClass {
	public:
		char const * Filename;

		MixFileClass(char const * filename) : Filename(filename) {}

		static bool Offset(char const *filename, void ** realptr = 0,
			MixFileClass ** mixfile = 0, cnc_long * offset = 0,
			cnc_long * size = 0);
};

class CCFileClass;

/* `EXTERNS.H`'s loader, reduced to the one overload the compat shim calls. */
void * Load_Alloc_Data(CCFileClass & file);

/* The `function.h` globals the error path reaches. The CD check never fails in
** a harness, and the exit is the game's. */
extern int RequiredCD;
extern int RunningAsDLL;
inline bool Force_CD_Available(int) { return true; }
inline void Prog_End(char const *, bool) {}

typedef FILE * HANDLE_TYPE;
#define	NULL_HANDLE		((FILE *)NULL)

/*
** `CDFileClass`, collapsed to the raw layer. The search-path machinery is not
** in the closure: `Searching` only sets the flag the module toggles around the
** mixfile open, and every open in the module is by an explicit name.
*/
class CDFileClass
{
	public:
		int Rights;
		int BiasStart;
		int BiasLength;

		CDFileClass(char const *filename);
		CDFileClass(void);
		~CDFileClass(void);

		char const * File_Name(void) const { return (Filename); }
		char const * Set_Name(char const *filename) {
			if (Filename != NULL && Allocated) {
				free((char *)Filename);
				Filename = NULL;
				Allocated = false;
			}
			if (filename == NULL) return (NULL);
			Bias(0);
			Filename = strdup(filename);
			if (Filename == NULL) {
				Error(ENOMEM, false, filename);
			}
			Allocated = true;
			return (Filename);
		}
		void Searching(int on) { IsDisabled = !on; }
		int Is_Available(int forced=false) {
			if (Filename == NULL) return (false);
			if (Is_Open()) return (true);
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
			if (Filename == NULL) {
				Error(ENOENT, false);
			}
			Rights = rights;
			char const * mode = NULL;
			switch (rights) {
				default: return (false);
				case READ: mode = "rb"; break;
				case WRITE: mode = "wb"; break;
				case READ|WRITE: mode = "rb+"; break;
			}
			Handle = fopen(Filename, mode);
			if (Handle == NULL_HANDLE) {
				Error(errno, false, Filename);
				return (false);
			}
			if (BiasStart != 0 || BiasLength != -1) {
				Seek(0, SEEK_SET);
			}
			return (true);
		}
		cnc_long Read(void *buffer, cnc_long size) {
			cnc_long bytesread = 0;
			int opened = false;
			if (!Is_Open()) {
				if (!Open(READ)) {
					return (0);
				}
				opened = true;
			}
			if (BiasLength != -1) {
				cnc_long remainder = BiasLength - Seek(0);
				size = size < remainder ? size : remainder;
			}
			while (size > 0) {
				cnc_long desired = size < 32000L ? size : 32000L;
				size_t actual = fread(buffer, 1, (size_t)desired, Handle);
				buffer = (char *)buffer + actual;
				bytesread += (cnc_long)actual;
				size -= (cnc_long)actual;
				if (actual != (size_t)desired) break;
			}
			if (opened) Close();
			return (bytesread);
		}
		cnc_long Seek(cnc_long pos, int dir=SEEK_CUR) {
			if (BiasLength != -1) {
				switch (dir) {
					case SEEK_SET:
						if (pos > BiasLength) {
							pos = BiasLength;
						}
						pos += BiasStart;
						break;
					case SEEK_CUR:
						break;
					case SEEK_END:
						dir = SEEK_SET;
						pos += BiasStart + BiasLength;
						break;
				}
				cnc_long newpos = Raw_Seek(pos, dir) - BiasStart;
				if (newpos < 0) {
					newpos = Raw_Seek(BiasStart, SEEK_SET) - BiasStart;
				}
				if (newpos > BiasLength) {
					newpos = Raw_Seek(BiasStart + BiasLength, SEEK_SET) - BiasStart;
				}
				return (newpos);
			}
			return (Raw_Seek(pos, dir));
		}
		cnc_long Size(void) {
			if (BiasLength != -1) {
				return (BiasLength);
			}
			if (Is_Open()) {
				cnc_long pos = Raw_Seek(0, SEEK_CUR);
				cnc_long end = Raw_Seek(0, SEEK_END);
				Raw_Seek(pos, SEEK_SET);
				return (end);
			}
			FILE * probe = Filename ? fopen(Filename, "rb") : NULL;
			if (probe == NULL) return (0);
			fseek(probe, 0, SEEK_END);
			cnc_long size = (cnc_long)ftell(probe);
			fclose(probe);
			return (size);
		}
		cnc_long Write(void const *buffer, cnc_long size) {
			cnc_long bytesread = 0;
			int opened = false;
			if (!Is_Open()) {
				if (!Open(WRITE)) {
					return (0);
				}
				opened = true;
			}
			while (size > 0) {
				cnc_long desired = size < 32000L ? size : 32000L;
				size_t actual = fwrite(buffer, 1, (size_t)desired, Handle);
				buffer = (char *)buffer + actual;
				bytesread += (cnc_long)actual;
				size -= (cnc_long)actual;
				if (actual != (size_t)desired) {
					Error(ENOSPC, false, Filename);
					break;
				}
			}
			if (BiasLength != -1) {
				if (Raw_Seek(0) > BiasStart + BiasLength) {
					BiasLength = (int)(Raw_Seek(0) - BiasStart);
				}
			}
			fflush(Handle);
			if (opened) Close();
			return (bytesread);
		}
		void Close(void) {
			if (Is_Open()) {
				fclose(Handle);
				Handle = NULL_HANDLE;
			}
		}
		uint32_t Get_Date_Time(void) { return (0); }
		bool Set_Date_Time(uint32_t datetime) { (void)datetime; return (true); }
		void Error(int error, int canretry = false, char const * filename=NULL) {
			(void)error; (void)canretry; (void)filename;
		}
		void Bias(int start, int length=-1) {
			if (start == 0) {
				BiasStart = 0;
				BiasLength = -1;
				return;
			}
			BiasLength = (int)Size();
			BiasStart += start;
			if (length != -1) {
				BiasLength = BiasLength < length ? BiasLength : length;
			}
			BiasLength = BiasLength > 0 ? BiasLength : 0;
			if (Is_Open()) {
				Seek(0, SEEK_SET);
			}
		}
		HANDLE_TYPE Get_File_Handle(void) { return (Handle); }

	protected:
		cnc_long Raw_Seek(cnc_long pos, int dir=SEEK_CUR) {
			if (!Is_Open()) {
				Error(EBADF, false, Filename);
				return (-1);
			}
			if (fseek(Handle, (cnc_long)pos, dir) != 0) {
				Error(errno, false, Filename);
				return (-1);
			}
			return ((cnc_long)ftell(Handle));
		}

	private:
		HANDLE_TYPE Handle;
		char const * Filename;
		bool Allocated;
		unsigned IsDisabled;
};

inline CDFileClass::CDFileClass(void) :
	Rights(READ),
	BiasStart(0),
	BiasLength(-1),
	Handle(NULL_HANDLE),
	Filename(0),
	Allocated(false),
	IsDisabled(false)
{
}

inline CDFileClass::CDFileClass(char const * filename) :
	Rights(READ),
	BiasStart(0),
	BiasLength(-1),
	Handle(NULL_HANDLE),
	Filename(0),
	Allocated(false),
	IsDisabled(false)
{
	Set_Name(filename);
}

inline CDFileClass::~CDFileClass(void)
{
	Close();
	if (Allocated && Filename) {
		free((char *)Filename);
		Filename = NULL;
		Allocated = false;
	}
}

#endif

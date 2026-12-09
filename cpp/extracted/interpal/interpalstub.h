// The closure `interpal.cpp` needs from the umbrella `function.h` -- the
// Tiberian Dawn copy.
//
// `TIBERIANDAWN/INTERPAL.CPP` includes `function.h` and nothing else. Measured
// (`tools/measure_units.py --defines shipped`): the unit is 70 own live lines,
// and the `*Class` set is `CCFileClass` (the palette file I/O),
// `GraphicBufferClass` and `GraphicViewPortClass` -- the last two only as the
// dead parameters of `Interpolate_2X_Scale`, whose entire body the shipped file
// compiles out under `#if (0)`.
//
// Every closure member is supplied here, de-virtualised:
//
//   * `BOOL`/`TRUE`/`FALSE` are the Win32 spellings (`windows.h`'s
//     `typedef int BOOL`; the game's headers guard theirs behind an
//     `#if (0)`, so the -DTRUE_FALSE_DEFINED build supplies them here).
//   * `READ`/`WRITE` are `WWFILE.H:42-43`'s `#define`s (1 and 2).
//   * `MIN` is `WIN32LIB/WWSTD.H`'s template, upper-case -- the shipped file
//     passes `MIN (cap,(int)red)`, and both arguments are `int`.
//   * `GraphicBufferClass`/`GraphicViewPortClass` are the dead parameter
//     types of the compiled-out `Interpolate_2X_Scale`; they are carried as
//     complete-but-empty structs so the (empty) translation keeps the
//     shipped signature.
//   * `CCFileClass` is `CCFILE.H`'s mixfile layer, derived from `CDFileClass`
//     and the Win32 `FileClass` vtable base. The unit reaches six members --
//     the `char const *` constructor, `Is_Available`, `Open(int)`, `Read`,
//     `Write` and `Close` -- and they are spelled here non-virtual and inline
//     over stdio exactly as `cpp/extracted/fuse_td/fusestub.h` spells the
//     base `FileClass` for the differential. A palette-table file the stub
//     writes is a real file, so the C++ and Rust halves of the differential
//     read the same bytes back through the same code paths.
#ifndef INTERPALSTUB_H
#define INTERPALSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* The stub's boolean spellings, as the shipped unit uses them. */
#define TRUE 1
#define FALSE 0
typedef int BOOL;

/* `WWFILE.H:42-43`'s access modes. */
#define READ  1
#define WRITE 2

/* The Win32 width the file layer's `long`s spell, pinned to 32 bits -- the
** shipped binary's `long`. */
typedef int32_t cnc_long;

/* `MAX` and `MIN`, from `WIN32LIB/WWSTD.H` (case-sensitive: upper-case). The
** unit only uses `MIN`, and both of its arguments are `int`. */
template<class T> T MIN(T a, T b)
{
	return (b < a) ? b : a;
}

template<class T> T MAX(T a, T b)
{
	return (b > a) ? b : a;
}

/* The dead parameter types of the compiled-out `Interpolate_2X_Scale`
** (`GRAPHDD.H`'s surface classes). The unit never constructs one and the
** function's body is `#if (0)`'d out; they exist so the shipped signature
** survives. */
class GraphicBufferClass
{
	public:
};

class GraphicViewPortClass
{
	public:
};

typedef FILE * HANDLE_TYPE;
#define	NULL_HANDLE		((FILE *)NULL)

/* `CCFILE.H`'s file layer, de-virtualised: the six members the unit reaches,
** inline over stdio. */
class CCFileClass
{
	public:
		CCFileClass(void)
		{
			Handle = NULL_HANDLE;
			Name[0] = '\0';
		}

		CCFileClass(char const *filename)
		{
			Handle = NULL_HANDLE;
			Name[0] = '\0';
			Set_Name(filename);
		}

		char const * Set_Name(char const *filename)
		{
			strncpy(Name, filename ? filename : "", sizeof(Name)-1);
			Name[sizeof(Name)-1] = '\0';
			return (Name);
		}

		int Is_Open(void) const
		{
			return (Handle != NULL_HANDLE);
		}

		int Is_Available(int forced=false)
		{
			(void)forced;
			if (Name[0] == '\0') return (false);
			if (Is_Open()) return (true);
			FILE * probe = fopen(Name, "rb");
			if (probe == NULL) return (false);
			fclose(probe);
			return (true);
		}

		int Open(char const *filename, int rights=READ)
		{
			Set_Name(filename);
			return (Open(rights));
		}

		int Open(int rights=READ)
		{
			Close();
			if (Name[0] == '\0') return (false);
			char const * mode = NULL;
			switch (rights) {
				default: return (false);
				case READ: mode = "rb"; break;
				case WRITE: mode = "wb"; break;
			}
			Handle = fopen(Name, mode);
			return (Handle != NULL_HANDLE);
		}

		cnc_long Read(void *buffer, cnc_long size)
		{
			if (!Is_Open()) return (0);
			return ((cnc_long)fread(buffer, 1, (size_t)size, Handle));
		}

		cnc_long Write(void const *buffer, cnc_long size)
		{
			if (!Is_Open()) return (0);
			return ((cnc_long)fwrite(buffer, 1, (size_t)size, Handle));
		}

		void Close(void)
		{
			if (Is_Open()) {
				fclose(Handle);
				Handle = NULL_HANDLE;
			}
		}

		/* The shipped members the unit does not reach, kept unimplemented:
		** the de-virtualised closure carries exactly the reached surface. */
		void Error(int, int = false, char const * = NULL) {}

		char Name[64];

	private:
		HANDLE_TYPE Handle;
};

#endif

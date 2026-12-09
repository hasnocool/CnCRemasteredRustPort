// The closure TIBERIANDAWN/JSHELL.CPP needs from the object model.
//
// JSHELL.CPP includes `function.h`, the umbrella that pulls in the whole object
// model, plus `wwfile.h` for the file interface. Measured with
// `tools/measure_units.py --defines shipped TIBERIANDAWN/JSHELL.CPP`: 137 own
// live lines and the `*Class` set is `['FileClass']` -- and `FileClass` is only
// a reference parameter here, never derived from. It is de-virtualised below in
// the way `expand_td` and `cfile` do for their file seams: the same call shapes,
// a scripted body, no vtable.
//
// Everything the live code names, transcribed from a header that is in the
// tree:
//
//   * `IControl_Type` -- `WIN32LIB/TILE.H`'s C&C layout (`#if (1)` branch,
//     "C&C version"): 24 bytes, with `long` pinned to `int32_t`. `Small_Icon`
//     reads `Map[iconnum]` and `Icons[iconnum * 24 * 24]`.
//   * `WindowList`/`WINDOWX..WINDOWCURSORY` -- `WIN32LIB/WW_WIN.H:57-72`.
//   * `CompHeaderType` -- `WIN32LIB/IFF.H:87-93`.
//   * `TLucentType` -- `FUNCTION.H:148-153`.
//   * `BuffType` (`BufferClass`) -- `WIN32LIB/BUFFER.H:56-92`: only
//     `Get_Buffer` and `Get_Size` are reached.
//   * `FileClass` -- `WWFILE.H:54-80`, de-virtualised to the five calls the
//     unit makes (`Is_Open`, `Open`, `Read`, `Seek`, `Size`, `Close`).
//   * `Add_Long_To_Pointer` -- `WIN32LIB/MEMFLAG.H:95`, inline: pointer plus
//     signed 32-bit offset.
//   * `Mem_Copy` -- `WIN32LIB/MEMFLAG.H:91`.
//   * `Uncompress_Data` -- `WIN32LIB/IFF.H:122`; the body is
//     `WIN32LIB/LOAD.CPP:330-384` (NOCOMPRESS copies, LCW decodes, HORIZONTAL
//     is compiled out in the shipped build).
//   * `Build_Fading_Table` / `Conquer_Build_Fading_Table` -- declared in
//     `WIN32LIB/MISC.H:233` and `FUNCTION.H:698`; the definitions are MASM
//     (`TIBERIANDAWN/SUPPORT.ASM:192-379` carries the Conquer variant; the
//     plain one lives in the Win32 library and is not in the tree). The
//     `jshellstub.cpp` spellings are the portable transcriptions documented
//     there.
//   * `Prog_End`, `Mono_Printf`, `GlyphX_Debug_Print`, `RunningAsDLL` --
//     `WIN32LIB/MISC.H:145`, `MONOC.H:179`, `FUNCTION.H:781,978`.
//
// The Win32 `long`/`unsigned long` are pinned to `int32_t`/`uint32_t` in every
// source the closure carries. `unsigned int` stays 32 bits on both hosts.
#ifndef JSHELLSTUB_H
#define JSHELLSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>

#ifndef TRUE_FALSE_DEFINED
#define TRUE_FALSE_DEFINED
#endif

#define TRUE 1
#define FALSE 0

typedef int BOOL;

#ifndef SEEK_SET
#define SEEK_SET 0
#define SEEK_CUR 1
#define SEEK_END 2
#endif

/* `WIN32LIB/TILE.H`'s C&C `IControl_Type`: a multiple of 16 bytes, with the
** Win32 `long` fields pinned to 32 bits. `Small_Icon` only reaches `Map` and
** `Icons`, but the whole shipped layout is kept so the field offsets are the
** shipped ones. */
typedef struct {
	int16_t Width;			/* Width of icons (pixels). */
	int16_t Height;			/* Height of icons (pixels). */
	int16_t Count;			/* Number of (logical) icons in this set. */
	int16_t Allocated;		/* Was this iconset allocated? */
	int32_t Size;			/* Size of entire iconset memory block. */
	unsigned char *Icons;		/* Offset from buffer start to icon data. */
	int32_t Palettes;		/* Offset from buffer start to palette data. */
	int32_t Remaps;			/* Offset from buffer start to remap index data. */
	int32_t TransFlag;		/* Offset for transparency flag table. */
	unsigned char *Map;		/* Icon map offset (if present). */
} IControl_Type;

/* `WIN32LIB/WW_WIN.H:57-72`. */
typedef enum {
	WINDOWX,			/* X byte position of left edge. */
	WINDOWY,			/* Y pixel position of top edge. */
	WINDOWWIDTH,			/* Width in bytes of the window. */
	WINDOWHEIGHT,			/* Height in pixels of the window. */
	WINDOWFCOL,			/* Default foreground color. */
	WINDOWBCOL,			/* Default background color. */
	WINDOWCURSORX,			/* Current cursor X position (in rows). */
	WINDOWCURSORY,			/* Current cursor Y position (in lines). */
	WINDOWPADDING=0x1000
} WindowIndexType;

extern int32_t WindowList[16][8];

/* `WIN32LIB/IFF.H:87-93`. `long Size` is the Win32 four-byte width. */
typedef struct {
	char Method;			/* Compression method (CompressionType). */
	char pad;			/* Reserved pad byte (always 0). */
	int32_t Size;			/* Size of the uncompressed data. */
	int16_t Skip;			/* Number of bytes to skip before data. */
} CompHeaderType;

/* `WIN32LIB/IFF.H:76-83`. */
typedef enum {
	NOCOMPRESS,			/* No compression (raw data). */
	LZW12,				/* LZW 12 bit codes. */
	LZW14,				/* LZW 14 bit codes. */
	HORIZONTAL,			/* Run length encoding (RLE). */
	LCW				/* Westwood proprietary compression. */
} CompressionType;

/* `FUNCTION.H:148-153`. */
typedef struct {
	unsigned char SourceColor;
	unsigned char DestColor;
	unsigned char Fading;
	unsigned char reserved;
} TLucentType;

/* `WIN32LIB/BUFFER.H:56-92`, narrowed to the two accessors the unit reaches. */
class BufferClass {
	public:
		void *Buffer;
		int32_t Size;

		BufferClass(void) : Buffer(0), Size(0) {}
		void * Get_Buffer(void) { return(Buffer); }
		int32_t Get_Size(void) { return(Size); }
};

typedef BufferClass BuffType;

/* `WWFILE.H:54-80`, de-virtualised. The shipped interface is pure-virtual; the
** unit only holds a reference and calls six methods, so the seam is a concrete
** scripted file with the shipped call shapes. */
class FileClass {
	public:
		unsigned char const *Data;
		int32_t DataSize;
		int32_t Position;
		int32_t OpenFlag;
		int32_t Rights;

		FileClass(void) : Data(0), DataSize(0), Position(0), OpenFlag(0),
			Rights(0) {}

		int Is_Open(void) const { return(OpenFlag); }

		int Open(int rights = 1) {
			Rights = rights;
			Position = 0;
			OpenFlag = 1;
			return(1);
		}

		int Close(void) {
			OpenFlag = 0;
			return(0);
		}

		int32_t Read(void *buffer, int32_t size) {
			int32_t avail = DataSize - Position;
			if (avail < 0) avail = 0;
			if (size > avail) size = avail;
			if (size > 0 && Data) {
				memcpy(buffer, Data + Position, (size_t)size);
			}
			Position += size;
			return(size);
		}

		int32_t Seek(int32_t pos, int dir = SEEK_CUR) {
			if (dir == SEEK_SET) {
				Position = pos;
			} else if (dir == SEEK_END) {
				Position = DataSize + pos;
			} else {
				Position += pos;
			}
			if (Position < 0) Position = 0;
			return(Position);
		}

		int32_t Size(void) { return(DataSize); }
};

/* `WIN32LIB/MEMFLAG.H:95`. */
inline void *Add_Long_To_Pointer(void const *ptr, int32_t size)
{
	return((void *)((char const *)ptr + size));
}

/* `<string.h>`, with the Win32 `unsigned long` pinned. */
inline void Mem_Copy(void const *source, void *dest, uint32_t bytes_to_copy)
{
	memcpy(dest, source, (size_t)bytes_to_copy);
}

/* `WIN32LIB/IFF.H:122`, body from `WIN32LIB/LOAD.CPP:330-384`. */
uint32_t Uncompress_Data(void const *src, void *dst);

/* `WIN32LIB/MISC.H:233` and `FUNCTION.H:698`; the MASM bodies are
** `TIBERIANDAWN/SUPPORT.ASM:192-379` (Conquer) and the Win32 library (plain).
** `jshellstub.cpp` carries the portable transcriptions. */
void *Build_Fading_Table(void const *palette, void const *dest, int32_t color, int32_t frac);
void *Conquer_Build_Fading_Table(void const *palette, void *dest, int32_t color, int32_t frac);

/* `WIN32LIB/MISC.H:145`, `MONOC.H:179`, `FUNCTION.H:781,978`. */
void Prog_End(void);
int Mono_Printf(char const *string, ...);
void GlyphX_Debug_Print(char const *debug_text);
extern bool RunningAsDLL;

#endif

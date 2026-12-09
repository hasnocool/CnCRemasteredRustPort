// The closure `REDALERT/JSHELL.CPP` needs from the object model.
//
// JSHELL.CPP includes `function.h` (the umbrella that pulls in the whole object
// model) plus `wwfile.h` (the pure-virtual file interface). Measured with
// `tools/measure_units.py --defines shipped REDALERT/JSHELL.CPP`: 173 own live
// lines and the `*Class` set `['BufferClass', 'CCFileClass', 'FileClass',
// 'PaletteClass', 'RGBClass']`. None is derived from by the unit; they are
// flattened here to the calls the live code makes, with the shipped bodies:
//
//   * `IControl_Type` -- `WIN32LIB/TILE.H:71-87`'s active C&C layout: 40
//     bytes, with `long` pinned to `int32_t`. `Small_Icon` reads the `Icons`
//     and `Map` byte offsets.
//   * `WindowList`/`WINDOWX..WINDOWCURSORY` -- `WIN32LIB/WW_WIN.H:57-72`.
//   * `CompHeaderType`, `CompressionType`, `PicturePlaneType` --
//     `WIN32LIB/IFF.H:59-95`.
//   * `TLucentType` -- `FUNCTION.H:238-243`.
//   * `RGBClass` -- `RGB.H:71-146`: the 6-bit guns, the shipped assignment
//     operator, `Adjust` (`RGB.CPP:67-87`) and `Difference`
//     (`RGB.CPP:109-122`).
//   * `PaletteClass` -- `PALETC.H:45-74`: the 256-entry palette, the two
//     `operator[]` spellings, `Get_Data` and `Closest_Color`
//     (`PALETC.CPP:325-343`).
//   * `BufferClass` -- `WIN32LIB/BUFFER.H:56-92`, narrowed to `Buffer`, `Size`
//     and the two accessors. `COMPAT.H:39` makes `BuffType` this class.
//   * `FileClass`/`CCFileClass` -- `WWFILE.H:69-91` and `CCFILE.H:50-90`,
//     de-virtualised to the calls the unit makes; the bytes come from
//     `CCFile_Test_Data`, which the harness mounts.
//   * `Mem_Copy`, `Add_Long_To_Pointer` -- `WIN32LIB/MEMFLAG.H:91-95`.
//   * `Uncompress_Data` -- `WIN32LIB/IFF.H:122`; body from
//     `WIN32LIB/LOAD.CPP:330-384`.
//   * `Prog_End`, `Mono_Printf`, `GlyphX_Debug_Print`, `RunningAsDLL` --
//     `WIN32LIB/MISC.H:145`, `MONOC.H:227`, `FUNCTION.H:1021`.
//
// The Win32 `long`/`unsigned long` are pinned to `int32_t`/`uint32_t` in every
// source the closure carries.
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

/* `WIN32LIB/TILE.H:71-87`, the active layout: 40 bytes with the Win32 `long`
** offsets pinned to 32 bits. `Small_Icon` reaches `Icons` and `Map`. */
typedef struct {
	int16_t Width;
	int16_t Height;
	int16_t Count;
	int16_t Allocated;
	int16_t MapWidth;
	int16_t MapHeight;
	int32_t Size;
	int32_t Icons;
	int32_t Palettes;
	int32_t Remaps;
	int32_t TransFlag;
	int32_t ColorMap;
	int32_t Map;
} IControl_Type;

/* `WIN32LIB/WW_WIN.H:57-72`. */
typedef enum {
	WINDOWX,
	WINDOWY,
	WINDOWWIDTH,
	WINDOWHEIGHT,
	WINDOWFCOL,
	WINDOWBCOL,
	WINDOWCURSORX,
	WINDOWCURSORY,
	WINDOWPADDING=0x1000
} WindowIndexType;

extern int32_t WindowList[16][8];

/* `WIN32LIB/IFF.H:59-95`. */
typedef enum {
	NOCOMPRESS,
	LZW12,
	LZW14,
	HORIZONTAL,
	LCW
} CompressionType;

typedef enum {
	BM_AMIGA,
	BM_MCGA,

	BM_DEFAULT=BM_MCGA
} PicturePlaneType;

typedef struct {
	char Method;
	char pad;
	int32_t Size;
	int16_t Skip;
} CompHeaderType;

/* `FUNCTION.H:238-243`. */
typedef struct {
	unsigned char SourceColor;
	unsigned char DestColor;
	unsigned char Fading;
	unsigned char reserved;
} TLucentType;

/* `RGB.H:71-146`, with the shipped `Adjust`/`Difference` bodies. */
class RGBClass
{
	public:
		RGBClass(void) : Red(0), Green(0), Blue(0) {};
		RGBClass(unsigned char red, unsigned char green, unsigned char blue) :
				Red((unsigned char)(red >> 2)),
				Green((unsigned char)(green >> 2)),
				Blue((unsigned char)(blue >> 2))
			{};

		RGBClass & operator = (RGBClass const & rgb) {
			if (this == &rgb) return(*this);
			Red = rgb.Red;
			Green = rgb.Green;
			Blue = rgb.Blue;
			return(*this);
		};

		void Adjust(int ratio, RGBClass const & rgb) {
			ratio &= 0x00FF;
			int value = (int)rgb.Red - (int)Red;
			Red = (int)Red + (value * ratio) / 256;
			value = (int)rgb.Green - (int)Green;
			Green = (int)Green + (value * ratio) / 256;
			value = (int)rgb.Blue - (int)Blue;
			Blue = (int)Blue + (value * ratio) / 256;
		};

		int Difference(RGBClass const & rgb) const {
			int r = (int)Red - (int)rgb.Red;
			if (r < 0) r = -r;
			int g = (int)Green - (int)rgb.Green;
			if (g < 0) g = -g;
			int b = (int)Blue - (int)rgb.Blue;
			if (b < 0) b = -b;
			return(r*r + g*g + b*b);
		};

		friend class PaletteClass;

	private:
		unsigned char Red;
		unsigned char Green;
		unsigned char Blue;
};

/* `PALETC.H:45-74`, with the shipped `Closest_Color` body. */
class PaletteClass
{
	public:
		enum {
			COLOR_COUNT=256
		};

		PaletteClass(void) {};

		RGBClass & operator[] (unsigned index) {
			return(Palette[index % COLOR_COUNT]);
		};

		const RGBClass & operator[] (unsigned index) const {
			return(Palette[index % COLOR_COUNT]);
		};

		void const * Get_Data(void) const { return(&Palette[0]); };
		void * Get_Data(void) { return(&Palette[0]); };

		int Closest_Color(RGBClass const & rgb) const {
			int closest = 0;
			int value = -1;
			RGBClass const * ptr = &Palette[0];
			for (int index = 0; index < COLOR_COUNT; index++) {
				int difference = rgb.Difference(*ptr++);
				if (value == -1 || difference < value) {
					value = difference;
					closest = index;
				}
			}
			return(closest);
		};

	protected:
		RGBClass Palette[COLOR_COUNT];
};

/* `WIN32LIB/BUFFER.H:56-92`, narrowed to the reached surface. `COMPAT.H:39`
** makes `BuffType` an alias of it. */
class BufferClass
{
	public:
		void *Buffer;
		int32_t Size;

		BufferClass(void) : Buffer(0), Size(0) {};
		BufferClass(void * ptr, int32_t size) : Buffer(ptr), Size(size) {};
		void * Get_Buffer(void) { return(Buffer); };
		int32_t Get_Size(void) { return(Size); };
};

typedef BufferClass BuffType;

/* The bytes the harness mounts for the next `CCFileClass(filename)`; a real
** MIX lookup is asset I/O, not this unit's arithmetic. */
extern unsigned char const * CCFile_Test_Data;
extern int32_t CCFile_Test_Size;

/* `WWFILE.H:69-91`, de-virtualised: the calls this unit makes, over the
** mounted bytes. */
class FileClass
{
	public:
		unsigned char const * Data;
		int32_t DataSize;
		int32_t Position;
		int32_t OpenFlag;
		int32_t Rights;

		FileClass(void) : Data(0), DataSize(0), Position(0), OpenFlag(0),
			Rights(0) {};

		int Is_Available(int forced = 0) {
			(void)forced;
			return(Data != 0);
		};

		int Is_Open(void) const { return(OpenFlag); };

		int Open(int rights = 1) {
			Rights = rights;
			Position = 0;
			OpenFlag = 1;
			return(1);
		};

		int32_t Read(void *buffer, int32_t size) {
			int32_t avail = DataSize - Position;
			if (avail < 0) avail = 0;
			if (size > avail) size = avail;
			if (size > 0 && Data) {
				memcpy(buffer, Data + Position, (size_t)size);
			}
			Position += size;
			return(size);
		};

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
		};

		int32_t Size(void) { return(DataSize); };

		int Close(void) {
			OpenFlag = 0;
			return(0);
		};
};

/* `CCFILE.H:50-90`, de-virtualised. The constructor mounts the harness bytes
** and remembers the name; the shipped mixfile lookup is asset I/O. */
class CCFileClass : public FileClass
{
	public:
		char Name[64];

		CCFileClass(void) : FileClass() { Name[0] = '\0'; };

		CCFileClass(char const * filename) : FileClass() {
			strncpy(Name, filename, sizeof(Name) - 1);
			Name[sizeof(Name) - 1] = '\0';
			Data = CCFile_Test_Data;
			DataSize = CCFile_Test_Size;
		};
};

/* `WIN32LIB/MEMFLAG.H:91-95`. */
inline void *Add_Long_To_Pointer(void const *ptr, int32_t size)
{
	return((void *)((char const *)ptr + size));
}

inline void Mem_Copy(void const *source, void *dest, uint32_t bytes_to_copy)
{
	memcpy(dest, source, (size_t)bytes_to_copy);
}

/* `WIN32LIB/IFF.H:122`, body from `WIN32LIB/LOAD.CPP:330-384`. */
uint32_t Uncompress_Data(void const *src, void *dst);

/* `WIN32LIB/MISC.H:233`; the plain fade body is in the Win32 library. */
void *Build_Fading_Table(void const *palette, void const *dest, int32_t color,
                         int32_t frac);

/* `WIN32LIB/MISC.H:145`, `MONOC.H:227`, `FUNCTION.H:1021`. */
void Prog_End(char const *why, bool fatal);
int Mono_Printf(char const *string, ...);
void GlyphX_Debug_Print(char const *debug_text);
void Emergency_Exit(int code);
extern bool RunningAsDLL;

#endif

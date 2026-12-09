// The behavioural half of the `jshell` closure.
//
// `REDALERT/JSHELL.CPP` reaches seams that live outside the unit:
//
//   * `Uncompress_Data` -- `WIN32LIB/LOAD.CPP:330-384`, transcribed with the
//     Win32 widths pinned. NOCOMPRESS copies `Size` bytes; LCW routes to the
//     separately extracted `LCW_Uncompress` (`REDALERT/LCWUNCMP.CPP`); the
//     HORIZONTAL branch is compiled out in the shipped build.
//   * `Build_Fading_Table` -- declared `WIN32LIB/MISC.H:233`, defined in the
//     Win32 library, which is not in the tree. The spelling below is the
//     documented C&C fade: each gun moves `(orig-target)*frac/256` toward the
//     target and the nearest palette entry is selected. This is a seam, not
//     the unit under test; the Rust side carries the identical spelling and
//     the harness pins that both sides agree.
//   * `Prog_End`, `Mono_Printf`, `GlyphX_Debug_Print`, `Emergency_Exit` --
//     recorders; a harness never reaches the fatal path.
//   * `WindowList` -- `GLOBALS.CPP:913`, the 16-window array.
//   * `CCFile_Test_Data`/`CCFile_Test_Size` -- the bytes the harness mounts
//     for `CCFileClass(filename)`; the shipped MIX lookup is asset I/O.
#include "jshellstub.h"

#include <string.h>

/* `WIN32LIB/IFF.H:76-83`, already visible. */
extern "C" uint32_t LCW_Uncompress(void *source, void *dest, uint32_t length);

/* `GLOBALS.CPP:913`. */
int32_t WindowList[16][8];

bool RunningAsDLL = false;

unsigned char const * CCFile_Test_Data = 0;
int32_t CCFile_Test_Size = 0;

void Prog_End(char const *why, bool fatal)
{
	(void)why;
	(void)fatal;
}

int Mono_Printf(char const *string, ...)
{
	(void)string;
	return(0);
}

void GlyphX_Debug_Print(char const *debug_text)
{
	(void)debug_text;
}

void Emergency_Exit(int code)
{
	(void)code;
}

uint32_t Uncompress_Data(void const *src, void *dst)
{
	uint32_t uncomp_size;
	uint32_t skip;
	CompressionType method;

	if (!src || !dst) return(0);

	uncomp_size = (uint32_t)((CompHeaderType const *)src)->Size;
	skip = (uint32_t)((CompHeaderType const *)src)->Skip;
	method = (CompressionType)((CompHeaderType const *)src)->Method;
	src = Add_Long_To_Pointer(src, (int32_t)sizeof(CompHeaderType) + (int32_t)skip);

	switch (method) {
		default:
		case NOCOMPRESS:
			Mem_Copy(src, dst, uncomp_size);
			break;

		case HORIZONTAL:
			break;

		case LCW:
			LCW_Uncompress((void *)src, dst, uncomp_size);
			break;
	}

	return(uncomp_size);
}

void *Build_Fading_Table(void const *palette, void const *dest, int32_t color,
                         int32_t frac)
{
	unsigned char const *pal;
	unsigned char *out;

	if (!palette || !dest) return((void *)dest);

	pal = (unsigned char const *)palette;
	out = (unsigned char *)dest;
	if (frac > 255) frac = 255;
	if (frac < 0) frac = 0;

	int tr = pal[color * 3 + 0];
	int tg = pal[color * 3 + 1];
	int tb = pal[color * 3 + 2];

	for (int index = 0; index < 256; index++) {
		int origr = pal[index * 3 + 0];
		int origg = pal[index * 3 + 1];
		int origb = pal[index * 3 + 2];
		int idealr = origr - (((origr - tr) * frac) >> 8);
		int idealg = origg - (((origg - tg) * frac) >> 8);
		int idealb = origb - (((origb - tb) * frac) >> 8);
		int best = 0;
		int64_t bestvalue = -1;

		for (int id = 0; id < 256; id++) {
			int dr = pal[id * 3 + 0] - idealr;
			int dg = pal[id * 3 + 1] - idealg;
			int db = pal[id * 3 + 2] - idealb;
			int64_t diff = (int64_t)dr * dr + (int64_t)dg * dg + (int64_t)db * db;
			if (bestvalue < 0 || diff < bestvalue) {
				bestvalue = diff;
				best = id;
			}
		}
		out[index] = (unsigned char)best;
	}

	return((void *)dest);
}

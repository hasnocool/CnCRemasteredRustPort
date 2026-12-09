// The behavioural half of the `jshell_td` closure.
//
// `TIBERIANDAWN/JSHELL.CPP` reaches five seams that live outside the unit:
//
//   * `Uncompress_Data` -- `WIN32LIB/LOAD.CPP:330-384`, transcribed here with
//     the Win32 widths pinned. NOCOMPRESS copies `Size` bytes; LCW routes to
//     the separately extracted `LCW_Uncompress` (`REDALERT/LCWUNCMP.CPP`, also
//     the decoder the Rust side routes to through `cnc_lcwuncmp`); HORIZONTAL
//     is compiled out in the shipped build (`#if LIB_EXTERNS_RESOLVED`) and is
//     likewise a no-op here.
//   * `Build_Fading_Table` -- declared `WIN32LIB/MISC.H:233`, defined in the
//     Win32 library, which is not in the tree. The spelling below is the
//     documented C&C fade: each gun moves `(orig-target)*frac/256` toward the
//     target and the nearest palette entry is selected. It is a seam, not the
//     unit under test; the Rust side carries the identical spelling and the
//     harness pins that both sides agree.
//   * `Conquer_Build_Fading_Table` -- `TIBERIANDAWN/SUPPORT.ASM:192-379` is the
//     shipped MASM. This is its portable transcription: black stays black, the
//     main sweep covers 1..239, the nearest match is searched in the 16-entry
//     exception range 240..255, and 240..255 are then filled with themselves so
//     repeated shadowing is deterministic.
//   * `Prog_End`, `Mono_Printf`, `GlyphX_Debug_Print` -- recorders; a harness
//     never reaches the fatal path.
//   * `WindowList` -- the shipped `GLOBALS.CPP:913` array, sized to the 16
//     windows the shipped initialiser lists.
#include "jshellstub.h"

#include <string.h>

/* `WIN32LIB/IFF.H:76-83`, already visible. */
extern "C" uint32_t LCW_Uncompress(void *source, void *dest, uint32_t length);

/* `GLOBALS.CPP:913`. */
int32_t WindowList[16][8];

bool RunningAsDLL = false;

void Prog_End(void)
{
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

void *Build_Fading_Table(void const *palette, void const *dest, int32_t color, int32_t frac)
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

void *Conquer_Build_Fading_Table(void const *palette, void *dest, int32_t color, int32_t frac)
{
	unsigned char const *pal;
	unsigned char *out;
	int tr, tg, tb;
	int index;

	if (!palette || !dest) return(dest);

	pal = (unsigned char const *)palette;
	out = (unsigned char *)dest;
	if (frac > 255) frac = 255;

	tr = pal[color * 3 + 0];
	tg = pal[color * 3 + 1];
	tb = pal[color * 3 + 2];

	out[0] = 0;

	for (index = 1; index < 240; index++) {
		int origr = pal[index * 3 + 0];
		int origg = pal[index * 3 + 1];
		int origb = pal[index * 3 + 2];
		int half = frac >> 1;
		int idealr = (unsigned char)(origr - (unsigned char)(((int16_t)((int8_t)(origr - tr) * (int8_t)half) << 1) >> 8));
		int idealg = (unsigned char)(origg - (unsigned char)(((int16_t)((int8_t)(origg - tg) * (int8_t)half) << 1) >> 8));
		int idealb = (unsigned char)(origb - (unsigned char)(((int16_t)((int8_t)(origb - tb) * (int8_t)half) << 1) >> 8));
		uint32_t matchvalue = 0xFFFFFFFFu;
		int matchcolor = color;

		for (int id = 240; id < 256; id++) {
			int dr = (int8_t)(pal[id * 3 + 0] - idealr);
			int dg = (int8_t)(pal[id * 3 + 1] - idealg);
			int db = (int8_t)(pal[id * 3 + 2] - idealb);
			uint32_t diff = (uint32_t)(dr * dr + dg * dg + db * db);

			if (diff == 0) {
				matchcolor = id;
				break;
			}
			if (diff < matchvalue) {
				matchvalue = diff;
				matchcolor = id;
			}
		}
		out[index] = (unsigned char)matchcolor;
	}

	for (index = 240; index < 256; index++) {
		out[index] = (unsigned char)index;
	}

	return(dest);
}

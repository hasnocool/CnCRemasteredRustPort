#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// The behaviour the credit display's closure carries -- recorders, not paint.
//
// `CREDITS.CPP:76-98` draws the credit tab, prints the running value and plays
// the up/down sample; `CREDITS.CPP:126-170` reads the player's money and steps
// the displayed total toward it. The arithmetic of both routines is the
// module. The display, sound, tab and map calls they make are the closure
// declared in `creditsstub.h`; this file supplies those calls for the C++ side
// of the differential harness, recording what was asked for so the Rust side
// can be compared against it without a screen or a sound card.
//
// The record layout is repeated verbatim in `cpp/harness/credits_td_diff.cpp`
// (one definition per translation unit, identical tokens) and in
// `rust/cnc_credits_td/src/lib.rs`'s `#[repr(C)] DrawRecord`. The accessor is a
// plain C symbol both sides declare.
#include "credits.h"

#include <stdarg.h>

struct CNC_Credits_Record {
	int SoundCalls;
	int SoundVoc[4];
	int SoundVolume[4];
	int SoundVariation[4];

	int TabCalls;

	int PrintCalls;
	char PrintText[4][16];
	int PrintX[4];
	int PrintY[4];
	int PrintFore[4];
	int PrintBack[4];
	int PrintFlag[4];
	cnc_long PrintData[4];

	int MapCalls;
	int MapComplete[4];

	int ResolutionCalls;
};

static CNC_Credits_Record Record;

GraphicViewPortClass SeenBuff = { 640 };
DisplayClass Map;
HouseClass *PlayerPtr = NULL;

static void Copy_Text(char *dest, char const *src)
{
	int i = 0;
	if (src != NULL) {
		for (; i < 15 && src[i] != '\0'; i++) {
			dest[i] = src[i];
		}
	}
	for (; i < 16; i++) {
		dest[i] = '\0';
	}
}

int Bound(int original, int min, int max)
{
	/* `JSHELL.H:188-201`'s shipped asm orders the pair, then clamps. */
	if (min > max) {
		int t = min;
		min = max;
		max = t;
	}
	if (original < min) {
		original = min;
	}
	if (original > max) {
		original = max;
	}
	return original;
}

int Sound_Effect(VocType voc, VolType volume, int variation, signed short panvalue)
{
	(void)panvalue;
	int i = Record.SoundCalls;
	if (i < 4) {
		Record.SoundVoc[i] = (int)voc;
		Record.SoundVolume[i] = (int)volume;
		Record.SoundVariation[i] = variation;
	}
	Record.SoundCalls++;
	return 1;
}

/* The last named parameter is the shipped enum, which is subject to default
** argument promotion in the varargs position; clang warns although the ABI
** promotes it identically. */
#if defined(__clang__)
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wvarargs"
#endif
void Fancy_Text_Print(char const *text, unsigned x, unsigned y, unsigned fore, unsigned back, TextPrintType flag, ...)
{
	va_list ap;
	va_start(ap, flag);
	cnc_long data = va_arg(ap, cnc_long);
	va_end(ap);

	int i = Record.PrintCalls;
	if (i < 4) {
		Copy_Text(Record.PrintText[i], text);
		Record.PrintX[i] = (int)x;
		Record.PrintY[i] = (int)y;
		Record.PrintFore[i] = (int)fore;
		Record.PrintBack[i] = (int)back;
		Record.PrintFlag[i] = (int)flag;
		Record.PrintData[i] = data;
	}
	Record.PrintCalls++;
}
#if defined(__clang__)
#pragma clang diagnostic pop
#endif

void TabClass::Draw_Credits_Tab(void)
{
	Record.TabCalls++;
}

void DisplayClass::Flag_To_Redraw(bool complete)
{
	int i = Record.MapCalls;
	if (i < 4) {
		Record.MapComplete[i] = complete ? 1 : 0;
	}
	Record.MapCalls++;
}

int GraphicViewPortClass::Get_Width(void) const
{
	return (Width);
}

int Get_Resolution_Factor(void)
{
	Record.ResolutionCalls++;
	return ((SeenBuff.Get_Width() == 320) ? 0 : 1);
}

extern "C" const CNC_Credits_Record *CNC_Credits_Record_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_Credits_Record_Reset(void)
{
	Record = CNC_Credits_Record();
	for (int i = 0; i < 4; i++) {
		for (int c = 0; c < 16; c++) {
			Record.PrintText[i][c] = '\0';
		}
	}
}

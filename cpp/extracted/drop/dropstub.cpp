// The closure inputs the drop list takes from the display layer.
//
// `DROP.CPP` draws nothing. Its constructor calls `Fancy_Text_Print("", 0, 0,
// 0, 0, flags)` and then reads `FontHeight` (`DROP.CPP:46-47`); the list base
// computes `LineHeight = FontHeight+FontYSpacing-1` (`LIST.CPP:105-106`).
// Those globals are display state, so the differential harness sets them on
// both sides and the printer call is recorded instead of painted. `Focused` is
// the shipped gadget focus pointer (`GADGET.H:199`), defined here because the
// inline focus guard writes it.
#include "drop.h"

int FontHeight = 0;
int FontYSpacing = 0;

GadgetClass *GadgetClass::Focused = 0;

/* The shipped `Set_Selected_Index(char const *)` compares with `stricmp`;
** the crate's `cnc_strcasecmp` is the same implementation, so the harness
** compares two callers of one function. */
extern "C" int cnc_strcasecmp(char const * a, char const * b);

int stricmp(char const * a, char const * b)
{
	return cnc_strcasecmp(a, b);
}

struct DropPrintRecord {
	unsigned Calls;
	unsigned X;
	unsigned Y;
	unsigned Back;
	unsigned Flag;
	unsigned ForeIsNull;
	char Text[4];
};

static DropPrintRecord PrintRecord = {0, 0, 0, 0, 0, 0, {0, 0, 0, 0}};

void Fancy_Text_Print(char const * text, unsigned x, unsigned y, RemapControlType * fore, unsigned back, TextPrintType flag)
{
	if (PrintRecord.Calls == 0) {
		PrintRecord.Text[0] = (text) ? text[0] : 0;
		PrintRecord.X = x;
		PrintRecord.Y = y;
		PrintRecord.ForeIsNull = (fore == 0) ? 1 : 0;
		PrintRecord.Back = back;
		PrintRecord.Flag = flag;
	}
	PrintRecord.Calls++;
}

extern "C" void CNC_Drop_Font_Set(int height, int yspacing)
{
	FontHeight = height;
	FontYSpacing = yspacing;
}

extern "C" int CNC_Drop_Font_Height_Get(void)
{
	return FontHeight;
}

extern "C" int CNC_Drop_Font_YSpacing_Get(void)
{
	return FontYSpacing;
}

extern "C" void CNC_Drop_Print_Reset(void)
{
	PrintRecord.Calls = 0;
	PrintRecord.X = 0;
	PrintRecord.Y = 0;
	PrintRecord.Back = 0;
	PrintRecord.Flag = 0;
	PrintRecord.ForeIsNull = 0;
	PrintRecord.Text[0] = 0;
	PrintRecord.Text[1] = 0;
	PrintRecord.Text[2] = 0;
	PrintRecord.Text[3] = 0;
}

extern "C" unsigned CNC_Drop_Print_Calls(void)
{
	return PrintRecord.Calls;
}

extern "C" unsigned CNC_Drop_Print_X(void)
{
	return PrintRecord.X;
}

extern "C" unsigned CNC_Drop_Print_Y(void)
{
	return PrintRecord.Y;
}

extern "C" unsigned CNC_Drop_Print_Back(void)
{
	return PrintRecord.Back;
}

extern "C" unsigned CNC_Drop_Print_Flag(void)
{
	return PrintRecord.Flag;
}

extern "C" unsigned CNC_Drop_Print_ForeIsNull(void)
{
	return PrintRecord.ForeIsNull;
}

extern "C" int CNC_Drop_Print_Text0(void)
{
	return (int)(unsigned char)PrintRecord.Text[0];
}

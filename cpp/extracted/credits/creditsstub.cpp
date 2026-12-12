#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
typedef uint32_t cnc_ulong;
static_assert(sizeof(cnc_ulong) == 4, "cnc_ulong width");
// The behaviour the credit display's closure carries -- recorders, not paint.
//
// `CREDITS.CPP`'s `Graphic_Logic` asks the display layer to print the current
// value and the mission timer, and asks the audio layer for the money
// up/down samples; `AI` asks the map screen for a redraw. Those calls are the
// closure declared in `creditsstub.h`. This file supplies them for the C++
// side of the differential harness, recording what was asked for so the Rust
// side can be compared against it without a screen or a mixer.
//
// The record layout is repeated verbatim in `cpp/harness/credits_diff.cpp`
// (one definition per translation unit, identical tokens). The accessor is a
// plain C symbol both sides declare.
#include "credits.h"

struct CNC_Credits_Record {
	int SoundCalls;
	int SoundVoc[4];
	int SoundVolume[4];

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

/* The seen page (`EXTERNS.H:127`); the harness sets its width. */
GraphicViewPortClass SeenBuff = { 640 };

/* The scenario global's mission timer (`EXTERNS.H:164`, `SCENARIO.H:92`). */
ScenarioClass Scen;

/* `JSHELL.H:344`'s frame counter, driven by the harness. */
cnc_long Frame = 0;

/* The map screen global (`EXTERNS.H:190`). */
MouseClass Map;

/* `EXTERNS.H:165`'s scheme table; only the `PCOLOR_GREY` entry's address is
** taken, and the recorders only observe the pointer's presence. */
RemapControlType ColorRemaps[PCOLOR_COUNT];

HouseClass *PlayerPtr = NULL;

extern "C" void CNC_Credits_Seen_Width_Set(int width)
{
	SeenBuff.Width = width;
}

extern "C" void CNC_Credits_Frame_Set(cnc_long frame)
{
	Frame = frame;
}

extern "C" void CNC_Credits_Timer_Set(cnc_long started, cnc_long delay, int was_started)
{
	Scen.MissionTimer.Started = (cnc_ulong)started;
	Scen.MissionTimer.DelayTime = (cnc_ulong)delay;
	Scen.MissionTimer.WasStarted = was_started ? true : false;
}

/* `GBUFFER.H:528-530`, body verbatim. */
int GraphicViewPortClass::Get_Width(void)
{
	return(Width);
}

/* `JSHELL.H:173-178`: the shipped clamp, no ordering swap. */
int Bound(int original, int min, int max)
{
	if (original < min) return(min);
	if (original > max) return(max);
	return(original);
}

int Sound_Effect(VocType voc, fixed volume)
{
	int i = Record.SoundCalls;
	if (i < 4) {
		Record.SoundVoc[i] = (int)voc;
		Record.SoundVolume[i] = (int)volume.Raw;
	}
	Record.SoundCalls++;
	return(1);
}

void Fancy_Text_Print(char const *text, unsigned x, unsigned y,
	RemapControlType * fore, unsigned back, TextPrintType flag, cnc_long value)
{
	(void)fore;
	(void)back;
	cnc_long data = value;

	int i = Record.PrintCalls;
	if (i < 4) {
		int n = 0;
		if (text) {
			while (text[n] && n < 15) {
				Record.PrintText[i][n] = text[n];
				n++;
			}
		}
		Record.PrintText[i][n] = 0;
		Record.PrintX[i] = (int)x;
		Record.PrintY[i] = (int)y;
		Record.PrintFore[i] = fore ? (int)fore->Color : -1;
		Record.PrintBack[i] = (int)back;
		Record.PrintFlag[i] = (int)flag;
		Record.PrintData[i] = data;
	}
	Record.PrintCalls++;
}

void MouseClass::Flag_To_Redraw(bool complete)
{
	int i = Record.MapCalls;
	if (i < 4) {
		Record.MapComplete[i] = complete ? 1 : 0;
	}
	Record.MapCalls++;
}

extern "C" const CNC_Credits_Record *CNC_Credits_Record_Get(void)
{
	return &Record;
}

/* Reset is the harness's, not the module's; exposed beside the read. */
extern "C" void CNC_Credits_Record_Reset(void)
{
	Record = CNC_Credits_Record();
}

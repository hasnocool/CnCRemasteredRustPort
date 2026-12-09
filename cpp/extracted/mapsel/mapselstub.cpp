// The behaviour the `mapsel` closure carries -- state, not paint.
//
// `MAPSEL.CPP`'s live bodies read the cursor, pulse a palette entry and push
// the palette. The pulse is the unit's arithmetic; the cursor and the pushes
// are the environment. This file supplies the environment so the differential
// harness can drive it and observe it without a screen:
//
//   * the cursor (`Get_Mouse_X`/`Get_Mouse_Y`), settable;
//   * the system tick the countdown timer reads, settable;
//   * `Call_Back_Delay`, counted rather than slept;
//   * the two palette globals (`GamePalette`, `BlackColor`).
//
// The record layout is repeated verbatim in `cpp/harness/mapsel_diff.cpp` (one
// definition per translation unit, identical tokens). The accessor symbols
// are plain C functions both sides declare.
#include "mapsel.h"

struct CNC_Mapsel_Input {
	int MouseX;
	int MouseY;
	int Tick;
	int DelayCalls;
	int DelayTotal;
};

static CNC_Mapsel_Input TheInput;

PaletteClass GamePalette;
RGBClass const BlackColor(0, 0, 0);

int Get_Mouse_X(void)
{
	return TheInput.MouseX;
}

int Get_Mouse_Y(void)
{
	return TheInput.MouseY;
}

int32_t Get_System_Tick_Count(void)
{
	return TheInput.Tick;
}

void Call_Back_Delay(int time)
{
	TheInput.DelayCalls++;
	TheInput.DelayTotal += time;
}

extern "C" const CNC_Mapsel_Input *CNC_Mapsel_Input_Get(void)
{
	return &TheInput;
}

extern "C" void CNC_Mapsel_Set_Mouse(int x, int y)
{
	TheInput.MouseX = x;
	TheInput.MouseY = y;
}

extern "C" void CNC_Mapsel_Set_Tick(int tick)
{
	TheInput.Tick = tick;
}

extern "C" void CNC_Mapsel_Reset_Delays(void)
{
	TheInput.DelayCalls = 0;
	TheInput.DelayTotal = 0;
}


// `RGBClass::Adjust` -- `RGB.CPP:67-87`, body verbatim.
void RGBClass::Adjust(int ratio, RGBClass const & rgb)
{
	ratio &= 0x00FF;

	int value = (int)rgb.Red - (int)Red;
	Red = (int)Red + (value * ratio) / 256;

	value = (int)rgb.Green - (int)Green;
	Green = (int)Green + (value * ratio) / 256;

	value = (int)rgb.Blue - (int)Blue;
	Blue = (int)Blue + (value * ratio) / 256;
}

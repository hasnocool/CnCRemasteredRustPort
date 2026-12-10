#include "morphpal_w32_td.h"
#include <cstring>

static long StubTick = 1000;
static int SetPaletteCount = 0;
static void *LastPalettePtr = NULL;
static unsigned char LastPalette[768];

TimerClass::TimerClass(BaseTimerEnum timer, BOOL on)
{
	Accumulated = 0;
	Started = 0;
	TickType = timer;
	if (on) Start();
}

long TimerClass::Get_Ticks(void)
{
	return(StubTick++);
}

long TimerClass::Time(void)
{
	if (Started) {
		long ticks = Get_Ticks();
		Accumulated += ticks - (Started - 1);
		Started = ticks + 1;
	}
	return(Accumulated);
}

long TimerClass::Stop(void)
{
	long time = Time();
	Started = 0;
	return(time);
}

long TimerClass::Start(void)
{
	if (!Started) {
		Started = Get_Ticks() + 1;
	}
	return(Time());
}

long TimerClass::Set(long value, BOOL start)
{
	Started = 0;
	Accumulated = value;
	if (start) return(Start());
	return(Time());
}

TimerClass TickCount(BT_SYSTEM, TRUE);
void (*cb_ptr) (void) = NULL;

void __cdecl Set_Palette(void *palette)
{
	SetPaletteCount++;
	LastPalettePtr = palette;
	if (palette) {
		std::memcpy(LastPalette, palette, 768);
	}
}

void CNC_MORPHPAL_W32_TD_Reset(void)
{
	StubTick = 1000;
	SetPaletteCount = 0;
	LastPalettePtr = NULL;
	std::memset(LastPalette, 0, sizeof(LastPalette));
	cb_ptr = NULL;
	TickCount.Set(0, TRUE);
}

int CNC_MORPHPAL_W32_TD_SetPaletteCount(void) { return(SetPaletteCount); }
void *CNC_MORPHPAL_W32_TD_LastPalettePtr(void) { return(LastPalettePtr); }
unsigned char CNC_MORPHPAL_W32_TD_PaletteByte(int index) { return(LastPalette[index]); }
void *CNC_MORPHPAL_W32_TD_CbPtr(void) { return((void *)cb_ptr); }

#include "palette_w32_td.h"

extern "C" unsigned char CurrentPalette[PALETTE_BYTES] = {0};

static unsigned char RecPalette[PALETTE_BYTES];
static int RecCount = 0;
static long StubTick = 1000;
static long StubTimeCalls = 0;

extern "C" void __cdecl Set_Palette_Range(void *palette)
{
	memcpy(CurrentPalette, palette, PALETTE_BYTES);
	memcpy(RecPalette, palette, PALETTE_BYTES);
	RecCount++;
}

TimerClass::TimerClass(void)
{
}

long TimerClass::Time(void)
{
	StubTimeCalls++;
	return(StubTick++);
}

TimerClass TickCount;

void CNC_PALETTE_W32_TD_Reset(void)
{
	memset(CurrentPalette, 0, PALETTE_BYTES);
	memset(RecPalette, 0, PALETTE_BYTES);
	RecCount = 0;
	StubTick = 1000;
	StubTimeCalls = 0;
	cb_ptr = NULL;
}

unsigned char CNC_PALETTE_W32_TD_CurrentByte(int index) { return(CurrentPalette[index]); }
void CNC_PALETTE_W32_TD_SetCurrentByte(int index, unsigned char value) { CurrentPalette[index] = value; }
unsigned char CNC_PALETTE_W32_TD_RecByte(int index) { return(RecPalette[index]); }
int CNC_PALETTE_W32_TD_RecCount(void) { return(RecCount); }
void CNC_PALETTE_W32_TD_SetTick(long value) { StubTick = value; }
long CNC_PALETTE_W32_TD_Tick(void) { return(StubTick); }
long CNC_PALETTE_W32_TD_TimeCalls(void) { return(StubTimeCalls); }

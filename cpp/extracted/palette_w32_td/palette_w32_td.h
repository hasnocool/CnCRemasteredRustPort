#include <stdint.h>
typedef int32_t cnc_long;
static_assert(sizeof(cnc_long) == 4, "cnc_long width");
// Closure TIBERIANDAWN/WIN32LIB/PALETTE.CPP needs, narrowed to the reached slice
// with shipped spellings (PALETTE.H, TIMER.H TickCount, WWSTD.H ABS/MIN/MAX,
// PALETTE.H constants). CurrentPalette and Set_Palette_Range are recorders
// in palettestub.cpp (identical semantics in the generated stub TU):
// Set_Palette_Range copies into CurrentPalette and a recorder buffer.
// TickCount.Time() returns a stub tick advancing by one per call.
// CNC_PALETTE_W32_TD_* controls drive both sides identically.
#ifndef PALETTE_W32_TD_H
#define PALETTE_W32_TD_H
#include <windows.h>
#include <string.h>
typedef void VOID;
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#ifndef IBM
#define IBM TRUE
#endif
#define PRIVATE static

template<class T> T ABS(T a) { return (a < 0) ? -a : a; }
template<class T> T MIN(T a, T b) { return (b < a) ? b : a; }
template<class T> T MAX(T a, T b) { return (b > a) ? b : a; }

#define RGB_BYTES 3
#define PALETTE_SIZE 256
#define PALETTE_BYTES 768

extern "C" extern unsigned char CurrentPalette[];
extern "C" void __cdecl Set_Palette_Range(void *palette);

class TimerClass {
	public:
		TimerClass(void);
		cnc_long Time(void);
};
extern TimerClass TickCount;

void __cdecl Set_Palette(void *palette);
void __cdecl Set_Palette_Color(void *palette, int color, void *data);
void Fade_Palette_To(void *palette1, unsigned int delay, void (*callback)());
extern void (*cb_ptr)(void);

void CNC_PALETTE_W32_TD_Reset(void);
unsigned char CNC_PALETTE_W32_TD_CurrentByte(int index);
void CNC_PALETTE_W32_TD_SetCurrentByte(int index, unsigned char value);
unsigned char CNC_PALETTE_W32_TD_RecByte(int index);
int CNC_PALETTE_W32_TD_RecCount(void);
void CNC_PALETTE_W32_TD_SetTick(cnc_long value);
cnc_long CNC_PALETTE_W32_TD_Tick(void);
cnc_long CNC_PALETTE_W32_TD_TimeCalls(void);

#endif

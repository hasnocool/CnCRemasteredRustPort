// The closure `palettec.cpp` needs from the win32lib headers.
//
// `REDALERT/PALETTEC.CPP` fades the display palette through a
// `CDTimerClass<SystemTimerClass>`, and under the shipped `WIN32` defines
// `SystemTimerClass` reads the tick from `WindowsTimer->Get_System_Tick_Count()`.
// `WinTimerClass` is declared in `WIN32LIB/TIMER.H` and reached through the
// `wwlib32.h` umbrella. The module consumes exactly one method of it
// (`Get_System_Tick_Count`, via the two conversions in `SystemTimerClass`),
// so that spelling lives here and the umbrella does not.
//
// The real `WinTimerClass` is driven by a WM_TIMER event that interrupts the
// game and updates `SysTicks`; here the tick advances when the harness calls
// `Update_Tick_Count()`, which is the same causal chain minus the event loop.
// With `WindowsTimer` null the two conversions answer 0 -- the shipped guard,
// kept verbatim -- which is what makes a fade started before the timer system
// came up read as time zero.
//
// The palette storage itself is the `CurrentPalette[768]` byte array the
// shipped build keeps in `pal.asm` (256 RGB triples in the 0..63 gun scale).
// `palettec.cpp` declares it `extern "C" unsigned char CurrentPalette[]` and
// aliases `PaletteClass::CurrentPalette` onto its first byte; the definition
// is here, in `palettecstub.cpp`, so both halves of the harness own their own
// storage.
#ifndef PALETTECSTUB_H
#define PALETTECSTUB_H

class WinTimerClass
{
	public:
		WinTimerClass(unsigned freq = 60) :
			Frequency(freq), SysTicks(0) {};

		void Update_Tick_Count(void) { SysTicks++; };
		unsigned Get_System_Tick_Count(void) { return(SysTicks); };

	private:

		unsigned		Frequency;	//Ticks per second of our windows timer
		unsigned		SysTicks;	//Tick count of timer.
};

extern WinTimerClass * WindowsTimer;

extern "C" unsigned char CurrentPalette[768];	/* in pal.asm */

#endif

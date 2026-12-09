// The closure stub's behaviour: the storage and one body.
//
// * `CurrentPalette[768]` -- the shipped build keeps this in `pal.asm`; the
//   definition lives here so the module links. `PaletteClass::CurrentPalette`
//   aliases its first byte, and `Set_Palette` writes into it.
// * `WindowsTimer` -- null until the harness installs a timer, exactly as the
//   shipped `SystemTimerClass` guard expects (`if (!WindowsTimer) return(0);`).
// * `Set_Palette` -- in the shipped WIN32 build this copies the palette into
//   `CurrentPalette` and then pushes the entries at DirectDraw. The DirectDraw
//   half is the one thing this closure cannot carry, so the stub is the
//   documented first half: the 768 bytes, gun order R,G,B per entry.
#include "palettecstub.h"
#include <string.h>

unsigned char CurrentPalette[768];

WinTimerClass * WindowsTimer = 0;

void __cdecl Set_Palette(void * palette)
{
	memcpy(CurrentPalette, palette, 768);
}

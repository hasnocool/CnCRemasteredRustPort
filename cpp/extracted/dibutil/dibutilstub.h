// The exact external closure of DIBUTIL.CPP: none.
//
// `REDALERT/DIBUTIL.CPP` is wrapped whole in `#if (0)` (`DIBUTIL.CPP:57-1313`):
// every DIB function definition (`CreateDIB`, `FindDIBBits`, `DIBWidth`,
// `DIBHeight`, `PaletteSize`, `DIBNumColors`, `CreateDIBPalette`,
// `DIBToBitmap`, `BitmapToDIB`, `PalEntriesOnDevice`, `GetSystemPalette`,
// `AllocRoomForDIB`, `ChangeDIBFormat`, `ChangeBitmapFormat`) lives inside
// that guard, including its `#include <windows.h>` / `"dibapi.h"` /
// `"dibutil.h"` lines, so no Win32 type or function is referenced by the
// live translation unit. `REDALERT/DIBUTIL.H` is not itself guarded, but
// its only prototype, `AllocRoomForDIB`, is defined solely inside the dead
// `#if (0)` body, and its macros are expanded nowhere in the live unit.
// Measured with `tools/measure_units.py REDALERT/DIBUTIL.CPP`: **0 own live
// lines**, class set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `dibutil.h`) and to record the
// measurement's empty closure instead of silently dropping the umbrella
// route. The dead `#if (0)` bodies are retained in `dibutil.cpp` and
// `dibutil.h` so the measured fact stays visible at the source.
#ifndef DIBUTILSTUB_H
#define DIBUTILSTUB_H

#endif

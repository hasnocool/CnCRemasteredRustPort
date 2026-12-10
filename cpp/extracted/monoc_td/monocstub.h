// The closure `TIBERIANDAWN/MONOC.CPP` needs from the game: the
// monochrome RAM the shipped `MonoClass::MonoSegment` points at
// physical `0xB0000` (`MONOC.CPP:70`, `MONOC.H` SEGMENT=0xB000).
//
// `MONOC.CPP` includes `function.h`, the umbrella over the whole
// game. Measured with `tools/measure_units.py --defines shipped`:
// **284 own live lines**, reaching only `MonoClass` itself. This
// stub supplies exactly the names the live lines reach:
//
//   * `MonoStub_Page(int)` -- the backing store for the 16 mono
//     pages (16 x 4000 bytes: `LINES`x`COLUMNS` `CellType`s). The
//     extraction routes `MonoSegment` at `MonoStub_Page(0)`
//     instead of the physical address, which no modern process
//     can touch; `Offset()` adds `SIZE_OF_PAGE*Page` on top.
//
// The `Text_String` overloads (`Printf(int,...)`, `Print(int)`,
// `Text_Print(int,...)`, `Mono_Printf(int,...)`) are all inside
// `#ifdef NEVER` in the shipped TD source, so no string table is
// needed on the live path.
#ifndef MONOCSTUB_H
#define MONOCSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

/* The 16 monochrome pages. */
void *MonoStub_Page(int page);
unsigned char *MonoStub_Page_Data(int page);
void MonoStub_Reset_Pages(void);

#endif

// The closure `REDALERT/MONOC.CPP` needs from the game: the
// `Text_String` lookup (`INLINE.H:921`) and the monochrome RAM the
// shipped `MonoClass::Raw_Ptr` points at physical `0xB0000`
// (`MONOC.H:208-210`).
//
// `MONOC.CPP` includes `function.h`, the umbrella over the whole
// game. Measured with `tools/measure_units.py --defines shipped`:
// **423 own live lines**, reaching only `MonoClass` itself. This
// stub supplies exactly the names the live lines reach:
//
//   * `Text_String(int)` -- the shipped body indexes the
//     `SystemStrings`/`DebugStrings` tables (`INLINE.H:921-931`);
//     here it is a harness-driven table (`MonoStub_Set_Text_String`),
//     empty string for unset ids. The Rust side spells the same
//     table in `rust/cnc_monoc/src/lib.rs`.
//   * `MonoStub_Page(int)` -- the backing store for the 16 mono
//     pages (16 x 4000 bytes: `LINES`x`COLUMNS` `CellType`s). The
//     extraction's `monoc.h` routes `Raw_Ptr` here instead of the
//     physical address, which no modern process can touch.
//   * `min`/`max` -- the macros the shipped body uses
//     (`MONOC.CPP:252-275` etc.); the `rulesstub.h:57-58` spelling.
#ifndef MONOCSTUB_H
#define MONOCSTUB_H

#include <stddef.h>
#include <stdint.h>
#include <string.h>

/* min/max macros are defined after the include guard below, so a
   second inclusion re-asserts them after the glibc stdlib header
   (included by monoc.cpp after monoc.h) undefines them. */

/* `INLINE.H:921` slice: the string-table lookup the unit calls. */
char const *Text_String(int string);
void MonoStub_Set_Text_String(int id, char const *text);
void MonoStub_Clear_Text_Strings(void);

/* The 16 monochrome pages (`MONOC.H:55-59,184-186`). */
void *MonoStub_Page(int page);
unsigned char *MonoStub_Page_Data(int page);
void MonoStub_Reset_Pages(void);

#endif

#define min(a, b) ((a) < (b) ? (a) : (b))
#define max(a, b) ((a) > (b) ? (a) : (b))

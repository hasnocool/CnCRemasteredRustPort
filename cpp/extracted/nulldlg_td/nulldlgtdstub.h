// The closure `nulldlg_td.cpp` needs from the object model.
//
// `TIBERIANDAWN/NULLDLG.CPP` includes `function.h`, `wincomm.h`,
// `modemreg.h` and `tcpip.h`. Measured with
// `tools/measure_units.py --defines shipped`: the unit is **98 own
// live lines** -- the three functions after the closing `#endif` of
// the big `#if (0)` block (line 8169):
//
//     void Smart_Printf( char *format, ... )
//     void Hex_Dump_Data( char *buffer, int length )
//     void itoh( int i, char *s)
//
// Everything from line 54 to line 8169 sits inside `#if (0)` and is
// compiled out of every build; it is kept verbatim in the extraction
// and never translated. So the closure is exactly the names those
// three live bodies reach:
//
//   * `Debug_Smart_Print` / `Debug_Heap_Dump` -- `EXTERNS.H:71-72`
//     (`extern bool`), defined `false` in `GLOBALS.CPP:55-56`;
//   * `Special.IsMonoEnabled` -- `SpecialClass`'s bitfield
//     `unsigned IsMonoEnabled:1` (`SPECIAL.H:160`), widened here to a
//     plain `unsigned` (the `init_td` stub precedent); the object
//     itself is `EXTERNS.H:135`;
//   * `Mono_Printf` -- `MONOC.H:179`, `int Mono_Printf(char const
//     *string, ...)`; supplied by the harness TU
//     (`nulldlgtdstub.cpp`), which formats with `vsnprintf` and
//     forwards the text to the Rust recorder, exactly as the C++
//     side of the differential harness needs;
//   * the C library surface the bodies call: `printf`, `vsprintf`
//     (via `va_start`/`va_end`) and `memcpy`.
//
// The three globals are owned by the Rust translation (exported
// under their plain symbol names), so both sides read one storage
// and the crate's parity tests link without a C++ TU.
#ifndef NULLDLGTDSTUB_H
#define NULLDLGTDSTUB_H

#include <stdarg.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

/* `EXTERNS.H:71-72`, verbatim. */
extern bool Debug_Heap_Dump;
extern bool Debug_Smart_Print;

/* `SPECIAL.H`'s `SpecialClass`, reduced to the one field the live
 * lines reach: `unsigned IsMonoEnabled:1` (`SPECIAL.H:160`), widened
 * to a plain `unsigned`. `EXTERNS.H:135` declares the object. */
class SpecialClass
{
	public:
		unsigned IsMonoEnabled;
};

extern SpecialClass Special;

/* `MONOC.H:179`, verbatim. */
int Mono_Printf(char const *string, ...);

/* The three live functions (`NULLDLG.CPP:8225,8251,8335`). */
void Smart_Printf( char *format, ... );
void Hex_Dump_Data( char *buffer, int length );
void itoh( int i, char *s);

#endif

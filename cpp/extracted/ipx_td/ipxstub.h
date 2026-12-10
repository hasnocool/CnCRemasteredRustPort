// Minimal stub for TIBERIANDAWN/IPX.CPP extraction.
//
// The vendor unit includes "function.h" (the whole-game umbrella) first.
// Under the shipped define set (WIN32 defined, NOT_FOR_WIN95 undefined,
// see tools/measure_units.py --defines shipped) only 4 own lines are
// live: IPX_SPX_Installed's signature, braces and
// `return (IPX_Initialise());`. Every other function in the file sits
// under `#ifdef NOT_FOR_WIN95` and is compiled out. The stub therefore
// carries what the live line and the preprocessed headers need:
// BOOL/__stdcall for IPX95.H's extern "C" declarations, the TRUE/FALSE
// vocabulary, and the IPX_Initialise recorder (ipxstub.cpp, translated
// with the unit) the live line calls. The dead DOS bodies are preserved
// verbatim in ipx.cpp and never reach the compiler under shipped defines.
#ifndef IPXSTUB_H
#define IPXSTUB_H
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>
#ifndef TRUE
#define TRUE 1
#endif
#ifndef FALSE
#define FALSE 0
#endif
#define __stdcall
typedef int BOOL;

/* Recorder for the IPX_Initialise (IPX95.H) call the live body makes:
** harness-set result, call count. Defined in ipxstub.cpp. */
#include "ipx.h"

extern "C" {
void CNC_IPX_Initialise_Set(int result);
int CNC_IPX_Initialise_Calls(void);
void CNC_IPX_Initialise_Reset(void);
}
#endif

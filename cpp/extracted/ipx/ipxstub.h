// Minimal stub for REDALERT/IPX.CPP extraction.
//
// The vendor unit includes "function.h" (the whole-game umbrella) first.
// Under the shipped define set (WIN32 defined, see
// tools/measure_units.py --defines shipped) only 4 own lines are live:
// IPX_SPX_Installed's signature, braces and `return false;`. Every other
// function in the file is under `#ifndef WIN32` ("WIN32 version is in
// IPX95.CPP") and is compiled out; the WIN32 branch's own body is under
// `#if (0)//PG`. The stub therefore carries only what the live line and
// the preprocessed headers need: BOOL/__stdcall for IPX95.H's extern "C"
// declarations and the TRUE/FALSE vocabulary. The dead DOS bodies are
// preserved verbatim in ipx.cpp and never reach the compiler under WIN32.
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
#endif

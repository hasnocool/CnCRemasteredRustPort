// The exact external closure of TOOLTIP.CPP: none.
//
// `REDALERT/TOOLTIP.CPP` is wrapped whole in `#if (0)//PG`
// (`TOOLTIP.CPP:17-294`): every `ToolTipClass` method definition lives
// inside that guard. Its header `REDALERT/TOOLTIP.H` is likewise wrapped
// whole in `#ifdef WOLAPI_INTEGRATION` (`TOOLTIP.H:18-74`), a macro
// neither the protocol defines nor the shipped defines (`TRUE_FALSE_DEFINED;
// ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;REDALERT_EXPORTS`) define, so
// `ToolTipClass` is not declared in the shipped build. Measured with
// `tools/measure_units.py REDALERT/TOOLTIP.CPP` (both define sets):
// **0 own live lines**, class set `[]`, umbrella-stripped and full
// expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `tooltip.h` right after its guard) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead `#if (0)` bodies are retained in
// `tooltip.cpp` and `tooltip.h` so the measured fact stays visible at the
// source.
#ifndef TOOLTIPSTUB_H
#define TOOLTIPSTUB_H

#endif

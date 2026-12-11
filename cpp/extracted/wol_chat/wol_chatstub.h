// The exact external closure of WOL_CHAT.CPP: none.
//
// `REDALERT/WOL_CHAT.CPP` is wrapped whole in `#ifdef WOLAPI_INTEGRATION`
// (`WOL_CHAT.CPP:16-1578`): every definition (`WOL_Chat_Dialog`,
// `EnterChannel`, ...) lives inside that guard. There is no
// `REDALERT/WOL_CHAT.H`. `WOLAPI_INTEGRATION` is defined by neither the
// protocol defines nor the shipped defines
// (`TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;REDALERT_EXPORTS`),
// so nothing in the unit is declared or defined in the shipped build.
// Measured with `tools/measure_units.py REDALERT/WOL_CHAT.CPP` (both
// define sets): **0 own live lines**, class set `[]`, umbrella-stripped
// and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to record
// the measurement's empty closure instead of silently dropping the umbrella
// route. The dead `#ifdef WOLAPI_INTEGRATION` bodies are retained in
// `wol_chat.cpp` so the measured fact stays visible at the source.
#ifndef WOL_CHATSTUB_H
#define WOL_CHATSTUB_H

#endif

// The exact external closure of DEBUG.CPP: none.
//
// `REDALERT/DEBUG.CPP` sits whole under `#ifdef CHEAT_KEYS`
// (`DEBUG.CPP:44-557`), and `REDALERT/DEFINES.H:153-155` defines
// `CHEAT_KEYS` only under `INTERNAL_VERSION` or `PLAYTEST_VERSION` --
// neither appears in the shipped build's defines
// (`TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;REDALERT_EXPORTS`).
// Measured with `tools/measure_units.py REDALERT/DEBUG.CPP`: **0 own live
// lines**, class set `[]`.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `debug.cpp` in place of `function.h`)
// and to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead `#ifdef CHEAT_KEYS` bodies are retained in
// `debug.cpp` so the measured fact stays visible at the source. The
// Tiberian Dawn twin is the opposite case -- its `DEFINES.H:88` defines
// `CHEAT_KEYS` unconditionally, so `cnc_debug_td` is live and translated.
#ifndef DEBUGSTUB_H
#define DEBUGSTUB_H

#endif

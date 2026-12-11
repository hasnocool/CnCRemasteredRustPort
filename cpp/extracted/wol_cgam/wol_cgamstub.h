// The exact external closure of WOL_CGAM.CPP: none.
//
// `REDALERT/WOL_CGAM.CPP` wraps its whole body in
// `#ifdef WOLAPI_INTEGRATION` (line 16 to the closing `#endif` at line 386),
// and there is no `REDALERT/WOL_CGAM.H` header at all.
// `WOLAPI_INTEGRATION` is not part of the shipped defines, so neither
// `WOL_CreateGame_Dialog` nor `SetPlayerCountList` ever reaches the
// shipped binary. Measured with
// `tools/measure_units.py REDALERT/WOL_CGAM.CPP` (both `--defines shipped`
// and the default true-false set): **0 own live lines**, class set `[]`,
// umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `wol_cgam.cpp` before its guard) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead guarded bodies are retained in
// `wol_cgam.cpp` so the measured fact stays visible at the source.
#ifndef WOL_CGAMSTUB_H
#define WOL_CGAMSTUB_H

#endif

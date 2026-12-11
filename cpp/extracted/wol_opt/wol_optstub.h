// The exact external closure of WOL_OPT.CPP: none.
//
// `REDALERT/WOL_OPT.CPP` is wrapped whole in `#ifdef WOLAPI_INTEGRATION`
// (WOL_OPT.CPP:16-254): the sole definition, `WOL_Options_Dialog`, lives
// inside that guard, and `WOLAPI_INTEGRATION` is defined by no shipped
// build (neither the protocol defines nor the shipped `.vcxproj` define
// set). Measured with `tools/measure_units.py REDALERT/WOL_OPT.CPP` under
// both define sets: **0 own live lines**, class set `[]`,
// umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no
// function, no global, no type, and no external closure. This header
// exists to carry the K1 include point (included from `wol_opt.cpp`
// before its guard) and to record the measurement's empty closure
// instead of silently dropping the umbrella route. The dead
// `#ifdef WOLAPI_INTEGRATION` body is retained in `wol_opt.cpp` so the
// measured fact stays visible at the source.
#ifndef WOL_OPTSTUB_H
#define WOL_OPTSTUB_H

#endif

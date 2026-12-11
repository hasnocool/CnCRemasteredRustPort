// The exact external closure of WOLEDIT.CPP: none.
//
// `REDALERT/WOLEDIT.CPP` is wrapped whole in `#ifdef WOLAPI_INTEGRATION`
// (`WOLEDIT.CPP:16-164`): every `WOLEditClass` method definition lives
// inside that guard. Its header `REDALERT/WOLEDIT.H` is likewise wrapped
// whole in `#ifdef WOLAPI_INTEGRATION` (`WOLEDIT.H:16-40`), so
// `WOLEditClass` is not declared in the shipped build, and
// `WOLAPI_INTEGRATION` is never defined anywhere in the tree (only
// `#ifdef` uses exist). Measured with
// `tools/measure_units.py REDALERT/WOLEDIT.CPP`: **0 own live lines**,
// class set `[]`, umbrella-stripped and full expansions both 0, under
// both the default and `--defines shipped` protocols.
//
// The live translation is therefore an empty translation unit: no
// function, no global, no type, and no external closure. This header
// exists to carry the K1 include point (included from `woledit.h` in
// place of `Function.h`) and to record the measurement's empty closure
// instead of silently dropping the umbrella route. The dead
// `#ifdef WOLAPI_INTEGRATION` bodies are retained in `woledit.cpp` and
// `woledit.h` so the measured fact stays visible at the source.
#ifndef WOLEDITSTUB_H
#define WOLEDITSTUB_H

#endif

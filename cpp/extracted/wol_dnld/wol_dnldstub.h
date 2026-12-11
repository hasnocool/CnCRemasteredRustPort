// The exact external closure of WOL_DNLD.CPP: none.
//
// `REDALERT/WOL_DNLD.CPP` is wrapped whole in `#ifdef WOLAPI_INTEGRATION`
// (`WOL_DNLD.CPP:16-260`): the sole definition `WOL_Download_Dialog`
// lives inside that guard. `WOLAPI_INTEGRATION` is never defined in the
// shipped build (no shipped define set, `.vcxproj`, or header defines
// it), so neither the function nor its `function.h` / `WolapiOb.h` /
// `WolStrng.h` includes reach the shipped translation unit. Measured
// with `tools/measure_units.py REDALERT/WOL_DNLD.CPP` (and with
// `--defines shipped`): **0 own live lines**, class set `[]`,
// umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no
// function, no global, no type, and no external closure. This header
// exists to carry the K1 include point (included from `wol_dnld.h`
// right after its guard) and to record the measurement's empty closure
// instead of silently dropping the umbrella route. The dead
// `#ifdef WOLAPI_INTEGRATION` body is retained verbatim in
// `wol_dnld.cpp` so the measured fact stays visible at the source.
#ifndef WOL_DNLDSTUB_H
#define WOL_DNLDSTUB_H

#endif

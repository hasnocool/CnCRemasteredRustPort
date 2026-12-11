// The exact external closure of BIGCHECK.CPP: none.
//
// `REDALERT/BIGCHECK.CPP` wraps its whole body in
// `#ifdef WOLAPI_INTEGRATION` (line 19 to the closing `#endif` at line 81),
// and `REDALERT/BIGCHECK.H` carries the matching guard (line 19).
// `WOLAPI_INTEGRATION` is not part of the shipped defines, so none of
// `BigCheckBoxClass::Draw_Me` / `BigCheckBoxClass::Action` ever reaches
// the shipped binary. Measured with
// `tools/measure_units.py BIGCHECK.CPP`: **0 own live lines**, class
// set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `bigcheck.h` before its guard) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead guarded bodies are retained in `bigcheck.cpp`
// and `bigcheck.h` so the measured fact stays visible at the source.
#ifndef BIGCHECKSTUB_H
#define BIGCHECKSTUB_H

#endif

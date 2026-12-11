// The exact external closure of WOLAPIOB.CPP: none.
//
// `REDALERT/WOLAPIOB.CPP` wraps its whole body in
// `#ifdef WOLAPI_INTEGRATION` (line 16 to the closing `#endif` at line 3432),
// and `REDALERT/WOLAPIOB.H` carries the matching guard (line 16).
// `WOLAPI_INTEGRATION` is not part of the shipped defines, so none of the
// `WolapiObject` methods / `HostNameFromGameChannelName` ever reaches
// the shipped binary. Measured with
// `tools/measure_units.py REDALERT/WOLAPIOB.CPP`: **0 own live lines**, class
// set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `wolapiob.h` before its guard) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead guarded bodies are retained in `wolapiob.cpp`
// and `wolapiob.h` so the measured fact stays visible at the source.
#ifndef WOLAPIOBSTUB_H
#define WOLAPIOBSTUB_H

#endif

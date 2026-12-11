// The exact external closure of MPMGRW.CPP: none.
//
// `REDALERT/MPMGRW.CPP` is wrapped whole in `#if (0)` (`MPMGRW.CPP:16-297`):
// every `MPlayerManClass` method definition lives inside that guard.
// `REDALERT/MPMGRW.H` declares `MPlayerManClass` (derived from
// `ConnManClass`), but no definition is live in the shipped build.
// Measured with `tools/measure_units.py REDALERT/MPMGRW.CPP`: **0 own live
// lines**, class set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `mpmgrw.h` right after its guard) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead `#if (0)` bodies are retained in `mpmgrw.cpp`
// so the measured fact stays visible at the source.
#ifndef MPMGRWSTUB_H
#define MPMGRWSTUB_H

#endif

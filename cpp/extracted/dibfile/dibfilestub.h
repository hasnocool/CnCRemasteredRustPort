// The exact external closure of DIBFILE.CPP: none.
//
// `REDALERT/DIBFILE.CPP` is wrapped whole in `#if (0)` (`DIBFILE.CPP:45-702`):
// every `LoadDIB`/`SaveDIB`/`DestroyDIB`/`LoadDIB_FromMemory` definition
// lives inside that guard. There is no `REDALERT/DIBFILE.H`. Measured with
// `tools/measure_units.py REDALERT/DIBFILE.CPP`: **0 own live lines**, class
// set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `dibfile.h`) and to record the
// measurement's empty closure instead of silently dropping the umbrella
// route. The dead `#if (0)` body is retained in `dibfile.cpp` so the
// measured fact stays visible at the source.
#ifndef DIBFILESTUB_H
#define DIBFILESTUB_H

#endif

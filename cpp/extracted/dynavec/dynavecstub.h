// The exact external closure of DYNAVEC.CPP: none.
//
// `REDALERT/DYNAVEC.CPP` is wrapped whole in `#if (0)` (`DYNAVEC.CPP:40-300`):
// every `DynamicVectorClass<T>` method definition lives inside that guard.
// There is no `DYNAVEC.H` in the shipped source; the `DynamicVectorClass`
// declaration lives in `REDALERT/VECTOR.H` and belongs to the vector unit,
// not this unit. Measured with
// `tools/measure_units.py REDALERT/DYNAVEC.CPP`: **0 own live lines**, class
// set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `dynavec.h` right after its guard) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead `#if (0)` bodies are retained in
// `dynavec.cpp` so the measured fact stays visible at the source.
#ifndef DYNAVECSTUB_H
#define DYNAVECSTUB_H

#endif

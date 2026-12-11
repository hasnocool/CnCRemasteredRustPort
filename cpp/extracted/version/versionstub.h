// The exact external closure of VERSION.CPP: none.
//
// `REDALERT/VERSION.CPP` is wrapped whole in `#if (0)` (`VERSION.CPP:44-850`):
// every `VersionClass` method definition lives inside that guard. Measured
// with `tools/measure_units.py REDALERT/VERSION.CPP`: **0 own live lines**,
// class set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `version.h` right after its guard) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead `#if (0)` bodies are retained in `version.cpp`
// so the measured fact stays visible at the source. `VERSION.H` itself is
// not inside `#if (0)`; it declares `VersionClass` and the version macros,
// but no definition in the shipped build backs them.
#ifndef VERSIONSTUB_H
#define VERSIONSTUB_H

#endif

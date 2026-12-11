// The exact external closure of EGOS.CPP: none.
//
// `REDALERT/EGOS.CPP` is wrapped whole in `#if(0)` (`EGOS.CPP:39-974`):
// every `EgoClass` method definition and `Slide_Show` lives inside that
// guard. Measured with `tools/measure_units.py REDALERT/EGOS.CPP`:
// **0 own live lines**, class set `[]`, umbrella-stripped and full
// expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `egos.h` right before `EgoClass`) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead `#if(0)` bodies are retained in `egos.cpp`
// and `egos.h` so the measured fact stays visible at the source. Note
// `egos.h` itself is not self-contained in the original build either: it
// is reached only through `FUNCTION.H` after `DEFINES.H` supplies
// `TextPrintType`, and no live TU outside `EGOS.CPP` uses `EgoClass`.
#ifndef EGOSSTUB_H
#define EGOSSTUB_H

#endif

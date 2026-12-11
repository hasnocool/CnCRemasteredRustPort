// The exact external closure of SURFACE.CPP: none.
//
// `REDALERT/SURFACE.CPP` is wrapped whole in `#if (0)//PG`
// (`SURFACE.CPP:34-160`): every `Surface` method definition lives inside
// that guard, and the `#include "surface.h"` is inside it too, so the
// shipped translation unit declares and defines nothing. Measured with
// `tools/measure_units.py --defines shipped REDALERT/SURFACE.CPP`:
// **0 own live lines**, class set `[]`, umbrella-stripped and full
// expansions both 0.
//
// The live translation is therefore an empty translation unit: no
// function, no global, no type, and no external closure. This header
// exists to carry the K1 include point (included from `surface.h` in
// place of `buff.h`/`rect.h`) and to record the measurement's empty
// closure instead of silently dropping the umbrella route. The dead
// `#if (0)` bodies are retained in `surface.cpp` so the measured fact
// stays visible at the source. `SURFACE.H` itself is not wrapped in
// `#if (0)` -- it declares `class Surface` -- but no shipped TU in this
// unit includes it, so it contributes no live line to SURFACE.CPP.
#ifndef SURFACESTUB_H
#define SURFACESTUB_H

#endif

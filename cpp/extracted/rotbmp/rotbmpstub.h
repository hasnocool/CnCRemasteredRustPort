// The exact external closure of ROTBMP.CPP: none.
//
// `REDALERT/ROTBMP.CPP` wraps the whole unit in `#if (0)//PG`
// (`ROTBMP.CPP:35-414`): the only definition, `Rotate_Bitmap`, lives
// inside that guard, and its `#include "rotbmp.h"` is inside the guard
// too, so the header's `Cos256`/`Sin256` tables never reach this
// translation unit. Measured with
// `tools/measure_units.py REDALERT/ROTBMP.CPP`: **0 own live lines**,
// class set `[]`, umbrella-stripped and full expansions both 0 (under
// both the protocol defines and `--defines shipped`).
//
// The live translation is therefore an empty translation unit: no
// function, no global, no type, and no external closure. This header
// exists to carry the K1 include point (included from `rotbmp.h`) and
// to record the measurement's empty closure instead of silently
// dropping the umbrella route. The dead `#if (0)` body is retained in
// `rotbmp.cpp` so the measured fact stays visible at the source.
#ifndef ROTBMPSTUB_H
#define ROTBMPSTUB_H

#endif

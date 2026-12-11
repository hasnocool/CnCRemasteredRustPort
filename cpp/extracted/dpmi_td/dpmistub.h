// The exact external closure of DPMI.CPP: none.
//
// `TIBERIANDAWN/DPMI.CPP` is wrapped whole in `#if (0)` (`DPMI.CPP:36-172`):
// every `DOSSegmentClass::Swap`/`Copy` definition lives inside that guard.
// Measured with `tools/measure_units.py TIBERIANDAWN/DPMI.CPP`: **0 own live
// lines**, class set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `dpmi.h` right after its guard) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead `#if (0)` bodies are retained in `dpmi.cpp`
// so the measured fact stays visible at the source. `TIBERIANDAWN/DPMI.H` is
// not itself inside `#if (0)`, but it is only included from inside the
// dead guard in `DPMI.CPP`, so it contributes nothing to this unit.
#ifndef DPMISTUB_H
#define DPMISTUB_H

#endif

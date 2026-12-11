// The exact external closure of NULLCONN.CPP (Tiberian Dawn): none.
//
// `TIBERIANDAWN/NULLCONN.CPP` wraps the entire `NullModemConnClass`
// implementation in `#if (0)` at line 46 through the closing `#endif`
// at line 267 (only the `#include` directives precede the guard), so
// no shipped Tiberian Dawn build contains it. Measured with
// `tools/measure_units.py --defines shipped TIBERIANDAWN/NULLCONN.CPP`:
// **0 own live lines**, classes `[]` (umbrella-stripped expansion 549
// lines from headers, none of them its own; full expansion 12691).
//
// The live translation is therefore an empty translation unit: no
// function, no global, no type, and no external closure. This header
// exists to carry the K1 include point and to record the measurement's
// empty closure instead of silently dropping the umbrella route. The
// dead `#if (0)` bodies are retained in `nullconn.cpp` so the measured
// fact stays visible at the source. (The live Red Alert unit is the
// separate `REDALERT/NULLCONN.CPP`, translated as `cnc_nullconn`.)
#ifndef NULLCONNSTUB_H
#define NULLCONNSTUB_H

#endif

// The exact external closure of SEQCONN.CPP: none.
//
// `TIBERIANDAWN/SEQCONN.CPP` includes `function.h` at line 43, before
// the `#if (0)` guard at line 46 (`// PG_TO_FIX`) that wraps the rest of
// the file to the closing `#endif` at line 561, so every
// `SequencedConnClass` method definition lives inside that guard and no
// build of the game contains it. The pre-guard `function.h` include is
// the umbrella header and contributes no own live lines.
// `TIBERIANDAWN/SEQCONN.H` is not guarded: it declares
// `SequencedConnClass : public ConnectionClass`, but a declaration with
// no live definition defines no function, global, or type in the
// translation unit. Measured with
// `tools/measure_units.py --defines shipped TIBERIANDAWN/SEQCONN.CPP`
// (and the true-false protocol default, which agrees): **0 own live
// lines**, class set `[]`, umbrella-stripped expansion 0.
//
// The live translation is therefore an empty translation unit: no
// function, no global, no type, and no external closure. This header
// exists to carry the K1 include point (included from `seqconn.h` right
// after its guard, and routed in place of the pre-guard `function.h`
// include in `seqconn.cpp`) and to record the measurement's empty
// closure instead of silently dropping the umbrella route. The dead
// `#if (0)` bodies are retained in `seqconn.cpp` and `seqconn.h` so the
// measured fact stays visible at the source.
#ifndef SEQCONNSTUB_H
#define SEQCONNSTUB_H

#endif

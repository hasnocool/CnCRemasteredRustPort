// The exact external closure of SEQCONN.CPP: none.
//
// `REDALERT/SEQCONN.CPP` wraps the entire file in `#if (0)//PG`
// (line 42 to the closing `#endif` at line 560), so every
// `SequencedConnClass` method definition lives inside that guard and no
// build of the game contains it. `REDALERT/SEQCONN.H` is not guarded: it
// declares `SequencedConnClass : public ConnectionClass`, but a declaration
// with no live definition defines no function, global, or type in the
// translation unit. Measured with
// `tools/measure_units.py REDALERT/SEQCONN.CPP`: **0 own live lines**, class
// set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `seqconn.h` right after its guard) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead `#if (0)` bodies are retained in
// `seqconn.cpp` and `seqconn.h` so the measured fact stays visible at the
// source.
#ifndef SEQCONNSTUB_H
#define SEQCONNSTUB_H

#endif

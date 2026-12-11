// The exact external closure of COMQUEUE.CPP: none.
//
// `TIBERIANDAWN/COMQUEUE.CPP` is wrapped whole in `#if (0)` (line 52 to the
// closing `#endif` at line 1009): every `CommQueueClass` method definition
// lives inside that guard, and the guard even precedes
// `#include "function.h"`, so no live code in the unit references any
// external symbol. Measured with
// `tools/measure_units.py TIBERIANDAWN/COMQUEUE.CPP`: **0 own live lines**,
// class set `[]`, umbrella-stripped and full expansions both 0.
//
// `TIBERIANDAWN/COMQUEUE.H` is NOT inside `#if (0)`: it declares
// `SendQueueType`, `ReceiveQueueType`, and `CommQueueClass` in the shipped
// build (included by `SEQCONN.H`), but declares no definition and needs no
// external type. The live translation of the .CPP unit is therefore an
// empty translation unit: no function, no global, and no external closure.
// This header exists to carry the K1 include point (included from
// `comqueue.h` right after its guard) and to record the measurement's
// empty closure instead of silently dropping the umbrella route. The dead
// `#if (0)` bodies are retained in `comqueue.cpp` so the measured fact
// stays visible at the source.
#ifndef COMQUEUESTUB_H
#define COMQUEUESTUB_H

#endif

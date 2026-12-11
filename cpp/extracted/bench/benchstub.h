// The exact external closure of BENCH.CPP: none.
//
// `REDALERT/BENCH.CPP` is wrapped whole in `#if (0)` (`BENCH.CPP:40-165`):
// every `Benchmark` method definition lives inside that guard. Its header
// `REDALERT/BENCH.H` is likewise wrapped whole in `#if (0)`
// (`BENCH.H:38-120`), so neither `Benchmark` nor `PentiumTimerClass` is
// declared in the shipped build. Measured with
// `tools/measure_units.py REDALERT/BENCH.CPP`: **0 own live lines**, class
// set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `bench.h` right after its guard) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead `#if (0)` bodies are retained in `bench.cpp`
// and `bench.h` so the measured fact stays visible at the source.
#ifndef BENCHSTUB_H
#define BENCHSTUB_H

#endif

// The exact external closure of MPU.CPP: none.
//
// `REDALERT/MPU.CPP` measures 0 own live lines: its only body,
// `Get_CPU_Clock`, sits under `#ifdef __BORLANDC__` (`MPU.CPP:38-45`),
// which the shipped clang build does not define. Its header
// `REDALERT/MPU.H` likewise wraps the declaration in `#if (0)`
// (`MPU.H:57-66`), so `Get_CPU_Clock` is not declared in the shipped
// build either. Measured with
// `tools/measure_units.py REDALERT/MPU.CPP`: **0 own live lines**, class
// set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `mpu.h` right after its guard) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead bodies are retained in `mpu.cpp` and
// `mpu.h` so the measured fact stays visible at the source.
#ifndef MPUSTUB_H
#define MPUSTUB_H

#endif

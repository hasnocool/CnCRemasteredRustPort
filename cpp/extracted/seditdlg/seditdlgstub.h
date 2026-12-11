// The exact external closure of SEDITDLG.CPP: none.
//
// `REDALERT/SEDITDLG.CPP` wraps its whole body in
// `#ifdef WOLAPI_INTEGRATION` (line 16 to the closing `#endif` at line 383),
// and `REDALERT/SEDITDLG.H` carries the matching guard (line 16 to line 53).
// `WOLAPI_INTEGRATION` is not part of the shipped defines, so none of
// `SimpleEditDlgClass` ever
// reaches the shipped binary. Measured with
// `tools/measure_units.py REDALERT/SEDITDLG.CPP`: **0 own live lines**, class
// set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `seditdlg.h` before its guard) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead guarded bodies are retained in `seditdlg.cpp`
// and `seditdlg.h` so the measured fact stays visible at the source.
#ifndef SEDITDLGSTUB_H
#define SEDITDLGSTUB_H

#endif

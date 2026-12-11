// The exact external closure of SENDFILE.CPP: none.
//
// `REDALERT/SENDFILE.CPP` is wrapped whole in `#if (0)//PG`
// (`SENDFILE.CPP:42` to end of file): every definition
// (`Get_Scenario_File_From_Host`, `Receive_Remote_File`,
// `Send_Remote_File`) lives inside that guard.
// There is no vendor `SENDFILE.H`; the externs live in `EXTERNS.H`.
// Measured with `tools/measure_units.py --defines shipped
// REDALERT/SENDFILE.CPP`: **0 own live lines**, class set `[]`,
// umbrella-stripped and full expansions both 0 (same with the
// true-false protocol defines).
//
// The live translation is therefore an empty translation unit: no
// function, no global, no type, and no external closure. This header
// exists to carry the K1 include point (included from `sendfile.h`)
// and to record the measurement's empty closure instead of silently
// dropping the umbrella route. The dead `#if (0)` body is retained in
// `sendfile.cpp` so the measured fact stays visible at the source.
#ifndef SENDFILESTUB_H
#define SENDFILESTUB_H

#endif

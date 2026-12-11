// The exact external closure of RAWOLAPI.CPP: none.
//
// `REDALERT/RAWOLAPI.CPP` wraps its whole body in
// `#ifdef WOLAPI_INTEGRATION` (line 16 to the closing `#endif` at line 2099),
// and `REDALERT/RAWOLAPI.H` carries the matching guard (line 16 to line 337).
// `WOLAPI_INTEGRATION` is not part of the shipped defines, so none of
// `RAChatEventSink` / `RADownloadEventSink` / `RANetUtilEventSink` ever
// reaches the shipped binary. Measured with
// `tools/measure_units.py REDALERT/RAWOLAPI.CPP`: **0 own live lines**, class
// set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point (included from `rawolapi.h` before its guard) and
// to record the measurement's empty closure instead of silently dropping
// the umbrella route. The dead guarded bodies are retained in `rawolapi.cpp`
// and `rawolapi.h` so the measured fact stays visible at the source.
#ifndef RAWOLAPISTUB_H
#define RAWOLAPISTUB_H

#endif

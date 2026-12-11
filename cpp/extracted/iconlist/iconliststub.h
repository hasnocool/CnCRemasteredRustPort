// The exact external closure of ICONLIST.CPP: none.
//
// The whole of `REDALERT/ICONLIST.CPP` sits under
// `#ifdef WOLAPI_INTEGRATION` (line 16 to the closing `#endif` at
// line 907), and `REDALERT/ICONLIST.H` is likewise wrapped whole in
// that guard (line 16 to its closing `#endif`), so `IconListClass`
// is not declared or defined in the shipped build: nothing in the
// shipped define string
// (`TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;REDALERT_EXPORTS`)
// defines `WOLAPI_INTEGRATION`, and `REDALERT/DEFINES.H` never
// defines it. Measured with
// `tools/measure_units.py REDALERT/ICONLIST.CPP`: **0 own live
// lines**, class set `[]`, umbrella-stripped and full expansions
// both 0.
//
// The live translation is therefore an empty translation unit: no
// function, no global, no type, and no external closure. This
// header exists to carry the K1 include point (included from
// `iconlist.h` right after its guard) and to record the
// measurement's empty closure instead of silently dropping the
// umbrella route. The dead `WOLAPI_INTEGRATION` bodies are retained
// in `iconlist.cpp` and `iconlist.h` so the measured fact stays
// visible at the source.
#ifndef ICONLISTSTUB_H
#define ICONLISTSTUB_H

#endif

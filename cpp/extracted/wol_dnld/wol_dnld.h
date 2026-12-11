// No shipped `WOL_DNLD.H` exists: `REDALERT/WOL_DNLD.CPP` declares no
// header of its own, and its sole definition `WOL_Download_Dialog` is
// declared `extern` at its one call site (`RAWOLAPI.CPP:985`).
//
// The whole unit is inside `#ifdef WOLAPI_INTEGRATION`
// (`WOL_DNLD.CPP:16-260`), and `WOLAPI_INTEGRATION` is never defined in
// the shipped build, so nothing is declared in the shipped build.
// Measured with `tools/measure_units.py REDALERT/WOL_DNLD.CPP`:
// **0 own live lines**, class set `[]`.
//
// This header exists only to carry the K1 include point
// (`wol_dnldstub.h`, the empty closure) for the extraction and the
// differential harness, mirroring `bench.h`'s routing.
#ifndef WOL_DNLD_H
#define WOL_DNLD_H
#include "wol_dnldstub.h"

#endif

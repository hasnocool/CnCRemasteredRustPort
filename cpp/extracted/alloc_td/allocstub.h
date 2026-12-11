// The exact external closure of ALLOC.CPP: none.
//
// `TIBERIANDAWN/ALLOC.CPP` is wrapped whole in `#if (0)` (`ALLOC.CPP:40-EOF`):
// every `Alloc`/`Free`/`Resize_Alloc`/`Ram_Free`/`Heap_Size`/`Total_Ram_Free`
// definition lives inside that guard. Measured with
// `tools/measure_units.py TIBERIANDAWN/ALLOC.CPP`: **0 own live lines**, class
// set `[]`, umbrella-stripped and full expansions both 0.
//
// The live translation is therefore an empty translation unit: no function,
// no global, no type, and no external closure. This header exists to carry
// the K1 include point and to record the measurement's empty closure instead
// of silently dropping the umbrella route. The dead `#if (0)` bodies are
// retained in `alloc.cpp` so the measured fact stays visible at the source.
// (The live allocator is the separate `TIBERIANDAWN/WIN32LIB/ALLOC.CPP`,
// translated as `cnc_alloc_w32_td`.)
#ifndef ALLOCSTUB_H
#define ALLOCSTUB_H

#endif

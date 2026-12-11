// The exact external closure of CREW.CPP / CREW.H.
//
// `TIBERIANDAWN/CREW.CPP` (35 lines) contains no code at all: license and
// file-header comments plus a single `#include "function.h"` at line 35.
// Measured with `tools/measure_units.py --defines shipped TIBERIANDAWN/CREW.CPP`:
// **0 own live lines**, class set `[]`, umbrella-stripped expansion 0
// (full umbrella expansion 12508 lines, none of them its own).
//
// `TIBERIANDAWN/CREW.H` defines `CrewClass` inline (its `Kills` counter and
// `Made_A_Kill`). Unlike the Red Alert header, the TD header has no
// `CrewClass(NoInitClass const &)` constructor and names no external type:
// its only member is `unsigned short Kills`. The translation unit itself
// (`crew.cpp`, routed at this stub in place of the umbrella) therefore
// needs nothing beyond an empty stub: no function, no global, no type of
// its own. `CrewClass` is also generated inside the crates whose units
// include `crew.h`; `cnc_crew_td`'s generated module is therefore only
// cpp2rust's init marker, and its wrapper mirrors the header inline for
// the differential harness.
#ifndef CREWSTUB_H
#define CREWSTUB_H

#endif

// The exact external closure of CREW.CPP / CREW.H.
//
// `REDALERT/CREW.CPP` (37 lines) contains no code at all: license and
// file-header comments plus a single `#include "function.h"` at line 35.
// Measured with `tools/measure_units.py --defines shipped REDALERT/CREW.CPP`:
// **0 own live lines**, class set `[]`, umbrella-stripped expansion 0
// (full umbrella expansion 17380 lines, none of them its own).
//
// `REDALERT/CREW.H` defines `CrewClass` inline (its `Kills` counter and
// `Made_A_Kill`), and its `CrewClass(NoInitClass const &)` constructor
// names `NoInitClass`. That tag is the one closure member the header
// needs; it is `FTIMER.H:84` / `FUNCTION.H:188`, verbatim below. The
// translation unit itself (`crew.cpp`, routed at this stub in place of
// the umbrella) needs nothing beyond it: no function, no global, no type
// of its own. `CrewClass` is also generated inside the crates whose
// units include `crew.h` (e.g. `cnc_techno`, `cnc_foot`); `cnc_crew`'s
// generated module is therefore only cpp2rust's init marker, and its
// wrapper mirrors the header inline for the differential harness.
#ifndef CREWSTUB_H
#define CREWSTUB_H

/* `FTIMER.H:84` names the tag; the complete definition
   (`struct NoInitClass { void operator()(void) const {} };`) is
   forward-declared here because neither CREW.CPP nor CREW.H's inline
   bodies use a member: `CrewClass(NoInitClass const &)` is empty. */
struct NoInitClass;

#endif

//! Scaffold crate for the C&C Remastered `seqconn_td` module.
//!
//! **Compiled out -- deliberately not translated.**
//! `TIBERIANDAWN/SEQCONN.CPP` (561 lines) wraps the entire body in
//! `#if (0)` at line 46 to the closing `#endif` at line 561, so no
//! build of the game contains it. The `#include "function.h"` at
//! line 43 sits before the guard, but contributes no own live lines.
//! Measured decisively with
//! `python3 tools/measure_units.py --defines shipped TIBERIANDAWN/SEQCONN.CPP`:
//! `TIBERIANDAWN/SEQCONN.CPP: 0 own live lines; classes: []`,
//! 0 umbrella-stripped expansion lines, 12508 full-expansion lines
//! (umbrella only). The protocol-default (true-false) defines agree:
//! 0 own live lines, 0 umbrella-stripped expansion lines.
//! `python3 tools/categorize_modules.py` agrees: "SEQCONN.CPP
//! TIBERIANDAWN 561 COMPILED OUT every line is inside #if (0)".
//! This matches the Red Alert counterpart `REDALERT/SEQCONN.CPP`
//! (`rust/cnc_seqconn`), likewise compiled out.
//!
//! There is nothing to migrate: fabricating a translation of dead code
//! would invent behaviour the shipped game does not have. This crate
//! stays a scaffold until the `#if (0)` is lifted upstream.

//! Scaffold crate for the C&C Remastered `comqueue` module.
//!
//! **Compiled out -- deliberately not translated.**
//! `REDALERT/COMQUEUE.CPP` (1002 lines) wraps the entire file in
//! `#if (0)` at line 53 to the closing `#endif` at line 1002 -- the
//! guard even precedes `#include "function.h"` at line 54 -- so no
//! build of the game contains it. Measured decisively with
//! `python3 tools/measure_units.py --defines shipped REDALERT/COMQUEUE.CPP`:
//! `REDALERT/COMQUEUE.CPP: 0 own live lines; classes: []`,
//! 0 umbrella-stripped expansion lines, 0 full-expansion lines.
//! The protocol-default (true-false) defines agree: 0 own live
//! lines, 0 expansion lines under either umbrella setting.
//! `python3 tools/categorize_modules.py` agrees: "COMQUEUE.CPP
//! REDALERT 1002 COMPILED OUT every line is inside #if (0)".
//!
//! There is nothing to migrate: fabricating a translation of dead code
//! would invent behaviour the shipped game does not have. This crate
//! stays a scaffold until the `#if (0)` is lifted upstream.

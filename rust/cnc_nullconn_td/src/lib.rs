//! Scaffold crate for the C&C Remastered `nullconn_td` module.
//!
//! **Compiled out -- deliberately not translated.**
//! `TIBERIANDAWN/NULLCONN.CPP` (267 lines) wraps the entire
//! `NullModemConnClass` implementation in `#if (0)` at line 46 through
//! the closing `#endif` at line 267 (only the `#include` directives
//! precede the guard), so no shipped Tiberian Dawn build contains it.
//! Measured decisively with
//! `tools/measure_units.py --defines shipped TIBERIANDAWN/NULLCONN.CPP`:
//! 0 own live lines, classes `[]` (umbrella-stripped expansion 549
//! lines from headers, none of them its own; full expansion 12691).
//! `tools/categorize_modules.py` agrees: "COMPILED OUT".
//!
//! Note this is the Tiberian Dawn unit only: `REDALERT/NULLCONN.CPP`
//! is a different, live unit shipped as `cnc_nullconn`.
//!
//! There is nothing to migrate: fabricating a translation of dead code
//! would invent behaviour the shipped game does not have. This crate
//! stays a scaffold until the `#if (0)` is lifted upstream; never
//! resurrect the body by stripping the guard.

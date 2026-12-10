//! Scaffold crate for the C&C Remastered `seqconn` module.
//!
//! **Compiled out -- deliberately not translated.**
//! `REDALERT/SEQCONN.CPP` wraps the entire file in `#if (0)//PG`
//! (line 42 to the closing `#endif` at line 560), so no build of the
//! game contains it. Measured with
//! `python3 tools/measure_units.py --defines shipped REDALERT/SEQCONN.CPP`:
//! `REDALERT/SEQCONN.CPP: 0 own live lines; classes: []`, 0
//! umbrella-stripped expansion lines, 0 full expansion lines.
//! `python3 tools/categorize_modules.py` agrees: "SEQCONN.CPP REDALERT
//! 560 COMPILED OUT every line is inside #if (0)".
//!
//! There is nothing to migrate: fabricating a translation of dead code
//! would invent behaviour the shipped game does not have. This crate
//! stays a scaffold until the `#if (0)` is lifted upstream.

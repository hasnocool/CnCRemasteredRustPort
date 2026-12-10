//! Scaffold crate for the C&C Remastered `dynavec` module.
//!
//! **Compiled out -- deliberately not translated.**
//! `REDALERT/DYNAVEC.CPP` wraps the entire file in `#if (0)`
//! (line 40 to the closing `#endif` at line 300), so no build of the
//! game contains it. Measured with
//! `python3 tools/measure_units.py --defines shipped REDALERT/DYNAVEC.CPP`:
//! `REDALERT/DYNAVEC.CPP: 0 own live lines; classes: []`, 0
//! umbrella-stripped expansion lines, 0 full expansion lines.
//! `python3 tools/categorize_modules.py` agrees: "DYNAVEC.CPP REDALERT
//! 300 COMPILED OUT every line is inside #if (0)".
//!
//! There is nothing to migrate: fabricating a translation of dead code
//! would invent behaviour the shipped game does not have. This crate
//! stays a scaffold until the `#if (0)` is lifted upstream.

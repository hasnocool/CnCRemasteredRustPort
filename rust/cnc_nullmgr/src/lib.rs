//! Scaffold crate for the C&C Remastered `nullmgr` module.
//!
//! **Compiled out -- deliberately not translated.**
//! `REDALERT/NULLMGR.CPP` wraps the entire file in `#if (0)//PG`
//! (line 49 to the closing `#endif` at line 2618), so no build of the
//! game contains it. Measured with `tools/measure_units.py`: under
//! `--defines shipped` and under the default protocol defines alike,
//! `REDALERT/NULLMGR.CPP` reports 0 own live lines, 0 umbrella-stripped
//! expansion lines, 0 full-expansion lines, and no classes reached.
//! `tools/categorize_modules.py` agrees: "COMPILED OUT -- every line is
//! inside a build symbol this build never defines".
//!
//! There is nothing to migrate: fabricating a translation of dead code
//! would invent behaviour the shipped game does not have. This crate
//! stays a scaffold until the `#if (0)` is lifted upstream.

//! Scaffold crate for the C&C Remastered `nullmgr_td` module.
//!
//! **Compiled out -- deliberately not translated.**
//! `TIBERIANDAWN/NULLMGR.CPP` wraps the file body in `#if (0)`
//! (line 57 onward), so no build of the game contains it. Measured
//! with `tools/measure_units.py --defines shipped`: 0 own live lines
//! and no classes reached.
//!
//! There is nothing to migrate: fabricating a translation of dead code
//! would invent behaviour the shipped game does not have. This crate
//! stays a scaffold until the `#if (0)` is lifted upstream.

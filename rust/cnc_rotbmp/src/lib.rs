//! Scaffold crate for the C&C Remastered `rotbmp` module (Red Alert).
//!
//! **Compiled out -- deliberately not translated.**
//! `REDALERT/ROTBMP.CPP` wraps the entire file in `#if (0)//PG`
//! (line 35 to the closing `#endif` at line 413), so no build of the
//! game contains it. Measured with `tools/measure_units.py` under both
//! the protocol defines and `--defines shipped`: 0 own live lines, 0
//! expansion lines, no classes reached.
//! `tools/categorize_modules.py` agrees: "COMPILED OUT -- every line
//! is inside #if (0)".
//!
//! There is nothing to migrate: fabricating a translation of dead code
//! would invent behaviour the shipped game does not have. This crate
//! stays a scaffold until the `#if (0)` is lifted upstream.

//! Scaffold crate for the C&C Remastered `inicode` module (Red Alert).
//!
//! **Compiled out -- deliberately not translated.**
//! The whole of `REDALERT/INICODE.CPP` (366 lines) sits under
//! `#ifdef TOFIX` (lines 38-357, closing `#endif` at line 357), and
//! `TOFIX` is never defined anywhere in the Red Alert headers or the
//! shipped build defines
//! (`TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;REDALERT_EXPORTS`).
//! Measured with `tools/measure_units.py` under both the protocol
//! defines and `--defines shipped`: 0 own live lines, 0
//! umbrella-stripped expansion lines, no classes reached.
//! `tools/categorize_modules.py` agrees the unit reaches no live code
//! under shipped defines (its only live-adjacent artefact is the
//! `function.h` umbrella expansion, which is not own code).
//!
//! There is nothing to migrate: fabricating a translation of dead code
//! would invent behaviour the shipped game does not have. This crate
//! stays a scaffold until the `#ifdef TOFIX` guard is lifted upstream.

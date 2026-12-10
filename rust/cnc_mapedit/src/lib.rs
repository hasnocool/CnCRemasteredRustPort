//! Scaffold crate for the C&C Remastered `mapedit` module.
//!
//! **Compiled out -- deliberately not translated.**
//! `REDALERT/MAPEDIT.CPP` (2171 lines) wraps the entire file in
//! `#ifdef SCENARIO_EDITOR` (line 60 to the closing `#endif` at line 2167).
//! `SCENARIO_EDITOR` is not part of the shipped defines
//! (`TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;REDALERT_EXPORTS`
//! per `tools/measure_units.py --defines shipped`), so no shipped build
//! contains it. Measured: 0 own live lines, 0 umbrella-stripped expansion,
//! no classes reached under shipped defines.
//!
//! There is nothing to migrate: fabricating a translation of dead code
//! would invent behaviour the shipped game does not have. This crate
//! stays a scaffold until `SCENARIO_EDITOR` is defined upstream.

//! Scaffold crate for the C&C Remastered `mapedit_td` module.
//!
//! **Compiled out -- deliberately not translated.**
//! `TIBERIANDAWN/MAPEDIT.CPP` (1922 lines) wraps the entire file in
//! `#ifdef SCENARIO_EDITOR` (line 61 to the closing `#endif` at line
//! 1921). `SCENARIO_EDITOR` is absent from the shipped Tiberian Dawn
//! defines (`TRUE_FALSE_DEFINED;WIN32;NDEBUG;_WINDOWS;_USRDLL;
//! TIBERIANDAWN_EXPORTS`). Measured with
//! `tools/measure_units.py --defines shipped`: 0 own live lines,
//! 0 umbrella-stripped expansion lines, no classes reached.
//!
//! There is nothing to migrate: fabricating a translation of dead code
//! would invent behaviour the shipped game does not have. This crate
//! stays a scaffold until `SCENARIO_EDITOR` is defined upstream.

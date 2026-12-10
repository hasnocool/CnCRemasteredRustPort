//! Scaffold crate for the C&C Remastered `mapedtm_td` module.
//!
//! **Compiled out in the shipped build -- no translation.**
//! `TIBERIANDAWN/MAPEDTM.CPP` (2074 lines) wraps its whole body in
//! `#ifdef SCENARIO_EDITOR` (line 44 to the closing `#endif` at line
//! 2074). `SCENARIO_EDITOR` is absent from the shipped Tiberian Dawn
//! defines (`TRUE_FALSE_DEFINED;WIN32;NDEBUG;_WINDOWS;_USRDLL;
//! TIBERIANDAWN_EXPORTS`). Measured with
//! `tools/measure_units.py --defines shipped`: 0 own live lines,
//! 0 umbrella-stripped expansion lines, no classes reached.
//!
//! Per the compiled-out rule, no extraction, cpp2rust translation, or
//! differential harness is produced for this module. This crate stays
//! an empty scaffold until/unless a build defines `SCENARIO_EDITOR`.

//! Scaffold crate for the C&C Remastered `mapedtm` module.
//!
//! **Compiled out in the shipped build -- no translation.**
//!
//! `REDALERT/MAPEDTM.CPP` (942 lines) wraps its whole body in
//! `#ifdef SCENARIO_EDITOR` (line 41 to the closing `#endif` at line
//! 942; the nested `TEENSY_WEENSY`/`WIN32` conditionals sit inside
//! the dead region). `SCENARIO_EDITOR` is defined in
//! `REDALERT/DEFINES.H` only under `#ifdef INTERNAL_VERSION`
//! (lines 144-146), and `INTERNAL_VERSION` itself is commented out
//! (`DEFINES.H:53`) and absent from both shipped and debug
//! `PreprocessorDefinitions` in `REDALERT/RedAlert.vcxproj`
//! (`TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;
//! REDALERT_EXPORTS`). So none of the `MapEditClass` team-dialog
//! methods in this file (`Handle_Teams`, `Select_Team`,
//! `Team_Members`, `Draw_Member`) ever reaches the shipped binary.
//!
//! Evidence:
//!
//! * `python3 tools/measure_units.py --defines shipped
//!   REDALERT/MAPEDTM.CPP` reports `0 own live lines; classes: []`
//!   and 0 umbrella-stripped expansion lines. The protocol-default
//!   defines give the identical result.
//! * `tools/categorize_modules.py` reports only `BLOCKED includes
//!   function.h` for this file; it does not evaluate the
//!   `INTERNAL_VERSION` gate in `DEFINES.H`, so the preprocessor
//!   measurement above is the decisive evidence.
//!
//! Per the compiled-out rule, no extraction, cpp2rust translation, or
//! differential harness is produced for this module: stripping the
//! guard would resurrect dead scenario-editor code the shipped build
//! never contained. This crate stays an empty scaffold until/unless
//! a build defines `INTERNAL_VERSION`.

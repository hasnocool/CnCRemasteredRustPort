//! Scaffold crate for the C&C Remastered `mapedplc` module.
//!
//! **Compiled out in the shipped build -- no translation.**
//!
//! `REDALERT/MAPEDPLC.CPP` (1821 lines) wraps its whole body in
//! `#ifdef SCENARIO_EDITOR` (line 56 to the closing `#endif` at line
//! 1821; the nested `#ifdef NEVER` block sits inside the dead
//! region). `SCENARIO_EDITOR` is defined in `REDALERT/DEFINES.H`
//! only under `#ifdef INTERNAL_VERSION` (lines 144-146), and
//! `INTERNAL_VERSION` itself is commented out (`DEFINES.H:53`) and
//! absent from both shipped and debug `PreprocessorDefinitions` in
//! `REDALERT/RedAlert.vcxproj` (`TRUE_FALSE_DEFINED;ENGLISH;WIN32;
//! NDEBUG;_WINDOWS;_USRDLL;REDALERT_EXPORTS`). So none of the
//! `MapEditClass` object-placement methods in this file
//! (`Placement_Dialog`, `Start_Placement`, `Place_Object`,
//! `Place_Home`, `Toggle_House`, `Start_Base_Building`,
//! `Build_Base_To`, and the rest) ever reaches the shipped binary.
//!
//! Evidence:
//!
//! * `python3 tools/measure_units.py --defines shipped
//!   REDALERT/MAPEDPLC.CPP` reports `0 own live lines; classes: []`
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

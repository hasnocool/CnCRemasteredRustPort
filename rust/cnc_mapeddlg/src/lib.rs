//! Scaffold crate for the C&C Remastered `mapeddlg` module.
//!
//! **Compiled out in the shipped build -- no translation.**
//!
//! `REDALERT/MAPEDDLG.CPP` (2706 lines) wraps its whole body in
//! `#ifdef SCENARIO_EDITOR` (line 47 to the closing `#endif` at line
//! 2705; the nested `NEVER`/`FIXIT_CSII`/`WIN32` conditionals sit
//! inside the dead region). `SCENARIO_EDITOR` is defined in
//! `REDALERT/DEFINES.H` only under `#ifdef INTERNAL_VERSION`
//! (lines 144-145), and `INTERNAL_VERSION` itself is commented out
//! (`DEFINES.H:53`) and absent from both shipped and debug
//! `PreprocessorDefinitions` in `REDALERT/RedAlert.vcxproj`
//! (`TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;
//! REDALERT_EXPORTS`). So none of the `MapEditClass` dialog methods
//! in this file (`New_Scenario`, `Load_Scenario`, `Save_Scenario`,
//! `Pick_Scenario`, `Size_Map`, `Scenario_Dialog`,
//! `Handle_Triggers`, `Select_Trigger`) ever reaches the shipped
//! binary.
//!
//! Evidence:
//!
//! * `python3 tools/measure_units.py --defines shipped
//!   REDALERT/MAPEDDLG.CPP` reports `0 own live lines; classes: []`
//!   and 0 umbrella-stripped expansion lines. The protocol-default
//!   defines give the identical result (0 own live lines, 0
//!   umbrella-stripped expansion).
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

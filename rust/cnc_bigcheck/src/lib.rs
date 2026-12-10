//! Scaffold crate for the C&C Remastered `bigcheck` module.
//!
//! **Compiled out in the shipped build -- no translation.**
//!
//! `REDALERT/BIGCHECK.CPP` (81 lines) wraps its whole body in
//! `#ifdef WOLAPI_INTEGRATION` (line 19 to the closing `#endif` at line 81),
//! and `REDALERT/BIGCHECK.H` carries the matching guard (line 19).
//! `WOLAPI_INTEGRATION` is not part of the shipped defines, so none of
//! `BigCheckBoxClass::Draw_Me` / `BigCheckBoxClass::Action` ever reaches
//! the shipped binary.
//!
//! Evidence (shipped defines):
//!
//! * `python3 tools/measure_units.py BIGCHECK.CPP` reports
//!   `REDALERT/BIGCHECK.CPP: 0 own live lines; classes: []`, with both
//!   umbrella-stripped and full expansions at 0.
//! * `python3 tools/categorize_modules.py` reports
//!   `BIGCHECK.CPP  REDALERT  82  COMPILED OUT  every line is inside a
//!   build symbol this build never defines`.
//!
//! Per the compiled-out verdict, no extraction, cpp2rust translation, or
//! differential harness is produced for this module: translating it would
//! invent code the shipped build never contained. This crate stays an
//! empty scaffold until/unless a build defines `WOLAPI_INTEGRATION`.

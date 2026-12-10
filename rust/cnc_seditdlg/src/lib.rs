//! Scaffold crate for the C&C Remastered `seditdlg` module.
//!
//! **Compiled out in the shipped build -- no translation.**
//! `REDALERT/SEDITDLG.CPP` (383 lines) wraps its whole body in
//! `#ifdef WOLAPI_INTEGRATION` (line 16 to the closing `#endif` at
//! line 383). `WOLAPI_INTEGRATION` is absent from the shipped defines
//! for both games. Measured with
//! `tools/measure_units.py --defines shipped REDALERT/SEDITDLG.CPP`:
//! 0 own live lines, 0 umbrella-stripped expansion lines, no classes
//! reached.
//!
//! Per the compiled-out rule, no extraction, cpp2rust translation, or
//! differential harness is produced for this module. This crate stays
//! an empty scaffold until/unless a build defines
//! `WOLAPI_INTEGRATION`.

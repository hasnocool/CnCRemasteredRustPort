//! Scaffold crate for the C&C Remastered `dpmi` module.
//!
//! **Compiled out -- deliberately not translated.**
//! `REDALERT/DPMI.CPP` (167 lines) wraps its entire body in `#if (0)`
//! at line 34 through the closing `#endif` at line 167 (the inner
//! `__FLAT__`/`OBSOLETE` guards never even come into play), so no build
//! of the game contains it. Measured decisively with
//! `tools/measure_units.py --defines shipped REDALERT/DPMI.CPP`:
//! 0 own live lines, 0 umbrella-stripped expansion lines, 0 full
//! expansion lines, classes `[]`. `tools/categorize_modules.py`
//! agrees: "COMPILED OUT -- every line is inside #if (0)".
//!
//! There is nothing to migrate: fabricating a translation of dead code
//! would invent behaviour the shipped game does not have. This crate
//! stays a scaffold until the `#if (0)` is lifted upstream; never
//! resurrect the body by stripping the guard.

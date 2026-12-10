//! Scaffold crate for the C&C Remastered `iconlist` module (Red Alert).
//!
//! **Compiled out -- deliberately not translated.**
//! The whole of `REDALERT/ICONLIST.CPP` sits under
//! `#ifdef WOLAPI_INTEGRATION` (line 16 to the closing `#endif` at
//! line 907), and nothing in the shipped build defines that symbol:
//! it is not in the shipped define string
//! (`TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;REDALERT_EXPORTS`)
//! and `REDALERT/DEFINES.H` never defines it (the WOLAPI integration
//! is described there only as an unshipped patch; see the
//! `FIXIT_CSII` note at `DEFINES.H:88-105`).
//! Measured with `tools/measure_units.py --defines shipped
//! REDALERT/ICONLIST.CPP`: **0 own live lines**, 0 expansion lines,
//! no classes reached. `tools/categorize_modules.py` agrees:
//! "COMPILED OUT -- every line is inside a build symbol this build
//! never defines" (908 lines).
//!
//! There is nothing to migrate: fabricating a translation of dead
//! code would invent behaviour the shipped game does not have. This
//! crate stays a scaffold until `WOLAPI_INTEGRATION` is defined
//! upstream.

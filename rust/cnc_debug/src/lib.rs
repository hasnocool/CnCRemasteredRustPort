//! Scaffold crate for the C&C Remastered `debug` module (Red Alert).
//!
//! **Compiled out of the shipped build -- deliberately not translated.**
//! The whole of `REDALERT/DEBUG.CPP` sits under `#ifdef CHEAT_KEYS`
//! (lines 44-557), and Red Alert's `DEFINES.H:153-155` defines
//! `CHEAT_KEYS` only under `INTERNAL_VERSION` or `PLAYTEST_VERSION` --
//! neither appears in the shipped build's defines
//! (`TRUE_FALSE_DEFINED;ENGLISH;WIN32;NDEBUG;_WINDOWS;_USRDLL;REDALERT_EXPORTS`).
//! Measured with `tools/measure_units.py` under both the protocol
//! defines and `--defines shipped`: 0 own live lines.
//!
//! The Tiberian Dawn twin is the opposite case -- its `DEFINES.H:88`
//! defines `CHEAT_KEYS` unconditionally, so `cnc_debug_td` is live and
//! translated. This Red Alert crate stays a scaffold; there is no
//! shipped behaviour to migrate.

//! `Select_Serial_Dialog` from `REDALERT/NULLDLG.CPP`.
//!
//! Measured with `tools/measure_units.py` under both the protocol defines
//! and `--defines shipped`: the unit is **1 own live line** --
//!
//! ```text
//! GameType Select_Serial_Dialog(void) { return GAME_NORMAL; }
//! ```
//!
//! Everything else in the shipped file sits inside `#if (0)//PG` (line 58
//! to the closing `#endif` at end of file) and is compiled out of every
//! build. That dead body is kept verbatim in the extraction
//! (`cpp/extracted/nulldlg/nulldlg.cpp`) and is never translated:
//! resurrecting it would invent behaviour the shipped game does not have.
//! So the closure is one type and one enumerator, both from `SESSION.H`,
//! supplied by `cpp/extracted/nulldlg/nulldlgstub.h`.
//!
//! `GAME_NORMAL` is the first enumerator of `SESSION.H`'s `GameEnum`,
//! hence 0 -- and the whole module is that one return, which makes this
//! the one unit where the constant *is* the behaviour.

pub use cnc_support::postfix;

mod generated {
    use crate::postfix::*;
    include!("generated.rs");
}

/// `GameType`, `SESSION.H`'s `GameEnum`: which protocol a game is using.
pub use generated::GameEnum as GameType;
/// The underlying generated enum type.
pub use generated::GameEnum;

/// Not multiplayer.
pub use generated::GameEnum_GAME_NORMAL as GAME_NORMAL;
/// Modem game.
pub use generated::GameEnum_GAME_MODEM as GAME_MODEM;
/// NULL-modem.
pub use generated::GameEnum_GAME_NULL_MODEM as GAME_NULL_MODEM;
/// IPX network game.
pub use generated::GameEnum_GAME_IPX as GAME_IPX;
/// Internet H2H.
pub use generated::GameEnum_GAME_INTERNET as GAME_INTERNET;
/// 1 player vs. AIs.
pub use generated::GameEnum_GAME_SKIRMISH as GAME_SKIRMISH;
/// TEN network game.
pub use generated::GameEnum_GAME_TEN as GAME_TEN;
/// MPath network game.
pub use generated::GameEnum_GAME_MPATH as GAME_MPATH;
/// Multiplayer game controlled by the GlyphX engine.
pub use generated::GameEnum_GAME_GLYPHX_MULTIPLAYER as GAME_GLYPHX_MULTIPLAYER;

/// `Select_Serial_Dialog`: the shipped serial-dialog stub -- it returns
/// `GAME_NORMAL` unconditionally. The whole of the module.
pub fn select_serial_dialog() -> GameType {
    unsafe { generated::Select_Serial_Dialog_0() }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `Select_Serial_Dialog`.
///
/// The return is widened to `i32`; the shipped values are 0 through 8, so
/// the widening is lossless and keeps the harness reading a full register.
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_select_serial_dialog() -> i32 {
    select_serial_dialog() as i32
}

/// The `GameType` values, so the harness can check both sides agree on them
/// before comparing any behaviour. Out-of-range indices return -1.
#[no_mangle]
pub unsafe extern "C" fn cnc_nulldlg_game_type(i: i32) -> i32 {
    match i {
        0 => GAME_NORMAL as i32,
        1 => GAME_MODEM as i32,
        2 => GAME_NULL_MODEM as i32,
        3 => GAME_IPX as i32,
        4 => GAME_INTERNET as i32,
        5 => GAME_SKIRMISH as i32,
        6 => GAME_TEN as i32,
        7 => GAME_MPATH as i32,
        8 => GAME_GLYPHX_MULTIPLAYER as i32,
        _ => -1,
    }
}

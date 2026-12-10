//! `Select_Serial_Dialog` reference tests.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/nulldlg_diff.cpp`), which drives the original C++ and
//! this translation over the same calls and checks both sides agree on
//! the constants before comparing behaviour.
//!
//! The unit is 1 own live line measured with `tools/measure_units.py`:
//! the shipped function returns `GAME_NORMAL` unconditionally, and the
//! rest of `NULLDLG.CPP` is inside `#if (0)` and compiled out of every
//! build. The interesting coverage is therefore not logic -- there is
//! none -- but the constants it rests on.

use cnc_nulldlg::{cnc_nulldlg_game_type, cnc_nulldlg_select_serial_dialog};
use cnc_nulldlg::{
    select_serial_dialog, GameType, GAME_GLYPHX_MULTIPLAYER, GAME_INTERNET, GAME_IPX, GAME_MODEM,
    GAME_MPATH, GAME_NORMAL, GAME_NULL_MODEM, GAME_SKIRMISH, GAME_TEN,
};

/// `GAME_NORMAL` is the first enumerator of `SESSION.H`'s `GameEnum`,
/// hence 0. The whole module is that return, so this constant *is* the
/// behaviour -- which makes it the one place in this unit worth pinning hard.
#[test]
fn game_normal_is_zero() {
    assert_eq!(GAME_NORMAL, 0, "first enumerator of SESSION.H GameEnum");
}

/// The whole enum, so a reordering in the stub would show up here rather
/// than as a silently wrong game type.
#[test]
fn the_game_type_enum_is_the_shipped_one() {
    assert_eq!(GAME_NORMAL, 0);
    assert_eq!(GAME_MODEM, 1);
    assert_eq!(GAME_NULL_MODEM, 2);
    assert_eq!(GAME_IPX, 3);
    assert_eq!(GAME_INTERNET, 4);
    assert_eq!(GAME_SKIRMISH, 5);
    assert_eq!(GAME_TEN, 6);
    assert_eq!(GAME_MPATH, 7);
    assert_eq!(GAME_GLYPHX_MULTIPLAYER, 8);
}

/// `Select_Serial_Dialog` returns `GAME_NORMAL`. The whole of the module.
#[test]
fn select_serial_dialog_returns_game_normal() {
    let result: GameType = select_serial_dialog();
    assert_eq!(result, GAME_NORMAL, "and that is the entire module");
    assert_eq!(result, 0);
}

/// It takes no argument and keeps no state, so repeated calls are
/// idempotent -- calling it twice from two entry points lands in the
/// same place. That is the shipped behaviour.
#[test]
fn select_serial_dialog_is_idempotent() {
    let first = select_serial_dialog();
    for _ in 0..100 {
        assert_eq!(select_serial_dialog(), first);
    }
    assert_eq!(first, GAME_NORMAL);
}

/// The C ABI boundary the harness drives agrees with the safe wrapper.
#[test]
fn the_c_abi_agrees() {
    unsafe {
        assert_eq!(cnc_nulldlg_select_serial_dialog(), GAME_NORMAL as i32);
        let expected = [
            GAME_NORMAL,
            GAME_MODEM,
            GAME_NULL_MODEM,
            GAME_IPX,
            GAME_INTERNET,
            GAME_SKIRMISH,
            GAME_TEN,
            GAME_MPATH,
            GAME_GLYPHX_MULTIPLAYER,
        ];
        for (i, value) in expected.iter().enumerate() {
            assert_eq!(
                cnc_nulldlg_game_type(i as i32),
                *value as i32,
                "GameType index {}",
                i
            );
        }
        assert_eq!(cnc_nulldlg_game_type(-1), -1);
        assert_eq!(cnc_nulldlg_game_type(9), -1);
    }
}

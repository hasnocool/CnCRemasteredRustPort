//! The IPX-unavailable stub path reference tests.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/ipx95_td_diff.cpp`), which drives the original C++ and this
//! translation over the same calls and compares every return value.
//!
//! This is the unit whose *whole behaviour is its constants*, so the tests pin
//! the constants rather than the logic. That is not a small claim, and it is worth
//! being precise about what it means: the file is the path the game takes when the
//! IPX protocol is unavailable on Windows 95, and every one of its fifteen
//! functions answers a question with a constant. `IPX_Open_Socket` returns `-1`
//! and `IPX_Get_Connection_Number` returns `-1`, because there is no IPX to open
//! a socket on and no connection to number; the ten `*95` API stubs all return `0`
//! or `false` for the same reason.
//!
//! A translation that returned anything else would make the game believe IPX was
//! available -- which is a behaviour change, not a cosmetic one, because the
//! caller branches on it.

use cnc_ipx95_td::{ipx_close_socket, ipx_get_connection_number, ipx_initialise, ipx_open_socket};

/// `IPX_Initialise` is `0`: the protocol is not there.
#[test]
fn ipx_initialise_says_no() {
    assert!(!ipx_initialise(), "the stub answers 0, which is \"no IPX\"");
}

/// `IPX_Open_Socket` is `-1`: there is nothing to open.
#[test]
fn opening_a_socket_fails() {
    assert_eq!(
        ipx_open_socket(0x869C),
        -1,
        "the stub answers -1: no socket can be opened"
    );
}

/// `IPX_Close_Socket` is `0` -- and note it is *not* `-1`, which is the difference
/// between the two halves of this stub path. Closing something that was never
/// opened is a success here; opening something that does not exist is a failure.
#[test]
fn closing_a_socket_succeeds() {
    assert_eq!(
        ipx_close_socket(0x869C),
        0,
        "closing is a success even though nothing was opened"
    );
}

/// `IPX_Get_Connection_Number` is `-1`.
#[test]
fn there_is_no_connection_number() {
    assert_eq!(
        ipx_get_connection_number(),
        -1,
        "no connection, so no number"
    );
}

/// The two `-1`s and the one `0` are the whole decision surface the game reads,
/// and they disagree with each other -- which is why they are pinned individually
/// rather than as a group.
#[test]
fn the_three_sentinel_values_are_not_the_same() {
    assert_eq!(ipx_initialise(), false);
    assert_eq!(ipx_open_socket(1), -1);
    assert_eq!(ipx_close_socket(1), 0);
    assert_eq!(ipx_get_connection_number(), -1);
}

//! The Red Alert IPX-unavailable stub path reference tests.
//!
//! Every value here is read off the shipped function, not guessed: each one was
//! then pinned by the differential harness (`cpp/harness/ipx95_ra_diff.cpp`),
//! which drives the original C++ and this translation over the same calls and
//! compares every return value.
//!
//! This is the unit whose *whole behaviour is its constants*, so the tests pin
//! the constants rather than the logic -- and the two halves disagree in a way a
//! caller branches on. The ten `*95` API stubs answer `0`/`false`, because there
//! is no Win95 IPX API on this path. The five `IPX_*` wrappers are the game's
//! own entry points and they answer `-1` on open and connection: there is no IPX
//! to open a socket on and no connection to number. Closing something that was
//! never opened is a success (`0`). A translation that carried the stub's `0`
//! into `IPX_Open_Socket` would make the game believe IPX was available.
//!
//! The Red Alert copy also defines `Load_IPX_Dll` (false -- the THIPX32.DLL
//! loading path is dead in the shipped source, "ST 5/13/2019") and the global
//! `bool WindowsNT = false;`. The Tiberian Dawn twin defines neither.

use cnc_ipx95_ra::{
    ipx_broadcast_packet, ipx_close_socket, ipx_close_socket95, ipx_get_connection_number,
    ipx_get_connection_number95, ipx_get_local_target, ipx_get_local_target95,
    ipx_get_outstanding_buffer95, ipx_initialise, ipx_open_socket, ipx_open_socket95,
    ipx_send_packet95, ipx_shut_down95, ipx_start_listening95, load_ipx_dll, unload_ipx_dll,
    windows_nt,
};

/// `IPX_Initialise` is `0`: the protocol is not there.
#[test]
fn ipx_initialise_says_no() {
    assert!(!ipx_initialise(), "the stub answers 0, which is \"no IPX\"");
}

/// The ten `*95` API stubs answer `0`/`false` -- this is the unavailable API,
/// reached only when the IPX path does not exist.
#[test]
fn the_api_stubs_all_answer_zero() {
    let mut buffer = [0x11u8; 16];
    assert!(!ipx_get_outstanding_buffer95(&mut buffer));
    assert_eq!(
        unsafe {
            ipx_send_packet95(
                buffer.as_mut_ptr(),
                buffer.as_mut_ptr(),
                16,
                buffer.as_mut_ptr(),
                buffer.as_mut_ptr(),
            )
        },
        0
    );
    assert_eq!(ipx_broadcast_packet95_ptr(), 0);
    assert!(!ipx_start_listening95());
    assert_eq!(ipx_open_socket95(0x0451), 0);
    ipx_close_socket95(0x0451);
    assert_eq!(ipx_get_connection_number95(), 0);
    assert_eq!(
        unsafe {
            ipx_get_local_target95(
                buffer.as_mut_ptr(),
                buffer.as_mut_ptr(),
                0x0451,
                buffer.as_mut_ptr(),
            )
        },
        0
    );
    ipx_shut_down95();
}

/// `IPX_Broadcast_Packet95` through the raw-pointer wrapper, kept separate so the
/// test above reads as one claim per API stub.
fn ipx_broadcast_packet95_ptr() -> i32 {
    let mut buffer = [0x11u8; 16];
    unsafe { cnc_ipx95_ra::ipx_broadcast_packet95(buffer.as_mut_ptr(), 16) }
}

/// `IPX_Open_Socket` is `-1`, and it is *not* the `*95` stub's `0`. This is the
/// pin a first reading would get wrong: the two halves share a name stem and
/// disagree.
#[test]
fn opening_a_socket_fails_where_the_api_stub_answers_zero() {
    assert_eq!(
        ipx_open_socket(0x869C),
        -1,
        "the wrapper answers -1: no socket can be opened"
    );
    assert_eq!(
        ipx_open_socket95(0x869C),
        0,
        "while the API stub it would call answers 0"
    );
    assert_ne!(ipx_open_socket(0x869C), ipx_open_socket95(0x869C));
}

/// `IPX_Close_Socket` is `0` -- the same answer as its API stub, which is the
/// exception that proves the halves are separate functions.
#[test]
fn closing_a_socket_succeeds() {
    assert_eq!(
        ipx_close_socket(0x869C),
        0,
        "closing is a success even though nothing was opened"
    );
}

/// `IPX_Get_Connection_Number` is `-1`, again unlike its API stub's `0`.
#[test]
fn there_is_no_connection_number() {
    assert_eq!(
        ipx_get_connection_number(),
        -1,
        "no connection, so no number"
    );
    assert_eq!(ipx_get_connection_number95(), 0);
}

/// `IPX_Broadcast_Packet` and `IPX_Get_Local_Target` answer `0`.
#[test]
fn the_remaining_wrappers_answer_zero() {
    let mut buffer = [0x22u8; 16];
    assert_eq!(ipx_broadcast_packet(&mut buffer), 0);
    let mut net = [0u8; 4];
    let mut node = [0u8; 6];
    let mut bridge = [0u8; 6];
    assert_eq!(
        ipx_get_local_target(&mut net, &mut node, 0x0451, &mut bridge),
        0
    );
}

/// `Load_IPX_Dll` is false: the shipped body is `return false;`.
#[test]
fn the_dll_never_loads() {
    assert!(
        !load_ipx_dll(),
        "the shipped source answers false and the loading path is dead"
    );
}

/// `Unload_IPX_Dll` returns nothing; calling it must not change the world it can
/// see (the global).
#[test]
fn unloading_changes_nothing() {
    let before = windows_nt();
    unload_ipx_dll();
    assert_eq!(windows_nt(), before);
}

/// The global starts `false` in the shipped source.
#[test]
fn windowsnt_starts_false() {
    assert!(!windows_nt(), "the shipped source defines it as false");
}

/// The sentinel values disagree, and that disagreement is the decision surface
/// the game reads -- pinned individually above, and as a group here.
#[test]
fn the_three_sentinel_values_are_not_the_same() {
    assert!(!ipx_initialise());
    assert_eq!(ipx_open_socket(1), -1);
    assert_eq!(ipx_close_socket(1), 0);
    assert_eq!(ipx_get_connection_number(), -1);
}

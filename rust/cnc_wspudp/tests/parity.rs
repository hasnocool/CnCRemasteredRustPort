//! `UDPInterfaceClass` from `REDALERT/WSPUDP.CPP`, checked against the shipped
//! source.
//!
//! Every expectation here was **read off the shipped function, not guessed** --
//! the extraction in `cpp/extracted/wspudp/` is compiled by
//! `cpp/harness/wspudp_diff.cpp` and drives the same bodies through the C++
//! class, while these tests drive the translated class through
//! `cnc_wspudp::Udp`.
//!
//! The pinned measured value: `tools/measure_units.py --defines shipped
//! REDALERT/WSPUDP.CPP` reports **136 own live lines** and the class set
//! `['UDPInterfaceClass', 'WinsockInterfaceClass']`. The shipped unit defines
//! exactly four members (`Set_Broadcast_Address`, `Open_Socket`, `Broadcast`,
//! `Message_Handler`) plus the constructor and destructor.
//!
//! Facts a first reading gets wrong, and which are pinned below:
//!
//! * `Set_Broadcast_Address` splits with `%hhu`, so each component is one
//!   byte: `"255.1.2.3"` is `[255,1,2,3]`.
//! * `Open_Socket` binds `PlanetWestwoodPortNumber` (1234) in **network**
//!   order and adds **every** `gethostbyname` address to `LocalAddresses`.
//! * a broadcast packet starts with four zero bytes; the target address is
//!   copied to `Address + 4`.
//! * on `FD_WRITE`, a `sendto` error that is **not** `WSAEWOULDBLOCK` returns
//!   without deleting the queued packet; `WSAEWOULDBLOCK` (10035) falls
//!   through and the packet **is** deleted.
//! * a datagram whose source matches a local address is discarded, not queued.

use cnc_wspudp::generated;
use cnc_wspudp::{Udp, FD_READ, FD_WRITE, WM_UDPASYNCEVENT};

const INVALID_SOCKET: u32 = 0xFFFF_FFFF;
const WSAEWOULDBLOCK: i32 = 10035;

fn reset() {
    unsafe { generated::cnc_wspudp_stub_reset() };
}

fn set_recv(data: &[u8], address: u32) {
    unsafe { generated::cnc_wspudp_stub_set_recv(data.as_ptr(), data.len() as i32, address) };
}

fn lparam(event: i32, error: i32) -> i32 {
    ((error & 0xFFFF) << 16) | (event & 0xFFFF)
}

/// The shipped constructor leaves the socket invalid and Winsock unopened.
#[test]
fn the_constructor_leaves_an_invalid_socket_and_no_addresses() {
    let _guard = cnc_wspudp::test_lock();
    reset();
    let udp = Udp::new();

    assert_eq!(
        udp.socket(),
        INVALID_SOCKET,
        "the shipped ctor's Socket sentinel"
    );
    assert!(!udp.initialised(), "Winsock is not initialised until Init");
    assert_eq!(udp.broadcast_count(), 0);
    assert_eq!(udp.local_count(), 0);
    assert_eq!(udp.in_count(), 0);
    assert_eq!(udp.out_count(), 0);
}

/// `sscanf(ip_addr, "%hhu.%hhu.%hhu.%hhu", ...)` -- one byte per component.
#[test]
fn set_broadcast_address_stores_one_byte_per_component() {
    let _guard = cnc_wspudp::test_lock();
    reset();
    let mut udp = Udp::new();

    udp.set_broadcast_address("255.1.2.3");
    udp.set_broadcast_address("10.0.0.1");

    assert_eq!(udp.broadcast_count(), 2, "one address per call");
    for (index, expected) in [255u8, 1, 2, 3].iter().enumerate() {
        assert_eq!(udp.broadcast_byte(0, index as i32), *expected);
    }
    for (index, expected) in [10u8, 0, 0, 1].iter().enumerate() {
        assert_eq!(udp.broadcast_byte(1, index as i32), *expected);
    }
}

/// `Open_Socket`: bind the network-order port and add every host address.
#[test]
fn open_socket_binds_the_port_and_learns_every_local_address() {
    let _guard = cnc_wspudp::test_lock();
    reset();
    let mut udp = Udp::new();

    // The shipped `(unsigned short)htons((unsigned short)1234)`.
    let expected_port = 1234u16.swap_bytes();

    assert!(udp.open_socket(), "the stub socket is valid");
    assert!(udp.initialised(), "Init ran");
    assert_ne!(udp.socket(), INVALID_SOCKET, "the socket was created");
    assert_eq!(unsafe { generated::cnc_wspudp_stub_bind_count() }, 1);
    assert_eq!(
        unsafe { generated::cnc_wspudp_stub_bound_port() },
        expected_port,
        "the port is stored in network order"
    );
    assert_eq!(udp.local_count(), 2, "both host addresses were added");
    for (index, expected) in [10u8, 1, 2, 3].iter().enumerate() {
        assert_eq!(udp.local_byte(0, index as i32), *expected);
    }
    for (index, expected) in [192u8, 168, 0, 7].iter().enumerate() {
        assert_eq!(udp.local_byte(1, index as i32), *expected);
    }

    // `ling.l_onoff = 0; ling.l_linger = 0;`
    assert_eq!(unsafe { generated::cnc_wspudp_stub_linger_onoff() }, 0);
    assert_eq!(unsafe { generated::cnc_wspudp_stub_linger_linger() }, 0);
    // `Set_Socket_Options` enables SO_BROADCAST.
    assert_eq!(unsafe { generated::cnc_wspudp_stub_broadcast_option() }, 1);
}

/// The socket and bind failures each return false, and bind failure closes.
#[test]
fn open_socket_failures_return_false() {
    let _guard = cnc_wspudp::test_lock();

    reset();
    unsafe { generated::cnc_wspudp_stub_set_socket_fail(1) };
    let mut udp = Udp::new();
    assert!(!udp.open_socket(), "a failed socket() returns false");
    assert_eq!(udp.socket(), INVALID_SOCKET);
    assert_eq!(udp.local_count(), 0);
    assert_eq!(unsafe { generated::cnc_wspudp_stub_bind_count() }, 0);

    reset();
    unsafe { generated::cnc_wspudp_stub_set_bind_error(1) };
    let mut udp = Udp::new();
    assert!(!udp.open_socket(), "a failed bind() returns false");
    assert_eq!(udp.socket(), INVALID_SOCKET, "Close_Socket ran");
    assert_eq!(unsafe { generated::cnc_wspudp_stub_bind_count() }, 1);
}

/// `Broadcast`: one packet per address, address at `+4`, IsBroadcast set.
#[test]
fn broadcast_queues_one_packet_per_address_with_the_address_at_plus_four() {
    let _guard = cnc_wspudp::test_lock();
    reset();
    let mut udp = Udp::new();
    udp.set_broadcast_address("1.2.3.4");

    let payload = [0xAAu8, 0xBB, 0xCC, 0xDD, 0xEE];
    udp.broadcast(&payload);

    assert_eq!(udp.out_count(), 1);
    assert_eq!(udp.packet_len(false, 0), 5);
    for (index, expected) in payload.iter().enumerate() {
        assert_eq!(udp.packet_byte(false, 0, index as i32), *expected);
    }
    for offset in 0..4 {
        assert_eq!(
            udp.packet_address_byte(false, 0, offset),
            0,
            "Address[0..4] is the zeroed family field"
        );
    }
    for (index, expected) in [1u8, 2, 3, 4].iter().enumerate() {
        assert_eq!(
            udp.packet_address_byte(false, 0, 4 + index as i32),
            *expected
        );
    }
    assert!(udp.packet_broadcast(0), "IsBroadcast is set");
    assert_eq!(
        unsafe { generated::cnc_wspudp_stub_send_message_count() },
        1
    );
    assert_eq!(unsafe { generated::cnc_wspudp_stub_keyboard_checks() }, 1);

    // A second address queues two more packets (the first is still unsent)
    // and posts once per address.
    udp.set_broadcast_address("5.6.7.8");
    udp.broadcast(&payload);
    assert_eq!(udp.out_count(), 3);
    assert_eq!(
        unsafe { generated::cnc_wspudp_stub_send_message_count() },
        3
    );
    assert_eq!(unsafe { generated::cnc_wspudp_stub_keyboard_checks() }, 3);

    // With no address at all, `Broadcast` is a no-op.
    reset();
    let mut empty = Udp::new();
    empty.broadcast(&payload);
    assert_eq!(empty.out_count(), 0);
    assert_eq!(
        unsafe { generated::cnc_wspudp_stub_send_message_count() },
        0
    );
}

/// `FD_READ`: queue a foreign datagram, discard a local one, clear errors.
#[test]
fn fd_read_queues_foreign_datagrams_and_discards_local_ones() {
    let _guard = cnc_wspudp::test_lock();
    reset();
    let mut udp = Udp::new();
    assert!(udp.open_socket());

    // A foreign source: 4.3.2.1 in memory (the stub writes the address word).
    set_recv(&[0x11, 0x22, 0x33], 0x0102_0304);
    assert_eq!(
        udp.message_handler(WM_UDPASYNCEVENT, 0, lparam(FD_READ, 0)),
        0
    );
    assert_eq!(udp.in_count(), 1);
    assert_eq!(udp.packet_len(true, 0), 3);
    assert_eq!(udp.packet_byte(true, 0, 0), 0x11);
    assert_eq!(udp.packet_byte(true, 0, 2), 0x33);
    // Address+4 holds the source's `sin_addr.s_addr`, little-endian bytes.
    for (offset, expected) in [0x04u8, 0x03, 0x02, 0x01].iter().enumerate() {
        assert_eq!(
            udp.packet_address_byte(true, 0, 4 + offset as i32),
            *expected
        );
    }

    // A datagram from one of our own addresses is thrown away.
    reset();
    let mut udp = Udp::new();
    assert!(udp.open_socket());
    set_recv(&[0x44], 0x0302_010A); // 10.1.2.3, the first local address
    assert_eq!(
        udp.message_handler(WM_UDPASYNCEVENT, 0, lparam(FD_READ, 0)),
        0
    );
    assert_eq!(udp.in_count(), 0, "our own packet is discarded");

    // A nonzero select error clears the socket error and queues nothing.
    reset();
    let mut udp = Udp::new();
    assert_eq!(
        udp.message_handler(WM_UDPASYNCEVENT, 0, lparam(FD_READ, 7)),
        0
    );
    assert_eq!(udp.in_count(), 0);
    assert_eq!(unsafe { generated::cnc_wspudp_stub_error_clears() }, 1);

    // A failed recvfrom clears the error too.
    reset();
    let mut udp = Udp::new();
    unsafe { generated::cnc_wspudp_stub_set_recv_error(1) };
    assert_eq!(
        udp.message_handler(WM_UDPASYNCEVENT, 0, lparam(FD_READ, 0)),
        0
    );
    assert_eq!(udp.in_count(), 0);
    assert_eq!(unsafe { generated::cnc_wspudp_stub_error_clears() }, 1);
    // A read of zero bytes queues nothing.
    reset();
    let mut udp = Udp::new();
    unsafe { generated::cnc_wspudp_stub_clear_recv() };
    assert_eq!(
        udp.message_handler(WM_UDPASYNCEVENT, 0, lparam(FD_READ, 0)),
        0
    );
    assert_eq!(udp.in_count(), 0);
}

/// `FD_WRITE`: send the head packet, and the WSAEWOULDBLOCK/non-block split.
#[test]
fn fd_write_sends_the_head_packet_and_keeps_it_on_a_hard_error() {
    let _guard = cnc_wspudp::test_lock();
    reset();
    let mut udp = Udp::new();
    udp.set_broadcast_address("1.2.3.4");
    udp.broadcast(b"hello");

    assert_eq!(
        udp.message_handler(WM_UDPASYNCEVENT, 0, lparam(FD_WRITE, 0)),
        0
    );
    assert_eq!(unsafe { generated::cnc_wspudp_stub_sent_count() }, 1);
    assert_eq!(unsafe { generated::cnc_wspudp_stub_sent_len() }, 5);
    for (index, expected) in b"hello".iter().enumerate() {
        assert_eq!(
            unsafe { generated::cnc_wspudp_stub_sent_byte(index as i32) },
            *expected
        );
    }
    // Address+4 bytes 1,2,3,4 are read back as a little-endian word.
    assert_eq!(
        unsafe { generated::cnc_wspudp_stub_sent_addr() },
        0x0403_0201
    );
    assert_eq!(udp.out_count(), 0, "the sent packet was deleted");

    // WSAEWOULDBLOCK: the shipped code falls through and deletes the packet.
    reset();
    let mut udp = Udp::new();
    udp.set_broadcast_address("1.2.3.4");
    udp.broadcast(b"x");
    unsafe { generated::cnc_wspudp_stub_set_send_error(WSAEWOULDBLOCK) };
    assert_eq!(
        udp.message_handler(WM_UDPASYNCEVENT, 0, lparam(FD_WRITE, 0)),
        0
    );
    assert_eq!(udp.out_count(), 0, "WSAEWOULDBLOCK still deletes");
    assert_eq!(unsafe { generated::cnc_wspudp_stub_sent_count() }, 0);

    // Any other error: return before the delete, so the packet stays queued.
    reset();
    let mut udp = Udp::new();
    udp.set_broadcast_address("1.2.3.4");
    udp.broadcast(b"x");
    unsafe { generated::cnc_wspudp_stub_set_send_error(10054) };
    assert_eq!(
        udp.message_handler(WM_UDPASYNCEVENT, 0, lparam(FD_WRITE, 0)),
        0
    );
    assert_eq!(udp.out_count(), 1, "a hard send error keeps the packet");
    assert_eq!(unsafe { generated::cnc_wspudp_stub_error_clears() }, 1);
}

/// Only `WM_UDPASYNCEVENT` is handled; everything else is answered with 1.
#[test]
fn any_other_message_is_answered_with_one() {
    let _guard = cnc_wspudp::test_lock();
    reset();
    let mut udp = Udp::new();
    assert_eq!(udp.message_handler(WM_UDPASYNCEVENT - 1, 0, 0), 1);
    assert_eq!(udp.message_handler(0, 0, 0), 1);
    assert_eq!(udp.in_count(), 0);
    assert_eq!(udp.out_count(), 0);
}

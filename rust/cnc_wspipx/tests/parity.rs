//! `IPXInterfaceClass` from `REDALERT/WSPIPX.CPP`, checked against the shipped
//! source.
//!
//! Every expectation here was **read off the shipped function, not guessed** --
//! the extraction in `cpp/extracted/wspipx/` is compiled by
//! `cpp/harness/wspipx_diff.cpp` and drives the same bodies through the C++
//! class, while these tests drive the translated class through
//! `cnc_wspipx::Ipx`.
//!
//! The pinned measured value: `tools/measure_units.py --defines shipped
//! REDALERT/WSPIPX.CPP` reports **172 own live lines** and the class set
//! `['IPXAddressClass', 'IPXInterfaceClass', 'WinsockInterfaceClass']`. The
//! shipped unit defines exactly four members (`Get_Network_Card_Address`,
//! `Open_Socket`, `Message_Handler`) plus the constructor.
//!
//! Facts a first reading gets wrong, and which are pinned below:
//!
//! * `MyNode` is all-ones and no shipped line ever assigns it; the
//!   "packet from me" test therefore matches only an all-ones node on the
//!   adapter's network.
//! * `Open_Socket` binds the main socket with length 16 even though
//!   `SOCKADDR_IPX` is 14 bytes.
//! * `Get_Network_Card_Address` rewrites the main bind address's netnum
//!   **and** nodenum, so the -1 node memset is overwritten.
//! * `BroadcastNode` stays all-ones, so a broadcast goes to
//!   `<adapter netnum><ff ff ff ff ff ff>`.
//! * on `FD_WRITE`, a `sendto` error that is **not** `WSAEWOULDBLOCK` leaves
//!   the packet queued; `WSAEWOULDBLOCK` (10035) falls through and the packet
//!   is deleted.

use cnc_wspipx::generated;
use cnc_wspipx::{Ipx, FD_READ, FD_WRITE, WM_IPXASYNCEVENT};

const INVALID_SOCKET: u32 = 0xFFFF_FFFF;
const WSAEWOULDBLOCK: i32 = 10035;

const ADAPTER_NET: [u8; 4] = [0x11, 0x22, 0x33, 0x44];
const ADAPTER_NODE: [u8; 6] = [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff];

fn reset() {
    unsafe { generated::cnc_wspipx_stub_reset() };
}

fn set_adapter() {
    unsafe {
        generated::cnc_wspipx_stub_set_adapter(ADAPTER_NET.as_ptr(), ADAPTER_NODE.as_ptr())
    };
}

fn set_recv(data: &[u8], netnum: &[u8; 4], nodenum: &[u8; 6]) {
    unsafe {
        generated::cnc_wspipx_stub_set_recv(
            data.as_ptr(),
            data.len() as i32,
            netnum.as_ptr(),
            nodenum.as_ptr(),
        )
    };
}

fn lparam(event: i32, error: i32) -> i32 {
    ((error & 0xFFFF) << 16) | (event & 0xFFFF)
}

fn open() -> Ipx {
    reset();
    set_adapter();
    let mut ipx = Ipx::new();
    assert!(ipx.open_socket(0x8813), "the stub socket opens");
    ipx
}

/// The shipped constructor's broadcast defaults and invalid socket.
#[test]
fn the_constructor_leaves_broadcast_defaults_and_an_invalid_socket() {
    let _guard = cnc_wspipx::test_lock();
    reset();
    let ipx = Ipx::new();

    assert_eq!(ipx.socket(), INVALID_SOCKET, "the shipped ctor's Socket sentinel");
    assert!(!ipx.initialised(), "Winsock is not initialised until Init");
    assert_eq!(ipx.in_count(), 0);
    assert_eq!(ipx.out_count(), 0);
    for offset in 0..4 {
        assert_eq!(ipx.broadcast_net_byte(offset), 0xff, "BroadcastNet is ff");
    }
    for offset in 0..6 {
        assert_eq!(ipx.broadcast_node_byte(offset), 0xff, "BroadcastNode is ff");
        assert_eq!(ipx.my_node_byte(offset), 0xff, "MyNode is ff");
    }
}

/// `Get_Network_Card_Address`: adapter data into `addr` and `BroadcastNet`.
#[test]
fn get_network_card_address_reads_the_bound_adapter() {
    let _guard = cnc_wspipx::test_lock();
    reset();
    set_adapter();
    let mut ipx = Ipx::new();

    let (ok, address) = ipx.get_network_card_address(0);
    assert!(ok, "the stub adapter answers");
    // Get_Network_Card_Address only fills sa_netnum and sa_nodenum;
    // sa_family and sa_socket are not set (remain 0 from default).
    assert_eq!(address[2..6], ADAPTER_NET, "sa_netnum");
    assert_eq!(address[6..12], ADAPTER_NODE, "sa_nodenum");

    for offset in 0..4 {
        assert_eq!(ipx.broadcast_net_byte(offset), ADAPTER_NET[offset as usize],
                   "BroadcastNet takes the adapter netnum");
    }

    unsafe {
        assert_eq!(generated::cnc_wspipx_stub_socket_count(), 1);
        assert_eq!(generated::cnc_wspipx_stub_bind_count(), 1);
        assert_eq!(generated::cnc_wspipx_stub_bind_family(0), 6);
        for offset in 0..4 {
            assert_eq!(generated::cnc_wspipx_stub_bind_net_byte(0, offset), 0,
                       "the temporary bind's netnum was memset");
        }
        for offset in 0..6 {
            assert_eq!(generated::cnc_wspipx_stub_bind_node_byte(0, offset), 0,
                       "the temporary bind's nodenum was memset");
        }
        assert_eq!(generated::cnc_wspipx_stub_bind_socket(0), 0);
        assert_eq!(generated::cnc_wspipx_stub_getsockopt_count(), 1);
        assert_eq!(generated::cnc_wspipx_stub_requested_adapter(), 0);
        assert_eq!(generated::cnc_wspipx_stub_close_count(), 1);
    }
}

/// Every failure path closes the temporary socket and returns false.
#[test]
fn get_network_card_address_failures_close_and_return_false() {
    let _guard = cnc_wspipx::test_lock();

    reset();
    unsafe { generated::cnc_wspipx_stub_set_socket_fail(1) };
    let mut ipx = Ipx::new();
    assert!(!ipx.get_network_card_address(0).0);
    unsafe {
        assert_eq!(generated::cnc_wspipx_stub_socket_count(), 1);
        assert_eq!(generated::cnc_wspipx_stub_bind_count(), 0);
        assert_eq!(generated::cnc_wspipx_stub_close_count(), 0);
    }

    reset();
    unsafe { generated::cnc_wspipx_stub_set_bind_error(1) };
    assert!(!ipx.get_network_card_address(0).0);
    unsafe {
        assert_eq!(generated::cnc_wspipx_stub_bind_count(), 1);
        assert_eq!(generated::cnc_wspipx_stub_close_count(), 1);
    }

    reset();
    unsafe { generated::cnc_wspipx_stub_set_getsockopt_error(1) };
    assert!(!ipx.get_network_card_address(0).0);
    unsafe {
        assert_eq!(generated::cnc_wspipx_stub_getsockopt_count(), 1);
        assert_eq!(generated::cnc_wspipx_stub_close_count(), 1);
    }
}

/// `Open_Socket`: adapter bind address, the packet-type options, buffers.
#[test]
fn open_socket_binds_the_adapter_and_sets_the_ipx_options() {
    let _guard = cnc_wspipx::test_lock();
    let ipx = open();

    assert!(ipx.initialised(), "Init ran");
    assert_ne!(ipx.socket(), INVALID_SOCKET, "the socket was created");
    assert_eq!(ipx.ipx_socket_number(), 0x8813, "the shipped VIRGIN_SOCKET");

    unsafe {
        assert_eq!(generated::cnc_wspipx_stub_socket_count(), 2,
                   "the temporary socket and the communication socket");
        assert_eq!(generated::cnc_wspipx_stub_bind_count(), 2);
        assert_eq!(generated::cnc_wspipx_stub_close_count(), 1,
                   "only the temporary socket is closed");
        assert_eq!(generated::cnc_wspipx_stub_bind_family(1), 6);
        for offset in 0..4 {
            assert_eq!(generated::cnc_wspipx_stub_bind_net_byte(1, offset),
                       ADAPTER_NET[offset as usize]);
        }
        for offset in 0..6 {
            assert_eq!(generated::cnc_wspipx_stub_bind_node_byte(1, offset),
                       ADAPTER_NODE[offset as usize],
                       "the adapter query overwrote the -1 node");
        }
        assert_eq!(generated::cnc_wspipx_stub_bind_socket(1), 0x8813u16.swap_bytes(),
                   "htons(socketnum)");

        assert_eq!(generated::cnc_wspipx_stub_broadcast_option(), 1,
                   "SO_BROADCAST");
        assert_eq!(generated::cnc_wspipx_stub_ptype(), 4, "IPX_PTYPE");
        assert_eq!(generated::cnc_wspipx_stub_filterptype(), 4, "IPX_FILTERPTYPE");
        assert_eq!(generated::cnc_wspipx_stub_rcvbuf(), 1024 * 128);
        assert_eq!(generated::cnc_wspipx_stub_sndbuf(), 1024 * 128);
    }
}

/// `FD_READ` queues the datagram and its ten-byte IPX address.
#[test]
fn fd_read_queues_the_packet_and_its_address() {
    let _guard = cnc_wspipx::test_lock();
    let mut ipx = open();

    let source_net = [1u8, 2, 3, 4];
    let source_node = [5u8, 6, 7, 8, 9, 10];
    set_recv(b"hello", &source_net, &source_node);
    let rc = ipx.message_handler(WM_IPXASYNCEVENT, 0, lparam(FD_READ, 0));

    assert_eq!(rc, 0);
    assert_eq!(ipx.in_count(), 1);
    assert_eq!(ipx.packet_len(true, 0), 5);
    for (offset, expected) in b"hello".iter().enumerate() {
        assert_eq!(ipx.packet_byte(true, 0, offset as i32), *expected);
    }
    for (offset, expected) in source_net.iter().chain(source_node.iter()).enumerate() {
        assert_eq!(ipx.packet_address_byte(true, 0, offset as i32), *expected,
                   "the IPXAddressClass is Address[0..10]");
    }
    unsafe { assert_eq!(generated::cnc_wspipx_stub_error_clears(), 0) };
}

/// A packet whose source matches `BroadcastNet`/`MyNode` is discarded.
#[test]
fn fd_read_discards_a_packet_from_my_all_ones_node() {
    let _guard = cnc_wspipx::test_lock();
    let mut ipx = open();

    set_recv(b"self", &ADAPTER_NET, &[0xff; 6]);
    ipx.message_handler(WM_IPXASYNCEVENT, 0, lparam(FD_READ, 0));
    assert_eq!(ipx.in_count(), 0, "MyNode is all-ones and never reassigned");

    // A different node on the same network is accepted.
    set_recv(b"self", &ADAPTER_NET, &[0, 0, 0, 0, 0, 1]);
    ipx.message_handler(WM_IPXASYNCEVENT, 0, lparam(FD_READ, 0));
    assert_eq!(ipx.in_count(), 1);
}

/// The selected error and the `recvfrom` error each clear the socket error.
#[test]
fn fd_read_errors_clear_the_socket_error() {
    let _guard = cnc_wspipx::test_lock();
    let mut ipx = open();

    ipx.message_handler(WM_IPXASYNCEVENT, 0, lparam(FD_READ, 123));
    unsafe {
        assert_eq!(generated::cnc_wspipx_stub_error_clears(), 1);
        assert_eq!(generated::cnc_wspipx_stub_error_sets(), 1);
    }

    reset();
    set_adapter();
    let mut ipx = open();
    unsafe { generated::cnc_wspipx_stub_set_recv_error(123) };
    ipx.message_handler(WM_IPXASYNCEVENT, 0, lparam(FD_READ, 0));
    unsafe {
        assert_eq!(generated::cnc_wspipx_stub_error_clears(), 1);
        assert_eq!(generated::cnc_wspipx_stub_last_error(), 123);
    }
}

/// A broadcast packet goes to the adapter net and the all-ones node.
#[test]
fn fd_write_broadcast_uses_broadcast_net_and_node() {
    let _guard = cnc_wspipx::test_lock();
    let mut ipx = open();

    ipx.queue_outgoing(b"abc", &[9, 9, 9, 9], &[1, 2, 3, 4, 5, 6], true);
    assert_eq!(ipx.out_count(), 1);
    let rc = ipx.message_handler(WM_IPXASYNCEVENT, 0, lparam(FD_WRITE, 0));

    assert_eq!(rc, 0);
    assert_eq!(ipx.out_count(), 0, "the sent packet is deleted");
    unsafe {
        assert_eq!(generated::cnc_wspipx_stub_sent_count(), 1);
        assert_eq!(generated::cnc_wspipx_stub_sent_len(), 3);
        assert_eq!(generated::cnc_wspipx_stub_sent_byte(0), b'a');
        for offset in 0..4 {
            assert_eq!(generated::cnc_wspipx_stub_sent_net_byte(offset),
                       ADAPTER_NET[offset as usize], "BroadcastNet");
        }
        for offset in 0..6 {
            assert_eq!(generated::cnc_wspipx_stub_sent_node_byte(offset), 0xff,
                       "BroadcastNode is never reassigned");
        }
        assert_eq!(generated::cnc_wspipx_stub_sent_socket(), 0x8813u16.swap_bytes());
    }
}

/// A directed packet uses the IPXAddressClass printed into `Address[0..10]`.
#[test]
fn fd_write_directed_uses_the_packet_address() {
    let _guard = cnc_wspipx::test_lock();
    let mut ipx = open();

    ipx.queue_outgoing(b"xy", &[7, 7, 7, 7], &[8, 8, 8, 8, 8, 8], false);
    ipx.message_handler(WM_IPXASYNCEVENT, 0, lparam(FD_WRITE, 0));

    assert_eq!(ipx.out_count(), 0);
    unsafe {
        assert_eq!(generated::cnc_wspipx_stub_sent_count(), 1);
        assert_eq!(generated::cnc_wspipx_stub_sent_len(), 2);
        for offset in 0..4 {
            assert_eq!(generated::cnc_wspipx_stub_sent_net_byte(offset), 7);
        }
        for offset in 0..6 {
            assert_eq!(generated::cnc_wspipx_stub_sent_node_byte(offset), 8);
        }
    }
}

/// A non-blocking error keeps the packet; `WSAEWOULDBLOCK` deletes it.
#[test]
fn fd_write_send_error_keeps_the_packet_except_would_block() {
    let _guard = cnc_wspipx::test_lock();
    let mut ipx = open();

    unsafe { generated::cnc_wspipx_stub_set_send_error(5) };
    ipx.queue_outgoing(b"keep", &[1, 1, 1, 1], &[2, 2, 2, 2, 2, 2], false);
    ipx.message_handler(WM_IPXASYNCEVENT, 0, lparam(FD_WRITE, 0));
    assert_eq!(ipx.out_count(), 1, "the non-blocking error breaks before delete");
    unsafe {
        assert_eq!(generated::cnc_wspipx_stub_sent_count(), 0);
        assert_eq!(generated::cnc_wspipx_stub_error_clears(), 1);
    }

    reset();
    set_adapter();
    let mut ipx = open();
    unsafe { generated::cnc_wspipx_stub_set_send_error(WSAEWOULDBLOCK) };
    ipx.queue_outgoing(b"drop", &[1, 1, 1, 1], &[2, 2, 2, 2, 2, 2], false);
    ipx.message_handler(WM_IPXASYNCEVENT, 0, lparam(FD_WRITE, 0));
    assert_eq!(ipx.out_count(), 0, "would-block falls through and deletes");
    unsafe {
        assert_eq!(generated::cnc_wspipx_stub_sent_count(), 0);
        assert_eq!(generated::cnc_wspipx_stub_error_clears(), 0);
    }
}

/// The message gate and the empty write queue.
#[test]
fn the_handler_ignores_other_messages_and_an_empty_queue() {
    let _guard = cnc_wspipx::test_lock();
    let mut ipx = open();

    assert_eq!(ipx.message_handler(WM_IPXASYNCEVENT + 1, 0, lparam(FD_READ, 0)), 1);
    assert_eq!(ipx.message_handler(WM_IPXASYNCEVENT, 0, lparam(FD_WRITE, 0)), 0);
    assert_eq!(ipx.out_count(), 0);
    unsafe { assert_eq!(generated::cnc_wspipx_stub_sent_count(), 0) };
}

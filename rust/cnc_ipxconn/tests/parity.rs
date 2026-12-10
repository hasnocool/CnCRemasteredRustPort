//! `IPXConnClass` from `REDALERT/IPXCONN.CPP`, checked against the shipped
//! source.
//!
//! Every expectation is read off the shipped function and is also compared
//! against the C++ extraction by `cpp/harness/ipxconn_diff.cpp`.
//!
//! The class's static state (`Socket`, `ConnectionNum`, `Configured`,
//! `SocketOpen`, `Listening`, ...) and the stub ABI's knobs are process-wide,
//! so each test takes one mutex and resets both first.

use cnc_ipxconn::*;
use std::ffi::CString;
use std::sync::Mutex;

static STATE: Mutex<()> = Mutex::new(());

fn fresh() -> std::sync::MutexGuard<'static, ()> {
    let guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    reset_class_state();
    reset_stub();
    guard
}

fn addr(net: [u8; 4], node: [u8; 6]) -> Address {
    Address { network: net, node }
}

fn make(address: Option<Address>) -> IpxConn {
    let name = CString::new("conn").unwrap();
    unsafe { IpxConn::new(0, 0, 64, 0x1234, address, 7, name.as_ptr(), 0) }
}

/// `IPXCONN.CPP:116-176`: the constructor stores the address, ID and name, and
/// with `Configured==0` leaves the immediate address zeroed and unset.
#[test]
fn the_constructor_stores_its_arguments() {
    let _g = fresh();
    let node = [1, 2, 3, 4, 5, 6];
    let conn = make(Some(addr([9, 8, 7, 6], node)));
    assert_eq!(conn.id(), 7);
    assert_eq!(conn.name(), "conn");
    let stored = conn.address();
    assert_eq!(stored.network, [9, 8, 7, 6]);
    assert_eq!(stored.node, node);
    // `Configured` is 0, so the pre-compute branch is skipped.
    assert_eq!(conn.immed_set(), 0);
    assert_eq!(conn.immediate_address(), [0u8; 6]);
}

/// A null address keeps `IPXAddressClass`'s broadcast default
/// (`IPXADDR.CPP:83-100`) and, with `Configured==0`, still yields an unset
/// immediate address.
#[test]
fn a_null_address_is_the_broadcast_default() {
    let _g = fresh();
    let conn = make(None);
    assert_eq!(conn.address().network, [0xff; 4]);
    assert_eq!(conn.address().node, [0xff; 6]);
    assert_eq!(conn.immed_set(), 0);
    assert_eq!(conn.immediate_address(), [0u8; 6]);
}

/// `IPXCONN.CPP:137-175`: with `Configured==1` and a non-broadcast address, a
/// logged-out connection copies the destination node into the immediate
/// address without asking IPX.
#[test]
fn a_configured_connection_copies_the_node() {
    let _g = fresh();
    configure(
        0x4321,
        0,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        64,
    );
    assert_eq!(configured(), 1);
    let node = [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff];
    let conn = make(Some(addr([1, 2, 3, 4], node)));
    assert_eq!(conn.immed_set(), 1);
    assert_eq!(conn.immediate_address(), node);
    assert_eq!(local_target_calls(), 0);
}

/// `IPXCONN.CPP:145-152`: a logged-in connection asks IPX for the bridge, and
/// a successful answer is what the immediate address becomes.
#[test]
fn a_logged_in_connection_uses_the_bridge() {
    let _g = fresh();
    configure(
        0x4321,
        5,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        64,
    );
    set_local_target(0, [0x11, 0x22, 0x33, 0x44, 0x55, 0x66]);
    let conn = make(Some(addr([1, 2, 3, 4], [7, 7, 7, 7, 7, 7])));
    assert_eq!(local_target_calls(), 1);
    assert_eq!(local_target_socket(), 0x4321);
    assert_eq!(
        conn.immediate_address(),
        [0x11, 0x22, 0x33, 0x44, 0x55, 0x66]
    );
    assert_eq!(conn.immed_set(), 1);
}

/// `IPXCONN.CPP:145-148`: when the bridge lookup fails, the destination node is
/// the fallback.
#[test]
fn a_failed_bridge_lookup_falls_back_to_the_node() {
    let _g = fresh();
    configure(
        0x4321,
        5,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        64,
    );
    set_local_target(1, [0u8; 6]);
    let node = [0x10, 0x20, 0x30, 0x40, 0x50, 0x60];
    let conn = make(Some(addr([1, 2, 3, 4], node)));
    assert_eq!(conn.immediate_address(), node);
    assert_eq!(conn.immed_set(), 1);
}

/// `IPXCONN.CPP:157-161`: a broadcast address (or `Configured!=1`) zeroes the
/// immediate address and clears the flag.
#[test]
fn a_broadcast_address_clears_the_immediate_address() {
    let _g = fresh();
    configure(
        0x4321,
        0,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        64,
    );
    let conn = make(None);
    assert_eq!(conn.immed_set(), 0);
    assert_eq!(conn.immediate_address(), [0u8; 6]);
}

/// `IPXCONN.CPP:399-415`: `Send` with `Immed_Set` sends to the pre-computed
/// bridge address.
#[test]
fn send_uses_the_immediate_address_when_set() {
    let _g = fresh();
    configure(
        0x4321,
        0,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        64,
    );
    let node = [1, 2, 3, 4, 5, 6];
    let mut conn = make(Some(addr([9, 8, 7, 6], node)));
    set_send_result(1);
    let mut packet = *b"hello";
    assert_eq!(conn.send(&mut packet), 1);
    assert_eq!(send_calls(), 1);
    assert_eq!(send_len(), 5);
    for (i, byte) in b"hello".iter().enumerate() {
        assert_eq!(send_byte(i as i32), *byte);
    }
    // `IPXCONN.CPP:423-428`: the immediate branch zeroes the network number and
    // uses the bridge for both `dest` and `node`.
    assert_eq!(send_dest_byte(0), node[0]);
    for i in 0..4 {
        assert_eq!(send_net_byte(i), 0);
    }
    assert_eq!(send_node_byte(0), node[0]);
}

/// `IPXCONN.CPP:416-490`: a logged-out connection's `Send_To` uses the
/// destination node as the bridge and a zero network number.
#[test]
fn send_to_uses_the_node_for_a_logged_out_connection() {
    let _g = fresh();
    configure(
        0x4321,
        0,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        64,
    );
    let node = [0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5];
    let mut conn = make(Some(addr([9, 8, 7, 6], node)));
    // `Immed_Set` is 1 after the pre-compute, so drive the other branch with a
    // fresh object whose address is broadcast but whose `Send` falls through to
    // the explicit address: the shipped `Send` passes `NULL` when unset.
    conn.raw_mut().Immed_Set = 0;
    set_send_result(0);
    let mut packet = *b"xyz";
    assert_eq!(conn.send(&mut packet), 0);
    assert_eq!(send_dest_byte(0), node[0]);
    // `IPXCONN.CPP:472-475`: the explicit-address branch takes `net` and `node`
    // from the address.
    assert_eq!(send_net_byte(0), 9);
    assert_eq!(send_node_byte(0), node[0]);
}

/// `IPXCONN.CPP:490-493` and `:285-300`: when Winsock is connected, `Send` and
/// `Broadcast` write the packet straight out and succeed without IPX.
#[test]
fn a_connected_winsock_bypasses_ipx() {
    let _g = fresh();
    set_winsock_connected(true);
    let mut conn = make(None);
    let mut packet = *b"hello";
    assert_eq!(conn.send(&mut packet), 1);
    assert_eq!(winsock_writes(), 1);
    assert_eq!(winsock_write_len(), 5);
    assert_eq!(winsock_write_byte(0), b'h');
    assert_eq!(send_calls(), 0);

    let mut bc = *b"bc";
    assert_eq!(broadcast(&mut bc), 1);
    assert_eq!(winsock_writes(), 2);
    assert_eq!(broadcast_calls(), 0);
}

/// `IPXCONN.CPP:496-508`: the unconnected `Broadcast` answers with the IPX
/// call's result.
#[test]
fn broadcast_answers_with_ipx() {
    let _g = fresh();
    set_broadcast_result(1);
    let mut packet = *b"broadcast";
    assert_eq!(broadcast(&mut packet), 1);
    assert_eq!(broadcast_calls(), 1);
    assert_eq!(broadcast_len(), 9);
    assert_eq!(broadcast_byte(0), b'b');
}

/// `IPXCONN.CPP:294-311`: `Start_Listening` opens the socket, starts IPX and
/// records both.
#[test]
fn start_listening_opens_then_listens() {
    let _g = fresh();
    configure(
        0x4321,
        0,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        64,
    );
    set_open_socket_results(0, 0);
    set_start_listening_result(1);
    assert_eq!(start_listening(), 1);
    assert_eq!(open_socket_calls(), 1);
    assert_eq!(open_socket_last(), 0x4321);
    assert_eq!(socket_open(), 1);
    assert_eq!(listening(), 1);
}

/// `IPXCONN.CPP:301-303`: a failed socket open stops the start and answers
/// false.
#[test]
fn start_listening_fails_when_the_socket_does_not_open() {
    let _g = fresh();
    configure(
        0x4321,
        0,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        64,
    );
    set_open_socket_results(1, 1);
    assert_eq!(start_listening(), 0);
    assert_eq!(open_socket_calls(), 1);
    assert_eq!(socket_open(), 0);
    assert_eq!(listening(), 0);
}

/// `IPXCONN.CPP:317-327`: the socket-already-open error closes, retries once,
/// and reports the diagnostic.
#[test]
fn the_socket_error_is_retried_once() {
    let _g = fresh();
    configure(
        0x4321,
        0,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        64,
    );
    set_open_socket_results(IPXERR_SOCKET_ERROR, 0);
    set_start_listening_result(1);
    assert_eq!(start_listening(), 1);
    assert_eq!(open_socket_calls(), 2);
    assert_eq!(close_socket_calls(), 1);
    assert_eq!(debug_strings(), 1);
    assert!(debug_last_socket_error());
}

/// `IPXCONN.CPP:315-327`: a failed start closes the socket it opened.
#[test]
fn a_failed_listen_closes_the_socket() {
    let _g = fresh();
    configure(
        0x4321,
        0,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        64,
    );
    set_open_socket_results(0, 0);
    set_start_listening_result(0);
    assert_eq!(start_listening(), 0);
    assert_eq!(close_socket_calls(), 1);
    assert_eq!(close_socket_last(), 0x4321);
    assert_eq!(socket_open(), 0);
    assert_eq!(listening(), 0);
}

/// `IPXCONN.CPP:330-354`: `Stop_Listening` answers false when nothing listens,
/// and otherwise shuts IPX down and closes the socket.
#[test]
fn stop_listening_shuts_ipx_down() {
    let _g = fresh();
    configure(
        0x4321,
        0,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        64,
    );
    assert_eq!(stop_listening(), 0);
    assert_eq!(shut_down_calls(), 0);

    set_open_socket_results(0, 0);
    set_start_listening_result(1);
    assert_eq!(start_listening(), 1);
    assert_eq!(stop_listening(), 1);
    assert_eq!(shut_down_calls(), 1);
    assert_eq!(close_socket_calls(), 1);
    assert_eq!(listening(), 0);
}

/// `IPXCONN.CPP:336-340`: a connected `Stop_Listening` clears the flag without
/// touching IPX.
#[test]
fn a_connected_stop_does_not_touch_ipx() {
    let _g = fresh();
    configure(
        0x4321,
        0,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0,
        64,
    );
    set_open_socket_results(0, 0);
    set_start_listening_result(1);
    assert_eq!(start_listening(), 1);
    set_winsock_connected(true);
    assert_eq!(stop_listening(), 1);
    assert_eq!(shut_down_calls(), 0);
    assert_eq!(listening(), 0);
}

/// `IPXCONN.CPP:229-283`: `Configure` stores every shared pointer and size.
#[test]
fn configure_stores_the_shared_state() {
    let _g = fresh();
    let mut ecb = ECB::default();
    configure(
        0x0abc,
        3,
        &mut ecb,
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        std::ptr::null_mut(),
        0x1234,
        512,
    );
    assert_eq!(configured(), 1);
    assert_eq!(socket(), 0x0abc);
    assert_eq!(connection_num(), 3);
    assert_eq!(handler(), 0x1234);
    assert_eq!(packet_len(), 512);
    let name = CString::new("x").unwrap();
    let mut conn = unsafe { IpxConn::new(0, 0, 64, 1, None, 1, name.as_ptr(), 0) };
    conn.init();
}

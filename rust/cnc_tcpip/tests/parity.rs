//! Parity pins for `TcpipManagerClass` (`REDALERT/TCPIP.CPP`), read
//! off the shipped source. The C++ differential harness
//! (`cpp/harness/tcpip_diff.cpp`) compares the same behaviour
//! against the extraction over the Winsock recorder stub.
//!
//! The recorder and the globals are process globals, so the
//! scenario runs as one sequential test.

use cnc_tcpip::{
    accept_result_set, add_client, clear_socket_error, close_method, close_socket, copy_to_in_buffer, create,
    destroy, get_connected, get_connection_status, global, global_init, init_method,
    inet_addr_result_set, main_window_set, message_handler, planet_ip_set, planet_port_set,
    read_method, record_get, record_reset, set_host_address, set_protocol_udp, socket_result_set,
    snapshot_values, start_client, start_server, wsa_startup_set, write_method,
};
use std::ffi::c_void;

#[test]
fn sequential_scenario() {
    // Constructor defaults (TCPIP.CPP:86-93) over zeroed storage.
    record_reset();
    let obj = create();
    let snap = snapshot_values(obj);
    assert_eq!(snap[0], 0); // WinsockInitialised
    assert_eq!(snap[9], 0); // Connected
    assert_eq!(snap[12], 1); // UseUDP
    assert_eq!(snap[14], 4096);
    assert_eq!(snap[15], 4096);
    assert_eq!(get_connected(obj), 0);
    assert_eq!(get_connection_status(obj), 0);

    // Init: version match required in both bytes (TCPIP.CPP:190-230).
    wsa_startup_set(-1, 0x0101);
    assert_eq!(init_method(obj), 0);
    record_reset();
    wsa_startup_set(0, 0x0102);
    assert_eq!(init_method(obj), 0);
    record_reset();
    wsa_startup_set(0, 0x0101);
    assert_eq!(init_method(obj), 1);
    assert_eq!(snapshot_values(obj)[3], 4294967295); // ListenSocket
    assert_eq!(init_method(obj), 1);
    assert_eq!(unsafe { (*record_get()).WsaStartupCalls }, 1);

    // Write/Read ring movement incl. the MIN double-evaluation.
    record_reset();
    main_window_set(0xABCD as *mut c_void);
    write_method(obj, b"HELLO".as_ptr() as *mut c_void, 5);
    let snap = snapshot_values(obj);
    assert_eq!(snap[20], 1); // TX[0].InUse
    assert_eq!(snap[36], 5); // TX[0].DataLength
    assert_eq!(snap[16], 1); // TXBufferHead
    assert_eq!(unsafe { (*record_get()).SendMessageMsg }, 1129);
    assert_eq!(unsafe { (*record_get()).SendMessageLParam }, 2);
    assert_eq!(unsafe { (*record_get()).KeyboardChecks }, 1);

    copy_to_in_buffer(obj, 3);
    let mut buf = [0u8; 16];
    assert_eq!(read_method(obj, buf.as_mut_ptr() as *mut c_void, 10), 0);
    // DataLength(3) < buffer_len(10) in the shipped MIN macro evaluates
    // the tail increment twice (TCPIP.CPP:315-323): the branch re-reads
    // slot 1's length (0), so Read returns 0 and the tail ends at 2.
    assert_eq!(snapshot_values(obj)[19], 2);
    assert_eq!(snapshot_values(obj)[18], 1); // RXBufferHead

    // Start_Client numeric-address path connects immediately.
    record_reset();
    inet_addr_result_set(0x01020304);
    socket_result_set(7);
    planet_ip_set(b"1.2.3.4\0".as_ptr() as *const i8);
    planet_port_set(1234);
    start_client(obj);
    let snap = snapshot_values(obj);
    assert_eq!(snap[5], 7); // UDPSocket
    assert_eq!(snap[9], 1); // Connected
    assert_eq!(snap[11], 0); // CONNECTED_OK
    assert_eq!(unsafe { (*record_get()).BindPort }, 53764); // htons(1234)

    // Start_Server flips the role flags after Start_Client.
    start_server(obj);
    let snap = snapshot_values(obj);
    assert_eq!(snap[8], 1); // IsServer
    assert_eq!(snap[11], 2); // CONNECTING

    // Message handler: FD_CONNECT failure status.
    message_handler(obj, 1128, 16 | (3 << 16));
    assert_eq!(get_connection_status(obj), 8); // UNABLE_TO_CONNECT

    // Host address copy and protocol toggle.
    set_host_address(obj, b"10.0.0.9\0".as_ptr() as *mut i8);
    set_protocol_udp(obj, 0);
    assert_eq!(snapshot_values(obj)[12], 0);

    // CloseSocket/ClearSocketError recorder shapes.
    record_reset();
    close_socket(obj, 42);
    let rec = unsafe { &*record_get() };
    assert_eq!(rec.SetsockoptCalls, 1);
    assert_eq!(rec.SetsockoptLevel, 65535);
    assert_eq!(rec.SetsockoptOptname, 128);
    assert_eq!(rec.CloseSocketLast[0], 42);
    clear_socket_error(obj, 9);
    let rec = unsafe { &*record_get() };
    assert_eq!(rec.GetsockoptCalls, 1);
    assert_eq!(rec.SetsockoptOptname, 4103);

    // Add_Client accept failure is a plain FALSE.
    record_reset();
    accept_result_set(4294967295, 0);
    assert_eq!(add_client(obj), 0);

    // Close restores INVALID_SOCKET and clears the flags.
    close_method(obj);
    let snap = snapshot_values(obj);
    assert_eq!(snap[0], 0);
    assert_eq!(snap[4], 4294967295);
    destroy(obj);

    // Global Winsock constructible through the explicit init.
    let g = global_init();
    assert_eq!(g, global());
    assert_eq!(snapshot_values(g)[12], 1);
    // The global storage is not heap-owned: no destroy() on it.
}

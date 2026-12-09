// read off the shipped class, not guessed
//
// `REDALERT/WSPROTO.CPP` and `WSPROTO.H`. Every expected value below is read
// from those lines:
//
//   ctor            :75-80    initialised false, socket/async invalid
//   Close           :117-140  uninitialised -> no calls; else stop/close/cleanup
//   Close_Socket    :158-163  invalid -> no close
//   Start_Listening :182-201  WSAAsyncSelect(socket, MainWindow, 0, FD_READ|FD_WRITE)
//   Stop_Listening  :212-225  cancel only when ASync is set
//   Init            :289-355  WSAStartup 0x0101, version check, discards buffers
//   Read            :368-404  copy BufferLen + all 64 address bytes, delete
//   WriteTo         :429-468  copy ten address bytes, IsBroadcast false
//   Broadcast       :479-506  no address copy, IsBroadcast true
//   Clear_Socket_Error :531-544 getsockopt then setsockopt SO_ERROR
//   Set_Socket_Options :561-591 SO_RCVBUF then SO_SNDBUF, 128 KiB each

use cnc_wsproto::{
    cnc_wsproto_stub_async_events, cnc_wsproto_stub_async_message,
    cnc_wsproto_stub_async_select_count, cnc_wsproto_stub_async_socket,
    cnc_wsproto_stub_async_window, cnc_wsproto_stub_cancel_count,
    cnc_wsproto_stub_cancel_request, cnc_wsproto_stub_close_count,
    cnc_wsproto_stub_closed_socket, cnc_wsproto_stub_cleanup_count,
    cnc_wsproto_stub_error_clears, cnc_wsproto_stub_getsockopt_count,
    cnc_wsproto_stub_keyboard_checks, cnc_wsproto_stub_last_error,
    cnc_wsproto_stub_push_packet, cnc_wsproto_stub_rcvbuf,
    cnc_wsproto_stub_reset, cnc_wsproto_stub_send_message_count,
    cnc_wsproto_stub_set_async_select_fail, cnc_wsproto_stub_set_main_window,
    cnc_wsproto_stub_set_setsockopt_fail, cnc_wsproto_stub_set_startup_fail,
    cnc_wsproto_stub_set_wsa_version, cnc_wsproto_stub_setsockopt_count,
    cnc_wsproto_stub_sndbuf, cnc_wsproto_stub_startup_count, test_lock,
    WinsockInterface, FD_READ, FD_WRITE,
};

const INVALID_SOCKET: u32 = 0xFFFF_FFFF;

#[test]
fn the_ipx_address_mirror_matches_cnc_ipxaddr() {
    // `WriteTo` copies `sizeof (IPXAddressClass)`; the extraction mirrors
    // `cnc_ipxaddr`'s two array fields, so the sizes must agree.
    assert_eq!(
        std::mem::size_of::<cnc_wsproto::IPXAddressClass>(),
        std::mem::size_of::<cnc_ipxaddr::IPXAddressClass>()
    );
    assert_eq!(std::mem::size_of::<cnc_wsproto::IPXAddressClass>(), 10);
}

#[test]
fn the_constructor_leaves_the_shipped_state() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let object = WinsockInterface::new();
    assert!(!object.initialised());
    assert_eq!(object.socket(), INVALID_SOCKET);
    assert_eq!(object.async_handle(), u64::MAX);
    assert_eq!(object.in_count(), 0);
    assert_eq!(object.out_count(), 0);
}

#[test]
fn init_starts_winsock_and_checks_the_version() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };

    let mut object = WinsockInterface::new();
    assert!(object.init());
    assert!(object.initialised());
    assert_eq!(unsafe { cnc_wsproto_stub_startup_count() }, 1);

    // Already initialised: the shipped early return, no second WSAStartup.
    assert!(object.init());
    assert_eq!(unsafe { cnc_wsproto_stub_startup_count() }, 1);

    // A version older than 1.1 fails the check (`:327-336`).
    unsafe {
        cnc_wsproto_stub_reset();
        cnc_wsproto_stub_set_wsa_version(0x0100);
    }
    let mut old = WinsockInterface::new();
    assert!(!old.init());
    assert!(!old.initialised());

    // WSAStartup itself failing (`:313-326`).
    unsafe {
        cnc_wsproto_stub_reset();
        cnc_wsproto_stub_set_startup_fail(1);
    }
    let mut failed = WinsockInterface::new();
    assert!(!failed.init());
    assert!(!failed.initialised());
    assert_eq!(unsafe { cnc_wsproto_stub_last_error() }, 10091);
}

#[test]
fn close_does_nothing_when_never_initialised() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let mut object = WinsockInterface::new();
    object.set_socket(0x99);
    object.set_async_handle(0x77);
    object.close();
    assert_eq!(unsafe { cnc_wsproto_stub_cancel_count() }, 0);
    assert_eq!(unsafe { cnc_wsproto_stub_close_count() }, 0);
    assert_eq!(unsafe { cnc_wsproto_stub_cleanup_count() }, 0);
    // The early return leaves both handles untouched.
    assert_eq!(object.socket(), 0x99);
    assert_eq!(object.async_handle(), 0x77);
}

#[test]
fn close_stops_listening_closes_and_cleans_up() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let mut object = WinsockInterface::new();
    assert!(object.init());
    object.set_socket(0x99);
    object.set_async_handle(0x77);

    unsafe { cnc_wsproto_stub_reset() };
    object.close();

    assert_eq!(unsafe { cnc_wsproto_stub_cancel_count() }, 1);
    assert_eq!(unsafe { cnc_wsproto_stub_cancel_request() }, 0x77);
    assert_eq!(unsafe { cnc_wsproto_stub_close_count() }, 1);
    assert_eq!(unsafe { cnc_wsproto_stub_closed_socket() }, 0x99);
    assert_eq!(unsafe { cnc_wsproto_stub_cleanup_count() }, 1);
    assert!(!object.initialised());
    assert_eq!(object.socket(), INVALID_SOCKET);
    assert_eq!(object.async_handle(), u64::MAX);
}

#[test]
fn close_socket_only_closes_a_valid_socket() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let mut object = WinsockInterface::new();

    object.close_socket();
    assert_eq!(unsafe { cnc_wsproto_stub_close_count() }, 0);
    assert_eq!(object.socket(), INVALID_SOCKET);

    object.set_socket(0x1234);
    object.close_socket();
    assert_eq!(unsafe { cnc_wsproto_stub_close_count() }, 1);
    assert_eq!(unsafe { cnc_wsproto_stub_closed_socket() }, 0x1234);
    assert_eq!(object.socket(), INVALID_SOCKET);
}

#[test]
fn start_listening_arms_the_async_event() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let mut object = WinsockInterface::new();
    unsafe { cnc_wsproto_stub_set_main_window(0x1234) };
    object.set_socket(0x55);

    assert!(object.start_listening());
    assert_eq!(unsafe { cnc_wsproto_stub_async_select_count() }, 1);
    assert_eq!(unsafe { cnc_wsproto_stub_async_socket() }, 0x55);
    assert_eq!(unsafe { cnc_wsproto_stub_async_window() }, 0x1234);
    // `Protocol_Event_Message()` is the base's 0.
    assert_eq!(unsafe { cnc_wsproto_stub_async_message() }, 0);
    assert_eq!(
        unsafe { cnc_wsproto_stub_async_events() },
        FD_READ | FD_WRITE
    );
    assert_eq!(unsafe { cnc_wsproto_stub_cancel_count() }, 0);
}

#[test]
fn a_failed_async_select_cancels_and_returns_false() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let mut object = WinsockInterface::new();
    unsafe {
        cnc_wsproto_stub_set_async_select_fail(1);
        cnc_wsproto_stub_set_main_window(0);
    }
    object.set_socket(0x55);
    object.set_async_handle(0xAB);

    assert!(!object.start_listening());
    assert_eq!(unsafe { cnc_wsproto_stub_cancel_count() }, 1);
    assert_eq!(unsafe { cnc_wsproto_stub_cancel_request() }, 0xAB);
    assert_eq!(object.async_handle(), u64::MAX);
}

#[test]
fn stop_listening_cancels_only_a_set_request() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let mut object = WinsockInterface::new();

    object.stop_listening();
    assert_eq!(unsafe { cnc_wsproto_stub_cancel_count() }, 0);

    object.set_async_handle(0x77);
    object.stop_listening();
    assert_eq!(unsafe { cnc_wsproto_stub_cancel_count() }, 1);
    assert_eq!(unsafe { cnc_wsproto_stub_cancel_request() }, 0x77);
    assert_eq!(object.async_handle(), u64::MAX);
}

#[test]
fn read_copies_the_packet_and_all_sixty_four_address_bytes() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let mut object = WinsockInterface::new();

    let payload = [1u8, 2, 3, 4, 5];
    let address: [u8; 64] = std::array::from_fn(|i| 0x10 + i as u8);
    unsafe {
        cnc_wsproto_stub_push_packet(
            &mut object,
            1,
            payload.as_ptr(),
            payload.len() as i32,
            address.as_ptr(),
        );
    }
    assert_eq!(object.in_count(), 1);

    let mut buffer = [0u8; 1024];
    let mut out_address = [0u8; 64];
    let (result, address_len) = object.read(&mut buffer, &mut out_address);
    assert_eq!(result, 5);
    assert_eq!(address_len, 64);
    assert_eq!(&buffer[..5], &payload);
    assert_eq!(out_address, address);
    assert_eq!(object.in_count(), 0);
    assert_eq!(unsafe { cnc_wsproto_stub_keyboard_checks() }, 1);
}

#[test]
fn read_without_a_packet_returns_zero_but_still_pumps_the_keyboard() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let mut object = WinsockInterface::new();
    let mut buffer = [0u8; 16];
    let mut address = [0u8; 64];
    let (result, _) = object.read(&mut buffer, &mut address);
    assert_eq!(result, 0);
    assert_eq!(unsafe { cnc_wsproto_stub_keyboard_checks() }, 1);
}

#[test]
fn write_to_copies_ten_address_bytes_and_posts_the_write_event() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let mut object = WinsockInterface::new();

    let payload = [9u8, 8, 7];
    let address: [u8; 16] = std::array::from_fn(|i| i as u8);
    object.write_to(&payload, &address);

    assert_eq!(object.out_count(), 1);
    assert_eq!(object.packet_len(false, 0), 3);
    assert_eq!(object.packet_byte(false, 0, 0), 9);
    assert_eq!(object.packet_byte(false, 0, 2), 7);
    // `sizeof (IPXAddressClass)` is ten: 0..9 copied, byte 10 left zero.
    for index in 0..10 {
        assert_eq!(object.packet_address_byte(false, 0, index), index as u8);
    }
    assert_eq!(object.packet_address_byte(false, 0, 10), 0);
    assert!(!object.packet_broadcast(0));
    assert_eq!(unsafe { cnc_wsproto_stub_send_message_count() }, 1);
    assert_eq!(unsafe { cnc_wsproto_stub_keyboard_checks() }, 1);
}

#[test]
fn broadcast_sets_the_flag_and_copies_no_address() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let mut object = WinsockInterface::new();

    object.broadcast(&[4u8, 5, 6, 7]);
    assert_eq!(object.out_count(), 1);
    assert_eq!(object.packet_len(false, 0), 4);
    assert_eq!(object.packet_byte(false, 0, 3), 7);
    assert!(object.packet_broadcast(0));
    for index in 0..64 {
        assert_eq!(object.packet_address_byte(false, 0, index), 0);
    }
    assert_eq!(unsafe { cnc_wsproto_stub_send_message_count() }, 1);
    assert_eq!(unsafe { cnc_wsproto_stub_keyboard_checks() }, 1);
}

#[test]
fn discard_drains_both_buffer_lists() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let mut object = WinsockInterface::new();

    object.write_to(&[1, 2], &[0u8; 10]);
    object.broadcast(&[3, 4, 5]);
    assert_eq!(object.out_count(), 2);
    object.discard_out_buffers();
    assert_eq!(object.out_count(), 0);

    let address = [0u8; 64];
    for _ in 0..2 {
        unsafe {
            cnc_wsproto_stub_push_packet(
                &mut object,
                1,
                [0u8; 2].as_ptr(),
                2,
                address.as_ptr(),
            );
        }
    }
    assert_eq!(object.in_count(), 2);
    object.discard_in_buffers();
    assert_eq!(object.in_count(), 0);
}

#[test]
fn clear_socket_error_drains_so_error() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let mut object = WinsockInterface::new();
    object.clear_socket_error(0x42);
    assert_eq!(unsafe { cnc_wsproto_stub_getsockopt_count() }, 1);
    assert_eq!(unsafe { cnc_wsproto_stub_setsockopt_count() }, 1);
    assert_eq!(unsafe { cnc_wsproto_stub_error_clears() }, 1);
}

#[test]
fn set_socket_options_sets_both_128k_buffers() {
    let _guard = test_lock();
    unsafe { cnc_wsproto_stub_reset() };
    let mut object = WinsockInterface::new();
    object.set_socket(0x42);

    assert!(object.set_socket_options());
    assert_eq!(unsafe { cnc_wsproto_stub_setsockopt_count() }, 2);
    assert_eq!(unsafe { cnc_wsproto_stub_rcvbuf() }, 1024 * 128);
    assert_eq!(unsafe { cnc_wsproto_stub_sndbuf() }, 1024 * 128);

    // A failed setsockopt is asserted against, not propagated (`:561-591`).
    unsafe {
        cnc_wsproto_stub_reset();
        cnc_wsproto_stub_set_setsockopt_fail(1);
    }
    assert!(object.set_socket_options());
    assert_eq!(unsafe { cnc_wsproto_stub_setsockopt_count() }, 2);
    assert_eq!(unsafe { cnc_wsproto_stub_last_error() }, 10042);
}

//! Parity pins for `REDALERT/WSPIPX.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/wspipx_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted Winsock stub.

use cnc_wspipx::*;
use std::ffi::c_void;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

fn reset() {
    record_reset();
}

#[test]
fn ctor_broadcast_defaults() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset();
    let mut iface = IpxInterface::new();
    let raw = iface.raw();
    unsafe {
        assert_eq!((*raw).BroadcastNet, [0xff; 4]);
        assert_eq!((*raw).BroadcastNode, [0xff; 6]);
        assert_eq!((*raw).MyNode, [0xff; 6]);
        assert!(!(*raw).WinsockInitialised);
        assert_eq!((*raw).Socket, u32::MAX);
    }
    let _ = &mut iface;
}

#[test]
fn card_address_success_and_failures() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        socket_set(77);
        bind_set(0);
        getsockopt_set(0, [10, 20, 30, 40].as_ptr(), [1, 2, 3, 4, 5, 6].as_ptr());
        let mut iface = IpxInterface::new();
        let mut addr: SOCKADDR_IPX = std::mem::zeroed();
        assert!(iface.get_network_card_address(2, &mut addr));
        assert_eq!(addr.sa_netnum, [10, 20, 30, 40]);
        assert_eq!(addr.sa_nodenum, [1, 2, 3, 4, 5, 6]);
        assert_eq!((*iface.raw()).BroadcastNet, [10, 20, 30, 40]);
        assert_eq!((*record_get()).CloseSocketCalls, 1);

        // Socket failure.
        reset();
        socket_set(u32::MAX);
        let mut iface = IpxInterface::new();
        assert!(!iface.get_network_card_address(0, &mut addr));

        // Bind failure closes and returns false.
        reset();
        socket_set(77);
        bind_set(-1);
        let mut iface = IpxInterface::new();
        assert!(!iface.get_network_card_address(0, &mut addr));
        assert_eq!((*record_get()).CloseSocketCalls, 1);
    }
}

#[test]
fn open_socket_success_and_init_failure() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        winsock_init_set(0);
        let mut iface = IpxInterface::new();
        assert!(!iface.open_socket(0x8813));
        assert_eq!((*record_get()).InitCalls, 1);

        reset();
        winsock_init_set(1);
        socket_set(55);
        bind_set(0);
        getsockopt_set(0, [10, 20, 30, 40].as_ptr(), [1, 2, 3, 4, 5, 6].as_ptr());
        setsockopt_set(0);
        let mut iface = IpxInterface::new();
        assert!(iface.open_socket(0x8813));
        assert_eq!((*iface.raw()).IPXSocketNumber, 0x8813);
        assert_eq!((*iface.raw()).Socket, 55);
        assert!((*iface.raw()).WinsockInitialised);
        assert_eq!((*record_get()).SetOptionsCalls, 1);
        assert_eq!((*record_get()).SetSockOptCalls, 3);
        // Bind address carries the byte-swapped socket number.
        let rec = &*record_get();
        assert_eq!(rec.BindLastSocket, [0x88, 0x13]); // htons(0x8813)=0x1388 stored LE
    }
}

#[test]
fn message_handler_paths() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe {
        reset();
        let mut iface = IpxInterface::new();
        // Wrong message: 1.
        assert_eq!(iface.message_handler(0x9999, (1 << 16) as i64), 1);

        // FD_READ success queues a packet.
        (*iface.raw()).Socket = 55;
        let fill = b"HELLO";
        recvfrom_set(
            5,
            fill.as_ptr(),
            5,
            [10, 20, 30, 40].as_ptr(),
            [1, 2, 3, 4, 5, 6].as_ptr(),
        );
        assert_eq!(iface.message_handler(0x473, (1 << 16) as i64), 0);
        assert_eq!((*iface.raw()).InBuffers.Count_, 1);
        let pkt = (*iface.raw()).InBuffers.Items[0];
        assert_eq!((*pkt).BufferLen, 5);
        assert_eq!(
            std::slice::from_raw_parts((*pkt).Buffer.as_ptr(), 5),
            b"HELLO"
        );
        assert_eq!(
            std::slice::from_raw_parts((*pkt).Address.as_ptr(), 4),
            &[10, 20, 30, 40]
        );
        assert_eq!(
            std::slice::from_raw_parts((*pkt).Address.as_ptr().add(4), 6),
            &[1, 2, 3, 4, 5, 6]
        );

        // FD_READ own-broadcast echo is suppressed (ctor defaults).
        reset();
        let mut iface = IpxInterface::new();
        (*iface.raw()).Socket = 55;
        recvfrom_set(
            3,
            b"XYZ".as_ptr(),
            3,
            [0xff; 4].as_ptr(),
            [0xff; 6].as_ptr(),
        );
        assert_eq!(iface.message_handler(0x473, (1 << 16) as i64), 0);
        assert_eq!((*iface.raw()).InBuffers.Count_, 0);

        // FD_WRITE drains the out queue.
        reset();
        let mut iface = IpxInterface::new();
        (*iface.raw()).Socket = 55;
        (*iface.raw()).IPXSocketNumber = 0x8813;
        let pkt = cnc_wspipx_new_packet();
        cnc_wspipx_packet_set_buffer(pkt, b"PING".as_ptr(), 4);
        cnc_wspipx_packet_set_broadcast(pkt, 1);
        cnc_wspipx_out_add(iface.raw() as *mut c_void, pkt);
        sendto_set(4);
        assert_eq!(iface.message_handler(0x473, (2 << 16) as i64), 0);
        assert_eq!((*iface.raw()).OutBuffers.Count_, 0);
        assert_eq!((*record_get()).SendToCalls, 1);
    }
}

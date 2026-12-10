//! Parity tests for `cnc_ipxmgr_td` (TIBERIANDAWN/IPXMGR.CPP).
//! The differential harness (`cpp/harness/ipxmgr_td_diff.cpp`) pins the C++
//! side call-by-call via the stub-ABI log; here the shipped behaviours
//! are asserted directly against the Rust translation.

use cnc_ipxmgr_td::*;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// The stub ABI state is process-global (one scripted world for both
/// harness halves), so these tests serialize on this lock.
fn serial() -> MutexGuard<'static, ()> {
    static S: OnceLock<Mutex<()>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(())).lock().unwrap()
}

fn new_manager() -> *mut IPXManagerClass {
    let boxed: Box<IPXManagerClass> = Box::new(unsafe { std::mem::zeroed() });
    let p = Box::leak(boxed) as *mut IPXManagerClass;
    unsafe { IPXManagerClass::construct(p, 500, 400, 4, 6, 0x1234, 0xaa01) };
    p
}

fn free_manager(p: *mut IPXManagerClass) {
    unsafe {
        IPXManagerClass::destroy(p);
        drop(Box::from_raw(p));
    }
}

#[test]
fn not_installed() {
    let _serial = serial();
    reset_state();
    set_ipx_installed(0);
    let m = new_manager();
    unsafe {
        assert_eq!(IPXManagerClass::Is_IPX(m), 0);
        assert_eq!(IPXManagerClass::Init(m), 0);
    }
    free_manager(m);
}

#[test]
fn installed_init_and_connections() {
    let _serial = serial();
    reset_state();
    set_ipx_installed(1);
    set_connection_number(7);
    let m = new_manager();
    unsafe {
        assert_eq!(IPXManagerClass::Is_IPX(m), 1);
        assert_eq!(IPXManagerClass::Init(m), 1);
        let log = take_log();
        // Socket 0x1234 is stored byte-swapped; Configure sees 0x3412.
        assert!(
            log.contains("configure socket=0x3412 conn_num=7"),
            "log: {}",
            log
        );
        assert!(log.contains("magic=0x1235"), "global magic in log: {}", log);

        let mut addr = IPXAddressClass::default();
        IPXAddressClass::construct_0(&mut addr);
        let mut net = [0x11u8; 4];
        let mut node = [0x22u8; 6];
        IPXAddressClass::Set_Address_2(&mut addr, net.as_mut_ptr(), node.as_mut_ptr());
        let mut name = *b"ALICE\0";
        assert!(IPXManagerClass::Create_Connection(
            m,
            5,
            name.as_mut_ptr() as *mut _,
            &mut addr
        ));
        assert_eq!(IPXManagerClass::Num_Connections(m), 1);
        assert_eq!(IPXManagerClass::Connection_ID(m, 0), 5);
        assert_eq!(IPXManagerClass::Connection_Index(m, 5), 0);
        assert_eq!(IPXManagerClass::Connection_Index(m, 99), CONNECTION_NONE);
        let nm = IPXManagerClass::Connection_Name(m, 5);
        assert!(!nm.is_null());
        assert!(IPXManagerClass::Delete_Connection(m, 5));
        assert_eq!(IPXManagerClass::Num_Connections(m), 0);
        let _ = (&mut net, &mut node, &mut name);
    }
    free_manager(m);
}

#[test]
fn shipped_constants() {
    assert_eq!(CONNECT_MAX, 6);
    assert_eq!(GAME_INTERNET, 4);
    assert_eq!(GAME_NORMAL, 0);
    assert_eq!(CONNECTION_NONE, -1);
}

#[test]
fn internet_session_pretends_ipx() {
    let _serial = serial();
    reset_state();
    set_ipx_installed(0);
    set_session_type(GAME_INTERNET);
    let m = new_manager();
    unsafe {
        assert_eq!(IPXManagerClass::Init(m), 1);
        assert_eq!(IPXManagerClass::Is_IPX(m), 1);
        let log = take_log();
        assert!(
            !log.contains("start_listening"),
            "no start in internet init: {}",
            log
        );
    }
    free_manager(m);
}

#[test]
fn socket_byte_swap() {
    let _serial = serial();
    reset_state();
    set_ipx_installed(1);
    let m = new_manager();
    unsafe {
        IPXManagerClass::Set_Socket(m, 0x00ff);
        assert_eq!(IPXManagerClass::Init(m), 1);
        let log = take_log();
        assert!(
            log.contains("configure socket=0xff00"),
            "swapped socket: {}",
            log
        );
    }
    free_manager(m);
}

#[test]
fn oldest_send_picks_earliest_ack() {
    let _serial = serial();
    reset_state();
    set_ipx_installed(1);
    let m = new_manager();
    unsafe {
        assert_eq!(IPXManagerClass::Init(m), 1);
        let mut addr = IPXAddressClass::default();
        IPXAddressClass::construct_0(&mut addr);
        let mut name = *b"CAROL\0";
        assert!(IPXManagerClass::Create_Connection(
            m,
            3,
            name.as_mut_ptr() as *mut _,
            &mut addr
        ));
        // Slot 1 is the private connection (slot 0 is the global channel).
        let mut buf = [0u8; 64];
        buf[0] = 0xAA;
        script_queue(1, 1, 4, 0, 0);
        script_get_send(1, 0, true, 0, 0, 50, &buf);
        let p = IPXManagerClass::Oldest_Send(m);
        assert!(!p.is_null());
        assert_eq!(*(p as *const u8), 0xAA);
    }
    free_manager(m);
}

#[test]
fn service_routes_winsock_packets() {
    let _serial = serial();
    reset_state();
    set_ipx_installed(1);
    set_winsock_connected(1);
    let m = new_manager();
    unsafe {
        assert_eq!(IPXManagerClass::Init(m), 1);
        // Global-magic packet (0x1235 little-endian).
        let mut pkt = vec![0u8; 24];
        pkt[0] = 0x35;
        pkt[1] = 0x12;
        winsock_push_packet(&pkt);
        assert_eq!(IPXManagerClass::Service(m), 1);
        let log = take_log();
        assert!(
            log.contains("global_receive slot=0"),
            "routed to global: {}",
            log
        );
        assert_eq!(IPXManagerClass::Get_Bad_Connection(m), CONNECTION_NONE);
    }
    free_manager(m);
}

//! Parity pins for `REDALERT/TENMGR.CPP`, read off the shipped
//! source. The differential harness (`cpp/harness/tenmgr_diff.cpp`)
//! compares the same behaviours against the C++ original over the
//! scripted recorder.
//!
//! The shipped body sits under `#if(TEN)` with `TEN 0` in the
//! shipped `DEFINES.H`; the stub header defines `TEN 1`, per the
//! assignment, so the shipped body is what runs here.
//!
//! `Flush_All`'s shipped loop reads an uninitialized `i`
//! (`while (i++ < 1000)`) — undefined behavior: the C++ harness
//! binary's stack garbage skips the loop while the translation
//! zero-initializes `i` and enters it. The loop is therefore
//! pinned Rust-side only (below); the harness does not execute it.

use cnc_tenmgr::*;
use std::ffi::c_char;

fn hash_str(s: &str) -> i64 {
    let mut h: u64 = 5381;
    for &b in s.as_bytes() {
        h = h.wrapping_mul(33).wrapping_add(b as u64);
    }
    h as i64
}

fn hash_bytes(b: &[u8]) -> i64 {
    let mut h: u64 = 5381;
    for &x in b {
        h = h.wrapping_mul(33).wrapping_add(x as u64);
    }
    h as i64
}

fn cstr(ptr: *const c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    unsafe { std::ffi::CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

fn suite_body() {
    // debugMessage's file branch writes tendebug.log/tenalert.log
    // relative to the cwd; keep the tree clean.
    std::env::set_current_dir("/tmp").unwrap();
    unsafe {
        // ctor: queues created (1,50,sizeof(GlobalPacketType)=128,4) and
        // (1,50,TenSize,4); connection table zeroed.
        record_reset();
        ten_size_set(256);
        let mut m = TenConn::new();
        let s = snapshot_values(m.raw());
        assert_eq!(s[49], 2); // CommBufferCtorCalls
        assert_eq!(s[50], 1); // LastCtorQueueId (private, created second)
        assert_eq!((s[51], s[52], s[53], s[54]), (1, 50, 256, 4));
        assert_eq!(s[90], 0); // NumConnections
        assert_eq!(s[91], 0); // IsHost

        // Init registers all six routines and inits the arena.
        assert_eq!(m.init(), 1);
        let s = snapshot_values(m.raw());
        assert_eq!(s[27], 1); // InitArenaCalls
        assert_eq!(s[28], hash_str("redalt"));
        assert_eq!(s[70], 1); // VerifyNoErrCalls
        assert_eq!(s[71], 0); // LastVerifyNoErrRc
        assert_eq!((s[72], s[73], s[74], s[75], s[76], s[77]), (1, 1, 1, 1, 1, 1));

        // Service idles the arena once.
        assert_eq!(m.service(), 1);
        assert_eq!(snapshot_values(m.raw())[29], 1); // IdleCalls
        drop(m);
        // Drop ran the shipped dtor: exit arena + both queue deletes.
        let s = snapshot_values(std::ptr::null());
        assert_eq!(s[67], 1); // ExitArenaCalls
        assert_eq!(s[55], 2); // CommBufferDeleteCalls

        // Connection table lifecycle.
        record_reset();
        ten_size_set(256);
        let mut m = TenConn::new();
        assert_eq!(m.create_connection(10, c"Alice".as_ptr() as *mut _, 2), 1);
        assert_eq!(m.create_connection(20, c"Bob".as_ptr() as *mut _, 5), 1);
        assert_eq!(m.create_connection(30, c"Carol".as_ptr() as *mut _, 7), 1);
        assert_eq!(m.num_connections(), 3);
        assert_eq!(m.connection_id(0), 10);
        assert_eq!(m.connection_id(2), 30);
        assert_eq!(m.connection_id(3), -1); // CONNECTION_NONE
        assert_eq!(m.connection_id(-1), -1);
        assert_eq!(m.connection_index(20), 1);
        assert_eq!(m.connection_index(99), -1);
        assert_eq!(cstr(m.connection_name(20)), "Bob");
        assert!(m.connection_name(99).is_null());
        assert_eq!(m.connection_address(30), 7);
        assert_eq!(m.connection_address(99), 0);
        assert_eq!(m.delete_connection(20), 1);
        assert_eq!(m.num_connections(), 2);
        assert_eq!(m.connection_id(1), 30);
        assert_eq!(cstr(m.connection_name(30)), "Carol");
        assert_eq!(m.delete_connection(99), 0);
        assert_eq!(m.num_connections(), 2);
        drop(m);

        // Sends.
        record_reset();
        ten_size_set(256);
        let mut m = TenConn::new();
        m.create_connection(10, c"Alice".as_ptr() as *mut _, 2);
        let mut buf = [0x01u8, 2, 3, 4, 0, 0, 0, 0];
        assert_eq!(m.send_private_message(buf.as_mut_ptr() as *mut _, 8, 1, -1), 1);
        let s = snapshot_values(m.raw());
        assert_eq!(s[56], 1); // SendToOthersCalls
        assert_eq!(s[68], 1); // VerifyCalls
        assert_eq!(s[69], 1); // LastVerifyResult (flag clear)
        assert_eq!(m.send_private_message(buf.as_mut_ptr() as *mut _, 8, 0, -1), 1);
        assert_eq!(snapshot_values(m.raw())[57], 1); // UnreliableSendToOthersCalls
        assert_eq!(m.send_private_message(buf.as_mut_ptr() as *mut _, 8, 1, 10), 1);
        let s = snapshot_values(m.raw());
        assert_eq!(s[58], 1); // SendToPlayerCalls
        assert_eq!(s[59], 2); // LastSendPid (Alice's address)
        assert_eq!(m.send_private_message(buf.as_mut_ptr() as *mut _, 8, 0, 99), 1);
        let s = snapshot_values(m.raw());
        assert_eq!(s[60], 1); // UnreliableSendToPlayerCalls
        assert_eq!(s[61], 0); // unknown id -> address 0

        // Global send sets then clears the channel flag in the buffer.
        let mut g = [0x02u8; 8];
        assert_eq!(m.send_global_message(g.as_mut_ptr() as *mut _, 8, 1, -1), 1);
        assert_eq!(g[0], 0x02);
        assert_eq!(m.send_global_message(g.as_mut_ptr() as *mut _, 8, 0, 3), 1);
        let s = snapshot_values(m.raw());
        assert_eq!(s[61], 3); // LastUnreliablePid = 3
        assert_eq!(g[0], 0x02);
        drop(m);

        // Receives.
        record_reset();
        ten_size_set(256);
        let mut m = TenConn::new();
        m.create_connection(20, c"Bob".as_ptr() as *mut _, 5);
        queue_content_set(1, b"hello-private".as_ptr(), 13, 5);
        num_receive_set(0, 1);
        let mut buf = [0u8; 64];
        let mut len = -1i32;
        let mut conn = -99i32;
        assert_eq!(m.get_private_message(buf.as_mut_ptr() as *mut _, &mut len, &mut conn), 1);
        assert_eq!(len, 13);
        assert_eq!(conn, 20);
        assert_eq!(&buf[..13], b"hello-private");

        queue_content_set(1, b"hello-private".as_ptr(), 13, 9);
        assert_eq!(m.get_private_message(buf.as_mut_ptr() as *mut _, &mut len, &mut conn), 0);
        assert_eq!(conn, -1);
        num_receive_set(0, 0);
        let unq = snapshot_values(m.raw())[45];
        assert_eq!(m.get_private_message(buf.as_mut_ptr() as *mut _, &mut len, &mut conn), 0);
        assert_eq!(snapshot_values(m.raw())[45], unq); // no UnQueue on empty

        queue_content_set(0, b"global-pkt".as_ptr(), 10, 7);
        num_receive_set(1, 0);
        let mut addr = -1i32;
        assert_eq!(m.get_global_message(buf.as_mut_ptr() as *mut _, &mut len, &mut addr), 1);
        assert_eq!((len, addr), (10, 7));
        assert_eq!(&buf[..10], b"global-pkt");
        drop(m);

        // Counters + timing no-ops + Response_Time.
        record_reset();
        ten_size_set(256);
        let mut m = TenConn::new();
        assert_eq!(m.global_num_send(), 0);
        assert_eq!(m.private_num_send(-1), 0);
        num_receive_set(3, 2);
        assert_eq!(m.global_num_receive(), 3);
        assert_eq!(m.private_num_receive(-1), 2);
        net_response_set(300);
        assert_eq!(m.response_time(), 18); // (300*60)/1000
        net_response_set(250);
        assert_eq!(m.response_time(), 15);
        m.reset_response_time();
        m.set_timing(1, 2, 3);
        m.configure_debug(0, 0, 0, std::ptr::null_mut(), 0, 0);
        m.mono_debug_print(1, 1);
        let s = snapshot_values(m.raw());
        assert_eq!(s[29], 0); // IdleCalls untouched by the no-ops
        drop(m);

        // Flush_All (Rust-side pin; see module note on the shipped UB):
        // SetOption(1, 45) runs first, then the drain loop breaks after
        // Init clears both queues on the second idle.
        record_reset();
        ten_size_set(256);
        let mut m = TenConn::new();
        num_receive_set(3, 2);
        drain_set(1, 1);
        m.flush_all();
        let s = snapshot_values(m.raw());
        assert_eq!(s[62], 1); // SetOptionCalls
        assert_eq!((s[63], s[64]), (1, 45)); // kTenArOptReadQueueSize=1, value 45
        assert_eq!(s[29], 2); // IdleCalls
        assert_eq!((s[47], s[48]), (1, 1)); // InitQueueCalls per queue
        assert_eq!((s[30], s[31]), (0, 0));
        drop(m);

        // Callbacks: incoming routing, player entered, pregame hook.
        record_reset();
        ten_size_set(256);
        let mut m = TenConn::new();
        m.init();
        set_ten(m.raw());
        let mut pkt = [0x85u8, 1, 2, 3];
        do_incoming_packet(4, pkt.as_mut_ptr() as *mut _, 4);
        assert_eq!(pkt[0], 0x05); // global flag cleared in the buffer
        let s = snapshot_values(m.raw());
        assert_eq!(s[42], 0); // LastQueueId: global queue
        assert_eq!(s[43], 4);
        assert_eq!(s[44], 4);
        let mut pkt2 = [0x03u8, 1, 2, 3];
        do_incoming_packet(6, pkt2.as_mut_ptr() as *mut _, 4);
        assert_eq!(snapshot_values(m.raw())[42], 1); // private queue

        do_player_entered(42, 1, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), 0, std::ptr::null_mut());
        assert_eq!(snapshot_values(m.raw())[88], 42); // TenPlayerID
        do_player_entered(7, 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), 0, std::ptr::null_mut());
        assert_eq!(snapshot_values(m.raw())[88], 42);

        invoke_pregame(c"create".as_ptr() as *mut _);
        let s = snapshot_values(m.raw());
        assert_eq!(s[91], 1); // IsHost
        assert_eq!(s[65], 1); // ReturnGameOptionsCalls
        assert_eq!(s[66], 1); // ReturnPlayerOptionsCalls
        invoke_pregame(c"join".as_ptr() as *mut _);
        let s = snapshot_values(m.raw());
        assert_eq!(s[65], 2); // still host: game options returned again
        assert_eq!(s[66], 2);
        set_ten(std::ptr::null_mut());
        drop(m);

        // Pregame "join" as non-host: no game options.
        record_reset();
        ten_size_set(256);
        let mut m = TenConn::new();
        m.init();
        set_ten(m.raw());
        invoke_pregame(c"join".as_ptr() as *mut _);
        let s = snapshot_values(m.raw());
        assert_eq!(s[91], 0);
        assert_eq!(s[65], 0);
        assert_eq!(s[66], 1);
        set_ten(std::ptr::null_mut());
        drop(m);

        // debugMessage/doAlert: mono path + message box; file path.
        record_reset();
        ten_size_set(256);
        let mut m = TenConn::new();
        m.init();
        mono_set(1);
        game_active_set(1);
        invoke_debug(0, c"dbg-one".as_ptr() as *mut _);
        let s = snapshot_values(m.raw());
        assert_eq!(s[79], 1); // MonoPrintCalls
        assert_eq!(s[80], hash_str("dbg-one\n"));
        assert_eq!(s[81], 1); // MessageBoxCalls
        assert_eq!(s[82], hash_str("dbg-one"));
        invoke_alert(0, 0, c"alert-one".as_ptr() as *mut _);
        let s = snapshot_values(m.raw());
        assert_eq!(s[79], 2);
        assert_eq!(s[82], hash_str("alert-one"));
        mono_set(0);
        invoke_debug(0, c"dbg-two".as_ptr() as *mut _);
        let s = snapshot_values(m.raw());
        assert_eq!(s[79], 2); // unchanged (file path taken)
        assert_eq!(s[81], 3);
        assert_eq!(hash_bytes(b"tendebug"), hash_str("tendebug")); // sanity
        drop(m);
    }
}

#[test]
fn tenmgr_parity_suite() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(suite_body)
        .unwrap()
        .join()
        .unwrap();
}

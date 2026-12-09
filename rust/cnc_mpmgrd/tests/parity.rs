//! Parity tests for `REDALERT/MPMGRD.CPP` (`MPlayerManClass`).
//!
//! Every expectation is read off the shipped source:
//!
//!   * the constructor's `CONNECT_MAX` clear loop and `LPCGetMPAddr` read
//!     (`:60-76`);
//!   * private send/receive: the `_nConnections == 0` early return, the
//!     `CONNECTION_NONE` broadcast address, the `rtqUpCtr = buflen + 4`
//!     payload size and the scan for a matching connection id
//!     (`:80-141`);
//!   * global send/receive: address 0 means broadcast, the `address` output
//!     is optional (`:143-198`);
//!   * create/delete: append and tail shift (`:219-247`);
//!   * lookup: name/address/index, -1 and null on a miss (`:249-292`);
//!   * queue counters: send is 0, receive is the pending queue's count
//!     (`:294-312`);
//!   * `Response_Time` is `(160 * 60) / 1000 == 9` (`:319-323`);
//!   * `Init`/`Service` are `STATUS_OK`, `Find_Num_Connections` is
//!     `numPlayers - 1`, `Flush_All` drains both pending queues
//!     (`:200-203`, `:341-362`).
//!
//! The synthetic queue is global; the tests serialise on `LOCK`.

use std::ffi::{c_void, CStr, CString};
use std::sync::Mutex;

use cnc_mpmgrd::*;

static LOCK: Mutex<()> = Mutex::new(());

const FREE: i32 = 0;
const DOSWORK: i32 = 1;
const WINSEND: i32 = 3;
const DOSPENDING: i32 = 4;
const GWINSEND: i32 = 16;
const GDOSPENDING: i32 = 17;

fn locked<T>(f: impl FnOnce() -> T) -> T {
    let guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let out = f();
    drop(guard);
    out
}

fn cstr(text: &str) -> CString {
    CString::new(text).unwrap()
}

fn peek(queue: i32) -> (u32, Vec<u8>) {
    let mut address = 0u32;
    let mut len = 0i32;
    let mut data = [0u8; 64];
    let ok = unsafe {
        peek_packet(
            queue,
            &mut address,
            data.as_mut_ptr().cast::<c_void>(),
            &mut len,
        )
    };
    assert_eq!(ok, 1, "no packet in queue {}", queue);
    (address, data[..len as usize].to_vec())
}

#[test]
fn constructor_reads_the_lpc_address_and_clears_the_tables() {
    locked(|| unsafe {
        reset(8);
        set_addr(0x1234);
        let man = MPlayerMan::new();
        assert_eq!(man.my_addr(), 0x1234);
        assert_eq!(man.num_connections(), 0);
        assert_eq!(queue_count(FREE), 8);
        assert_eq!(post_count(), 0);
        assert_eq!(yield_count(), 0);
    });
}

#[test]
fn create_and_query_the_connection_tables() {
    locked(|| unsafe {
        reset(8);
        let mut man = MPlayerMan::new();
        assert_eq!(man.create_connection(10, &cstr("alpha"), 100), 1);
        assert_eq!(man.create_connection(20, &cstr("beta"), 200), 1);
        assert_eq!(man.create_connection(30, &cstr("gamma"), 300), 1);
        assert_eq!(man.num_connections(), 3);
        assert_eq!(man.connection_id(0), 10);
        assert_eq!(man.connection_id(2), 30);
        assert_eq!(man.connection_index(20), 1);
        assert_eq!(man.connection_index(99), -1);
        assert_eq!(CStr::from_ptr(man.connection_name(20)).to_str().unwrap(), "beta");
        assert!(man.connection_name(99).is_null());
        assert_eq!(man.connection_address(30), 300);
        assert_eq!(man.connection_address(99), 0);
    });
}

#[test]
fn delete_shifts_the_tail_down() {
    locked(|| unsafe {
        reset(8);
        let mut man = MPlayerMan::new();
        for (id, name, address) in [(10, "a", 100), (20, "b", 200), (30, "c", 300)] {
            man.create_connection(id, &cstr(name), address);
        }
        assert_eq!(man.delete_connection(20), 1);
        assert_eq!(man.num_connections(), 2);
        assert_eq!(man.connection_id(1), 30);
        assert_eq!(man.connection_address(30), 300);
        assert_eq!(CStr::from_ptr(man.connection_name(30)).to_str().unwrap(), "c");
        assert_eq!(man.delete_connection(99), 0);
        assert_eq!(man.delete_connection(10), 1);
        assert_eq!(man.num_connections(), 1);
        assert_eq!(man.connection_id(0), 30);
    });
}

#[test]
fn send_private_selects_the_connection_address() {
    locked(|| unsafe {
        reset(8);
        let mut man = MPlayerMan::new();
        man.create_connection(10, &cstr("a"), 100);
        man.create_connection(20, &cstr("b"), 200);
        let payload = [1u8, 2, 3, 4, 5];
        let rc = man.send_private(
            payload.as_ptr() as *mut c_void,
            payload.len() as i32,
            1,
            20,
        );
        assert_eq!(rc, 1);
        assert_eq!(queue_count(FREE), 7);
        assert_eq!(queue_count(DOSWORK), 0);
        assert_eq!(queue_count(WINSEND), 1);
        assert_eq!(post_count(), 1);
        assert_eq!(yield_count(), 1);
        let (address, data) = peek(WINSEND);
        assert_eq!(address, 200);
        assert_eq!(data, payload);

        reset(8);
        let rc = man.send_private(
            payload.as_ptr() as *mut c_void,
            payload.len() as i32,
            1,
            -1,
        );
        assert_eq!(rc, 1);
        let (address, _) = peek(WINSEND);
        assert_eq!(address, 0);
    });
}

#[test]
fn send_private_with_no_connections_does_not_touch_the_queues() {
    locked(|| unsafe {
        reset(8);
        let mut man = MPlayerMan::new();
        let payload = [9u8];
        let rc = man.send_private(payload.as_ptr() as *mut c_void, 1, 1, -1);
        assert_eq!(rc, 1);
        assert_eq!(queue_count(FREE), 8);
        assert_eq!(queue_count(WINSEND), 0);
        assert_eq!(post_count(), 0);
        assert_eq!(yield_count(), 0);
    });
}

#[test]
fn get_private_maps_the_address_back_to_a_connection_id() {
    locked(|| unsafe {
        reset(8);
        let mut man = MPlayerMan::new();
        man.create_connection(10, &cstr("a"), 100);
        man.create_connection(20, &cstr("b"), 200);
        let payload = [7u8, 8, 9];
        push_packet(
            DOSPENDING,
            200,
            payload.as_ptr().cast::<c_void>(),
            payload.len() as i32,
        );
        let mut buf = [0u8; 64];
        let mut len = 0i32;
        let mut id = 0i32;
        let rc = man.get_private(buf.as_mut_ptr().cast::<c_void>(), &mut len, &mut id);
        assert_eq!(rc, 1);
        assert_eq!(len, 3);
        assert_eq!(id, 20);
        assert_eq!(&buf[..3], &payload);
        assert_eq!(queue_count(DOSPENDING), 0);
        assert_eq!(queue_count(DOSWORK), 0);
        assert_eq!(queue_count(FREE), 8);

        push_packet(DOSPENDING, 999, payload.as_ptr().cast::<c_void>(), 1);
        let rc = man.get_private(buf.as_mut_ptr().cast::<c_void>(), &mut len, &mut id);
        assert_eq!(rc, 1);
        assert_eq!(len, 1);
        assert_eq!(id, -1);
    });
}

#[test]
fn get_private_on_an_empty_queue_reports_zero() {
    locked(|| unsafe {
        reset(8);
        let mut man = MPlayerMan::new();
        let mut buf = [0u8; 8];
        let mut len = 123i32;
        let mut id = 55i32;
        let rc = man.get_private(buf.as_mut_ptr().cast::<c_void>(), &mut len, &mut id);
        assert_eq!(rc, 0);
        assert_eq!(len, 0);
    });
}

#[test]
fn send_global_zero_is_broadcast_and_nonzero_is_the_address() {
    locked(|| unsafe {
        reset(8);
        let mut man = MPlayerMan::new();
        let payload = [3u8, 1, 4];
        assert_eq!(
            man.send_global(payload.as_ptr() as *mut c_void, 3, 0, 0),
            1
        );
        let (address, data) = peek(GWINSEND);
        assert_eq!(address, 0);
        assert_eq!(data, payload);

        reset(8);
        assert_eq!(
            man.send_global(payload.as_ptr() as *mut c_void, 3, 0, 777),
            1
        );
        let (address, _) = peek(GWINSEND);
        assert_eq!(address, 777);
        assert_eq!(post_count(), 1);
        assert_eq!(yield_count(), 1);
    });
}

#[test]
fn get_global_reports_the_optional_address() {
    locked(|| unsafe {
        reset(8);
        let mut man = MPlayerMan::new();
        let payload = [5u8, 6];
        let mut buf = [0u8; 16];
        let mut len = 0i32;

        push_packet(
            GDOSPENDING,
            0,
            payload.as_ptr().cast::<c_void>(),
            payload.len() as i32,
        );
        let mut address = -1i32;
        assert_eq!(
            man.get_global(buf.as_mut_ptr().cast::<c_void>(), &mut len, &mut address),
            1
        );
        assert_eq!(address, 0);
        assert_eq!(len, 2);
        assert_eq!(&buf[..2], &payload);

        push_packet(
            GDOSPENDING,
            555,
            payload.as_ptr().cast::<c_void>(),
            payload.len() as i32,
        );
        assert_eq!(
            man.get_global(
                buf.as_mut_ptr().cast::<c_void>(),
                &mut len,
                std::ptr::null_mut(),
            ),
            1
        );
        assert_eq!(len, 2);

        assert_eq!(
            man.get_global(
                buf.as_mut_ptr().cast::<c_void>(),
                &mut len,
                std::ptr::null_mut(),
            ),
            0
        );
        assert_eq!(len, 0);
    });
}

#[test]
fn queue_counters_report_the_pending_queues() {
    locked(|| unsafe {
        reset(8);
        let mut man = MPlayerMan::new();
        assert_eq!(man.global_num_send(), 0);
        assert_eq!(man.private_num_send(-1), 0);
        assert_eq!(man.global_num_receive(), 0);
        assert_eq!(man.private_num_receive(-1), 0);
        let byte = [1u8];
        push_packet(DOSPENDING, 1, byte.as_ptr().cast::<c_void>(), 1);
        push_packet(GDOSPENDING, 1, byte.as_ptr().cast::<c_void>(), 1);
        push_packet(GDOSPENDING, 1, byte.as_ptr().cast::<c_void>(), 1);
        assert_eq!(man.private_num_receive(-1), 1);
        assert_eq!(man.global_num_receive(), 2);
    });
}

#[test]
fn flush_all_drains_both_pending_queues() {
    locked(|| unsafe {
        reset(8);
        let mut man = MPlayerMan::new();
        let byte = [1u8];
        push_packet(DOSPENDING, 1, byte.as_ptr().cast::<c_void>(), 1);
        push_packet(GDOSPENDING, 1, byte.as_ptr().cast::<c_void>(), 1);
        man.flush_all();
        assert_eq!(queue_count(DOSPENDING), 0);
        assert_eq!(queue_count(GDOSPENDING), 0);
        assert_eq!(queue_count(FREE), 8);
    });
}

#[test]
fn fixed_results_and_player_count() {
    locked(|| unsafe {
        reset(8);
        set_players(5);
        let mut man = MPlayerMan::new();
        assert_eq!(man.service(), 1);
        assert_eq!(man.init(), 1);
        assert_eq!(man.response_time(), 9);
        assert_eq!(man.find_num_connections(), 4);
        set_players(1);
        assert_eq!(man.find_num_connections(), 0);
        man.reset_response_time();
        man.set_timing(1, 2, 3);
        assert_eq!(man.response_time(), 9);
    });
}

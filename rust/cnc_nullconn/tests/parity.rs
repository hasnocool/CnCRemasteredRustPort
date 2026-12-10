//! `REDALERT/NULLCONN.CPP` against the shipped behaviour.
//!
//! Every expectation here was **read off the shipped function, not guessed**.
//! The two details a first reading gets wrong are pinned below:
//!
//! * `Send` returns `0` before `#if (0)//PG`, so every call answers `0`; the
//!   serial write and its `true`/`1` answers are dead.
//! * `Actual_Max_Packet` is not `maxlen + 8`: it adds the 6-byte
//!   `SerialHeaderType`, the 4-byte serial CRC and one `char` on top of the
//!   base's `maxlen + sizeof(CommHeaderType)`, so it is `maxlen + 19`, and
//!   `Packet_Overhead_Size` is `(6 + 4) + 8 = 18`.

use cnc_nullconn::*;

#[test]
fn the_shipped_crc_values_hold() {
    // Read off `NullModemConnClass::Compute_CRC` (`NULLCONN.CPP:191-219`):
    // rotate the high bit in, shift, add the byte, 32-bit wrap.
    assert_eq!(NullConnection::compute_crc(b""), 0);
    assert_eq!(NullConnection::compute_crc(b"\x00"), 0);
    assert_eq!(NullConnection::compute_crc(b"\xff"), 255);
    assert_eq!(NullConnection::compute_crc(b"123456789"), 25541);
    assert_eq!(NullConnection::compute_crc(b"ABCD"), 986);
    assert_eq!(NullConnection::compute_crc(b"\x00\x01\x02\x03"), 11);
    assert_eq!(NullConnection::compute_crc(b"nullmodem"), 56847);
    assert_eq!(
        NullConnection::compute_crc(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
        65519
    );
    assert_eq!(NullConnection::compute_crc(b"\xff\xff\xff\xff"), 3825);
    assert_eq!(
        NullConnection::compute_crc(&[0x80, 0x00, 0x00, 0x00, 0x01]),
        2049
    );
}

#[test]
fn the_shipped_overhead_sizes_hold() {
    // `PACKET_SERIAL_OVERHEAD_SIZE` is `sizeof(SerialHeaderType)` (6) +
    // `sizeof(SerialCRCType)` (4); the member adds `sizeof(CommHeaderType)` (8).
    assert_eq!(NullConnection::packet_overhead_size(), 18);

    let cases = [(0, 19u32), (1, 20), (100, 119), (1000, 1019)];
    for &(maxlen, expected) in &cases {
        let conn = NullConnection::new(8, 8, maxlen, 0xDABD);
        assert_eq!(conn.actual_max_packet(), expected, "maxlen {maxlen}");
    }
}

#[test]
fn the_shipped_constructor_chain_holds() {
    // `NULLCONN.CPP:56-58` chains the base constructor with 60, -1, 1200.
    let conn = NullConnection::new(8, 8, 100, 0xDABD);
    assert_eq!(conn.max_packet_len(), 108); // 100 + sizeof(CommHeaderType) 8
    assert_eq!(conn.magic_num(), 0xDABD);
    assert_eq!(conn.retry_delta(), 60);
    assert_eq!(conn.max_retries(), 0xFFFF_FFFF); // the shipped -1
    assert_eq!(conn.time_out(), 1200);
    assert!(conn.packet_buf_is_allocated());
    assert!(conn.send_buf_is_allocated());
}

#[test]
fn the_shipped_send_always_answers_zero() {
    let mut case = NullConnection::new(8, 8, 32, 0xDABD);
    let mut buf = [0u8; 4];
    let mut extra = [0u8; 4];
    for &buflen in &[0, 1, 4, 32, 4096] {
        assert_eq!(
            case.send(
                buf.as_mut_ptr() as *mut std::ffi::c_char,
                buflen,
                extra.as_mut_ptr() as *mut std::ffi::c_void,
                buflen,
            ),
            0
        );
    }
    // The dead `#if (0)//PG` path is never reached, so null pointers are safe.
    assert_eq!(
        case.send(std::ptr::null_mut(), 0, std::ptr::null_mut(), 0),
        0
    );
}

#[test]
fn the_shipped_init_stores_the_port_handle() {
    let mut conn = NullConnection::new(8, 8, 32, 0xDABD);
    assert!(conn.port_handle().is_null()); // `PortHandle = NULL` in the ctor
    let mut port = 0x1234u64;
    let expected = &mut port as *mut u64 as *mut std::ffi::c_void;
    conn.init(expected);
    assert_eq!(conn.port_handle(), expected);
    // `Init` runs `ConnectionClass::Init()` first and stores the handle after;
    // the unit's own `Send` remains the constant answer.
    assert_eq!(
        conn.send(std::ptr::null_mut(), 0, std::ptr::null_mut(), 0),
        0
    );
}

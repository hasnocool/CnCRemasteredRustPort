use cnc_dipthong_w32_td::*;
use std::ffi::{c_char, CStr};

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::LazyLock<std::sync::Mutex<()>> =
        std::sync::LazyLock::new(|| std::sync::Mutex::new(()));
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn bytes_to_cstr(buf: &[u8]) -> String {
    let end = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..end]).into_owned()
}
fn raw_bytes(buf: &[u8]) -> Vec<u8> {
    let end = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
    buf[..end].to_vec()
}

#[test]
fn dip_the_and_hello_match_shipped_tables() {
    let _g = lock();
    let mut dest = [0u8; 32];
    let n = dip_text(c"the".as_ptr(), dest.as_mut_ptr() as *mut c_char);
    assert_eq!(n, 2);
    assert_eq!(raw_bytes(&dest), vec![0x90, b'e']);

    let mut dest2 = [0u8; 32];
    let n2 = dip_text(c"hello".as_ptr(), dest2.as_mut_ptr() as *mut c_char);
    assert_eq!(n2, 3);
    assert_eq!(raw_bytes(&dest2), vec![0xD0, 0xC9, b'o']);
}

#[test]
fn undip_roundtrips_dipped_text() {
    let _g = lock();
    let mut dipped = [0u8; 32];
    dip_text(c"hello".as_ptr(), dipped.as_mut_ptr() as *mut c_char);
    let mut out = [0u8; 32];
    let n = undip_text(
        dipped.as_ptr() as *const c_char,
        out.as_mut_ptr() as *mut c_char,
    );
    assert_eq!(n, 5);
    assert_eq!(bytes_to_cstr(&out), "hello");

    let mut out2 = [0u8; 32];
    assert_eq!(
        undip_text(c"abc".as_ptr(), out2.as_mut_ptr() as *mut c_char),
        3
    );
    assert_eq!(bytes_to_cstr(&out2), "abc");

    // 0xFF: common 15 ('m'), dipthong[15][7] ('m') -> "mm".
    let src = [0xFFu8, 0];
    let mut out3 = [0u8; 8];
    assert_eq!(
        undip_text(
            src.as_ptr() as *const c_char,
            out3.as_mut_ptr() as *mut c_char
        ),
        2
    );
    assert_eq!(bytes_to_cstr(&out3), "mm");
}

#[test]
fn dip_high_bytes_emit_extend_prefix() {
    let _g = lock();
    // Byte 200 > 127: emits (char)KA_EXTEND = 0x1B, then 200-127 = 73.
    let src = [200u8, 0, 0];
    let mut dest = [0u8; 8];
    let n = dip_text(
        src.as_ptr() as *const c_char,
        dest.as_mut_ptr() as *mut c_char,
    );
    assert_eq!(n, 2);
    assert_eq!(raw_bytes(&dest), vec![0x1B, 73]);
}

#[test]
fn dip_empty_string_returns_zero() {
    let _g = lock();
    let src = [0u8, 0];
    let mut dest = [0xEEu8; 4];
    assert_eq!(
        dip_text(
            src.as_ptr() as *const c_char,
            dest.as_mut_ptr() as *mut c_char
        ),
        0
    );
    assert_eq!(dest[0], 0);
}

#[test]
fn fixup_text_dead_extend_branch_and_null_guards() {
    let _g = lock();
    // KA_EXTEND is 0x101B; a signed char promotes to at most 127, so the
    // extend branch is dead shipped code: 0x1B passes through unchanged.
    let src = [0x1Bu8, 65, 0];
    let mut dest = [0u8; 8];
    fixup_text(
        src.as_ptr() as *const c_char,
        dest.as_mut_ptr() as *mut c_char,
    );
    assert_eq!(raw_bytes(&dest), vec![0x1B, 65]);

    let mut dest2 = [0u8; 8];
    fixup_text(c"hello".as_ptr(), dest2.as_mut_ptr() as *mut c_char);
    assert_eq!(bytes_to_cstr(&dest2), "hello");

    // NULL guards: dest untouched (sentinel stays, no NUL written).
    let mut dest3 = [0xEEu8; 4];
    fixup_text(std::ptr::null(), dest3.as_mut_ptr() as *mut c_char);
    assert_eq!(dest3[0], 0xEE);
    fixup_text(c"hi".as_ptr(), std::ptr::null_mut());
}

fn string_block() -> Vec<u8> {
    // Header: three u16 offsets; strings follow at 6, 10, 13.
    let mut b = vec![0u8; 16];
    b[0..2].copy_from_slice(&6u16.to_le_bytes());
    b[2..4].copy_from_slice(&10u16.to_le_bytes());
    b[4..6].copy_from_slice(&13u16.to_le_bytes());
    b[6..10].copy_from_slice(b"abc\0");
    b[10..13].copy_from_slice(b"de\0");
    b[13..15].copy_from_slice(b"f\0");
    b
}

#[test]
fn extract_string_from_block_and_internet_table() {
    let _g = lock();
    let block = string_block();
    let p = block.as_ptr() as *const std::ffi::c_void;
    let get = |i: i32| unsafe {
        CStr::from_ptr(extract_string(p, i))
            .to_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(get(0), "abc");
    assert_eq!(get(1), "de");
    assert_eq!(get(2), "f");
    assert!(extract_string(p, -1).is_null());
    assert!(extract_string(std::ptr::null(), 0).is_null());
    assert!(extract_string(std::ptr::null(), 4567).is_null());

    let geti = |i: i32| unsafe {
        CStr::from_ptr(extract_string(p, i))
            .to_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(geti(4567), "Internet H2H");
    assert_eq!(geti(4567 + 3), "Guest");
    assert_eq!(geti(4567 + 21), "Resolving address of host...");
}

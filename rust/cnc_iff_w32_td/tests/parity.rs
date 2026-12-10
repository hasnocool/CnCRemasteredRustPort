use cnc_iff_w32_td::*;
use std::ffi::{c_char, c_void, CString};
use std::path::PathBuf;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
fn tmp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("cnc_iff_w32_td_{}_{}", std::process::id(), name))
}
fn cstr(p: &PathBuf) -> CString {
    CString::new(p.to_str().unwrap()).unwrap()
}
fn be32(v: u32) -> [u8; 4] {
    v.to_be_bytes()
}

fn sample_iff() -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(b"FORM");
    b.extend_from_slice(&be32(30));
    b.extend_from_slice(b"ILBM");
    b.extend_from_slice(b"BODY");
    b.extend_from_slice(&be32(5));
    b.extend_from_slice(b"HELLO\0");
    b.extend_from_slice(b"DATA");
    b.extend_from_slice(&be32(3));
    b.extend_from_slice(b"abc\0");
    assert_eq!(b.len(), 38);
    b
}
const BODY: [u8; 4] = [b'B', b'O', b'D', b'Y'];
const DATA: [u8; 4] = [b'D', b'A', b'T', b'A'];
const ILBM: [u8; 4] = [b'I', b'L', b'B', b'M'];

#[test]
fn open_validates_form_and_chunk_search_reads() {
    let _g = lock();
    recorder_reset();
    let path = tmp("sample.iff");
    std::fs::write(&path, sample_iff()).unwrap();
    let fh = open_iff_file(cstr(&path).as_ptr());
    assert!(fh >= 0);
    // BODY size via search (first iteration consumes the ILBM type).
    assert_eq!(
        get_iff_chunk_size(fh, make_id(BODY[0], BODY[1], BODY[2], BODY[3])),
        5
    );
    // Position is back at the BODY chunk start; read it fully.
    let mut buf = [0u8; 64];
    assert_eq!(
        read_iff_chunk(
            fh,
            make_id(BODY[0], BODY[1], BODY[2], BODY[3]),
            buf.as_mut_ptr() as *mut c_void,
            64
        ),
        5
    );
    assert_eq!(&buf[..5], b"HELLO");
    // DATA chunk (search from after BODY, first-iteration seek still applies).
    assert_eq!(
        read_iff_chunk(
            fh,
            make_id(DATA[0], DATA[1], DATA[2], DATA[3]),
            buf.as_mut_ptr() as *mut c_void,
            64
        ),
        3
    );
    assert_eq!(&buf[..3], b"abc");
    // Not found.
    assert_eq!(get_iff_chunk_size(fh, make_id(b'X', b'X', b'X', b'X')), 0);
    assert_eq!(
        read_iff_chunk(
            fh,
            make_id(b'X', b'X', b'X', b'X'),
            buf.as_mut_ptr() as *mut c_void,
            64
        ),
        0
    );
    close_iff_file(fh);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn ilbm_type_matches_on_first_iteration_quirk() {
    let _g = lock();
    recorder_reset();
    let path = tmp("sample2.iff");
    std::fs::write(&path, sample_iff()).unwrap();
    let fh = open_iff_file(cstr(&path).as_ptr());
    assert!(fh >= 0);
    // First iteration reads form="ILBM" and chunksize from the "BODY" id
    // bytes reversed: LE long of BODY is 0x59444F42, reversed 0x424F4459.
    assert_eq!(
        get_iff_chunk_size(fh, make_id(ILBM[0], ILBM[1], ILBM[2], ILBM[3])),
        0x424F4459
    );
    // Position rewound to byte 8; BODY search still works from there.
    assert_eq!(
        get_iff_chunk_size(fh, make_id(BODY[0], BODY[1], BODY[2], BODY[3])),
        5
    );
    close_iff_file(fh);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn read_chunk_truncates_to_maxsize_and_skips_rest() {
    let _g = lock();
    recorder_reset();
    let path = tmp("sample3.iff");
    std::fs::write(&path, sample_iff()).unwrap();
    let fh = open_iff_file(cstr(&path).as_ptr());
    let mut buf = [0u8; 8];
    assert_eq!(
        read_iff_chunk(
            fh,
            make_id(DATA[0], DATA[1], DATA[2], DATA[3]),
            buf.as_mut_ptr() as *mut c_void,
            2
        ),
        2
    );
    assert_eq!(&buf[..2], b"ab");
    close_iff_file(fh);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn open_rejects_non_form_and_missing() {
    let _g = lock();
    recorder_reset();
    let path = tmp("bad.iff");
    std::fs::write(&path, b"NOPE12345678").unwrap();
    assert_eq!(open_iff_file(cstr(&path).as_ptr()), -1);
    let missing = tmp("missing.iff");
    let _ = std::fs::remove_file(&missing);
    assert_eq!(open_iff_file(cstr(&missing).as_ptr()), -1);
    // Close on the error handle is a no-op.
    close_iff_file(-1);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn write_iff_chunk_appends_and_updates_sizes() {
    let _g = lock();
    recorder_reset();
    let path = tmp("written.iff");
    let mut hdr = Vec::new();
    hdr.extend_from_slice(b"FORM");
    hdr.extend_from_slice(&be32(4));
    hdr.extend_from_slice(b"ILBM");
    std::fs::write(&path, &hdr).unwrap();
    let fh = open_file(cstr(&path).as_ptr(), WRITE);
    assert!(fh >= 0);
    assert_eq!(seek_file(fh, 0, SEEK_END), 12);
    let mut data = *b"abc";
    write_iff_chunk(
        fh,
        make_id(BODY[0], BODY[1], BODY[2], BODY[3]),
        data.as_mut_ptr() as *mut c_void,
        3,
    );
    let mut data2 = *b"xy";
    write_iff_chunk(
        fh,
        make_id(DATA[0], DATA[1], DATA[2], DATA[3]),
        data2.as_mut_ptr() as *mut c_void,
        2,
    );
    // Zero-length write is a no-op.
    write_iff_chunk(
        fh,
        make_id(b'Z', b'Z', b'Z', b'Z'),
        data.as_mut_ptr() as *mut c_void,
        0,
    );
    close_file(fh);

    let bytes = std::fs::read(&path).unwrap();
    let mut want = Vec::new();
    want.extend_from_slice(b"FORM");
    want.extend_from_slice(&be32(26));
    want.extend_from_slice(b"ILBM");
    want.extend_from_slice(b"BODY");
    want.extend_from_slice(&be32(3));
    want.extend_from_slice(b"abc\0");
    want.extend_from_slice(b"DATA");
    want.extend_from_slice(&be32(2));
    want.extend_from_slice(b"xy");
    assert_eq!(bytes, want);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn write_iff_chunk_overwrite_does_not_update_form_size() {
    let _g = lock();
    recorder_reset();
    let path = tmp("written2.iff");
    let mut hdr = Vec::new();
    hdr.extend_from_slice(b"FORM");
    hdr.extend_from_slice(&be32(26));
    hdr.extend_from_slice(b"ILBM");
    hdr.extend_from_slice(b"BODY");
    hdr.extend_from_slice(&be32(3));
    hdr.extend_from_slice(b"abc\0");
    hdr.extend_from_slice(b"DATA");
    hdr.extend_from_slice(&be32(2));
    hdr.extend_from_slice(b"xy");
    std::fs::write(&path, &hdr).unwrap();
    let fh = open_file(cstr(&path).as_ptr(), WRITE);
    assert!(fh >= 0);
    assert_eq!(seek_file(fh, 12, SEEK_SET), 12);
    let mut data = *b"zz";
    write_iff_chunk(
        fh,
        make_id(BODY[0], BODY[1], BODY[2], BODY[3]),
        data.as_mut_ptr() as *mut c_void,
        2,
    );
    close_file(fh);
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(bytes.len(), 34);
    assert_eq!(&bytes[4..8], &be32(26)); // FORM size untouched (overwrite)
    assert_eq!(&bytes[12..16], b"BODY");
    assert_eq!(&bytes[16..20], &be32(2));
    assert_eq!(&bytes[20..22], b"zz");
    assert_eq!(bytes[22], b'c'); // leftover from the longer old chunk
    let _ = std::fs::remove_file(&path);
}

#[test]
fn make_id_shipped_byte_order() {
    assert_eq!(make_id(b'F', b'O', b'R', b'M'), 0x4D524F46);
    assert_eq!(make_id(BODY[0], BODY[1], BODY[2], BODY[3]), 0x59444F42);
}

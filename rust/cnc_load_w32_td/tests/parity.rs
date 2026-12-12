use cnc_load_w32_td::*;
use std::ffi::CString;
use std::path::{Path, PathBuf};

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
fn tmp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("cnc_load_w32_td_{}_{}", std::process::id(), name))
}
fn cstr(p: &Path) -> CString {
    CString::new(p.to_str().unwrap()).unwrap()
}

#[test]
fn load_data_reads_file_and_missing_file_returns_zero() {
    let _g = lock();
    recorder_reset();
    let path = tmp("a.bin");
    std::fs::write(&path, b"hello world").unwrap();
    let mut buf = [0u8; 64];
    let n = load_data(
        cstr(&path).as_ptr(),
        buf.as_mut_ptr() as *mut std::ffi::c_void,
        64,
    );
    assert_eq!(n, 11);
    assert_eq!(&buf[..11], b"hello world");
    // Short buffer reads only that many bytes.
    let mut small = [0u8; 5];
    assert_eq!(
        load_data(
            cstr(&path).as_ptr(),
            small.as_mut_ptr() as *mut std::ffi::c_void,
            5
        ),
        5
    );
    assert_eq!(&small, b"hello");
    // Missing file: Open_File fails, Read_File on bad handle returns 0.
    let missing = tmp("missing.bin");
    let _ = std::fs::remove_file(&missing);
    assert_eq!(
        load_data(
            cstr(&missing).as_ptr(),
            buf.as_mut_ptr() as *mut std::ffi::c_void,
            64
        ),
        0
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn write_data_roundtrips_through_disk() {
    let _g = lock();
    recorder_reset();
    let path = tmp("b.bin");
    let data: Vec<u8> = (0..32u8).collect();
    let n = write_data(
        cstr(&path).as_ptr(),
        data.as_ptr() as *mut std::ffi::c_void,
        32,
    );
    assert_eq!(n, 32);
    assert_eq!(std::fs::read(&path).unwrap(), data);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn load_alloc_data_returns_file_contents() {
    let _g = lock();
    recorder_reset();
    let path = tmp("c.bin");
    std::fs::write(&path, b"alloc-me-please").unwrap();
    let p = load_alloc_data(cstr(&path).as_ptr(), MEM_NORMAL);
    assert!(!p.is_null());
    let bytes = unsafe { std::slice::from_raw_parts(p as *const u8, 15) };
    assert_eq!(bytes, b"alloc-me-please");
    free_block(p);
    let _ = std::fs::remove_file(&path);
}

// Pinned CompHeaderType (cnc_long=i32): Method@0, Size(i32)@4, Skip(i16)@8, data@12.
fn make_uncomp_fixture(
    method: u8,
    size: i32,
    skip: i16,
    skip_bytes: &[u8],
    payload: &[u8],
) -> Vec<u8> {
    let mut buf = vec![0u8; 12 + skip_bytes.len() + payload.len()];
    buf[0] = method;
    buf[4..8].copy_from_slice(&size.to_le_bytes());
    buf[8..10].copy_from_slice(&skip.to_le_bytes());
    buf[12..12 + skip_bytes.len()].copy_from_slice(skip_bytes);
    buf[12 + skip_bytes.len()..].copy_from_slice(payload);
    buf
}

#[test]
fn uncompress_nocompress_copies_after_header_and_skip() {
    let _g = lock();
    recorder_reset();
    let src = make_uncomp_fixture(0, 5, 3, b"XYZ", b"HELLO");
    let mut dst = [0xEEu8; 16];
    let n = uncompress_data(
        src.as_ptr() as *const std::ffi::c_void,
        dst.as_mut_ptr() as *mut std::ffi::c_void,
    );
    assert_eq!(n, 5);
    assert_eq!(&dst[..5], b"HELLO");
    assert_eq!(recorder_memcopy_calls(), 1);
    assert_eq!(recorder_lcw_calls(), 0);
}

#[test]
fn uncompress_unknown_method_defaults_to_copy() {
    let _g = lock();
    recorder_reset();
    let src = make_uncomp_fixture(99, 3, 0, b"", b"abc");
    let mut dst = [0u8; 8];
    assert_eq!(
        uncompress_data(
            src.as_ptr() as *const std::ffi::c_void,
            dst.as_mut_ptr() as *mut std::ffi::c_void
        ),
        3
    );
    assert_eq!(&dst[..3], b"abc");
    assert_eq!(recorder_memcopy_calls(), 1);
}

#[test]
fn uncompress_horizontal_does_nothing_without_lib_externs() {
    let _g = lock();
    recorder_reset();
    let src = make_uncomp_fixture(3, 4, 0, b"", b"wxyz");
    let mut dst = [0xEEu8; 8];
    assert_eq!(
        uncompress_data(
            src.as_ptr() as *const std::ffi::c_void,
            dst.as_mut_ptr() as *mut std::ffi::c_void
        ),
        4
    );
    assert!(dst.iter().all(|b| *b == 0xEE));
    assert_eq!(recorder_memcopy_calls(), 0);
    assert_eq!(recorder_lcw_calls(), 0);
}

#[test]
fn uncompress_lcw_uses_recorder_copy() {
    let _g = lock();
    recorder_reset();
    let src = make_uncomp_fixture(4, 4, 2, b"SK", b"lcwz");
    let mut dst = [0u8; 8];
    assert_eq!(
        uncompress_data(
            src.as_ptr() as *const std::ffi::c_void,
            dst.as_mut_ptr() as *mut std::ffi::c_void
        ),
        4
    );
    assert_eq!(&dst[..4], b"lcwz");
    assert_eq!(recorder_lcw_calls(), 1);
    assert_eq!(recorder_memcopy_calls(), 0);
}

#[test]
fn uncompress_null_returns_zero() {
    let _g = lock();
    recorder_reset();
    let mut dst = [0u8; 4];
    assert_eq!(
        uncompress_data(std::ptr::null(), dst.as_mut_ptr() as *mut std::ffi::c_void),
        0
    );
    let src = make_uncomp_fixture(0, 1, 0, b"", b"q");
    assert_eq!(
        uncompress_data(
            src.as_ptr() as *const std::ffi::c_void,
            std::ptr::null_mut()
        ),
        0
    );
}

// Load_Uncompress file fixture under pinned CompHeaderType (both sides
// compile the same stub header): [u16 total][8 hdr bytes: Size i32 low at
// 4..6, skip length at 6..8 (zeroed by Load_Uncompress)][skip bytes]
// [region: Skip i16, pad2, data]. Total counts everything after size field.
fn make_load_uncompress_file() -> Vec<u8> {
    let mut file = Vec::new();
    file.extend_from_slice(&23u16.to_le_bytes());
    let mut hdr = [0u8; 8];
    hdr[0] = 0; // NOCOMPRESS
    hdr[4] = 5; // Size i32 at dest header +4 (bytes 6..8 zeroed by loader)
    hdr[6..8].copy_from_slice(&3u16.to_le_bytes()); // skip length at short[3]
    file.extend_from_slice(&hdr);
    file.extend_from_slice(b"XYZ");
    file.extend_from_slice(&0i16.to_le_bytes()); // Skip at dest header +8
    file.extend_from_slice(&[0u8; 2]);
    file.extend_from_slice(b"HELLO");
    file.extend_from_slice(&[0u8; 3]); // pad: aligns dest header (offset 44) for i32 Size deref
    assert_eq!(file.len(), 25);
    file
}

#[test]
fn load_uncompress_seek_path() {
    let _g = lock();
    recorder_reset();
    let path = tmp("d.bin");
    std::fs::write(&path, make_load_uncompress_file()).unwrap();
    let mut uncomp_buf = vec![0u8; 64];
    let mut dest_buf = vec![0u8; 64];
    let uncomp = new_buffer_user(uncomp_buf.as_mut_ptr() as *mut std::ffi::c_void, 64);
    let dest = new_buffer_user(dest_buf.as_mut_ptr() as *mut std::ffi::c_void, 64);
    let n = load_uncompress(cstr(&path).as_ptr(), uncomp, dest, std::ptr::null_mut());
    assert_eq!(n, 5);
    assert_eq!(&dest_buf[..5], b"HELLO");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn load_uncompress_reserved_data_path() {
    let _g = lock();
    recorder_reset();
    let path = tmp("e.bin");
    std::fs::write(&path, make_load_uncompress_file()).unwrap();
    let mut uncomp_buf = vec![0u8; 64];
    let mut dest_buf = vec![0u8; 64];
    let mut reserved = [0u8; 3];
    let uncomp = new_buffer_user(uncomp_buf.as_mut_ptr() as *mut std::ffi::c_void, 64);
    let dest = new_buffer_user(dest_buf.as_mut_ptr() as *mut std::ffi::c_void, 64);
    let n = load_uncompress(
        cstr(&path).as_ptr(),
        uncomp,
        dest,
        reserved.as_mut_ptr() as *mut std::ffi::c_void,
    );
    assert_eq!(n, 5);
    assert_eq!(&reserved, b"XYZ");
    assert_eq!(&dest_buf[..5], b"HELLO");
    let _ = std::fs::remove_file(&path);
}

// c_void alias so the test does not need to import it under a conflicting name.

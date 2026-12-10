use cnc_writepcx_w32_td::*;
use std::ffi::CString;
use std::path::PathBuf;

fn lock() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::OnceLock<std::sync::Mutex<()>> = std::sync::OnceLock::new();
    LOCK.get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}
fn tmp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "cnc_writepcx_w32_td_{}_{}",
        std::process::id(),
        name
    ))
}
fn picture() -> Vec<u8> {
    // width=8 height=3 xpos=1 ypos=1 xadd=4 => scanline stride 12, first
    // pixel at offset 13. Rows at 13, 25, 37.
    let mut buf = vec![0u8; 64];
    buf[13..21].copy_from_slice(&[1, 1, 1, 2, 2, 3, 4, 4]);
    buf[25..33].copy_from_slice(&[0xAB; 8]);
    buf[37..45].copy_from_slice(&[0xC0, 0xC0, 1, 1, 1, 1, 1, 1]);
    buf
}
fn palette() -> Vec<u8> {
    (0..768).map(|i| ((i * 37) % 256) as u8).collect()
}

#[test]
fn write_pcx_file_bytes_match_shipped_layout() {
    let _g = lock();
    recorder_reset();
    let path = tmp("out.pcx");
    let _ = std::fs::remove_file(&path);
    let mut pic_buf = picture();
    let pal = palette();
    let pal_orig = pal.clone();
    let vp = new_viewport(
        pic_buf.as_mut_ptr() as *mut std::ffi::c_void,
        64,
        8,
        3,
        1,
        1,
        4,
    );
    let name = CString::new(path.to_str().unwrap()).unwrap();
    let rc = write_pcx_file(
        name.as_ptr() as *mut std::ffi::c_char,
        vp,
        pal.as_ptr() as *mut u8,
    );
    assert_eq!(rc, 0);
    assert_eq!(recorder_memcopy_calls(), 1);
    assert_eq!(recorder_open_calls(), 1);
    // The caller's palette is copied before shifting, so it is unchanged.
    assert_eq!(pal, pal_orig);

    let bytes = std::fs::read(&path).unwrap();
    // Host PCX_HEADER is 128 bytes; scanlines RLE to 7+2+4=13 bytes; then
    // the 0x0C palette marker and 768 shifted palette bytes.
    assert_eq!(bytes.len(), 128 + 13 + 1 + 768);
    assert_eq!(bytes[0], 10);
    assert_eq!(bytes[1], 5);
    assert_eq!(bytes[2], 1);
    assert_eq!(bytes[3], 8);
    let rd16 = |off: usize| i16::from_le_bytes([bytes[off], bytes[off + 1]]);
    assert_eq!(rd16(8), 7); // width-1
    assert_eq!(rd16(10), 2); // height-1
    assert_eq!(rd16(12), 320);
    assert_eq!(rd16(14), 200);
    assert_eq!(bytes[64], 0); // nothing
    assert_eq!(bytes[65], 1); // color_planes
    assert_eq!(rd16(66), 8); // byte_per_line = width
    assert_eq!(rd16(68), 1); // palette_type
    assert_eq!(
        &bytes[128..141],
        &[0xC3, 1, 0xC2, 2, 3, 0xC2, 4, 0xC8, 0xAB, 0xC2, 0xC0, 0xC6, 1]
    );
    assert_eq!(bytes[141], 0x0C);
    for i in 0..768 {
        assert_eq!(bytes[142 + i], pal_orig[i] << 2, "palette byte {i}");
    }
    let _ = std::fs::remove_file(&path);
}

#[test]
fn write_pcx_file_open_failure_returns_false_and_creates_nothing() {
    let _g = lock();
    recorder_reset();
    let mut pic_buf = picture();
    let pal = palette();
    let vp = new_viewport(
        pic_buf.as_mut_ptr() as *mut std::ffi::c_void,
        64,
        8,
        3,
        1,
        1,
        4,
    );
    let name = CString::new("/nonexistent-dir-cnc-writepcx/x.pcx").unwrap();
    // Shipped quirk: failure returns FALSE (0), the same value as success.
    assert_eq!(
        write_pcx_file(
            name.as_ptr() as *mut std::ffi::c_char,
            vp,
            pal.as_ptr() as *mut u8
        ),
        0
    );
    assert_eq!(recorder_open_calls(), 1);
    assert_eq!(recorder_memcopy_calls(), 0);
}

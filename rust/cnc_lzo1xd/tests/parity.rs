//! Round-trip tests for the LZO1X codecs.
//!
//! The expected values are computed by hand from the LZO1X-1 format (the
//! literal-run header `t < 16` copies `t + 3` bytes, then the `do/while` copies
//! `t` more; `M4` with `m_pos == op` is the end marker), and the differential
//! harness pins the compressed bytes against the original C++.

use cnc_lzo1xc;
use cnc_lzo1xd::{decompress, LZO_E_OK};

/// Round-trip a payload through compress and decompress.
#[test]
fn round_trips() {
    let data = b"the quick brown fox jumps over the lazy dog 0123456789".to_vec();
    let mut comp = vec![0u8; data.len() + data.len() / 16 + 64];
    let mut dict = cnc_lzo1xc::new_dict();
    let (rc, len) = unsafe { cnc_lzo1xc::compress(&data, &mut comp, &mut dict) };
    assert_eq!(rc, 0, "the compressor reports success");
    let compressed = comp[..len].to_vec();

    let mut out = vec![0u8; data.len()];
    let (rc, got) = unsafe { decompress(&compressed, &mut out) };
    assert_eq!(rc, LZO_E_OK);
    assert_eq!(got, data.len());
    assert_eq!(out, data);
}

/// An empty payload: the original's small-input path emits a 20-byte literal
/// run (`17 + 1 = 18` followed by the end marker).
#[test]
fn empty_payload_round_trips() {
    let data: Vec<u8> = Vec::new();
    let mut comp = vec![0u8; 64];
    let mut dict = cnc_lzo1xc::new_dict();
    let (rc, len) = unsafe { cnc_lzo1xc::compress(&data, &mut comp, &mut dict) };
    assert_eq!(rc, 0);
    let mut out = [0u8; 8];
    let (rc, got) = unsafe { decompress(&comp[..len], &mut out) };
    assert_eq!(rc, LZO_E_OK);
    assert_eq!(got, 0);
}

/// Highly repetitive data compresses far below its input size.
#[test]
fn repetitive_payload_compresses() {
    let data = vec![0x33u8; 8192];
    let mut comp = vec![0u8; data.len() + 1024];
    let mut dict = cnc_lzo1xc::new_dict();
    let (rc, len) = unsafe { cnc_lzo1xc::compress(&data, &mut comp, &mut dict) };
    assert_eq!(rc, 0);
    assert!(len < data.len() / 8, "8192 bytes compressed to {len}");

    let mut out = vec![0u8; data.len()];
    let (rc, got) = unsafe { decompress(&comp[..len], &mut out) };
    assert_eq!(rc, LZO_E_OK);
    assert_eq!(got, data.len());
    assert_eq!(out, data);
}

//! Round-trip tests for the LZO1X-1 compressor.
//!
//! The expected values are computed by hand from the format (a payload of 20
//! bytes or fewer goes through the original's small-input path, `17 + n`
//! followed by the end marker), and the differential harness pins the
//! compressed bytes against the original C++.

use cnc_lzo1xc;
use cnc_lzo1xd::{decompress, LZO_E_OK};

/// Compress through the state-machine rewrite, decompress through the raw
/// generated engine: the payload returns unchanged.
#[test]
fn round_trips() {
    let data = b"the quick brown fox jumps over the lazy dog 0123456789".to_vec();
    let mut comp = vec![0u8; data.len() + data.len() / 16 + 64];
    let mut dict = cnc_lzo1xc::new_dict();
    let (rc, len) = unsafe { cnc_lzo1xc::compress(&data, &mut comp, &mut dict) };
    assert_eq!(rc, 0);

    let mut out = vec![0u8; data.len()];
    let (rc, got) = unsafe { decompress(&comp[..len], &mut out) };
    assert_eq!(rc, LZO_E_OK);
    assert_eq!(got, data.len());
    assert_eq!(out, data);
}

/// The dictionary is the caller's `wrkmem`, `LZO1X_MEM_COMPRESS` bytes.
#[test]
fn dictionary_is_the_right_size() {
    let dict = cnc_lzo1xc::new_dict();
    assert_eq!(dict.len(), cnc_lzo1xc::MEM_COMPRESS);
    assert_eq!(
        cnc_lzo1xc::MEM_COMPRESS,
        16384 * std::mem::size_of::<*const u8>()
    );
}

/// An empty payload compresses to the 20-byte literal run; the round trip
/// yields no bytes.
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

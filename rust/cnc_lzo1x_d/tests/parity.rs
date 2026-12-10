//! Decompressor parity tests.
//!
//! The compressed vectors are the bytes the ORIGINAL vendor compressor
//! (`REDALERT/LZO1X_C.CPP`, compiled unmodified) emits for each payload,
//! pinned here as hex. `cpp/harness/lzo1x_d_diff.cpp` sweeps synthetic
//! patterns against the original goto-based decompressor byte for byte.

use cnc_lzo1x_d::{decompress, LZO_E_OK};

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len() / 2)
        .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
        .collect()
}

#[test]
fn empty_stream_decompresses_to_empty() {
    // Vendor compressor on empty input: 11 00 00.
    let comp = unhex("110000");
    let mut out = [0u8; 8];
    let (rc, got) = unsafe { decompress(&comp, &mut out) };
    assert_eq!(rc, LZO_E_OK);
    assert_eq!(got, 0);
}

#[test]
fn single_byte_round_trips() {
    let comp = unhex("1261110000");
    let mut out = [0u8; 8];
    let (rc, got) = unsafe { decompress(&comp, &mut out) };
    assert_eq!(rc, LZO_E_OK);
    assert_eq!(&out[..got], b"a");
}

#[test]
fn literal_text_round_trips() {
    let comp = unhex("2474686520717569636b2062726f776e20666f78110000");
    let mut out = [0u8; 64];
    let (rc, got) = unsafe { decompress(&comp, &mut out) };
    assert_eq!(rc, LZO_E_OK);
    assert_eq!(&out[..got], b"the quick brown fox");
}

#[test]
fn long_match_run_round_trips() {
    // 8192 bytes of 0x33 compress to 43 bytes (long M3/M4 matches).
    let comp = unhex(
        "01333333332000000000000000000000000000000000000000000000000000000000000000fa0000110000",
    );
    let mut out = vec![0u8; 8192];
    let (rc, got) = unsafe { decompress(&comp, &mut out) };
    assert_eq!(rc, LZO_E_OK);
    assert_eq!(got, 8192);
    assert!(out.iter().all(|b| *b == 0x33), "every byte is the run byte");
}

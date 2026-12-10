//! Reference-value tests for `cnc_lzw`.
//!
//! The expected streams are the shipped engine's output, pinned by the
//! differential harness (`cpp/harness/lzw_diff.cpp`) against the original
//! C++ byte for byte: codes are host-order `short`s, 256 is end-of-stream.
//! The round-trip corpus mirrors the harness's `fill_pattern` generator.

use cnc_lzw::{compress, compress_into, uncompress};

/// The synthetic corpus, shared with the differential harness.
fn fill_pattern(data: &mut Vec<u8>, mut seed: u32, iterations: usize) {
    for _ in 0..iterations {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        match seed % 5 {
            0 | 1 => {
                for _ in 0..8 {
                    data.push((seed >> 16) as u8);
                }
            }
            2 => {
                for _ in 0..4 {
                    data.push((seed >> 24) as u8);
                }
            }
            3 => data.push((seed >> 8) as u8),
            _ => {
                if data.is_empty() {
                    data.push((seed >> 8) as u8);
                    continue;
                }
                let mut back = ((seed >> 12) as usize) % data.len();
                let count = 3 + ((seed >> 20) % 40) as usize;
                for _ in 0..count {
                    if back >= data.len() {
                        break;
                    }
                    data.push(data[back]);
                    back += 1;
                }
            }
        }
    }
}

fn roundtrip(data: &[u8]) {
    let stream = compress(data);
    let mut out = vec![0u8; data.len() + 16];
    let written = uncompress(&stream, &mut out);
    assert_eq!(written as usize, data.len());
    assert_eq!(&out[..data.len()], data);
}

/// Empty input is the lone end-of-stream code, and that stream expands
/// back to one NUL byte: the shipped quirk, pinned on purpose.
#[test]
fn empty_vectors() {
    assert_eq!(compress(b""), vec![0x00, 0x01]);
    let mut out = [0xAAu8; 4];
    assert_eq!(uncompress(&[0x00, 0x01], &mut out), 1);
    assert_eq!(out[0], 0);
    assert_eq!(uncompress(b"", &mut out), 0);
}

/// Single-character and repeated-character streams, hand-checked against
/// the code assignments (65 = 'A', 257 = first dictionary code).
#[test]
fn small_vectors() {
    assert_eq!(compress(b"A"), vec![0x41, 0x00, 0x00, 0x01]);
    assert_eq!(
        compress(b"AAAA"),
        vec![0x41, 0x00, 0x01, 0x01, 0x41, 0x00, 0x00, 0x01]
    );
}

/// The harness reference stream for the pangram: literals until the
/// dictionary phrases ("ve" as 257, " th" as 259) take over.
#[test]
fn fox_vector() {
    let expect: Vec<u8> = vec![
        0x74, 0x00, 0x68, 0x00, 0x65, 0x00, 0x20, 0x00, 0x71, 0x00, 0x75, 0x00, 0x69, 0x00, 0x63,
        0x00, 0x6b, 0x00, 0x20, 0x00, 0x62, 0x00, 0x72, 0x00, 0x6f, 0x00, 0x77, 0x00, 0x6e, 0x00,
        0x20, 0x00, 0x66, 0x00, 0x6f, 0x00, 0x78, 0x00, 0x20, 0x00, 0x6a, 0x00, 0x75, 0x00, 0x6d,
        0x00, 0x70, 0x00, 0x73, 0x00, 0x20, 0x00, 0x6f, 0x00, 0x76, 0x00, 0x65, 0x00, 0x72, 0x00,
        0x20, 0x00, 0x01, 0x01, 0x03, 0x01, 0x6c, 0x00, 0x61, 0x00, 0x7a, 0x00, 0x79, 0x00, 0x20,
        0x00, 0x64, 0x00, 0x6f, 0x00, 0x67, 0x00, 0x00, 0x01,
    ];
    assert_eq!(
        compress(b"the quick brown fox jumps over the lazy dog"),
        expect
    );
}

#[test]
fn round_trips() {
    roundtrip(b"A");
    roundtrip(b"AAAA");
    roundtrip(b"the quick brown fox jumps over the lazy dog");
    roundtrip(&vec![0x5Au8; 4096]);
    let mut ramp = Vec::new();
    for _ in 0..4 {
        for v in 0..256u16 {
            ramp.push(v as u8);
        }
    }
    roundtrip(&ramp);
    for seed in [7u32, 42, 999] {
        let mut data = Vec::new();
        fill_pattern(&mut data, seed, 600);
        roundtrip(&data);
    }
    // Past the 4095-code dictionary limit.
    let mut big = Vec::new();
    fill_pattern(&mut big, 31337, 20000);
    roundtrip(&big);
    // Incompressible bytes.
    let mut noise = Vec::new();
    let mut x = 12345u32;
    for _ in 0..8192 {
        x = x.wrapping_mul(1103515245).wrapping_add(12345);
        noise.push((x >> 16) as u8);
    }
    roundtrip(&noise);
}

#[test]
fn repetitive_data_compresses() {
    let data = vec![0x5Au8; 4096];
    assert!(compress(&data).len() < data.len());
}

/// A short output buffer truncates the stream, exactly as the shipped
/// `BufferPipe` does, and the count reports the truncated length.
#[test]
fn truncated_output() {
    let mut data = Vec::new();
    fill_pattern(&mut data, 42, 600);
    let full = compress(&data);
    let mut short = vec![0u8; full.len() / 2];
    let written = compress_into(&data, &mut short);
    assert_eq!(written as usize, short.len());
    assert_eq!(short, full[..full.len() / 2]);

    let mut ten = [0u8; 10];
    assert_eq!(uncompress(&full, &mut ten), 10);
    assert_eq!(&ten, &data[..10]);
}

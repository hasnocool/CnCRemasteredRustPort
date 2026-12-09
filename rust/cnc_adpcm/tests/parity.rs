//! The SOS ADPCM decoder reference tests.
//!
//! Every expectation here was **read off the shipped function, not guessed**.
//! The differential harness (`cpp/harness/adpcm_diff.cpp`) encodes the same
//! silence, ramp and full-scale blocks and compares every decoded sample against
//! the shipped `sosCODECDecompressData`; the values pinned below are that
//! harness's measured output, not a first reading.
//!
//! Three things a first reading gets wrong, and the tests pin the measured
//! answer instead:
//!
//! * The return value is **always 0**, even for a non-empty block. The shipped
//!   loop decrements `numbytes` to zero before `return(numbytes << 2)`, so the
//!   answer is the consumed count, not the produced sample count.
//! * `fastindex` is a **flattened table index**, not an index into the 89-input
//!   grid. The shipped code adds the nibble to it and indexes `DiffTable`
//!   directly; `IndexTable` stores the next flattened index.
//! * The output is an `unsigned short` holding a two's-complement sample. The
//!   decoder saturates to `[-32768, 32767]` before narrowing, so a full-scale
//!   block decodes to those signed extremes rather than wrapping.

use cnc_adpcm::{decode, diff_table, index_table, decompress_data, init_stream, SosCompressInfo};

/// The state the caller preloads and the decoder writes back.
#[test]
fn the_struct_is_the_shipped_eight_word_state() {
    assert_eq!(std::mem::size_of::<SosCompressInfo>(), 72,
               "two pointers, three u32 fields, two i32 fields, four i16 \
                fields, then the second half's u32/i32/i32 and six i16 fields");
}

/// `sosCODECInitStream` clears exactly the two resume fields.
#[test]
fn init_stream_clears_the_sample_index_and_prediction() {
    let mut info = SosCompressInfo::default();
    info.dwSampleIndex = 1234;
    info.dwPredicted = -4321;
    info.dwDifference = 99;
    init_stream(&mut info);
    assert_eq!(info.dwSampleIndex, 0);
    assert_eq!(info.dwPredicted, 0);
    assert_eq!(info.dwDifference, 99,
               "the shipped initializer touches only the two resume fields");
}

/// Silence is the all-zero token path: every sample zero, state zero.
#[test]
fn silence_decodes_to_silence() {
    let (samples, predicted, index) = decode(&[0u8; 32], 0, 0);
    assert_eq!(samples.len(), 64);
    assert!(samples.iter().all(|s| *s == 0));
    assert_eq!(predicted, 0);
    assert_eq!(index, 0);
}

/// The shipped return value is the **remaining** count, which the loop has
/// already reduced to zero. A non-empty block therefore returns 0.
#[test]
fn a_non_empty_block_still_returns_zero() {
    let mut info = SosCompressInfo::default();
    let input = [0u8; 8];
    let mut output = [0u16; 16];
    info.lpSource = input.as_ptr() as *mut std::ffi::c_char;
    info.lpDest = output.as_mut_ptr() as *mut std::ffi::c_char;
    assert_eq!(decompress_data(&mut info, 8), 0);
}

/// A 64-sample ramp from `-32768` to `32767` decodes to this measured prefix.
///
/// The first answers are small because the codec starts from a zero prediction;
/// the later values are the shipped table's rounding of the ramp.
#[test]
fn the_ramp_decodes_to_the_measured_signal() {
    let mut input = Vec::new();
    let mut ramp = Vec::new();
    for i in 0..64 {
        ramp.push((-32768 + (i * 65535) / 63) as i16);
    }
    // The same test-only nearest-nibble encoder the harness uses, written over
    // the shipped tables so the reference bytes and the Rust tables agree.
    let mut predicted = 0i32;
    let mut index = 0i32;
    for pair in ramp.chunks(2) {
        let mut packed = 0u8;
        for (slot, sample) in pair.iter().enumerate() {
            let base = index as usize;
            let mut best = 0usize;
            let mut best_error = i32::MAX;
            for token in 0..16 {
                let decoded = (predicted + diff_table()[base + token])
                    .clamp(-32768, 32767);
                let error = (decoded - *sample as i32).abs();
                if error < best_error {
                    best_error = error;
                    best = token;
                }
            }
            predicted = (predicted + diff_table()[base + best])
                .clamp(-32768, 32767);
            index = index_table()[base + best] as i32;
            packed |= (best as u8) << (slot * 4);
        }
        input.push(packed);
    }

    let (samples, predicted, index) = decode(&input, 0, 0);
    assert_eq!(&samples[..16],
               &[-11, -41, -104, -240, -533, -1164, -2521, -5431,
                 -11667, -23256, -21677, -20242, -21547, -20361, -19283, -16342]);
    assert_eq!(predicted, 32767);
    assert_eq!(index, 864);
}

/// A full-scale alternating block saturates at both signed extremes.
#[test]
fn the_full_scale_block_saturates_at_both_extremes() {
    let mut input = Vec::new();
    let samples_in: Vec<i16> = (0..64)
        .map(|i| if i & 1 == 0 { 32767 } else { -32768 })
        .collect();
    let mut predicted = 0i32;
    let mut index = 0i32;
    for pair in samples_in.chunks(2) {
        let mut packed = 0u8;
        for (slot, sample) in pair.iter().enumerate() {
            let base = index as usize;
            let mut best = 0usize;
            let mut best_error = i32::MAX;
            for token in 0..16 {
                let decoded = (predicted + diff_table()[base + token])
                    .clamp(-32768, 32767);
                let error = (decoded - *sample as i32).abs();
                if error < best_error {
                    best_error = error;
                    best = token;
                }
            }
            predicted = (predicted + diff_table()[base + best])
                .clamp(-32768, 32767);
            index = index_table()[base + best] as i32;
            packed |= (best as u8) << (slot * 4);
        }
        input.push(packed);
    }

    let (samples, predicted, index) = decode(&input, 0, 0);
    assert_eq!(&samples[..16],
               &[11, -19, 44, -92, 201, -430, 927, -1983,
                 4253, -9119, 19547, -32768, 28668, -32768, 28668, -32768]);
    assert_eq!(predicted, -32768);
    assert_eq!(index, 1408);
}

/// The two shipped tables, at their boundaries and their flattened lengths.
#[test]
fn the_tables_are_the_shipped_ones() {
    assert_eq!(index_table()[..8], [0, 0, 0, 0, 32, 64, 96, 128]);
    assert_eq!(&index_table()[1404..], &[1408, 1408, 1408, 1408,
                                         1392, 1392, 1392, 1392,
                                         1408, 1408, 1408, 1408,
                                         1392, 1392, 1392, 1392,
                                         1408, 1408, 1408, 1408]);
    assert_eq!(diff_table()[..16],
               [0, 1, 3, 4, 7, 8, 10, 11, 0, -1, -3, -4, -7, -8, -10, -11]);
    assert_eq!(&diff_table()[1404..], &[-33518, -40966, -48415, -55863,
                                         4095, 12286, 20478, 28669,
                                         36862, 45053, 53245, 61436,
                                         -4095, -12286, -20478, -28669,
                                         -36862, -45053, -53245, -61436]);
}

/// Zero bytes means no loop and no writes, and the shipped answer is still 0.
#[test]
fn zero_bytes_writes_nothing() {
    let mut info = SosCompressInfo::default();
    let input: [u8; 0] = [];
    let mut output = [0xAAAAu16, 0xBBBB];
    info.lpSource = input.as_ptr() as *mut std::ffi::c_char;
    info.lpDest = output.as_mut_ptr() as *mut std::ffi::c_char;
    info.dwPredicted = 321;
    info.dwSampleIndex = 77;
    assert_eq!(decompress_data(&mut info, 0), 0);
    assert_eq!(output, [0xAAAA, 0xBBBB]);
    assert_eq!(info.dwPredicted, 321);
    assert_eq!(info.dwSampleIndex, 77);
}
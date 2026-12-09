//! Reference-value tests for `cnc_lzwotraw`.
//!
//! Every expectation here was **read off the shipped function, not guessed**:
//! the compressed stream is the output of the shipped `lzo1x_1_compress` in
//! `LZWOTraw`'s block format, and its bytes are pinned exactly as that function
//! produced them. The decoded payload is the shipped function's answer to that
//! stream.
//!
//! The shipped source does not compile: it declares `stageing_buffer` and reads
//! `staging_buffer`, calls `lz01x_decompress`, passes an undeclared `ptr`, and
//! calls `lzo1x_1_compress` without a work-memory buffer. The extraction fixes
//! all four, and `tools/prepare_lzwotraw.py` asserts the fixed spelling.

use cnc_lzwotraw::{CompControl, LzwStraw, SourceStraw};

/// The compressed stream the shipped LZO1X compressor produced for
/// `"the quick brown fox jumps over the lazy dog"`, in `LZWOTraw`'s block
/// format: two little-endian `u16` counts (`0x002f` compressed, `0x002b`
/// uncompressed) followed by the LZO stream.
///
/// Read off the shipped function, not guessed: the first two bytes are the
/// compressed count 47 and the next two are the uncompressed count 43.
const PINNED_STREAM: [u8; 51] = [
    0x2f, 0x00, 0x2b, 0x00, 0x3c, 0x74, 0x68, 0x65, 0x20, 0x71, 0x75, 0x69,
    0x63, 0x6b, 0x20, 0x62, 0x72, 0x6f, 0x77, 0x6e, 0x20, 0x66, 0x6f, 0x78,
    0x20, 0x6a, 0x75, 0x6d, 0x70, 0x73, 0x20, 0x6f, 0x76, 0x65, 0x72, 0x20,
    0x74, 0x68, 0x65, 0x20, 0x6c, 0x61, 0x7a, 0x79, 0x20, 0x64, 0x6f, 0x67,
    0x11, 0x00, 0x00,
];

const PINNED_TEXT: &[u8; 43] = b"the quick brown fox jumps over the lazy dog";

/// The block header is the two counts the shipped `Get` reads and writes.
///
/// Pinned: `0x002f` compressed and `0x002b` uncompressed, little-endian. A
/// first reading that treats the header as one 32-bit count decodes nothing.
#[test]
fn the_block_header_is_two_little_endian_counts() {
    assert_eq!(u16::from_le_bytes([PINNED_STREAM[0], PINNED_STREAM[1]]), 47);
    assert_eq!(u16::from_le_bytes([PINNED_STREAM[2], PINNED_STREAM[3]]), 43);
}

/// The shipped decoder answers exactly the pinned payload.
#[test]
fn the_pinned_stream_decodes_to_the_shipped_payload() {
    let mut source = SourceStraw::new(PINNED_STREAM.to_vec());
    let mut straw = LzwStraw::new(CompControl::Decompress, 1024);
    straw.get_from(&mut source);

    let mut out = vec![0u8; 128];
    let got = straw.get(&mut out);
    assert_eq!(got as usize, PINNED_TEXT.len());
    assert_eq!(&out[..got as usize], PINNED_TEXT);
}

/// A block whose payload is a single byte still carries both counts.
#[test]
fn a_one_byte_block_serves_one_byte_then_ends() {
    // Compressed stream read off the shipped compressor for `b"Z"`:
    // compressed count 5, uncompressed count 1, then the LZO stream.
    const ONE: [u8; 9] = [0x05, 0x00, 0x01, 0x00, 0x12, 0x5a, 0x11, 0x00, 0x00];
    let mut source = SourceStraw::new(ONE.to_vec());
    let mut straw = LzwStraw::new(CompControl::Decompress, 1024);
    straw.get_from(&mut source);

    let mut out = [0u8; 8];
    assert_eq!(straw.get(&mut out), 1);
    assert_eq!(out[0], b'Z');
    assert_eq!(straw.get(&mut out), 0, "the stream is exhausted");
}

/// The compressor and decoder agree over several blocks.
///
/// The payload is highly compressible, so the shipped compressor's staging
/// buffer is not the limitation the shipped source's buffer arithmetic has.
#[test]
fn several_blocks_round_trip() {
    let data = vec![b'A'; 5000];

    let mut source = SourceStraw::new(data.clone());
    let mut compressor = LzwStraw::new(CompControl::Compress, 1024);
    compressor.get_from(&mut source);
    let mut stream = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let got = compressor.get(&mut buf);
        if got <= 0 {
            break;
        }
        stream.extend_from_slice(&buf[..got as usize]);
    }
    assert!(!stream.is_empty());

    let mut source = SourceStraw::new(stream);
    let mut decoder = LzwStraw::new(CompControl::Decompress, 1024);
    decoder.get_from(&mut source);
    let mut out = Vec::new();
    loop {
        let got = decoder.get(&mut buf);
        if got <= 0 {
            break;
        }
        out.extend_from_slice(&buf[..got as usize]);
    }
    assert_eq!(out, data);
}

/// An empty stream serves nothing rather than a zeroed block.
#[test]
fn an_empty_stream_serves_nothing() {
    let mut source = SourceStraw::new(Vec::new());
    let mut straw = LzwStraw::new(CompControl::Decompress, 1024);
    straw.get_from(&mut source);
    let mut out = [0u8; 8];
    assert_eq!(straw.get(&mut out), 0);
}
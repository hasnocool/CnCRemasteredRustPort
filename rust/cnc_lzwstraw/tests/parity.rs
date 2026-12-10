//! Reference-value tests for `cnc_lzwstraw` and `cnc_lzwpipe`.
//!
//! The expected values are computed by hand from the LZW block format in
//! `LZWSTRAW.CPP`/`LZWPIPE.CPP` (the 4-byte header of two `unsigned short`
//! counts) and from the deterministic engine, which the differential harness
//! pins against the original C++ byte for byte.

use cnc_lzwpipe::{LzwPipe, SinkPipe};
use cnc_lzwstraw::{LzwStraw, SourceStraw};

/// Compress through the pipe, decompress through the straw: the data comes
/// back, and the block headers are well-formed.
#[test]
fn pipe_then_straw_round_trips() {
    let data: Vec<u8> = b"the quick brown fox jumps over the lazy dog".to_vec();
    let blocksize = 1024;

    // Write side.
    let mut sink = SinkPipe::new();
    let mut pipe = LzwPipe::new(cnc_lzwpipe::CompControl::Compress, blocksize);
    pipe.attach(&mut sink);
    // A sub-block payload is staged, not emitted: `Put` reports 0 and the
    // block appears at `Flush`, exactly as the original does.
    pipe.put(&data);
    let flush = pipe.flush();
    assert!(flush > 0, "the staged block is emitted at flush");
    let compressed = sink.collected();
    // Four header bytes precede each block; the payload is only one block.
    assert_eq!(&compressed[2..4], &((data.len() as u16).to_le_bytes()));
    assert!(compressed.len() > 4);

    // Read side.
    let mut source = SourceStraw::new(compressed);
    let mut straw = LzwStraw::new(cnc_lzwstraw::CompControl::Decompress, blocksize);
    straw.get_from(&mut source);
    let mut out = vec![0u8; data.len()];
    let got = straw.get(&mut out);
    assert_eq!(got as usize, data.len());
    assert_eq!(out, data);

    // Pulling again reports end-of-stream.
    let mut extra = [0u8; 8];
    assert_eq!(straw.get(&mut extra), 0);
}

/// An empty payload round-trips to nothing.
#[test]
fn empty_payload_round_trips() {
    let mut sink = SinkPipe::new();
    let mut pipe = LzwPipe::new(cnc_lzwpipe::CompControl::Compress, 1024);
    pipe.attach(&mut sink);
    pipe.flush();
    let compressed = sink.collected();
    assert!(
        compressed.is_empty(),
        "no blocks for no data, got {}",
        compressed.len()
    );
}

/// RLE-ish data compresses smaller than its input through the pipe.
#[test]
fn repetitive_data_compresses() {
    let data = vec![0x5Au8; 4096];
    let mut sink = SinkPipe::new();
    let mut pipe = LzwPipe::new(cnc_lzwpipe::CompControl::Compress, 4096);
    pipe.attach(&mut sink);
    pipe.put(&data);
    pipe.flush();
    let compressed = sink.collected();
    assert!(
        compressed.len() < data.len(),
        "{} bytes in, {} out",
        data.len(),
        compressed.len()
    );

    let mut source = SourceStraw::new(compressed);
    let mut straw = LzwStraw::new(cnc_lzwstraw::CompControl::Decompress, 4096);
    straw.get_from(&mut source);
    let mut out = vec![0u8; data.len()];
    assert_eq!(straw.get(&mut out) as usize, data.len());
    assert_eq!(out, data);
}

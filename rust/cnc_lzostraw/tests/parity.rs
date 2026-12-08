//! Reference-value tests for `cnc_lzostraw` through the LZO block protocol.
//!
//! The block header is two `unsigned short`s, and `Get` serves the
//! decompressed payload until exhausted -- which is what the original does.
//! The compressed bytes themselves are pinned against the original C++ by the
//! differential harness.

use cnc_lzopipe::{CompControl, LzoPipe, SinkPipe};
use cnc_lzostraw::{CompControl as StrawControl, LzoStraw, SourceStraw};

/// Compress through the pipe, decompress through the straw: the data returns,
/// and a second Get reports end-of-stream.
#[test]
fn round_trips_through_the_straw() {
    let data: Vec<u8> = b"the quick brown fox jumps over the lazy dog".to_vec();

    let mut sink = SinkPipe::new();
    let mut pipe = LzoPipe::new(CompControl::Compress, 1024);
    pipe.attach(&mut sink);
    pipe.put(&data);
    pipe.flush();
    let compressed = sink.collected();
    assert_eq!(&compressed[2..4], &(data.len() as u16).to_le_bytes());

    let mut source = SourceStraw::new(compressed);
    let mut straw = LzoStraw::new(StrawControl::Decompress, 1024);
    straw.get_from(&mut source);
    let mut out = vec![0u8; data.len()];
    let got = straw.get(&mut out);
    assert_eq!(got as usize, data.len());
    assert_eq!(out, data);

    let mut extra = [0u8; 8];
    assert_eq!(straw.get(&mut extra), 0, "the stream is exhausted");
}

/// An empty payload produces no blocks, so the straw serves nothing.
#[test]
fn empty_stream_serves_nothing() {
    let source = SourceStraw::new(Vec::new());
    let mut straw = LzoStraw::new(StrawControl::Decompress, 1024);
    straw.get_from(&mut (source as SourceStraw));
    let mut out = [0u8; 8];
    assert_eq!(straw.get(&mut out), 0);
}

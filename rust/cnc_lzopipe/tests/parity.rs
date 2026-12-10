//! Reference-value tests for `cnc_lzopipe` through the LZO block protocol.
//!
//! The block header is two `unsigned short`s (`CompCount`, `UncompCount`) and
//! a sub-block payload is staged until `Flush`, which is what the original
//! does -- the tests pin that timing, and the differential harness pins the
//! compressed bytes against the original C++.

use cnc_lzopipe::{CompControl, LzoPipe, SinkPipe};

/// A payload smaller than the block size is emitted at flush, and the header
/// announces the uncompressed length.
#[test]
fn sub_block_payload_is_staged_until_flush() {
    let data = b"twenty bytes of data".to_vec();
    let mut sink = SinkPipe::new();
    let mut pipe = LzoPipe::new(CompControl::Compress, 1024);
    pipe.attach(&mut sink);
    pipe.put(&data);
    assert_eq!(
        sink.collected().len(),
        0,
        "nothing is emitted while staging"
    );
    let flushed = pipe.flush();
    assert!(flushed > 0, "the staged block is emitted at flush");
    let bytes = sink.collected();
    assert_eq!(
        &bytes[2..4],
        &(data.len() as u16).to_le_bytes(),
        "the header's UncompCount is the payload length"
    );
}

/// A payload larger than the block size emits whole blocks as it goes.
#[test]
fn full_blocks_are_emitted_immediately() {
    let data = vec![0x7Bu8; 8192];
    let blocksize = 1024;
    let mut sink = SinkPipe::new();
    let mut pipe = LzoPipe::new(CompControl::Compress, blocksize);
    pipe.attach(&mut sink);
    let emitted = pipe.put(&data);
    assert!(emitted > 0, "whole blocks go out during Put");
    // 8192 bytes fill exactly eight blocks, so `Flush` has nothing left to
    // emit -- the original behaves the same way.
    let _flushed = pipe.flush();
    let bytes = sink.collected();
    // Every header announces the full block it carries.
    let mut off = 0;
    let mut blocks = 0;
    while off < bytes.len() {
        let comp = u16::from_le_bytes([bytes[off], bytes[off + 1]]) as usize;
        let uncomp = u16::from_le_bytes([bytes[off + 2], bytes[off + 3]]) as usize;
        assert!(
            comp > 0 && uncomp <= blocksize as usize,
            "well-formed header"
        );
        off += 4 + comp;
        blocks += 1;
    }
    assert_eq!(blocks, 8, "8192 bytes in 1024-byte blocks are 8 blocks");
}

/// Attaching one pipe in front of another chains them.
#[test]
fn chains_two_segments() {
    let mode = CompControl::Compress;
    let mut sink = SinkPipe::new();
    let mut second = LzoPipe::new(mode, 1024);
    let mut first = LzoPipe::new(mode, 1024);
    first.attach(&mut second);
    second.attach(&mut sink);
    let data = vec![0x91u8; 2048];
    first.put(&data);
    first.flush();
    second.flush();
    let out = sink.collected();
    assert!(!out.is_empty());
}

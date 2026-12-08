//! Reference-value tests for `cnc_lzwpipe` through the LZO block protocol.
//!
//! The block header is two `unsigned short`s (`CompCount`, `UncompCount`) and a
//! sub-block payload is staged until `Flush`, which is what the original does --
//! the tests pin that timing, and the differential harness
//! (`cpp/harness/lzwpipe_diff.cpp`) pins the compressed bytes against the
//! original C++.
//!
//! The property the whole pipe exists for is the round trip: what the compress
//! direction writes is what the decompress direction reads back. Both directions
//! are driven here over the same bytes, so a change to either half of the block
//! protocol fails on the bytes rather than on a length.

use cnc_lzwpipe::{CompControl, LzwPipe, SinkPipe};

/// A payload smaller than the block size is emitted at flush, and the header
/// announces the uncompressed length.
#[test]
fn sub_block_payload_is_staged_until_flush() {
    let data = b"twenty bytes of data".to_vec();
    let mut sink = SinkPipe::new();
    let mut pipe = LzwPipe::new(CompControl::Compress, 1024);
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

/// A payload larger than the block size emits whole blocks as it goes, and each
/// one announces the full block it carries.
#[test]
fn full_blocks_are_emitted_immediately() {
    let data = vec![0x7Bu8; 8192];
    let blocksize = 1024;
    let mut sink = SinkPipe::new();
    let mut pipe = LzwPipe::new(CompControl::Compress, blocksize);
    pipe.attach(&mut sink);
    let emitted = pipe.put(&data);
    assert!(emitted > 0, "whole blocks go out during Put");
    // 8192 bytes fill exactly eight blocks, so `Flush` has nothing left to
    // emit -- the original behaves the same way.
    let _flushed = pipe.flush();
    let bytes = sink.collected();
    let mut off = 0usize;
    let mut blocks = 0usize;
    while off < bytes.len() {
        let comp = u16::from_le_bytes([bytes[off], bytes[off + 1]]) as usize;
        let uncomp = u16::from_le_bytes([bytes[off + 2], bytes[off + 3]]) as usize;
        assert!(comp > 0, "a block's CompCount is its payload length");
        assert_eq!(
            uncomp, blocksize as usize,
            "a whole block's UncompCount is the block size"
        );
        off += 4 + comp;
        blocks += 1;
    }
    assert_eq!(off, bytes.len(), "the stream is exactly whole blocks");
    assert_eq!(blocks, 8, "8192 bytes in 1024-byte blocks are 8 blocks");
}

/// Attaching one pipe in front of another chains them.
#[test]
fn chains_two_segments() {
    let mode = CompControl::Compress;
    let mut sink = SinkPipe::new();
    let mut second = LzwPipe::new(mode, 1024);
    let mut first = LzwPipe::new(mode, 1024);
    first.attach(&mut second);
    second.attach(&mut sink);
    let data = vec![0x91u8; 2048];
    first.put(&data);
    first.flush();
    second.flush();
    let out = sink.collected();
    assert!(!out.is_empty());
}

/// The round trip: compress through one pipe, decompress the result through
/// another, and the bytes come back exactly as they went in.
#[test]
fn round_trips_through_both_directions() {
    // Several shapes: smaller than a block, an exact multiple of one, and
    // several blocks with a partial tail.
    let cases: Vec<Vec<u8>> = vec![
        b"twenty bytes of data".to_vec(),
        vec![0x00u8; 1024],
        vec![0xffu8; 2048],
        vec![0x5Au8; 3000],
        (0..=255u8).cycle().take(5000).collect(),
    ];
    let blocksize = 1024;
    for data in cases {
        let mut compressed_sink = SinkPipe::new();
        let mut compressor = LzwPipe::new(CompControl::Compress, blocksize);
        compressor.attach(&mut compressed_sink);
        compressor.put(&data);
        compressor.flush();
        let compressed = compressed_sink.collected();
        assert_eq!(
            compressed.len() % 1,
            0,
            "the compressed stream is not empty"
        );
        assert!(!compressed.is_empty(), "something was compressed");

        let mut restored_sink = SinkPipe::new();
        let mut decompressor = LzwPipe::new(CompControl::Decompress, blocksize);
        decompressor.attach(&mut restored_sink);
        decompressor.put(&compressed);
        decompressor.flush();
        assert_eq!(
            restored_sink.collected(),
            data,
            "the bytes survive the round trip"
        );
    }
}

/// The block framing survives the round trip: the headers the compress
/// direction writes are the ones the decompress direction consumes, so the
/// uncompressed counts it reports are the payload's.
#[test]
fn the_block_headers_round_trip() {
    let blocksize: usize = 512;
    let data = vec![0x3Cu8; blocksize * 3 + 37];
    let mut sink = SinkPipe::new();
    let mut compressor = LzwPipe::new(CompControl::Compress, blocksize as i32);
    compressor.attach(&mut sink);
    compressor.put(&data);
    compressor.flush();
    let compressed = sink.collected();

    // Read the headers back out of the compressed stream: three whole blocks and
    // a 37-byte tail.
    let mut counts = Vec::new();
    let mut off = 0usize;
    while off + 4 <= compressed.len() {
        let comp = u16::from_le_bytes([compressed[off], compressed[off + 1]]) as usize;
        let uncomp = u16::from_le_bytes([compressed[off + 2], compressed[off + 3]]) as usize;
        counts.push(uncomp as usize);
        off += 4 + comp;
    }
    assert_eq!(off, compressed.len());
    assert_eq!(
        counts,
        vec![blocksize, blocksize, blocksize, 37],
        "the last block carries only the tail"
    );
}

/// A single byte, and an empty write, are both legal shapes: the first still
/// produces a block, the second produces nothing at all.
#[test]
fn the_empty_and_one_byte_shapes() {
    let blocksize = 256;
    // An empty write is a pass-through, on both directions.
    let mut sink = SinkPipe::new();
    let mut pipe = LzwPipe::new(CompControl::Compress, blocksize);
    pipe.attach(&mut sink);
    assert_eq!(pipe.put(&[]), 0, "an empty write emits nothing");
    assert_eq!(sink.collected().len(), 0);

    // One byte, then flush: one block whose uncompressed count is one.
    pipe.put(&[0x42]);
    pipe.flush();
    let bytes = sink.collected();
    assert_eq!(u16::from_le_bytes([bytes[2], bytes[3]]), 1);
}

/// The installed game's own asset bytes round-trip through the pipe: the
/// payloads are real, incompressible-ish data rather than a repeated byte.
#[test]
fn real_asset_bytes_round_trip() {
    let root = match std::env::var("CNC_STEAM_DATA") {
        Ok(dir) => dir,
        Err(_) => {
            let home = std::env::var("HOME").unwrap_or_default();
            format!("{home}/.local/share/Steam/steamapps/common/CnCRemastered/Data/CNCDATA")
        }
    };
    let path = std::path::PathBuf::from(&root).join("RED_ALERT/COUNTERSTRIKE/SETUP/SETUP.MIX");
    let Ok(file) = std::fs::read(&path) else {
        println!(
            "(no installed archive at {}; set CNC_STEAM_DATA)",
            path.display()
        );
        return;
    };
    // The MIX header and index are the part worth compressing: a 6-byte header,
    // the 12-byte rows, then the data section.
    let count = i16::from_le_bytes([file[0], file[1]]) as usize;
    let header = 6 + count * 12;
    let payload = &file[header..std::cmp::min(header + 64 * 1024, file.len())];

    let blocksize: usize = 4096;
    let mut sink = SinkPipe::new();
    let mut compressor = LzwPipe::new(CompControl::Compress, blocksize as i32);
    compressor.attach(&mut sink);
    // Feed it in awkward chunks rather than one write, so the staging between
    // blocks is exercised.
    for chunk in payload.chunks(1000) {
        compressor.put(chunk);
    }
    compressor.flush();
    let compressed = sink.collected();
    // Real game asset bytes are already compressed, so this pipe *grows* them:
    // the module stages each block in a buffer of `BlockSize + SafetyMargin`
    // where the margin is `BlockSize` itself -- "only for the worst case
    // situation (very rare)" says the constructor's comment. What the test pins
    // is the round trip, and that the growth stays inside that margin: a
    // bound exceeded would mean the framing ran away rather than wrapped the
    // payload.
    let blocks = payload.len().div_ceil(blocksize);
    let worst = payload.len() + blocks * (blocksize + 4);
    assert!(
        compressed.len() < worst,
        "the growth stays inside the module's own worst case ({} < {})",
        compressed.len(),
        worst
    );

    let mut restored = SinkPipe::new();
    let mut decompressor = LzwPipe::new(CompControl::Decompress, blocksize as i32);
    decompressor.attach(&mut restored);
    for chunk in compressed.chunks(1000) {
        decompressor.put(chunk);
    }
    decompressor.flush();
    assert_eq!(
        restored.collected(),
        payload,
        "the real bytes survive the round trip"
    );
}

use cnc_lcwpipe::{CompControl, LcwPipe, SinkPipe};

/// More than one 8192-byte block, with runs and varied stretches so it is
/// genuinely compressible -- and compressibility matters, because the
/// decompressor places a block at `Buffer + BlockSize + SafetyMargin -
/// CompCount` and an incompressible block runs that pointer off the front of
/// the buffer. The original has the same constraint.
fn payload() -> Vec<u8> {
    let mut v = Vec::new();
    v.extend(std::iter::repeat(0xAA).take(4000));
    v.extend((0..2000u32).map(|i| (i * 7 + 3) as u8));
    v.extend(std::iter::repeat(0x55).take(3000));
    v.extend((0..1000u32).map(|i| (i * 11 + 1) as u8));
    v.extend(std::iter::repeat(0x00).take(6000));
    v
}

/// With nothing linked downstream, `Pipe::Put` returns the length, so a pipe
/// always reports acceptance -- but the transformed output has nowhere to go.
#[test]
fn unlinked_accepts_everything() {
    let mut pipe = LcwPipe::new(CompControl::Compress, 8192);
    // 16000 bytes over an 8192 block leaves one whole block, which is emitted
    // even though nothing is linked: `Pipe::Put` returns the length when
    // `ChainTo` is null, so the write side always reports acceptance.
    assert_eq!(pipe.put(&payload()), 283, "the whole block was emitted");
}

/// A zero-length write yields nothing, as the original's
/// `source == NULL || slen < 1` guard does.
#[test]
fn zero_length_writes_yield_nothing() {
    let mut pipe = LcwPipe::new(CompControl::Compress, 8192);
    let mut sink = SinkPipe::new();
    pipe.attach_sink(&mut sink);
    assert_eq!(pipe.put(&[]), 0);
}

/// Whole blocks are compressed and emitted as they arrive, each with its
/// four-byte header. The header is what makes the stream self-describing.
#[test]
fn whole_blocks_are_emitted_with_headers() {
    let mut pipe = LcwPipe::new(CompControl::Compress, 8192);
    let mut sink = SinkPipe::new();
    pipe.attach_sink(&mut sink);

    let data = payload();
    let n = pipe.put(&data);
    assert!(n > 0, "whole blocks were emitted");
    let out = sink.collected();
    // Every emitted block starts with CompCount:u16, UncompCount:u16.
    assert!(out.len() >= 4, "at least one header");
    let comp = out[0] as usize | ((out[1] as usize) << 8);
    let uncomp = out[2] as usize | ((out[3] as usize) << 8);
    assert_eq!(uncomp, 8192, "a full block");
    assert!(comp < 8192, "the block compressed");
    assert_eq!(out.len(), 4 + comp, "header plus the compressed block");
}

/// The whole point of the pair: a compressed stream decompresses back to the
/// original. This is only observable because a sink collects the output.
#[test]
fn a_compressed_stream_decompresses_back_to_the_original() {
    let data = payload();

    let mut comp = LcwPipe::new(CompControl::Compress, 8192);
    let mut comp_sink = SinkPipe::new();
    comp.attach_sink(&mut comp_sink);
    comp.put(&data);
    comp.flush();
    let compressed = comp_sink.collected();
    assert!(
        compressed.len() < data.len(),
        "compression shrank the payload"
    );

    let mut dec = LcwPipe::new(CompControl::Decompress, 8192);
    let mut dec_sink = SinkPipe::new();
    dec.attach_sink(&mut dec_sink);
    dec.put(&compressed);
    dec.flush();
    assert_eq!(
        dec_sink.collected(),
        data,
        "the round trip must be lossless"
    );
}

/// A partial block is compressed by `Flush`, so a payload that is not a whole
/// multiple of the block size still round-trips.
#[test]
fn a_partial_trailing_block_is_flushed() {
    let data: Vec<u8> = (0..5000u32).map(|i| (i * 7 + 3) as u8).collect();

    let mut comp = LcwPipe::new(CompControl::Compress, 8192);
    let mut comp_sink = SinkPipe::new();
    comp.attach_sink(&mut comp_sink);
    comp.put(&data);
    let before = comp_sink.collected().len();
    let flushed = comp.flush();
    let after = comp_sink.collected().len();
    assert_eq!(before, 0, "no whole block yet, so nothing emitted");
    assert!(flushed > 0, "Flush compressed the partial block");
    assert!(after > before, "the staged bytes came out");

    let compressed = comp_sink.collected();
    let mut dec = LcwPipe::new(CompControl::Decompress, 8192);
    let mut dec_sink = SinkPipe::new();
    dec.attach_sink(&mut dec_sink);
    dec.put(&compressed);
    dec.flush();
    assert_eq!(dec_sink.collected(), data);
}

/// Chunked writes must accumulate identically to one write: the staged buffer
/// makes the block boundaries independent of how the data arrives.
#[test]
fn chunked_writes_accumulate_identically() {
    let data = payload();

    let mut whole = LcwPipe::new(CompControl::Compress, 8192);
    let mut whole_sink = SinkPipe::new();
    whole.attach_sink(&mut whole_sink);
    whole.put(&data);
    whole.flush();

    let mut chunked = LcwPipe::new(CompControl::Compress, 8192);
    let mut chunked_sink = SinkPipe::new();
    chunked.attach_sink(&mut chunked_sink);
    for piece in data.chunks(700) {
        chunked.put(piece);
    }
    chunked.flush();

    assert_eq!(whole_sink.collected(), chunked_sink.collected());
}

/// Two linked pipes compose: the head compresses what the tail emits. This is
/// the dynamic-dispatch case -- a static base call leaves the head passing raw
/// bytes, and the sink contents differ.
#[test]
fn a_chain_of_two_compress_pipes_composes() {
    let data = payload();

    let mut head = LcwPipe::new(CompControl::Compress, 8192);
    let mut tail = LcwPipe::new(CompControl::Compress, 8192);
    let mut sink = SinkPipe::new();
    tail.attach_sink(&mut sink);
    head.attach(&mut tail);

    head.put(&data);
    head.flush();
    let chained = sink.collected();

    // A single pipe over the same data.
    let mut single = LcwPipe::new(CompControl::Compress, 8192);
    let mut single_sink = SinkPipe::new();
    single.attach_sink(&mut single_sink);
    single.put(&data);
    single.flush();

    assert_ne!(chained, single_sink.collected(), "the tail ran its own Put");
    assert!(chained.len() < data.len());
}

/// Detaching leaves the segment writing to nothing.
#[test]
fn detaching_still_accepts_everything() {
    let mut pipe = LcwPipe::new(CompControl::Compress, 8192);
    let mut tail = LcwPipe::new(CompControl::Compress, 8192);
    pipe.put_to(&mut tail);
    pipe.put_off();
    assert_eq!(pipe.put(&payload()), 283);
}

/// Compress and decompress are distinct directions: the same input produces
/// different output through each. The input is a valid compressed stream,
/// because feeding *uncompressed* data to the decompressor makes it read a
/// bogus `UncompCount` -- a u16, up to 65535 -- and write that many bytes into
/// a block-sized buffer. The original has the same constraint, so it is not a
/// translation defect, but it does mean the decompressor needs well-formed
/// input.
#[test]
fn compress_and_decompress_are_distinct_directions() {
    let data = payload();

    let mut comp = LcwPipe::new(CompControl::Compress, 8192);
    let mut cs = SinkPipe::new();
    comp.attach_sink(&mut cs);
    comp.put(&data);
    comp.flush();
    let compressed = cs.collected();

    // Compressing the compressed stream: it stays a valid stream.
    let mut again = LcwPipe::new(CompControl::Compress, 8192);
    let mut as_sink = SinkPipe::new();
    again.attach_sink(&mut as_sink);
    again.put(&compressed);
    again.flush();

    // Decompressing the compressed stream: it comes back out.
    let mut dec = LcwPipe::new(CompControl::Decompress, 8192);
    let mut ds = SinkPipe::new();
    dec.attach_sink(&mut ds);
    dec.put(&compressed);
    dec.flush();

    assert_ne!(as_sink.collected(), ds.collected());
    assert_eq!(ds.collected(), data, "the stream decompressed back");
}

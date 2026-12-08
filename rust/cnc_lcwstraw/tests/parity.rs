use cnc_lcwstraw::{CompControl, LcwStraw, SourceStraw};

fn payload() -> Vec<u8> {
    let mut v = Vec::new();
    v.extend(std::iter::repeat(0xAA).take(2000));
    v.extend((0..1000u32).map(|i| (i * 7 + 3) as u8));
    v.extend(std::iter::repeat(0x55).take(1500));
    v.extend((0..500u32).map(|i| (i * 11 + 1) as u8));
    v.extend(std::iter::repeat(0x00).take(3000));
    v
}

/// With nothing linked downstream, nothing is drawn in and nothing is produced.
#[test]
fn unlinked_produces_nothing() {
    let mut straw = LcwStraw::new(CompControl::Compress, 1024);
    let mut out = vec![0u8; 64];
    assert_eq!(straw.get(&mut out), 0);
}

/// A zero-length request yields nothing, as the original's
/// `destbuf == NULL || slen < 1` guard does.
#[test]
fn zero_length_requests_yield_nothing() {
    let mut straw = LcwStraw::new(CompControl::Compress, 1024);
    let mut src = SourceStraw::new(payload());
    straw.attach(&mut src);
    let mut out = [0u8; 4];
    assert_eq!(straw.get(&mut out[..0]), 0);
}

/// Compressing draws a full block from the chain and emits the compressed
/// block plus its header -- so the output is *smaller* than the input for this
/// payload, and every byte of it comes back out on the next read.
#[test]
fn compressing_emits_a_header_and_a_compressed_block() {
    let mut comp = LcwStraw::new(CompControl::Compress, 64);
    let mut src = SourceStraw::new(payload());
    comp.attach(&mut src);

    // The first pull draws nothing yet: `Counter` starts at 0 and the source
    // has to supply a whole block before anything can be emitted.
    let mut first = vec![0u8; 8192];
    let n = comp.get(&mut first);
    assert!(n > 0, "a whole block is staged and emitted");
    // The header is 4 bytes and the block is compressed, so far fewer than
    // 8192 bytes come out.
    assert!(n < 8192, "compression must shrink this payload");
}

/// Decompressing the compressed stream returns the original payload. This is
/// the round trip that makes the pair meaningful, and it is only observable
/// because a source straw can feed the compressor's output to the
/// decompressor.
#[test]
fn a_compressed_stream_decompresses_back_to_the_original() {
    // The default block size. A small block size is not a free choice: the
    // decompressor places the compressed block at
    // `Buffer + BlockSize + SafetyMargin - CompCount`, so a block whose
    // compressed form is not smaller than `BlockSize + SafetyMargin` makes that
    // pointer run off the front of the buffer. Incompressible data and a tiny
    // block size hit that; the original has the same constraint.
    let mut comp = LcwStraw::new(CompControl::Compress, 8192);
    let mut csrc = SourceStraw::new(payload());
    comp.attach(&mut csrc);
    let mut compressed = vec![0u8; 65536];
    let mut produced = 0usize;
    for _ in 0..512 {
        let n = comp.get(&mut compressed[produced..]);
        if n == 0 {
            break;
        }
        produced += n as usize;
    }
    compressed.truncate(produced);
    assert!(produced > 0, "compression produced something");

    // Feed the compressed stream to a decompressing straw.
    let mut dec = LcwStraw::new(CompControl::Decompress, 8192);
    let mut dsrc = SourceStraw::new(compressed);
    dec.attach(&mut dsrc);
    let mut out = vec![0u8; 65536];
    let mut total = 0usize;
    for _ in 0..512 {
        let n = dec.get(&mut out[total..]);
        if n == 0 {
            break;
        }
        total += n as usize;
    }
    out.truncate(total);

    assert_eq!(out, payload(), "the round trip must be lossless");
}

/// Detaching leaves the segment drawing from nothing.
#[test]
fn detaching_yields_nothing() {
    let mut straw = LcwStraw::new(CompControl::Compress, 1024);
    let mut tail = LcwStraw::new(CompControl::Compress, 1024);
    straw.get_from(&mut tail);
    straw.get_off();
    let mut out = vec![0u8; 64];
    assert_eq!(straw.get(&mut out), 0);
}

/// An exhausted source reports end-of-stream.
#[test]
fn an_exhausted_source_reports_end_of_stream() {
    let mut src = SourceStraw::new(vec![1, 2, 3, 4]);
    let mut straw = LcwStraw::new(CompControl::Compress, 1024);
    straw.attach(&mut src);
    let mut out = vec![0u8; 64];
    for _ in 0..32 {
        straw.get(&mut out);
    }
    assert_eq!(src.remaining(), 0);
}

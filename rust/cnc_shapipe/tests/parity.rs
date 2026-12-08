//! Reference-value tests for `cnc_shapipe` (`SHAPipe`) and `cnc_shastraw`
//! (`SHAStraw`) through their shared engine.
//!
//! The expected digests are the reference SHA-1 values, which the original C++
//! also produces (the differential harness compares against it).

use cnc_shapipe::{ShaPipe, SinkPipe};

/// The classic vector, which the original also produces.
#[test]
fn sha1_of_abc() {
    let mut pipe = ShaPipe::new();
    let mut sink = SinkPipe::new();
    pipe.put_to(&mut sink);
    let put = pipe.put(b"abc");
    assert_eq!(put, 3);
    let digest = pipe.result();
    assert_eq!(
        digest,
        [
            0xa9, 0x99, 0x3e, 0x36, 0x47, 0x06, 0x81, 0x6a,
            0xba, 0x3e, 0x25, 0x71, 0x78, 0x50, 0xc2, 0x6c,
            0x9c, 0xd0, 0xd8, 0x9d,
        ]
    );
    // The bytes crossed the chain unmodified.
    assert_eq!(sink.collected(), b"abc");
}

/// Incremental feeding gives the same digest as a single feed.
#[test]
fn incremental_feed_matches_single_feed() {
    let mut single = ShaPipe::new();
    let mut single_sink = SinkPipe::new();
    single.put_to(&mut single_sink);
    single.put(b"abcdefgh");
    let digest = single.result();

    let mut parts = ShaPipe::new();
    let mut parts_sink = SinkPipe::new();
    parts.put_to(&mut parts_sink);
    for chunk in [b"ab", b"cd", b"ef", b"gh"] {
        assert_eq!(parts.put(chunk), 2);
    }
    assert_eq!(parts.result(), digest);
    assert_eq!(parts_sink.collected(), b"abcdefgh");
}

/// The empty digest, which is the SHA-1 of no input.
#[test]
fn empty_digest() {
    let pipe = ShaPipe::new();
    assert_eq!(
        pipe.result(),
        [
            0xda, 0x39, 0xa3, 0xee, 0x5e, 0x6b, 0x4b, 0x0d,
            0x32, 0x55, 0xbf, 0xef, 0x95, 0x60, 0x18, 0x90,
            0xaf, 0xd8, 0x07, 0x09,
        ]
    );
}
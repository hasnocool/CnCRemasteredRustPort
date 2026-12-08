//! Reference-value tests for `cnc_shastraw` (`SHAStraw`) and `cnc_lzwstraw`
//! (`LZWStraw`) through the differential harness values.
//!
//! The expected digests are the reference SHA-1 values, which the original C++
//! also produces.

use cnc_shastraw::{ShaStraw, SourceStraw};

/// The classic vector, pulled through the hashing straw.
#[test]
fn sha1_of_abc_through_the_chain() {
    let mut pipe = ShaStraw::new();
    let mut source = SourceStraw::new(b"abc".to_vec());
    pipe.get_from(&mut source);
    let mut out = [0u8; 8];
    assert_eq!(pipe.get(&mut out), 3);
    assert_eq!(&out[..3], b"abc");
    assert_eq!(
        pipe.result(),
        [
            0xa9, 0x99, 0x3e, 0x36, 0x47, 0x06, 0x81, 0x6a,
            0xba, 0x3e, 0x25, 0x71, 0x78, 0x50, 0xc2, 0x6c,
            0x9c, 0xd0, 0xd8, 0x9d,
        ]
    );
}

/// The empty digest: a straw with an empty source pulls nothing.
#[test]
fn empty_source_gives_the_empty_digest() {
    let mut pipe = ShaStraw::new();
    let mut source = SourceStraw::new(Vec::new());
    pipe.get_from(&mut source);
    let mut out = [0u8; 8];
    assert_eq!(pipe.get(&mut out), 0);
    assert_eq!(
        pipe.result(),
        [
            0xda, 0x39, 0xa3, 0xee, 0x5e, 0x6b, 0x4b, 0x0d,
            0x32, 0x55, 0xbf, 0xef, 0x95, 0x60, 0x18, 0x90,
            0xaf, 0xd8, 0x07, 0x09,
        ]
    );
}

/// Incremental pulls hash the same as one pull of the same bytes.
#[test]
fn incremental_pulls_match_one_pull() {
    let payload: Vec<u8> = b"abcdefgh".to_vec();

    let mut whole = ShaStraw::new();
    let mut whole_src = SourceStraw::new(payload.clone());
    whole.get_from(&mut whole_src);
    let mut buf = [0u8; 16];
    whole.get(&mut buf);
    let digest = whole.result();

    let mut parts = ShaStraw::new();
    let mut parts_src = SourceStraw::new(payload);
    parts.get_from(&mut parts_src);
    let mut one = [0u8; 1];
    for _ in 0..8 {
        assert_eq!(parts.get(&mut one), 1);
    }
    assert_eq!(parts.result(), digest);
}
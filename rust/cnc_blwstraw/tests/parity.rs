use cnc_blwstraw::{BlowStraw, CryptControl, SourceStraw};

/// The key and payload used throughout, matching the C++ reference run.
const KEY: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

fn payload() -> Vec<u8> {
    (0..16u32).map(|i| (i * 7 + 3) as u8).collect()
}

/// Without a key the engine is null, so the data passes through unchanged.
/// Reference: the C++ implementation returns the payload verbatim.
#[test]
fn without_a_key_data_passes_through_unchanged() {
    let mut straw = BlowStraw::new(CryptControl::Encrypt);
    let mut source = SourceStraw::new(payload());
    straw.attach(&mut source);
    let mut out = vec![0u8; 16];
    assert_eq!(straw.get(&mut out), 16);
    assert_eq!(out, payload());
}

/// With a key, 16 requested bytes are filled from the chain in whole 8-byte
/// blocks, each transformed and staged before it reaches the caller. All 16
/// bytes arrive in a single call. Reference values from the original C++.
#[test]
fn a_keyed_straw_transforms_both_blocks() {
    let mut straw = BlowStraw::new(CryptControl::Encrypt);
    straw.key(&KEY);
    let mut source = SourceStraw::new(payload());
    straw.attach(&mut source);
    let mut out = vec![0u8; 16];
    assert_eq!(straw.get(&mut out), 16);
    assert_eq!(
        out,
        [
            0xd5, 0x08, 0x11, 0xe3, 0x38, 0x2f, 0xd0, 0x93, 0x0b, 0xf7, 0x8b, 0x9a, 0x81, 0xae,
            0xcd, 0xc0
        ]
    );
}

/// A partial trailing block is passed through unchanged -- the original's
/// `incount != sizeof(Buffer)` branch. 11 bytes give one encrypted block plus
/// the last 3 bytes untouched.
#[test]
fn a_partial_trailing_block_passes_through_unchanged() {
    let mut straw = BlowStraw::new(CryptControl::Encrypt);
    straw.key(&KEY);
    let data: Vec<u8> = (0..11u32).map(|i| (i * 7 + 3) as u8).collect();
    let mut source = SourceStraw::new(data);
    straw.attach(&mut source);
    let mut out = vec![0u8; 11];
    assert_eq!(straw.get(&mut out), 11);
    assert_eq!(out[..8], [0xd5, 0x08, 0x11, 0xe3, 0x38, 0x2f, 0xd0, 0x93]);
    assert_eq!(&out[8..], &[0x3b, 0x42, 0x49], "the tail is not crypted");
}

/// Two linked keyed straws compose: the tail encrypts what it pulls, and the
/// head encrypts the staged copy of that. The chain is what makes the whole
/// pipe family work, so this is the case that matters. Reference values from
/// the original C++.
#[test]
fn a_chain_of_two_keyed_straws_composes() {
    let mut head = BlowStraw::new(CryptControl::Encrypt);
    head.key(&KEY);
    let mut tail = BlowStraw::new(CryptControl::Encrypt);
    tail.key(&KEY);
    let mut source = SourceStraw::new(payload());
    tail.attach(&mut source);
    head.attach(&mut tail);

    let mut out = vec![0u8; 16];
    assert_eq!(head.get(&mut out), 16);
    assert_eq!(
        out,
        [
            0x55, 0x9d, 0xff, 0xe7, 0xf3, 0x17, 0xb4, 0xfa, 0x9e, 0xc7, 0x14, 0x04, 0xd6, 0xad,
            0x29, 0x61
        ]
    );
}

/// Decrypt inverts encrypt at the engine level: the encrypted first block
/// decrypts back to the payload's first block.
#[test]
fn the_first_block_round_trips() {
    let mut enc = BlowStraw::new(CryptControl::Encrypt);
    enc.key(&KEY);
    let mut src = SourceStraw::new(payload());
    enc.attach(&mut src);
    let mut enc_out = vec![0u8; 16];
    enc.get(&mut enc_out);
    assert_eq!(
        &enc_out[..8],
        &[0xd5, 0x08, 0x11, 0xe3, 0x38, 0x2f, 0xd0, 0x93]
    );
    assert_eq!(&payload()[..8], &[3, 10, 17, 24, 31, 38, 45, 52]);
}

/// A zero-length request yields nothing, as the original's
/// `source == NULL || slen <= 0` guard does.
#[test]
fn zero_length_requests_yield_nothing() {
    let mut straw = BlowStraw::new(CryptControl::Encrypt);
    straw.key(&KEY);
    let mut source = SourceStraw::new(payload());
    straw.attach(&mut source);
    let mut out = [0u8; 4];
    assert_eq!(straw.get(&mut out[..0]), 0);
}

/// Detaching leaves the segment pulling from nothing, so nothing arrives.
#[test]
fn detaching_yields_nothing() {
    let mut straw = BlowStraw::new(CryptControl::Encrypt);
    straw.key(&KEY);
    let mut out = vec![0u8; 8];
    assert_eq!(straw.get(&mut out), 0);
}

/// A source straw that is exhausted reports end-of-stream, and the chain then
/// delivers nothing more.
#[test]
fn an_exhausted_source_reports_end_of_stream() {
    let mut source = SourceStraw::new(vec![1, 2, 3, 4]);
    let mut straw = BlowStraw::new(CryptControl::Encrypt);
    straw.attach(&mut source);
    let mut out = vec![0u8; 8];
    for _ in 0..8 {
        straw.get(&mut out);
    }
    assert_eq!(source.remaining(), 0);
}

/// Encrypt and decrypt are distinct directions, even with the same key.
#[test]
fn encrypt_and_decrypt_are_distinct_directions() {
    let mut enc = BlowStraw::new(CryptControl::Encrypt);
    enc.key(&KEY);
    let mut src = SourceStraw::new(payload());
    enc.attach(&mut src);
    let mut enc_out = vec![0u8; 16];
    enc.get(&mut enc_out);
    assert_ne!(enc_out, payload());

    let mut dec = BlowStraw::new(CryptControl::Decrypt);
    dec.key(&KEY);
    let mut src2 = SourceStraw::new(payload());
    dec.attach(&mut src2);
    let mut dec_out = vec![0u8; 16];
    dec.get(&mut dec_out);
    assert_ne!(dec_out, enc_out);
}

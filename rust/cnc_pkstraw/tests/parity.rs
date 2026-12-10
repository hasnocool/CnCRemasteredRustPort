//! `PKStraw` / `PKey` reference tests.
//!
//! Every expected value here was produced by the original C++ and is pinned by
//! the differential harness (`cpp/harness/pkstraw_diff.cpp`), which compares
//! the two implementations byte for byte over the same inputs.
//!
//! The key pair is a fixed 128-bit RSA pair: `PKey::Generate` is compiled out of
//! the shipped source (`#if (0)`), so a serialized key is the only way in. The
//! modulus is a whole number of bytes because the shipped block sizes are
//! `(BitPrecision-1)/8` and `+1`: a modulus that is not a byte multiple has its
//! ciphertext truncated by a byte on decryption, so the pair only round-trips
//! when the modulus fills whole bytes.

use cnc_pkstraw::{CryptControl, PKStraw, PKey, RandomStraw, SourceStraw};
use std::sync::Mutex;

/// The long-precision engine keeps its modulus scratch space in globals, the
/// way the original's `XMP_Prepare_Modulus` does, so two key operations in
/// flight at once would share them. The original is single-threaded per stream;
/// the tests serialise on the same terms.
static ENGINE: Mutex<()> = Mutex::new(());

fn with_engine<T>(what: impl FnOnce() -> T) -> T {
    let _guard = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
    what()
}

/// DER-encoded modulus (128 bits, two 64-bit primes).
const MODULUS: [u8; 19] = [
    2, 17, 0, 167, 181, 247, 119, 100, 99, 11, 240, 161, 71, 57, 244, 129, 119, 89, 175,
];

/// The public exponent, 65537.
const FAST_EXPONENT: [u8; 5] = [2, 3, 1, 0, 1];

/// The private exponent.
const SLOW_EXPONENT: [u8; 18] = [
    2, 16, 56, 119, 170, 52, 198, 214, 26, 132, 133, 30, 53, 85, 127, 14, 216, 33,
];

/// Sixteen seed bytes, which is what the game feeds a random straw before it
/// starts drawing entropy.
const SEED: [u8; 16] = [
    0x0c, 0x1f, 0x2a, 0x3b, 0x4c, 0x5d, 0x6e, 0x7f, 0x80, 0x91, 0xa2, 0xb3, 0xc4, 0xd5, 0xe6, 0xf7,
];

const PAYLOAD: &[u8] = b"The quick brown fox jumps over!";

const WRAPPED_KEY: [u8; 64] = [
    0x6e, 0xb8, 0xed, 0x51, 0x39, 0x26, 0x65, 0x18, 0x02, 0x14, 0x9a, 0x3d, 0x0e, 0x6d, 0x1d, 0x2d,
    0x30, 0x68, 0x44, 0x3c, 0x95, 0xf3, 0xe0, 0xec, 0xec, 0x35, 0xf5, 0xab, 0xbf, 0x58, 0x3b, 0x33,
    0x39, 0xde, 0x7c, 0x6f, 0x2e, 0x02, 0x3c, 0xd5, 0x1c, 0x40, 0x7a, 0x16, 0xaf, 0xb4, 0x7b, 0x8c,
    0xeb, 0x86, 0x2e, 0xf2, 0x23, 0xc0, 0xc1, 0x87, 0xf1, 0x77, 0xa7, 0xc8, 0xde, 0x10, 0x4a, 0x6e,
];

const CRYPTED_PAYLOAD: [u8; 31] = [
    0x0e, 0xa2, 0x8a, 0xc4, 0xd8, 0x19, 0x85, 0xe2, 0x9d, 0x87, 0x84, 0x25, 0x85, 0xf9, 0xcb, 0xca,
    0xf6, 0xbe, 0xcb, 0xed, 0x16, 0xa1, 0xc3, 0x04, 0x73, 0x20, 0x6f, 0x76, 0x65, 0x72, 0x21,
];

/// The blowfish session key the random straw served, before it was wrapped.
const RAW_SESSION_KEY: [u8; 56] = [
    0x44, 0x48, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c,
    0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c, 0x0c,
    0x02, 0x30, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05,
    0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05, 0x05,
];

const PLAIN_BLOCK: [u8; 15] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
const CRYPT_BLOCK: [u8; 16] = [
    0x9c, 0x33, 0xea, 0x8b, 0xda, 0x0b, 0xd5, 0x65, 0x46, 0x1d, 0xa4, 0x86, 0xf2, 0xb6, 0xec, 0x4a,
];

fn fast_key() -> PKey {
    PKey::from_der(&FAST_EXPONENT, &MODULUS)
}

fn slow_key() -> PKey {
    PKey::from_der(&SLOW_EXPONENT, &MODULUS)
}

fn seeded() -> RandomStraw {
    let mut rnd = RandomStraw::new();
    for byte in SEED {
        rnd.seed_byte(byte);
    }
    rnd
}

/// `PKey::Plain_Block_Size` / `Crypt_Block_Size`, from the key's own
/// definition: `(BitPrecision-1)/8` and one more. A 128-bit modulus gives 15
/// and 16, which is what makes the pair round-trip.
#[test]
fn block_sizes_come_from_the_modulus() {
    with_engine(|| {
        let key = fast_key();
        assert_eq!(key.plain_block_size(), 15);
        assert_eq!(key.crypt_block_size(), 16);
        assert_eq!(slow_key().plain_block_size(), 15);
    });
}

/// One plaintext block, encrypted with the fast key, must be the value the
/// original C++ produces.
#[test]
fn the_public_key_encrypts_one_block() {
    with_engine(|| {
        let ct = fast_key().encrypt(&PLAIN_BLOCK);
        assert_eq!(ct, CRYPT_BLOCK);
    });
}

/// The mate key decrypts it back, exactly.
#[test]
fn the_private_key_decrypts_the_block() {
    with_engine(|| {
        let pt = slow_key().decrypt(&CRYPT_BLOCK);
        assert_eq!(pt, PLAIN_BLOCK);
    });
}

/// The wrapped session key is four PK blocks: the blowfish key is 56 bytes and
/// `Plain_Key_Length` rounds that up to whole 15-byte blocks (`Block_Count`).
#[test]
fn the_wrapped_key_is_four_blocks_long() {
    let key = fast_key();
    let wrapped = 4 * key.crypt_block_size() as usize;
    assert_eq!(wrapped, WRAPPED_KEY.len());
}

/// The random straw feeds the encryption side its session key; with the same
/// seed both implementations serve the same bytes.
#[test]
fn the_random_straw_serves_a_deterministic_session_key() {
    let mut rnd = seeded();
    let mut key = [0u8; 56];
    assert_eq!(rnd.get(&mut key), 56);
    assert_eq!(key, RAW_SESSION_KEY);
}

/// A `Get` of exactly the wrapped-key length is consumed entirely by the key
/// exchange: the bytes it returns are the RSA-wrapped session key, not the
/// blowfish key itself.
#[test]
fn the_first_get_returns_the_wrapped_key() {
    with_engine(|| {
        let mut rnd = seeded();
        let mut source = SourceStraw::new(PAYLOAD.to_vec());
        let mut straw = PKStraw::new(CryptControl::Encrypt, &mut rnd);
        let key = fast_key();
        straw.key(&key);
        straw.attach(&mut source);
        let mut out = [0u8; 64];
        assert_eq!(straw.get(&mut out), 64);
        assert_eq!(out, WRAPPED_KEY);
        // ...and it is not the raw session key.
        assert_ne!(&out[..56], &RAW_SESSION_KEY);
    });
}

/// Everything after the key exchange is blowfish-crypted payload.
#[test]
fn the_next_gets_return_crypted_payload() {
    with_engine(|| {
        let mut rnd = seeded();
        let mut source = SourceStraw::new(PAYLOAD.to_vec());
        let mut straw = PKStraw::new(CryptControl::Encrypt, &mut rnd);
        let key = fast_key();
        straw.key(&key);
        straw.attach(&mut source);
        let mut key = [0u8; 64];
        straw.get(&mut key);
        let mut body = [0u8; PAYLOAD.len()];
        assert_eq!(straw.get(&mut body), PAYLOAD.len() as i32);
        assert_eq!(body, CRYPTED_PAYLOAD);
        // The ciphertext is not the plaintext.
        assert_ne!(&body[..], PAYLOAD);
    });
}

/// The whole exchange, end to end: a stream encrypted with the fast key and
/// decrypted with the slow one must come back as the payload. This is the path
/// the game protects a session with -- RSA for the key, blowfish for the data.
#[test]
fn encrypt_then_decrypt_returns_the_payload() {
    with_engine(|| {
        let mut rnd = seeded();
        let mut source = SourceStraw::new(PAYLOAD.to_vec());
        let mut enc = PKStraw::new(CryptControl::Encrypt, &mut rnd);
        let key = fast_key();
        enc.key(&key);
        enc.attach(&mut source);
        let mut key = [0u8; 64];
        assert_eq!(enc.get(&mut key), 64);
        assert_eq!(key, WRAPPED_KEY);
        let mut stream = key.to_vec();
        let mut body = [0u8; PAYLOAD.len()];
        assert_eq!(enc.get(&mut body), PAYLOAD.len() as i32);
        assert_eq!(body, CRYPTED_PAYLOAD);
        stream.extend_from_slice(&body);

        // The decrypting side consumes the wrapped key first, then serves the
        // payload through the blowfish engine the exchange armed.
        let mut reader = SourceStraw::new(stream);
        let mut rnd = seeded();
        let mut dec = PKStraw::new(CryptControl::Decrypt, &mut rnd);
        let key = slow_key();
        dec.key(&key);
        dec.attach(&mut reader);
        let mut back = [0u8; PAYLOAD.len()];
        assert_eq!(dec.get(&mut back), PAYLOAD.len() as i32);
        assert_eq!(&back[..], PAYLOAD);
    });
}

/// With no key submitted the segment is a pass-through, which is what lets the
/// same chain carry unprotected traffic.
#[test]
fn without_a_key_the_segment_passes_data_through() {
    with_engine(|| {
        let mut rnd = seeded();
        let mut source = SourceStraw::new(PAYLOAD.to_vec());
        let mut straw = PKStraw::new(CryptControl::Encrypt, &mut rnd);
        straw.attach(&mut source);
        let mut out = [0u8; PAYLOAD.len()];
        assert_eq!(straw.get(&mut out), PAYLOAD.len() as i32);
        assert_eq!(&out[..], PAYLOAD);
    });
}

/// `Straw::Get` returns 0 when there is nothing left to serve, so the source
/// straw must report end-of-stream rather than block or invent data.
#[test]
fn the_source_straw_reports_end_of_stream() {
    let mut source = SourceStraw::new(vec![1, 2, 3]);
    let mut out = [0u8; 4];
    assert_eq!(source.get(&mut out), 3);
    assert_eq!(source.get(&mut out), 0);
}

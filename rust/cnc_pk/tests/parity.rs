//! `PKey` reference tests.
//!
//! Every expected value here was produced by the original C++ and is pinned by
//! the differential harness (`cpp/harness/pk_diff.cpp`), which compares the two
//! implementations over the same inputs. The key pair is a fixed 128-bit RSA
//! pair: `PKey::Generate` is compiled out of the shipped source
//! (`REDALERT/PK.CPP:197-256`, inside `#if (0)`), so a serialized key is the
//! only way in.
//!
//! The modulus fills a whole number of bytes on purpose. The shipped block
//! sizes are `(BitPrecision-1)/8` and `+1` (`PK.H:64-65`), so a modulus that is
//! not a byte multiple has its ciphertext truncated by a byte on decryption.

use cnc_pk::PKey;
use std::sync::Mutex;

/// The long-precision engine keeps its modulus scratch space in globals, the
/// way the original's `XMP_Prepare_Modulus` does, so two key operations in
/// flight at once would share them. The original is single-threaded; the tests
/// serialise on the same terms.
static ENGINE: Mutex<()> = Mutex::new(());

fn with_engine<T>(what: impl FnOnce() -> T) -> T {
    let _guard = ENGINE.lock().unwrap_or_else(|e| e.into_inner());
    what()
}

/// DER-encoded modulus (128 bits, two 64-bit primes), from `PK.CPP:63-66`.
const MODULUS: [u8; 19] = [
    2, 17, 0, 167, 181, 247, 119, 100, 99, 11, 240, 161, 71, 57, 244, 129, 119, 89, 175,
];

/// The public exponent, 65537 (`PK.H:74`).
const FAST_EXPONENT: [u8; 5] = [2, 3, 1, 0, 1];

/// The private exponent.
const SLOW_EXPONENT: [u8; 18] = [
    2, 16, 56, 119, 170, 52, 198, 214, 26, 132, 133, 30, 53, 85, 127, 14, 216, 33,
];

/// Two whole plaintext blocks plus a two-byte remainder: the remainder is the
/// case `Encrypt`'s `while (slen >= Plain_Block_Size())` loop must leave alone
/// (`PK.CPP:288`).
const PAYLOAD: [u8; 32] = [
    0x00, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff,
    b'T', b'h', b'e', b' ', b'q', b'u', b'i', b'c', b'k', b' ', b'b', b'r', b'o', b'w', b'n', b' ',
];

/// `cpp_fast.Encrypt(PAYLOAD, 15, ...)`: one 15-byte plaintext block.
const BLOCK_CIPHER: [u8; 16] = [
    0x66, 0xba, 0xf3, 0xfa, 0x01, 0xc1, 0xd5, 0xd1, 0x4f, 0x8b, 0x9c, 0x9a, 0x12, 0x14, 0x55, 0x49,
];

/// `cpp_fast.Encrypt(PAYLOAD, 32, ...)`: two whole blocks, 32 bytes of
/// ciphertext. The trailing two payload bytes are not processed.
const MULTI_CIPHER: [u8; 32] = [
    0x66, 0xba, 0xf3, 0xfa, 0x01, 0xc1, 0xd5, 0xd1, 0x4f, 0x8b, 0x9c, 0x9a, 0x12, 0x14, 0x55, 0x49,
    0xd3, 0xf9, 0xd0, 0x71, 0xec, 0xd6, 0x51, 0x8b, 0xa4, 0x60, 0xa7, 0xaa, 0x75, 0xb1, 0x6b, 0x5f,
];

fn fast_key() -> PKey {
    PKey::from_der(&FAST_EXPONENT, &MODULUS)
}

fn slow_key() -> PKey {
    PKey::from_der(&SLOW_EXPONENT, &MODULUS)
}

#[test]
fn block_geometry_comes_from_the_modulus() {
    with_engine(|| {
        let key = fast_key();
        // `PK.H:64-65`: (BitPrecision-1)/8 and +1. The modulus is 122 bits, so
        // the plaintext block is 15 bytes and the ciphertext block 16.
        assert_eq!(key.plain_block_size(), 15);
        assert_eq!(key.crypt_block_size(), 16);
        // `PK.H:66`: ((56-1)/15)+1 = 4, the wrapped-key length the game uses.
        assert_eq!(key.block_count(56), 4);
        assert_eq!(PKey::fast_exponent(), 65537);
        assert_eq!(slow_key().plain_block_size(), 15);
    });
}

#[test]
fn der_encoding_round_trips() {
    with_engine(|| {
        let key = fast_key();
        assert_eq!(key.encode_modulus(), MODULUS);
        assert_eq!(key.encode_exponent(), FAST_EXPONENT);
        assert_eq!(slow_key().encode_exponent(), SLOW_EXPONENT);
    });
}

#[test]
fn single_block_ciphertext_matches_the_original() {
    with_engine(|| {
        let key = fast_key();
        let cipher = key.encrypt(&PAYLOAD[..15]);
        assert_eq!(cipher, BLOCK_CIPHER);
        // `PK.CPP:332-344`: the mate key decrypts one whole block back.
        assert_eq!(slow_key().decrypt(&cipher), PAYLOAD[..15]);
    });
}

#[test]
fn partial_trailing_block_is_not_processed() {
    with_engine(|| {
        let key = fast_key();
        // `PK.CPP:288`: the loop only runs while a whole plaintext block is left.
        assert_eq!(key.encrypt(&PAYLOAD[..14]), Vec::<u8>::new());
        // Two whole blocks encrypt; the two-byte remainder is dropped.
        assert_eq!(key.encrypt(&PAYLOAD), MULTI_CIPHER);
        assert_eq!(slow_key().decrypt(&MULTI_CIPHER), PAYLOAD[..30]);
    });
}

#[test]
fn decode_replaces_the_key_and_re_derives_the_block_size() {
    with_engine(|| {
        let mut key = PKey::new();
        // `PK.CPP:63-66`: a default key has no modulus, so BitPrecision is 0 and
        // (0-1)/8 truncates to 0.
        assert_eq!(key.plain_block_size(), 0);
        assert_eq!(key.crypt_block_size(), 1);
        key.decode_modulus(&MODULUS);
        assert_eq!(key.plain_block_size(), 15);
        key.decode_exponent(&FAST_EXPONENT);
        assert_eq!(key.encrypt(&PAYLOAD[..15]), BLOCK_CIPHER);
    });
}

#[test]
fn generate_is_the_compiled_out_no_op() {
    with_engine(|| {
        // `PK.CPP:192-256`: the body is inside `#if (0)`; the live function only
        // names its out-parameters, so both keys stay in the default state.
        let mut fast = PKey::new();
        let mut slow = PKey::new();
        PKey::generate(128, &mut fast, &mut slow);
        assert_eq!(fast.plain_block_size(), 0);
        assert_eq!(slow.plain_block_size(), 0);
    });
}

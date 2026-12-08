use cnc_blowfish::{decrypt, encrypt};

const KEY: &[u8] = b"abcdefghijklmnop";

#[test]
fn block_round_trip() {
    let plaintext = b"Hello!!?";
    let cyphertext = encrypt(KEY, plaintext);
    assert_eq!(decrypt(KEY, &cyphertext), plaintext);
}

#[test]
fn known_cyphertext_from_the_original() {
    // From the original C++ BlowfishEngine with this key, pinned to 32-bit
    // tables. Guards against the `unsigned long` width (the P array and the
    // four 256-entry S boxes silently double on x86_64).
    let cyphertext = encrypt(KEY, b"Hello!!?");
    assert_eq!(cyphertext, [0x7f, 0xc0, 0x55, 0xdf, 0xb3, 0x39, 0xdf, 0xfe]);

    let data: Vec<u8> = (0u8..64).collect();
    assert_eq!(
        encrypt(KEY, &data),
        [
            0x79, 0xc0, 0xcb, 0xac, 0x66, 0x40, 0xdc, 0x40, 0xd8, 0xa7, 0x93, 0xda, 0x6c, 0x80,
            0x7d, 0x28, 0xef, 0xf2, 0x41, 0xbc, 0x7b, 0xee, 0xaf, 0x7e, 0x43, 0xb1, 0x34, 0x1c,
            0x0f, 0x15, 0xca, 0x20, 0xd4, 0x7d, 0x0e, 0x4f, 0x29, 0x9d, 0xfe, 0x3c, 0xe6, 0x35,
            0x76, 0xc3, 0x22, 0x6e, 0x2c, 0x02, 0x82, 0x5d, 0x4f, 0x4b, 0x08, 0x92, 0x8d, 0xae,
            0x63, 0x1e, 0x6f, 0x8b, 0x18, 0x76, 0x0d, 0xa3,
        ]
    );
}

#[test]
fn long_input_round_trips() {
    let data: Vec<u8> = (0u8..=255).cycle().take(1000).collect();
    let encoded = encrypt(KEY, &data);
    assert_eq!(decrypt(KEY, &encoded), data);
}

#[test]
fn different_keys_give_different_results() {
    let plaintext = b"the same data";
    let a = encrypt(b"key number one", plaintext);
    let b = encrypt(b"key number two", plaintext);
    assert_ne!(a, b);
    // Each key decrypts only its own ciphertext back correctly.
    assert_eq!(decrypt(b"key number one", &a), plaintext);
    assert_ne!(decrypt(b"key number two", &a), plaintext);
}

#[test]
fn keys_up_to_the_documented_limit_work() {
    // The original asserts on a key longer than 56 bytes, so 56 is the widest
    // usable key and is also exercised here.
    for len in [1usize, 8, 32, 55, 56] {
        let key = vec![b'k'; len];
        let plaintext = b"payload!!";
        let cyphertext = encrypt(&key, plaintext);
        assert_eq!(decrypt(&key, &cyphertext), plaintext, "key length {len}");
    }
}

#[test]
#[should_panic(expected = "assertion")]
fn a_key_over_the_limit_is_rejected() {
    // The original C++ asserts here too; keeping the assert means a caller that
    // passes an over-long key fails loudly in both languages.
    let _ = encrypt(&vec![b'k'; 80], b"payload!!");
}

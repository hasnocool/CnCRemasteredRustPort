use cnc_base64::{decode, encode};

#[test]
fn rfc4648_vectors() {
    let cases: &[(&[u8], &[u8])] = &[
        (b"f", b"Zg=="),
        (b"fo", b"Zm8="),
        (b"foo", b"Zm9v"),
        (b"foob", b"Zm9vYg=="),
        (b"fooba", b"Zm9vYmE="),
        (b"foobar", b"Zm9vYmFy"),
        (b"Hello, world!", b"SGVsbG8sIHdvcmxkIQ=="),
    ];
    for (plain, encoded) in cases {
        assert_eq!(encode(plain), *encoded, "encode {plain:?}");
        assert_eq!(decode(encoded), *plain, "decode {encoded:?}");
    }
}

#[test]
fn empty_input() {
    assert!(encode(b"").is_empty());
    assert!(decode(b"").is_empty());
}

#[test]
fn round_trip_all_bytes() {
    let data: Vec<u8> = (0u8..=255).collect();
    assert_eq!(decode(&encode(&data)), data);

    // Also round-trip every length in a range that exercises each padding case.
    for len in 1..=64 {
        let data: Vec<u8> = (0..len).map(|i| (i * 37 + 11) as u8).collect();
        assert_eq!(decode(&encode(&data)), data, "len {len}");
    }
}

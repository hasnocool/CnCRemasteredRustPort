use cnc_sha::{digest, Sha1, DIGEST_SIZE};

const EMPTY: &str = "da39a3ee5e6b4b0d3255bfef95601890afd80709";
const ABC: &str = "a9993e364706816aba3e25717850c26c9cd0d89d";
const LONG: &str = "84983e441c3bd26ebaae4aa1f95129e5e54670f1";
const MILLION_A: &str = "34aa973cd4c4daa4f61eeb2bdbad27316534016f";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn rfc3174_test_vectors() {
    // FIPS 180-1 / RFC 3174 test vectors, independent of the CnC source.
    assert_eq!(hex(&digest(b"")), EMPTY);
    assert_eq!(hex(&digest(b"abc")), ABC);
    assert_eq!(
        hex(&digest(
            b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"
        )),
        LONG
    );
}

#[test]
fn million_a() {
    // One million 'a' characters. The original's 64-byte partial-block path is
    // what this exercises; a 32-bit/64-bit width error shows up here.
    let mut sha = Sha1::new();
    let chunk = [b'a'; 1000];
    for _ in 0..1000 {
        sha.update(&chunk);
    }
    assert_eq!(hex(&sha.digest()), MILLION_A);
}

#[test]
fn streaming_matches_one_shot() {
    let data: Vec<u8> = (0u8..=255).cycle().take(5000).collect();
    let one_shot = digest(&data);
    for split in [1usize, 3, 64, 100, 4096] {
        let mut sha = Sha1::new();
        for chunk in data.chunks(split) {
            sha.update(chunk);
        }
        assert_eq!(sha.digest(), one_shot, "chunk size {split}");
    }
}

#[test]
fn digest_is_stable_and_repeatable() {
    let mut sha = Sha1::new();
    sha.update(b"hello");
    let first = sha.digest();
    let second = sha.digest();
    assert_eq!(first, second, "Result() must be idempotent");
    assert_eq!(first.len(), DIGEST_SIZE);
}

#[test]
fn engines_are_independent() {
    let mut a = Sha1::new();
    let mut b = Sha1::new();
    a.update(b"one");
    b.update(b"two");
    assert_ne!(a.digest(), b.digest());
    // Interleaved use must not share state.
    a.update(b"plus");
    assert_eq!(digest(b"oneplus"), a.digest());
}

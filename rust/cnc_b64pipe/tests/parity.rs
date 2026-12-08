use cnc_b64pipe::{Base64Pipe, CodeControl};

/// With nothing linked downstream, `Pipe::Put` still accepts everything (it
/// returns the length when `ChainTo` is null), so the write side of a pipe is
/// observable even without a consumer.
///
/// `Base64Pipe::Put` returns the number of bytes *emitted downstream*, which is
/// the inflated count, not the number accepted.
///
/// The inputs here are arbitrary bytes, not valid Base64, so the emitted counts
/// are whatever the codec produces for them -- the reference values below are
/// checked against the original C++ implementation, not assumed.
#[test]
fn unlinked_accepts_everything() {
    let mut encode = Base64Pipe::new(CodeControl::Encode);
    // 10 bytes -> 3 whole blocks of 3 -> 12 Base64 chars, 1 byte left staged.
    assert_eq!(encode.put(&[1u8, 2, 3, 4, 5, 6, 7, 8, 9, 10]), 12);

    let mut decode = Base64Pipe::new(CodeControl::Decode);
    // 12 bytes are invalid Base64; the decoder emits what it can.
    assert_eq!(decode.put(&[1u8; 12]), 3);
}

/// Flushing after a full block emits nothing further: the block was already
/// emitted by `Put`, and the staging counter is empty.
#[test]
fn flushing_after_a_full_block_emits_nothing() {
    let mut encode = Base64Pipe::new(CodeControl::Encode);
    assert_eq!(encode.put(b"abc"), 4);
    assert_eq!(encode.flush(), 0, "nothing left staged");
    assert_eq!(encode.flush(), 0);
}

/// Writing a partial block does not emit anything downstream yet.
#[test]
fn a_partial_block_waits_for_flush() {
    let mut encode = Base64Pipe::new(CodeControl::Encode);
    assert_eq!(encode.put(b"ab"), 0, "less than 3 bytes stays staged");
    // Flushing it emits the trailing encoded bytes.
    assert_eq!(encode.flush(), 4);
}

/// The chain dispatches virtually: the head's output is fed to the tail's own
/// `Put`, which stages and re-encodes it. This is the behaviour that a static
/// base call would silently drop.
#[test]
fn a_chain_dispatches_to_the_tail_implementation() {
    let mut head = Base64Pipe::new(CodeControl::Encode);
    let mut tail = Base64Pipe::new(CodeControl::Encode);
    head.put_to(&mut tail);
    assert_eq!(head.put(b"abc"), 4, "the whole block is emitted");
    // The tail has those 4 chars staged as *plain* bytes, which is not a whole
    // 3-byte block, so nothing is emitted yet -- and `Flush` drains it.
    assert_eq!(tail.flush(), 4);
}

/// Detaching and re-attaching keeps the segment usable.
#[test]
fn detaching_keeps_accepting() {
    let mut head = Base64Pipe::new(CodeControl::Encode);
    let mut tail = Base64Pipe::new(CodeControl::Encode);
    head.put_to(&mut tail);
    head.put_off();
    assert_eq!(head.put(b"abcdef"), 8);
    assert_eq!(head.flush(), 0);
}

/// Encoding is a real conversion: a long stream yields inflated bytes.
#[test]
fn encoding_inflates() {
    let mut encode = Base64Pipe::new(CodeControl::Encode);
    let data = vec![0xABu8; 300];
    assert_eq!(encode.put(&data), 400, "300 bytes -> 400 Base64 chars");
}

/// The two directions are distinct and both start empty.
#[test]
fn encode_and_decode_are_distinct_directions() {
    let mut encode = Base64Pipe::new(CodeControl::Encode);
    let mut decode = Base64Pipe::new(CodeControl::Decode);
    assert_eq!(encode.put(b"\x01\x02\x03\x04\x05\x06"), 8);
    assert_eq!(decode.put(b"\x01\x02\x03\x04\x05\x06\x07\x08"), 2);
}

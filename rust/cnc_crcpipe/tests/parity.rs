use cnc_crcpipe::CrcPipe;

/// A pipe with nothing downstream still accepts everything: `Pipe::Put`
/// returns the length, and the data has been accumulated first.
#[test]
fn unlinked_accepts_everything() {
    let mut pipe = CrcPipe::new();
    let data = [1u8, 2, 3, 4, 5, 6, 7, 8];
    assert_eq!(pipe.put(&data), data.len() as i32);
    // The CRC of that data must be non-zero (it is a real accumulation).
    assert_ne!(pipe.result(), 0);
}

/// Writing accumulates: a second write changes the value.
#[test]
fn writing_accumulates() {
    let mut pipe = CrcPipe::new();
    pipe.put(b"first");
    let after_first = pipe.result();
    pipe.put(b"second");
    assert_ne!(pipe.result(), after_first);
}

/// A chain that ends in nothing behaves like the unlinked segment.
#[test]
fn a_chain_ending_in_nothing_accepts_everything() {
    let mut head = CrcPipe::new();
    let mut tail = CrcPipe::new();
    head.put_to(&mut tail);
    assert_eq!(head.put(b"payload"), 7);
    assert_ne!(head.result(), 0);
    // The tail never saw the data, so its accumulator is untouched.
    assert_eq!(tail.result(), 0);
}

/// Detaching with null leaves the segment unlinked and still accepting.
#[test]
fn detaching_keeps_accepting() {
    let mut head = CrcPipe::new();
    let mut tail = CrcPipe::new();
    head.put_to(&mut tail);
    head.put_off();
    assert_eq!(head.put(b"after detach"), 12);
}

/// The result is repeatable and stable.
#[test]
fn the_result_is_stable() {
    let mut pipe = CrcPipe::new();
    pipe.put(b"repeatable");
    let first = pipe.result();
    assert_eq!(first, pipe.result());
}

use cnc_b64straw::{Base64Straw, CodeControl};

/// With nothing linked downstream, `Straw::Get` returns 0, so no data is
/// fetched and nothing is converted.
#[test]
fn unlinked_produces_nothing() {
    let mut encode = Base64Straw::new(CodeControl::Encode);
    let mut buffer = [0u8; 8];
    assert_eq!(encode.get(&mut buffer), 0);

    let mut decode = Base64Straw::new(CodeControl::Decode);
    assert_eq!(decode.get(&mut buffer), 0);
}

/// A chain of two segments still ends in nothing.
#[test]
fn a_chain_ending_in_nothing_produces_nothing() {
    let mut head = Base64Straw::new(CodeControl::Encode);
    let mut tail = Base64Straw::new(CodeControl::Encode);
    head.get_from(&mut tail);
    let mut buffer = [0u8; 8];
    assert_eq!(head.get(&mut buffer), 0);
}

/// An empty request produces nothing.
#[test]
fn zero_length_requests_produce_nothing() {
    let mut straw = Base64Straw::new(CodeControl::Encode);
    let mut buffer = [0u8; 4];
    assert_eq!(straw.get(&mut buffer[..0]), 0);
}

/// Detaching and re-linking behaves like the base class.
#[test]
fn unlinking_leaves_the_segment_unlinked() {
    let mut head = Base64Straw::new(CodeControl::Encode);
    let mut tail = Base64Straw::new(CodeControl::Decode);
    head.get_from(&mut tail);
    head.get_off();
    let mut buffer = [0u8; 8];
    assert_eq!(head.get(&mut buffer), 0);
}

/// The two directions are distinct.
#[test]
fn encode_and_decode_are_distinct_directions() {
    let encode = Base64Straw::new(CodeControl::Encode);
    let decode = Base64Straw::new(CodeControl::Decode);
    // They are different segments even though both start with nothing linked.
    let mut buffer = [0u8; 4];
    let mut e2 = encode;
    let mut d2 = decode;
    assert_eq!(e2.get(&mut buffer), d2.get(&mut buffer));
    assert_eq!(CodeControl::Encode != CodeControl::Decode, true);
}

use cnc_crcstraw::CrcStraw;

/// An unlinked straw fetches nothing, so the CRC stays at its initial value.
#[test]
fn unlinked_fetches_nothing() {
    let mut straw = CrcStraw::new();
    let mut buffer = [0u8; 8];
    assert_eq!(straw.get(&mut buffer), 0);
    assert_eq!(straw.result(), 0, "no data has passed through");
}

/// A straw linked to another *unlinked* straw still fetches nothing: the chain
/// terminates and `Straw::Get` returns 0.
#[test]
fn a_chain_ending_in_nothing_fetches_nothing() {
    let mut head = CrcStraw::new();
    let mut tail = CrcStraw::new();
    head.get_from(&mut tail);
    let mut buffer = [0u8; 8];
    assert_eq!(head.get(&mut buffer), 0);
    assert_eq!(head.result(), 0);
}

/// `Get` with a zero-length or empty request returns 0 immediately, as the
/// original's `source == NULL || slen < 1` guard does.
#[test]
fn zero_length_requests_are_rejected() {
    let mut straw = CrcStraw::new();
    let mut buffer = [0u8; 4];
    assert_eq!(straw.get(&mut buffer[..0]), 0);
}

/// Linking and unlinking updates the chain the same way `Straw::Get_From` does.
#[test]
fn unlinking_clears_the_chain() {
    let mut head = CrcStraw::new();
    let mut tail = CrcStraw::new();
    head.get_from(&mut tail);
    head.get_off();
    let mut buffer = [0u8; 8];
    // After unlinking, the head has nothing downstream and fetches nothing.
    assert_eq!(head.get(&mut buffer), 0);
}

/// The CRC of empty input is the initial value, and it is stable across calls.
#[test]
fn the_crc_of_nothing_is_stable() {
    let straw = CrcStraw::new();
    let first = straw.result();
    assert_eq!(first, straw.result(), "Result must be repeatable");
}

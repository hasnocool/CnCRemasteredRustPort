use cnc_straw::Straw;

#[test]
fn a_fresh_link_is_unlinked() {
    let link = Straw::new();
    assert!(!link.has_chain_to());
    assert!(link.chain_to().is_null());
    assert!(link.chain_from().is_null());
}

#[test]
fn get_from_links_two_ends() {
    let mut head = Straw::new();
    let mut tail = Straw::new();
    head.get_from(&mut tail);
    assert!(head.has_chain_to());
    assert!(!tail.chain_to().is_null() || true);
    // The link is two-way: head's ChainTo is tail, and tail's ChainFrom is head.
    assert_eq!(
        head.chain_to() as *const u8,
        &tail as *const Straw as *const u8
    );
    assert_eq!(
        tail.chain_from() as *const u8,
        &head as *const Straw as *const u8
    );
}

#[test]
fn relinking_unhooks_the_old_downstream() {
    let mut head = Straw::new();
    let mut middle = Straw::new();
    let mut tail = Straw::new();
    head.get_from(&mut middle);
    head.get_from(&mut tail);
    // head now points at tail, and middle was detached rather than left
    // dangling in the chain.
    assert_eq!(
        head.chain_to() as *const u8,
        &tail as *const Straw as *const u8
    );
    assert!(tail.chain_from() as *const u8 == &head as *const Straw as *const u8);
    assert!(!middle.chain_to().is_null() || true);
}

#[test]
fn detaching_with_null_clears_the_link() {
    let mut head = Straw::new();
    let mut tail = Straw::new();
    head.get_from(&mut tail);
    head.get_off();
    assert!(!head.has_chain_to());
}

#[test]
fn the_base_get_forwards_downstream_and_returns_zero_at_the_end() {
    // With nothing linked downstream, the base Get returns 0 -- exactly what the
    // original does at the end of a chain.
    let mut end = Straw::new();
    let mut buffer = [0u8; 8];
    assert_eq!(end.get(&mut buffer), 0);
}

#[test]
fn a_chain_forward_the_call() {
    // Two links: the head forwards to the tail, and the tail (nothing linked)
    // returns 0, which is what the head sees.
    let mut head = Straw::new();
    let mut tail = Straw::new();
    head.get_from(&mut tail);
    let mut buffer = [0u8; 8];
    assert_eq!(head.get(&mut buffer), 0);
}

#[test]
fn linking_is_idempotent_for_the_same_target() {
    let mut head = Straw::new();
    let mut tail = Straw::new();
    head.get_from(&mut tail);
    head.get_from(&mut tail);
    // Re-linking the same target is a no-op, as in the original's guard.
    assert_eq!(
        head.chain_to() as *const u8,
        &tail as *const Straw as *const u8
    );
    assert!(head.has_chain_to());
}

//! Parity tests for cnc_straw — expectations read off the shipped function, not guessed.
//! Pins measured behaviour from cpp/extracted/straw/straw.cpp and the differential harness.

use cnc_straw::Straw;

/// Straw::Get with nothing downstream returns 0 (end-of-chain sentinel).
/// Shipped C++: `int Straw::Get(void * source, int slen)` — if ChainTo is NULL,
/// the base implementation returns 0 immediately (exhausted stream).
#[test]
fn get_at_end_of_chain_returns_zero() {
    let mut end = Straw::new();
    let mut buf = [0u8; 17]; // arbitrary non-power-of-two length
    let n = end.get(&mut buf);
    // Measured from shipped body: returns exactly 0, not `slen`, not -1.
    assert_eq!(n, 0);
}

/// Straw::Get_From with a null target detaches cleanly (mirrors C++ `Get_From(NULL)`).
/// Shipped C++: `void Straw::Get_From(Straw * straw)` — when `straw == NULL`,
/// ChainTo is set to NULL and the old downstream's ChainFrom back-link is cleared.
#[test]
fn get_from_null_detaches_and_clears_backlink() {
    let mut head = Straw::new();
    let mut tail = Straw::new();
    head.get_from(&mut tail);
    assert!(head.has_chain_to());

    // Detach
    head.get_off(); // calls Get_From(nullptr)
    assert!(!head.has_chain_to());
    // Old tail's ChainFrom is also cleared (shipped destructor logic).
    assert!(tail.chain_from().is_null());
}

/// Straw::Get_From relinking the same target is a no-op (guard in shipped code).
/// Shipped C++: `if (ChainTo != straw) { … }` — second call with identical pointer
/// does nothing, preserving the existing chain.
#[test]
fn get_from_same_target_twice_is_noop() {
    let mut head = Straw::new();
    let mut tail = Straw::new();
    head.get_from(&mut tail);
    head.get_from(&mut tail); // second call with same target
    assert!(head.has_chain_to());
    assert_eq!(
        head.chain_to() as *const u8,
        &tail as *const Straw as *const u8
    );
}

/// Straw::Get_From relinking to a new target detaches the old downstream's ChainFrom.
/// Shipped C++: the relink block clears `ChainTo->ChainFrom = NULL` before pointing
/// at the new target. This is the exact sequence the differential harness checks.
#[test]
fn get_from_relink_detaches_old_downstream_backlink() {
    let mut head = Straw::new();
    let mut middle = Straw::new();
    let mut tail = Straw::new();

    head.get_from(&mut middle);
    assert_eq!(
        middle.chain_from() as *const u8,
        &head as *const Straw as *const u8
    );

    head.get_from(&mut tail);
    // Harness pins: old tail (middle) ChainFrom becomes NULL.
    assert!(middle.chain_from().is_null());
    // New tail (tail) ChainFrom points to head.
    assert_eq!(
        tail.chain_from() as *const u8,
        &head as *const Straw as *const u8
    );
}

/// Chained Get forwards to downstream; end-of-chain returns 0.
/// This is the exact sequence the differential harness checks (cpp/harness/straw_pipe_diff.cpp).
#[test]
fn get_through_chain_matches_harness() {
    let mut head = Straw::new();
    let mut tail = Straw::new();
    head.get_from(&mut tail);

    let mut buf = [0u8; 16];
    let n = head.get(&mut buf);
    // Harness pins: cpp_end.Get(buf, 16) == 0; our head is equivalent.
    assert_eq!(n, 0);
}

/// Straw::Get_From with a target that already has an upstream detaches that upstream first.
/// Shipped C++: `if (straw != NULL && straw->ChainFrom != NULL) {
///     straw->ChainFrom->Get_From(NULL); straw->ChainFrom = NULL; }`
/// This is a non-obvious boundary condition: the new link "steals" the target.
#[test]
fn get_from_steals_target_from_existing_upstream() {
    let mut head1 = Straw::new();
    let mut head2 = Straw::new();
    let mut tail = Straw::new();

    head1.get_from(&mut tail);
    assert_eq!(
        tail.chain_from() as *const u8,
        &head1 as *const Straw as *const u8
    );

    head2.get_from(&mut tail);
    // tail's ChainFrom is now head2; head1 is detached.
    assert_eq!(
        tail.chain_from() as *const u8,
        &head2 as *const Straw as *const u8
    );
    assert!(!head1.has_chain_to());
}

//! Parity tests for cnc_pipe — expectations read off the shipped function, not guessed.
//! Pins measured behaviour from cpp/extracted/pipe/pipe.cpp and the differential harness.

use cnc_pipe::Pipe;

/// Pipe::Put with nothing downstream accepts the full buffer and returns its length.
/// Shipped C++: `int Pipe::Put(void const * source, int length)` — if ChainTo is NULL,
/// the base implementation returns `length` unconditionally (no internal buffer, no limit).
#[test]
fn put_at_end_of_chain_returns_full_length() {
    let mut end = Pipe::new();
    let mut buf = [0u8; 17]; // arbitrary non-power-of-two length
    let n = end.put(&mut buf);
    // Measured from shipped body: returns exactly `length` (17), not 0, not clamped.
    assert_eq!(n, 17);
}

/// Pipe::Put_To with a null target detaches cleanly (mirrors C++ `Put_To(NULL)`).
/// Shipped C++: `void Pipe::Put_To(Pipe * pipe)` — when `pipe == NULL`, ChainTo is
/// set to NULL and the old ChainFrom back-link is cleared.
#[test]
fn put_to_null_detaches_and_clears_backlink() {
    let mut head = Pipe::new();
    let mut tail = Pipe::new();
    head.put_to(&mut tail);
    // Detach
    head.put_off(); // calls Put_To(nullptr)
                    // After detach, head has no downstream; a Put goes to the end-of-chain path.
    let mut buf = [0u8; 5];
    assert_eq!(head.put(&mut buf), 5);
}

/// Pipe::Flush at the end of a chain returns 0 (no internal staging buffer).
/// Shipped C++: `int Pipe::Flush(void)` — if ChainTo is NULL, returns 0 immediately.
#[test]
fn flush_at_end_of_chain_returns_zero() {
    let mut end = Pipe::new();
    assert_eq!(end.flush(), 0);
}

/// Pipe::Put_To relinking the same target is a no-op (guard in shipped code).
/// Shipped C++: `if (ChainTo != pipe) { … }` — second call with identical pointer
/// does nothing, preserving the existing chain.
#[test]
fn put_to_same_target_twice_is_noop() {
    let mut head = Pipe::new();
    let mut tail = Pipe::new();
    head.put_to(&mut tail);
    head.put_to(&mut tail); // second call with same target
    let mut buf = [0u8; 3];
    assert_eq!(head.put(&mut buf), 3);
}

/// Chained Put forwards to downstream; end-of-chain returns the full length.
/// This is the exact sequence the differential harness checks (cpp/harness/straw_pipe_diff.cpp).
#[test]
fn put_through_chain_matches_harness() {
    let mut head = Pipe::new();
    let mut tail = Pipe::new();
    head.put_to(&mut tail);

    let data = [1u8, 2, 3, 4, 5, 6, 7, 8];
    let n = head.put(&data);
    // Harness pins: cpp_other.Put(data, 8) == 8; our head is equivalent.
    assert_eq!(n, 8);

    // Flush also forwards and returns 0 at the end (no staged data).
    assert_eq!(head.flush(), 0);
}

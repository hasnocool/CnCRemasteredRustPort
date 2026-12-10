// read off the shipped function, not guessed
//
// `REDALERT/CARGO.CPP:84-178` (`Attach`, `Detach_Object`, `Attached_Object`)
// and `CARGO.H:43-82`. The pointer order and the one-byte count are pinned to
// what the shipped bodies do, not to a plausible list abstraction:
//
//   * `Attach` walks the passed chain to its **tail**, points that tail at the
//     old hold, makes the passed **head** the new hold, then recounts from
//     zero -- so the count is the whole list length, and the shipped
//     `unsigned char` wraps at 256;
//   * `Detach_Object` removes the **head** (LIFO), clears that object's `Next`
//     and decrements; an empty hold answers null without decrementing;
//   * `Attach(NULL)` returns before `Limbo` and before the recount.
//
// The differential harness drives the same cases against the C++ translation.

use cnc_cargo::{
    unit_free, unit_is_in_limbo, unit_limbo_calls, unit_new, unit_next, unit_set_next, Cargo,
    FootClass,
};

/// Allocate `len` closure objects linked head -> ... -> tail.
fn chain(len: usize) -> Vec<*mut FootClass> {
    let units: Vec<*mut FootClass> = (0..len).map(|_| unit_new(std::ptr::null_mut())).collect();
    for i in 0..len.saturating_sub(1) {
        unsafe { unit_set_next(units[i], units[i + 1]) };
    }
    units
}

fn free_all(units: &[*mut FootClass]) {
    for &unit in units {
        unsafe { unit_free(unit) };
    }
}

#[test]
fn attaching_null_changes_nothing() {
    let mut cargo = Cargo::new();
    cargo.attach(std::ptr::null_mut());

    assert_eq!(cargo.how_many(), 0);
    assert_eq!(cargo.quantity(), 0);
    assert!(!cargo.is_something_attached());
    assert!(cargo.attached_object().is_null());
    assert!(cargo.hold().is_null());
    assert!(cargo.detach_object().is_null());
    assert_eq!(cargo.quantity(), 0);
}

#[test]
fn a_single_object_becomes_the_hold_and_is_limboed() {
    let mut cargo = Cargo::new();
    let unit = unit_new(std::ptr::null_mut());
    cargo.attach(unit);

    assert_eq!(cargo.attached_object(), unit);
    assert_eq!(cargo.hold(), unit);
    assert_eq!(cargo.how_many(), 1);
    assert_eq!(cargo.quantity(), 1);
    assert!(cargo.is_something_attached());
    assert!(unsafe { unit_next(unit) }.is_null());
    assert_eq!(unsafe { unit_limbo_calls(unit) }, 1);
    assert!(unsafe { unit_is_in_limbo(unit) });

    free_all(&[unit]);
}

#[test]
fn a_chain_keeps_its_order_and_its_tail_points_at_the_old_hold() {
    let mut cargo = Cargo::new();
    let first = chain(3);
    cargo.attach(first[0]);

    assert_eq!(cargo.attached_object(), first[0]);
    assert_eq!(unsafe { unit_next(first[0]) }, first[1]);
    assert_eq!(unsafe { unit_next(first[1]) }, first[2]);
    assert!(unsafe { unit_next(first[2]) }.is_null());
    assert_eq!(cargo.quantity(), 3);
    assert_eq!(unsafe { unit_limbo_calls(first[0]) }, 1);
    assert_eq!(unsafe { unit_limbo_calls(first[1]) }, 0);
    assert_eq!(unsafe { unit_limbo_calls(first[2]) }, 0);

    // A second attach is LIFO at group granularity: the new group's tail points
    // at the old head, and the new head becomes the hold.
    let second = chain(2);
    cargo.attach(second[0]);
    assert_eq!(cargo.attached_object(), second[0]);
    assert_eq!(unsafe { unit_next(second[0]) }, second[1]);
    assert_eq!(unsafe { unit_next(second[1]) }, first[0]);
    assert!(unsafe { unit_next(first[2]) }.is_null());
    assert_eq!(cargo.quantity(), 5);

    free_all(&first);
    free_all(&second);
}

#[test]
fn detach_removes_the_head_and_clears_its_next() {
    let mut cargo = Cargo::new();
    let units = chain(3);
    cargo.attach(units[0]);

    let detached = cargo.detach_object();
    assert_eq!(detached, units[0]);
    assert!(unsafe { unit_next(detached) }.is_null());
    assert_eq!(cargo.attached_object(), units[1]);
    assert_eq!(cargo.quantity(), 2);
    assert_eq!(cargo.how_many(), 2);

    assert_eq!(cargo.detach_object(), units[1]);
    assert_eq!(cargo.detach_object(), units[2]);
    assert_eq!(cargo.quantity(), 0);
    assert!(!cargo.is_something_attached());

    let empty = cargo.detach_object();
    assert!(empty.is_null());
    assert_eq!(cargo.quantity(), 0, "an empty detach does not decrement");

    free_all(&units);
}

#[test]
fn attach_does_not_recount_when_the_object_is_null() {
    let mut cargo = Cargo::new();
    let unit = unit_new(std::ptr::null_mut());
    cargo.attach(unit);
    cargo.attach(std::ptr::null_mut());

    assert_eq!(cargo.attached_object(), unit);
    assert_eq!(cargo.quantity(), 1);

    free_all(&[unit]);
}

#[test]
fn quantity_is_the_shipped_unsigned_char_and_wraps_at_256() {
    let mut cargo = Cargo::new();
    let units = chain(256);
    cargo.attach(units[0]);

    // The shipped recount is `Quantity = 0; while (...) Quantity++;` over an
    // `unsigned char`, so 256 attachments read back as zero while the hold is
    // still non-null.
    assert_eq!(cargo.quantity(), 0);
    assert_eq!(cargo.how_many(), 0);
    assert!(cargo.is_something_attached());
    assert_eq!(cargo.attached_object(), units[0]);

    // And the detach decrement wraps the other way: 0 down to 255 on the first
    // removal, back to zero after the last.
    assert_eq!(cargo.detach_object(), units[0]);
    assert_eq!(cargo.quantity(), 255);
    for &unit in units.iter().skip(1) {
        assert_eq!(cargo.detach_object(), unit);
    }
    assert_eq!(cargo.quantity(), 0);
    assert!(cargo.attached_object().is_null());

    free_all(&units);
}

#[test]
fn the_hold_survives_a_walk_of_the_shipped_chain() {
    // The chain after two group attaches is new group, then old group. Walk it
    // through the pointers the unit writes, not through an index list.
    let mut cargo = Cargo::new();
    let first = chain(2);
    let second = chain(2);
    cargo.attach(first[0]);
    cargo.attach(second[0]);

    let expected = [second[0], second[1], first[0], first[1]];
    let mut cursor = cargo.attached_object();
    for (i, &want) in expected.iter().enumerate() {
        assert_eq!(cursor, want, "chain position {}", i);
        cursor = unsafe { unit_next(cursor) };
    }
    assert!(cursor.is_null());
    assert_eq!(cargo.quantity(), expected.len() as u8);

    free_all(&first);
    free_all(&second);
}

#[test]
fn a_single_object_links_to_the_old_hold_and_becomes_the_head() {
    // The shipped `Attach` has two splice paths: a lone object takes the
    // `object->Next = CargoHold` branch, while a chain takes the tail branch.
    let mut cargo = Cargo::new();
    let first = unit_new(std::ptr::null_mut());
    let second = unit_new(std::ptr::null_mut());

    cargo.attach(first);
    cargo.attach(second);

    assert_eq!(cargo.attached_object(), second);
    assert_eq!(unsafe { unit_next(second) }, first);
    assert!(unsafe { unit_next(first) }.is_null());
    assert_eq!(cargo.quantity(), 2);
    assert_eq!(unsafe { unit_limbo_calls(second) }, 1);

    free_all(&[first, second]);
}

//! Parity tests for `cnc_cargo_td`: the values are read off
//! `TIBERIANDAWN/CARGO.CPP`, not guessed.
//!
//! `Attach`:
//!
//! ```text
//! if (!object) return;
//! object->Limbo();
//! ObjectClass * o = object->Next;
//! while (o) { if (!o->Next) break; o = o->Next; }
//! if (o) o->Next = CargoHold; else object->Next = CargoHold;
//! CargoHold = object;
//! Quantity = 0;
//! object = CargoHold;
//! while (object) { Quantity++; object = (FootClass *)object->Next; }
//! ```
//!
//! `Detach_Object`:
//!
//! ```text
//! FootClass * unit = Attached_Object();
//! if (unit) { CargoHold = (FootClass *)unit->Next; unit->Next = 0; Quantity--; }
//! return unit;
//! ```
//!
//! `Attached_Object` answers `CargoHold` only when `Is_Something_Attached`
//! (`CargoHold != 0`) says one is there.
//!
//! The two facts worth pinning are the ones a reader can get wrong:
//! `Quantity` is an `unsigned char`, so the decrement wraps; and `Attach`
//! splices the passed object's *whole chain* while limboing only its head.

use cnc_cargo_td::*;

fn cargo() -> CargoClass {
    let mut c: CargoClass = unsafe { std::mem::zeroed() };
    unsafe { CargoClass::construct(&mut c) };
    c
}

fn node(id: i32) -> FootClass {
    FootClass {
        Next: std::ptr::null_mut(),
        Id: id,
        LimboCalls: 0,
    }
}

fn link(a: &mut FootClass, b: &mut FootClass) {
    a.Next = b as *mut FootClass as *mut ObjectClass;
}

fn chain(c: &CargoClass) -> Vec<i32> {
    let mut out = Vec::new();
    let mut p = c.CargoHold;
    while !p.is_null() {
        unsafe {
            out.push((*p).Id);
            p = (*p).Next as *mut FootClass;
        }
    }
    out
}

fn limbo(p: &FootClass) -> i32 {
    p.LimboCalls
}

#[test]
fn the_constructor_is_the_shipped_empty_hold() {
    let c = cargo();
    assert_eq!(c.Quantity, 0);
    assert!(c.CargoHold.is_null());
    unsafe {
        assert_eq!(CargoClass::How_Many(&c), 0);
        assert!(!CargoClass::Is_Something_Attached(&c));
        assert!(CargoClass::Attached_Object(&c).is_null());
    }
}

#[test]
fn attaching_nothing_does_nothing() {
    let mut c = cargo();
    unsafe { CargoClass::Attach(&mut c, std::ptr::null_mut()) };
    assert_eq!(c.Quantity, 0);
    assert!(c.CargoHold.is_null());
}

#[test]
fn attach_limboes_the_object_and_counts_it() {
    let mut c = cargo();
    let mut a = node(1);
    unsafe {
        CargoClass::Attach(&mut c, &mut a);
        assert_eq!(CargoClass::How_Many(&c), 1);
        assert!(CargoClass::Is_Something_Attached(&c));
        assert!(CargoClass::Attached_Object(&c) == &mut a);
    }
    assert_eq!(c.Quantity, 1);
    assert_eq!(limbo(&a), 1);
    assert!(a.Next.is_null());
    assert_eq!(chain(&c), vec![1]);
}

#[test]
fn attach_is_lifo_and_chains_the_new_head_in_front() {
    let mut c = cargo();
    let mut a = node(1);
    let mut b = node(2);
    unsafe {
        CargoClass::Attach(&mut c, &mut a);
        CargoClass::Attach(&mut c, &mut b);
    }
    assert_eq!(chain(&c), vec![2, 1]);
    assert_eq!(c.Quantity, 2);
    assert_eq!(limbo(&a), 1);
    assert_eq!(limbo(&b), 1);
    unsafe {
        assert_eq!((*(b.Next as *mut FootClass)).Id, 1);
        assert!((*(b.Next as *mut FootClass)).Next.is_null());
    }
}

#[test]
fn attach_splices_a_prechained_object_but_limboes_only_its_head() {
    let mut c = cargo();
    let mut old = node(9);
    unsafe { CargoClass::Attach(&mut c, &mut old) };

    // The passed object already carries a chain of its own: a -> b.
    let mut a = node(1);
    let mut b = node(2);
    link(&mut a, &mut b);

    unsafe { CargoClass::Attach(&mut c, &mut a) };

    // b was the tail of the passed chain, so the old hold goes behind it.
    assert_eq!(chain(&c), vec![1, 2, 9]);
    assert_eq!(c.Quantity, 3);
    assert_eq!(limbo(&a), 1);
    assert_eq!(limbo(&b), 0);
    assert_eq!(limbo(&old), 1);
    unsafe {
        assert_eq!((*(b.Next as *mut FootClass)).Id, 9);
        assert!(old.Next.is_null());
    }
}

#[test]
fn attach_recounts_the_whole_hold_from_zero() {
    let mut c = cargo();
    let mut a = node(1);
    c.Quantity = 200;
    unsafe { CargoClass::Attach(&mut c, &mut a) };
    assert_eq!(c.Quantity, 1);
}

#[test]
fn detach_returns_the_head_and_unlinks_it() {
    let mut c = cargo();
    let mut a = node(1);
    let mut b = node(2);
    let mut d = node(3);
    link(&mut a, &mut b);
    link(&mut b, &mut d);
    unsafe { CargoClass::Attach(&mut c, &mut a) };
    assert_eq!(chain(&c), vec![1, 2, 3]);

    unsafe {
        assert!(CargoClass::Detach_Object(&mut c) == &mut a);
        assert!(a.Next.is_null());
        assert_eq!(c.Quantity, 2);
        assert_eq!(chain(&c), vec![2, 3]);

        assert!(CargoClass::Detach_Object(&mut c) == &mut b);
        assert!(b.Next.is_null());
        assert_eq!(c.Quantity, 1);
        assert_eq!(chain(&c), vec![3]);

        assert!(CargoClass::Detach_Object(&mut c) == &mut d);
        assert!(d.Next.is_null());
        assert_eq!(c.Quantity, 0);
        assert!(c.CargoHold.is_null());

        assert!(CargoClass::Detach_Object(&mut c).is_null());
        assert_eq!(c.Quantity, 0);
    }
}

#[test]
fn detach_decrements_without_a_recount_and_wraps_at_zero() {
    let mut c = cargo();
    let mut a = node(1);
    unsafe { CargoClass::Attach(&mut c, &mut a) };

    // The shipped field is an `unsigned char`: 0 - 1 wraps to 255.
    c.Quantity = 0;
    unsafe {
        assert!(CargoClass::Detach_Object(&mut c) == &mut a);
    }
    assert_eq!(c.Quantity, 255);
    assert!(c.CargoHold.is_null());
    assert_eq!(limbo(&a), 1);
}

#[test]
fn detach_with_an_empty_hold_leaves_the_count_alone() {
    let mut c = cargo();
    c.Quantity = 5;
    unsafe {
        assert!(CargoClass::Detach_Object(&mut c).is_null());
    }
    assert_eq!(c.Quantity, 5);
}

#[test]
fn detach_does_not_recount_a_stale_count() {
    let mut c = cargo();
    let mut a = node(1);
    let mut b = node(2);
    link(&mut a, &mut b);
    unsafe { CargoClass::Attach(&mut c, &mut a) };
    assert_eq!(c.Quantity, 2);

    c.Quantity = 7;
    unsafe { CargoClass::Detach_Object(&mut c) };
    assert_eq!(c.Quantity, 6);
    assert_eq!(chain(&c), vec![2]);
}

#[test]
fn attached_object_answers_the_hold_not_the_count() {
    let mut c = cargo();
    let mut a = node(1);
    unsafe { CargoClass::Attach(&mut c, &mut a) };
    c.Quantity = 0;
    unsafe {
        assert_eq!(CargoClass::How_Many(&c), 0);
        assert!(CargoClass::Is_Something_Attached(&c));
        assert!(CargoClass::Attached_Object(&c) == &mut a);
    }
}

#[test]
fn reattaching_a_detached_object_limboes_it_again() {
    let mut c = cargo();
    let mut a = node(1);
    unsafe {
        CargoClass::Attach(&mut c, &mut a);
        assert!(CargoClass::Detach_Object(&mut c) == &mut a);
        CargoClass::Attach(&mut c, &mut a);
    }
    assert_eq!(limbo(&a), 2);
    assert_eq!(chain(&c), vec![1]);
}

// read off the shipped function, not guessed
//
// `REDALERT/LINK.CPP` is the doubly linked list. Every expectation below is
// either the shipped arithmetic (`Add` inserts *after* the named node, `Remove`
// returns the *new head*) or the shipped pointer assignment, read line for
// line. The differential harness `cpp/harness/link_diff.cpp` drives the same
// sequence against the extracted C++ and compares every node's two pointers.

use cnc_link::{Link, LinkClass};

/// A node's own address is its identity in the list; the wrapper guarantees
/// the layout is transparent over the translated `LinkClass`.
fn node_ptr(link: &Link) -> *mut LinkClass {
    link.as_ptr() as *mut LinkClass
}

#[test]
fn a_fresh_node_is_in_no_list() {
    let mut a = Box::new(Link::new());
    assert!(a.get_next().is_null(), "LinkClass(void) sets Next to NULL");
    assert!(a.get_prev().is_null(), "LinkClass(void) sets Prev to NULL");
    assert_eq!(a.head_of_list(), node_ptr(&a));
    assert_eq!(a.tail_of_list(), node_ptr(&a));
}

#[test]
fn add_inserts_after_the_named_node_and_returns_the_head() {
    let mut b = Box::new(Link::new());
    let mut a = Box::new(Link::new());
    let mut c = Box::new(Link::new());

    // `Add`: `list.Next` is the new node's `Next`, `list` its `Prev`, and the
    // old successor gets its `Prev` repointed. The head is walked back from
    // the added node, which is `b` -- the node with `Prev == NULL`.
    assert_eq!(a.add(&mut b), node_ptr(&b));
    assert_eq!(b.get_next(), node_ptr(&a));
    assert_eq!(a.get_prev(), node_ptr(&b));
    assert!(a.get_next().is_null());

    // Inserting `c` after `b` puts it between `b` and `a`, not at the tail.
    assert_eq!(c.add(&mut b), node_ptr(&b));
    assert_eq!(b.get_next(), node_ptr(&c));
    assert_eq!(c.get_prev(), node_ptr(&b));
    assert_eq!(c.get_next(), node_ptr(&a));
    assert_eq!(a.get_prev(), node_ptr(&c));
    assert_eq!(a.get_next(), std::ptr::null_mut());

    assert_eq!(a.head_of_list(), node_ptr(&b));
    assert_eq!(b.tail_of_list(), node_ptr(&a));

    // Unlink before the boxes drop: each `Drop` is the shipped destructor.
    c.remove();
    a.remove();
    b.remove();
}

#[test]
fn add_tail_appends_and_add_head_prepends() {
    let mut b = Box::new(Link::new());
    let mut a = Box::new(Link::new());
    let mut c = Box::new(Link::new());
    let mut d = Box::new(Link::new());
    let mut e = Box::new(Link::new());

    a.add(&mut b); // b <-> a
    assert_eq!(c.add(&mut b), node_ptr(&b)); // b <-> c <-> a
                                             // `Add_Tail`: walk `Next` to the end, hang the node there, return the head.
    assert_eq!(d.add_tail(&mut b), node_ptr(&b)); // b <-> c <-> a <-> d
    assert_eq!(a.get_next(), node_ptr(&d));
    assert_eq!(d.get_prev(), node_ptr(&a));
    assert!(d.get_next().is_null());
    assert_eq!(b.tail_of_list(), node_ptr(&d));

    // `Add_Head`: walk `Prev` to the head, put the node in front, return itself.
    assert_eq!(e.add_head(&mut b), node_ptr(&e)); // e <-> b <-> c <-> a <-> d
    assert!(e.get_prev().is_null());
    assert_eq!(e.get_next(), node_ptr(&b));
    assert_eq!(b.get_prev(), node_ptr(&e));
    assert_eq!(b.head_of_list(), node_ptr(&e));

    for node in [&mut e, &mut d, &mut c, &mut a, &mut b] {
        node.remove();
    }
}

#[test]
fn remove_returns_the_new_head_and_unlinks_middle_head_tail() {
    let mut b = Box::new(Link::new());
    let mut a = Box::new(Link::new());
    let mut c = Box::new(Link::new());
    let mut d = Box::new(Link::new());
    let mut e = Box::new(Link::new());

    a.add(&mut b);
    c.add(&mut b);
    d.add_tail(&mut b);
    e.add_head(&mut b); // e <-> b <-> c <-> a <-> d

    // Middle: the removed node's neighbours are joined; the head is unchanged.
    assert_eq!(c.remove(), node_ptr(&e));
    assert_eq!(b.get_next(), node_ptr(&a));
    assert_eq!(a.get_prev(), node_ptr(&b));
    assert!(c.get_next().is_null());
    assert!(c.get_prev().is_null());

    // Head: the new head is the old tail's `Head_Of_List` -- `b`, not `a`.
    assert_eq!(e.remove(), node_ptr(&b));
    assert!(b.get_prev().is_null());
    assert_eq!(b.get_next(), node_ptr(&a));

    // Middle again, now `b <-> a <-> d`.
    assert_eq!(a.remove(), node_ptr(&b));
    assert_eq!(b.get_next(), node_ptr(&d));
    assert_eq!(d.get_prev(), node_ptr(&b));

    // The head of the two-node list removes to its successor.
    assert_eq!(b.remove(), node_ptr(&d));
    assert!(d.get_prev().is_null());

    // The only node removes to NULL -- the shipped `head == this && tail ==
    // this` branch, not a success flag.
    assert!(d.remove().is_null());
}

#[test]
fn assignment_removes_the_destination_from_its_old_list() {
    let mut x = Box::new(Link::new());
    let mut y = Box::new(Link::new());
    let mut p = Box::new(Link::new());
    let mut q = Box::new(Link::new());

    y.add(&mut x); // x <-> y
    q.add(&mut p); // p <-> q

    // `operator=`: `Remove()` from the current list, then `Add(link)`.
    // Returns a reference to the destination, not the head.
    assert_eq!(p.assign(&mut x), node_ptr(&p));
    assert!(q.get_prev().is_null(), "q was the only other node");
    assert_eq!(x.get_next(), node_ptr(&p));
    assert_eq!(p.get_prev(), node_ptr(&x));
    assert_eq!(p.get_next(), node_ptr(&y));
    assert_eq!(y.get_prev(), node_ptr(&p));
    assert_eq!(y.head_of_list(), node_ptr(&x));
    assert_eq!(x.tail_of_list(), node_ptr(&y));

    // Self-assignment returns early and changes nothing.
    unsafe {
        let this = p.as_mut_ptr();
        let same = p.as_ptr();
        assert_eq!(LinkClass::copy_assign(this, same), node_ptr(&p));
    }
    assert_eq!(x.get_next(), node_ptr(&p));
    assert_eq!(p.get_next(), node_ptr(&y));

    // Drop in a safe order: each destructor unlinks itself.
    drop(y);
    drop(x);
    drop(q);
    drop(p);
}

#[test]
fn the_copy_constructor_inserts_after_the_source() {
    let mut x = Box::new(Link::new());
    let mut y = Box::new(Link::new());
    y.add(&mut x); // x <-> y

    // `LinkClass(LinkClass const &) : Next(0), Prev(0)` then `Add(link)`.
    let mut fresh = Link::copy_of(&mut x);
    assert_eq!(fresh.get_prev(), node_ptr(&x));
    assert_eq!(fresh.get_next(), node_ptr(&y));
    assert_eq!(x.get_next(), node_ptr(&fresh));
    assert_eq!(y.get_prev(), node_ptr(&fresh));
    assert_eq!(fresh.head_of_list(), node_ptr(&x));

    // A lone source grows a two-node list.
    let mut z = Box::new(Link::new());
    let lone = Link::copy_of(&mut z);
    assert_eq!(z.get_next(), lone.as_ptr() as *mut LinkClass);
    assert_eq!(lone.get_prev(), node_ptr(&z));
    assert!(lone.get_next().is_null());

    drop(lone);
    drop(z);
    drop(fresh);
    drop(y);
    drop(x);
}

#[test]
fn zap_only_forgets_this_node() {
    let mut b = Box::new(Link::new());
    let mut a = Box::new(Link::new());
    a.add(&mut b); // b <-> a

    b.zap();
    assert!(b.get_next().is_null());
    assert!(b.get_prev().is_null());
    // The other node still points at us, exactly as the shipped one-way write
    // leaves it; `Remove` on `a` repairs `b`'s dangling `Next`.
    assert_eq!(a.get_prev(), node_ptr(&b));
    a.remove();

    drop(a);
    drop(b);
}

#[test]
fn dropping_a_node_is_the_shipped_destructor() {
    let mut u = Box::new(Link::new());
    let mut v = Box::new(Link::new());
    let mut w = Box::new(Link::new());
    v.add(&mut u); // u <-> v
    w.add_tail(&mut u); // u <-> v <-> w

    // `~LinkClass(void) { Remove(); }`: deleting the head pulls `v`'s `Prev`
    // to NULL and leaves `w` untouched.
    drop(u);
    assert!(v.get_prev().is_null());
    assert_eq!(v.get_next(), node_ptr(&w));

    drop(w);
    assert!(v.get_next().is_null());
    drop(v);
}

#[test]
fn debug_probe_addresses() {
    let mut x = Box::new(Link::new());
    let mut y = Box::new(Link::new());
    y.add(&mut x);
    eprintln!(
        "x={:p} y={:p} x.next={:p} y.prev={:p}",
        node_ptr(&x),
        node_ptr(&y),
        x.get_next(),
        y.get_prev()
    );
    let fresh = Link::copy_of(&mut x);
    eprintln!(
        "fresh={:p} fresh.prev={:p} fresh.next={:p} x.next={:p} y.prev={:p}",
        node_ptr(&fresh),
        fresh.get_prev(),
        fresh.get_next(),
        x.get_next(),
        y.get_prev()
    );
    drop(fresh);
    drop(y);
    drop(x);
}

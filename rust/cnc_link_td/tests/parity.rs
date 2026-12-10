// read off the shipped function, not guessed
//
// `TIBERIANDAWN/LINK.CPP` is the doubly linked list, the TD cut of the pair
// (every member `virtual`, non-const copy/assign signatures `LINK.H:67-68`, no
// `NoInitClass` constructor). Every expectation below is either the shipped
// arithmetic (`Add` inserts *after* the named node, `LINK.CPP:280-305`;
// `Remove` returns the *new head*, `LINK.CPP:390-410`) or the shipped pointer
// assignment, read line for line. The differential harness
// `cpp/harness/link_td_diff.cpp` drives the same sequence against the
// extracted C++ and compares every node's two pointers.

use cnc_link_td::{Link, LinkClass};

/// A node's own address is its identity in the list; the wrapper guarantees
/// the layout is transparent over the translated `LinkClass`.
fn node_ptr(link: &Link) -> *mut LinkClass {
    link.as_ptr() as *mut LinkClass
}

/// `LinkClass::LinkClass(void) { LinkClass::Zap(); }` (`LINK.CPP:67-70`):
/// both pointers NULL.
#[test]
fn a_fresh_node_is_in_no_list() {
    let mut a = Box::new(Link::new());
    assert!(a.get_next().is_null(), "LinkClass(void) sets Next to NULL");
    assert!(a.get_prev().is_null(), "LinkClass(void) sets Prev to NULL");
    assert_eq!(a.head_of_list(), node_ptr(&a));
    assert_eq!(a.tail_of_list(), node_ptr(&a));
}

/// `Add` (`LINK.CPP:280-305`): `list.Next` is the new node's `Next`, `list`
/// its `Prev`, and the old successor gets its `Prev` repointed; the return is
/// the head, walked back from the added node (`LINK.CPP:303`).
#[test]
fn add_inserts_after_the_named_node_and_returns_the_head() {
    let mut b = Box::new(Link::new());
    let mut a = Box::new(Link::new());
    let mut c = Box::new(Link::new());

    assert_eq!(a.add(&mut b), node_ptr(&b));
    assert_eq!(b.get_next(), node_ptr(&a));
    assert_eq!(a.get_prev(), node_ptr(&b));
    assert!(a.get_next().is_null());

    // Inserting `c` after `b` puts it between `b` and `a`, not at the tail
    // (`LINK.CPP:287-297`).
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

/// `Add_Tail` (`LINK.CPP:353-375`) walks `Next` to the end
/// (`Tail_Of_List`, `LINK.CPP:253-270`) and hangs the node there, returning
/// the head; `Add_Head` (`LINK.CPP:320-337`) walks `Prev`
/// (`Head_Of_List`, `LINK.CPP:227-244`), puts the node in front, and returns
/// itself.
#[test]
fn add_tail_appends_and_add_head_prepends() {
    let mut b = Box::new(Link::new());
    let mut a = Box::new(Link::new());
    let mut c = Box::new(Link::new());
    let mut d = Box::new(Link::new());
    let mut e = Box::new(Link::new());

    a.add(&mut b); // b <-> a
    assert_eq!(c.add(&mut b), node_ptr(&b)); // b <-> c <-> a
    assert_eq!(d.add_tail(&mut b), node_ptr(&b)); // b <-> c <-> a <-> d
    assert_eq!(a.get_next(), node_ptr(&d));
    assert_eq!(d.get_prev(), node_ptr(&a));
    assert!(d.get_next().is_null());
    assert_eq!(b.tail_of_list(), node_ptr(&d));

    assert_eq!(e.add_head(&mut b), node_ptr(&e)); // e <-> b <-> c <-> a <-> d
                                                  // `Prev = NULL` is the shipped `LINK.CPP:334`.
    assert!(e.get_prev().is_null());
    assert_eq!(e.get_next(), node_ptr(&b));
    assert_eq!(b.get_prev(), node_ptr(&e));
    assert_eq!(b.head_of_list(), node_ptr(&e));

    for node in [&mut e, &mut d, &mut c, &mut a, &mut b] {
        node.remove();
    }
}

/// `Remove` (`LINK.CPP:390-410`): the neighbours are joined
/// (`LINK.CPP:396-401`), the pointers are nulled (`402-403`), and the return
/// is the *new head* -- the old tail's `Head_Of_List` for a head removal
/// (`LINK.CPP:408`), NULL for the only node (`406`, the
/// `head == this && tail == this` branch, which is not a success flag).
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

    // The only node removes to NULL.
    assert!(d.remove().is_null());
}

/// `operator=` (`LINK.CPP:162-166`) is the TD shape: `Remove(); Add(link);
/// return(link);` -- no self-assignment check, and it returns *the source*,
/// not the destination and not the head. This is the deliberate difference
/// from the Red Alert twin, pinned here rather than "fixed".
#[test]
fn assignment_moves_the_destination_and_returns_the_source() {
    let mut x = Box::new(Link::new());
    let mut y = Box::new(Link::new());
    let mut p = Box::new(Link::new());
    let mut q = Box::new(Link::new());

    y.add(&mut x); // x <-> y
    q.add(&mut p); // p <-> q

    // `Remove()` from the current list (`LINK.CPP:164`), then `Add(link)`
    // (`165`); the value of `p = x` is `x` (`166`).
    assert_eq!(p.assign(&mut x), node_ptr(&x));
    assert!(q.get_prev().is_null(), "q was the only other node");
    assert_eq!(x.get_next(), node_ptr(&p));
    assert_eq!(p.get_prev(), node_ptr(&x));
    assert_eq!(p.get_next(), node_ptr(&y));
    assert_eq!(y.get_prev(), node_ptr(&p));
    assert_eq!(y.head_of_list(), node_ptr(&x));
    assert_eq!(x.tail_of_list(), node_ptr(&y));

    // Self-assignment is *not* short-circuited: `Remove(); Add(this);` first
    // detaches `p` from `x <-> y`, then re-inserts it after itself, so `p`
    // ends in a self-loop and the old list closes up.
    unsafe {
        let this = p.as_mut_ptr();
        assert_eq!(LinkClass::copy_assign(this, this), node_ptr(&p));
    }
    assert_eq!(x.get_next(), node_ptr(&y));
    // `Add(this)` with `list == this`: `list.Next = this` is immediately
    // overwritten by `Next = ptr` (the pre-insert successor, NULL), so the
    // node keeps `Prev == this` and `Next == NULL` -- the shipped write
    // order, pinned as it stands (`LINK.CPP:287-294`).
    assert_eq!(p.get_prev(), node_ptr(&p));
    assert!(p.get_next().is_null());

    // Drop in a safe order: each destructor unlinks itself.
    drop(y);
    drop(x);
    drop(q);
    drop(p);
}

/// `LinkClass(LinkClass & link)` (`LINK.CPP:89-93`): `Zap()` then
/// `Add(link)` -- a fresh node inserted right after the source.
#[test]
fn the_copy_constructor_inserts_after_the_source() {
    let mut x = Box::new(Link::new());
    let mut y = Box::new(Link::new());
    y.add(&mut x); // x <-> y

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

/// `Zap` (`LINK.CPP:133-137`) clears only this node's pointers; the neighbour
/// keeps its one-way reference until `Remove` repairs it.
#[test]
fn zap_only_forgets_this_node() {
    let mut b = Box::new(Link::new());
    let mut a = Box::new(Link::new());
    a.add(&mut b); // b <-> a

    b.zap();
    assert!(b.get_next().is_null());
    assert!(b.get_prev().is_null());
    assert_eq!(a.get_prev(), node_ptr(&b));
    a.remove();

    drop(a);
    drop(b);
}

/// `~LinkClass(void) { Remove(); }` (`LINK.CPP:110-113`): deleting the head
/// pulls the successor's `Prev` to NULL and leaves the rest untouched.
#[test]
fn dropping_a_node_is_the_shipped_destructor() {
    let mut u = Box::new(Link::new());
    let mut v = Box::new(Link::new());
    let mut w = Box::new(Link::new());
    v.add(&mut u); // u <-> v
    w.add_tail(&mut u); // u <-> v <-> w

    drop(u);
    assert!(v.get_prev().is_null());
    assert_eq!(v.get_next(), node_ptr(&w));

    drop(w);
    assert!(v.get_next().is_null());
    drop(v);
}

/// The `const` scans are the shipped overloads (`LINK.CPP:227-244`,
/// `253-270`), reachable through a shared reference.
#[test]
fn the_const_scans_walk_the_same_chains() {
    let mut b = Box::new(Link::new());
    let mut a = Box::new(Link::new());
    let mut c = Box::new(Link::new());
    a.add(&mut b); // b <-> a
    c.add(&mut a); // b <-> a <-> c

    assert_eq!(b.head_of_list_const(), node_ptr(&b));
    assert_eq!(b.tail_of_list_const(), node_ptr(&c));
    assert_eq!(a.head_of_list_const(), node_ptr(&b));
    assert_eq!(a.tail_of_list_const(), node_ptr(&c));
    assert_eq!(c.head_of_list_const(), node_ptr(&b));
    assert_eq!(c.tail_of_list_const(), node_ptr(&c));

    c.remove();
    a.remove();
    b.remove();
}

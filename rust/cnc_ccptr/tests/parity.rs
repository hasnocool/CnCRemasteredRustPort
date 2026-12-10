//! `CCPtr<T>` from `REDALERT/CCPTR.CPP`, checked against the shipped source.
//!
//! Every expectation here was **read off the shipped function, not guessed** —
//! the extraction in `cpp/extracted/ccptr/` is compiled and `cpp/harness/
//! ccptr_diff.cpp` drives the same constructor and the same `operator >`
//! through both sides.
//!
//! The two values a first reading gets wrong, and which are pinned here:
//!
//! * the constructor stores **`ptr->ID`**, not the heap slot it found the
//!   object in. A `CCPtr` built from the object at slot 0 whose `ID` is 7 is
//!   `7` — and every later dereference looks up slot 7, not slot 0.
//! * `operator >` is `stricmp`, not `strcmp`: `"ALPHA"` and `"alpha"` compare
//!   equal, so neither is greater; and `"alpha "` is greater than `"alpha"`,
//!   because the space (`0x20`) outscores the terminator (`0x00`).

use cnc_ccptr::Heap;

/// Six objects named to hit the case folding, the prefix, and the ordering.
fn named_heap() -> Heap {
    let mut heap = Heap::new();
    assert_eq!(heap.push(0, b"alpha"), 0);
    assert_eq!(heap.push(1, b"beta"), 1);
    assert_eq!(heap.push(2, b"ALPHA"), 2);
    assert_eq!(heap.push(3, b"Zebra"), 3);
    assert_eq!(heap.push(4, b"apple"), 4);
    assert_eq!(heap.push(5, b"alpha "), 5);
    heap
}

/// `CCPtr(void) : ID(-1)` and `CCPtr(T *) : ID(-1) { if (ptr) ID = ptr->ID; }`.
#[test]
fn the_constructor_copies_the_object_id_and_the_sentinel_is_minus_one() {
    let mut heap = Heap::new();

    // `CCPtr(void) : ID(-1)` -- the shipped default constructor.
    assert_eq!(heap.default_handle(), -1, "the null handle is -1");

    // A null pointer leaves the sentinel in place.
    assert_eq!(heap.construct(None), -1, "null construction is -1");
    assert!(!heap.is_valid(-1), "the sentinel is not valid");
    assert!(heap.is_valid(0), "a live ID is valid");

    // The object can live at slot 0 while carrying ID 7; the constructor copies
    // the ID, so the handle answers 7. This is the shipped body:
    //     if (ptr != NULL) { ID = ptr->ID; }
    heap.push(7, b"seventh");
    assert_eq!(heap.construct(Some(0)), 7, "the constructor copies ptr->ID");

    // `Raw` / `Set_Raw` are 32-bit handle operations.
    assert_eq!(heap.raw(1234567), 1234567);
}

/// `operator >` is the shipped `stricmp((*this)->Name(), rvalue->Name()) > 0`.
#[test]
fn greater_is_a_case_insensitive_name_comparison() {
    let heap = named_heap();

    // "beta" > "alpha": the first bytes differ after folding, 98 > 97.
    assert!(heap.greater(1, 0), "\"beta\" > \"alpha\"");
    assert!(
        !heap.greater(0, 1),
        "\"alpha\" is not greater than \"beta\""
    );

    // "ALPHA" and "alpha" fold equal; strict greater is false both ways.
    assert!(!heap.greater(0, 2), "\"alpha\" > \"ALPHA\" is false");
    assert!(!heap.greater(2, 0), "\"ALPHA\" > \"alpha\" is false");

    // A handle never beats itself.
    assert!(!heap.greater(0, 0), "\"alpha\" > \"alpha\" is false");

    // "Zebra" > "apple": 'z' folds to 122, 'a' is 97.
    assert!(heap.greater(3, 4), "\"Zebra\" > \"apple\"");
    assert!(
        !heap.greater(4, 3),
        "\"apple\" is not greater than \"Zebra\""
    );

    // The prefix is shorter, so it compares NUL (0) against space (32).
    assert!(!heap.greater(0, 5), "\"alpha\" > \"alpha \" is false");
    assert!(heap.greater(5, 0), "\"alpha \" > \"alpha\"");
}

/// A handle is an ID, so two handles to the same object are equal and neither
/// compares greater; two objects with different names order by `Name()`.
#[test]
fn a_handle_is_the_id_not_the_pointer() {
    let heap = named_heap();
    let first = heap.construct(Some(0));
    let second = heap.construct(Some(0));
    let third = heap.construct(Some(1));

    assert_eq!(first, 0, "constructing from slot 0 stores ID 0");
    assert_eq!(second, first, "two handles to one object carry one ID");
    assert!(!heap.greater(first, second), "equal IDs are not greater");
    assert!(heap.greater(third, first), "slot 1's \"beta\" beats slot 0");

    // The heap the handle resolves in is the one the harness fills; the bound
    // is `Length()`, and the shipped assertion is `ID < Length()`.
    assert_eq!(heap.construct(Some(5)), 5, "the last slot resolves");
    assert!(heap.is_valid(5), "a handle at the bound is valid");
}

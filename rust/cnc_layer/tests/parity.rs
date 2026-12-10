// read off the shipped function, not guessed
//
// `REDALERT/LAYER.CPP:59-158` and `LAYER.H:43-56`, with the container's bodies
// read off `VECTOR.H:451-570` and `VECTOR.CPP:89-107,125-128,295-385`. Every
// expectation below is read off those bodies and is also compared against the
// C++ extraction by `cpp/harness/layer_diff.cpp`.
//
// The values worth pinning are the ones a carried-over or guessed value would
// silently change: the growth step 10, the default size 0, the `Add` admission
// test (`ActiveCount >= Length()` then `(IsAllocated || !VectorMax) &&
// GrowthStep > 0`), the single bubble pass in `Sort`, and `Sorted_Add`'s
// strictly-greater stop, which inserts after equal elements.

use cnc_layer::{Layer, LayerObject};

fn coords(layer: &Layer) -> Vec<u32> {
    (0..layer.count() as u32)
        .map(|index| layer.coord_at(index).unwrap())
        .collect()
}

#[test]
fn the_default_layer_is_the_shipped_empty_vector() {
    let layer = Layer::new();
    assert_eq!(layer.count(), 0, "no active objects");
    assert_eq!(layer.length(), 0, "VECTOR.H:451 default size is 0");
    assert_eq!(layer.vector_max(), 0, "VectorMax starts at 0");
    assert_eq!(layer.growth_step(), 10, "VECTOR.H:455 GrowthStep is 10");
    assert_eq!(layer.coord_at(0), None, "no element at index 0");
}

#[test]
fn a_sized_layer_starts_with_that_many_slots() {
    let layer = Layer::with_size(3);
    assert_eq!(layer.count(), 0, "the constructor does not activate slots");
    assert_eq!(layer.length(), 3, "VectorMax is the constructor size");
}

#[test]
fn unsorted_submit_appends_in_submission_order() {
    let mut layer = Layer::new();
    let a = LayerObject::new(30);
    let b = LayerObject::new(10);
    let c = LayerObject::new(20);
    assert!(layer.submit(&a, false), "the first add succeeds");
    assert!(layer.submit(&b, false), "the second add succeeds");
    assert!(layer.submit(&c, false), "the third add succeeds");
    assert_eq!(coords(&layer), vec![30, 10, 20], "Add appends");
}

#[test]
fn sort_is_one_bubble_pass_not_a_full_sort() {
    let mut layer = Layer::new();
    // `LAYER.CPP:89-103` compares only `index` and `index+1`, once per index.
    let values = [30, 20, 10];
    let objects: Vec<LayerObject> = values.iter().map(|v| LayerObject::new(*v)).collect();
    for object in &objects {
        assert!(layer.submit(object, false));
    }
    layer.sort();
    assert_eq!(
        coords(&layer),
        vec![20, 10, 30],
        "one pass: 20<30 swaps, then 10<30 swaps; a full sort would be 10,20,30"
    );

    let mut layer = Layer::new();
    let objects: Vec<LayerObject> = [10, 30, 20].iter().map(|v| LayerObject::new(*v)).collect();
    for object in &objects {
        assert!(layer.submit(object, false));
    }
    layer.sort();
    assert_eq!(coords(&layer), vec![10, 20, 30], "30<20 swaps");
}

#[test]
fn sort_of_zero_or_one_element_does_nothing() {
    let mut empty = Layer::new();
    empty.sort();
    assert_eq!(empty.count(), 0);

    let mut one = Layer::new();
    let object = LayerObject::new(7);
    assert!(one.submit(&object, false));
    one.sort();
    assert_eq!(coords(&one), vec![7]);
}

#[test]
fn sorted_add_inserts_after_equal_elements() {
    let mut layer = Layer::new();
    let ten = LayerObject::new(10);
    let thirty = LayerObject::new(30);
    assert!(layer.sorted_add(&ten));
    assert!(layer.sorted_add(&thirty));
    assert_eq!(coords(&layer), vec![10, 30]);

    let twenty = LayerObject::new(20);
    assert!(layer.sorted_add(&twenty));
    assert_eq!(coords(&layer), vec![10, 20, 30], "inserted between");

    let twenty_again = LayerObject::new(20);
    assert!(layer.sorted_add(&twenty_again));
    assert_eq!(
        coords(&layer),
        vec![10, 20, 20, 30],
        "equal elements are not greater, so the new one goes after them"
    );
}

#[test]
fn sorted_add_inserts_at_the_front() {
    let mut layer = Layer::new();
    let twenty = LayerObject::new(20);
    let thirty = LayerObject::new(30);
    assert!(layer.sorted_add(&twenty));
    assert!(layer.sorted_add(&thirty));
    let ten = LayerObject::new(10);
    assert!(layer.sorted_add(&ten));
    assert_eq!(coords(&layer), vec![10, 20, 30]);
}

#[test]
fn submit_sorted_uses_sorted_add() {
    let mut layer = Layer::new();
    let thirty = LayerObject::new(30);
    let ten = LayerObject::new(10);
    assert!(layer.submit(&thirty, true));
    assert!(layer.submit(&ten, true));
    assert_eq!(coords(&layer), vec![10, 30], "sorted insert, not append");
}

#[test]
fn the_vector_grows_by_the_shipped_growth_step() {
    let mut layer = Layer::new();
    let objects: Vec<LayerObject> = (0..10).map(|i| LayerObject::new(i)).collect();
    for object in &objects {
        assert!(layer.submit(object, false));
    }
    assert_eq!(layer.count(), 10, "ten active objects");
    assert_eq!(layer.length(), 10, "the first add resized 0+10");

    let eleventh = LayerObject::new(10);
    assert!(layer.submit(&eleventh, false));
    assert_eq!(layer.count(), 11, "the eleventh is admitted");
    assert_eq!(layer.length(), 20, "full, so 10+10");
}

#[test]
fn a_sized_layer_grows_from_its_own_length() {
    let mut layer = Layer::with_size(3);
    let objects: Vec<LayerObject> = (0..3).map(|i| LayerObject::new(i)).collect();
    for object in &objects {
        assert!(layer.submit(object, false));
    }
    assert_eq!(layer.length(), 3, "still the constructor size");

    let fourth = LayerObject::new(3);
    assert!(layer.submit(&fourth, false));
    assert_eq!(layer.count(), 4);
    assert_eq!(layer.length(), 13, "3+10");
}

#[test]
fn a_zero_growth_step_refuses_the_addition() {
    let mut layer = Layer::new();
    assert_eq!(layer.set_growth_step(0), 0, "returns the new value");
    assert_eq!(layer.growth_step(), 0);

    let object = LayerObject::new(5);
    assert!(!layer.submit(&object, false), "Add reports failure");
    assert_eq!(layer.count(), 0, "nothing was added");
    assert_eq!(layer.length(), 0, "nothing was resized");

    assert!(!layer.sorted_add(&object), "Sorted_Add reports failure");
    assert_eq!(layer.count(), 0);
    assert_eq!(layer.length(), 0);
}

#[test]
fn a_full_layer_without_growth_refuses_a_sorted_add() {
    let mut layer = Layer::with_size(2);
    let a = LayerObject::new(10);
    let b = LayerObject::new(20);
    assert!(layer.sorted_add(&a));
    assert!(layer.sorted_add(&b));
    assert_eq!(layer.count(), 2, "both slots active");

    // The layer was constructed over its own allocation (`IsAllocated`), so it
    // is allowed to grow -- until the growth step is removed.
    assert_eq!(layer.set_growth_step(0), 0);
    let c = LayerObject::new(15);
    assert!(!layer.sorted_add(&c), "full and forbidden to grow");
    assert_eq!(coords(&layer), vec![10, 20], "no insertion happened");
}

#[test]
fn init_clears_the_vector_back_to_empty() {
    let mut layer = Layer::new();
    let a = LayerObject::new(1);
    let b = LayerObject::new(2);
    assert!(layer.submit(&a, false));
    assert!(layer.submit(&b, false));
    assert_eq!(layer.length(), 10);

    layer.init();
    assert_eq!(layer.count(), 0, "Clear resets ActiveCount");
    assert_eq!(layer.length(), 0, "VectorClass::Clear resets VectorMax");
    assert_eq!(layer.vector_max(), 0);

    let c = LayerObject::new(3);
    assert!(layer.submit(&c, false));
    assert_eq!(layer.length(), 10, "the first add grows from empty again");
    assert_eq!(coords(&layer), vec![3]);
}

#[test]
fn the_growth_step_setter_returns_its_new_value() {
    let mut layer = Layer::new();
    assert_eq!(
        layer.set_growth_step(4),
        4,
        "VECTOR.H:162 returns the assignment"
    );
    assert_eq!(layer.growth_step(), 4);
    assert_eq!(layer.set_growth_step(10), 10);
}

// read off the shipped function, not guessed
//
// `TIBERIANDAWN/LAYER.CPP:59-155` and `LAYER.H:40-66`, with the base bodies read
// off `TIBERIANDAWN/VECTOR.H` (`88-89`, `101`, `148`, `151`, `154`, `164`) and
// `TIBERIANDAWN/VECTOR.CPP` (`77-92`, `282-292`, `313-375`, `398-435`,
// `482-506`). Every expectation is read off those bodies and is also compared
// against the C++ extraction by `cpp/harness/layer_td_diff.cpp`.
//
// The values worth pinning are the ones a carried-over Red Alert value or a
// full sort would silently change: the initial zero state, the growth step of
// 10, the strict `>` insertion point (equal keys land after their equals), the
// single-pass `Sort`, and the unsigned 32-bit `COORDINATE` comparison.

use cnc_layer_td::{create_object, destroy_object, Layer, ObjectClass, GROWTH_STEP};

fn keys(layer: &Layer) -> Vec<u32> {
    (0..layer.count())
        .map(|index| layer.sort_y_at(index))
        .collect()
}

fn build(input: &[u32], sorted: bool) -> (Layer, Vec<*mut ObjectClass>) {
    let mut layer = Layer::new();
    let mut objects = Vec::new();
    for &key in input {
        let object = create_object(key);
        assert!(
            unsafe { layer.submit(object, sorted) },
            "the submit was accepted"
        );
        objects.push(object);
    }
    (layer, objects)
}

fn cleanup(objects: Vec<*mut ObjectClass>) {
    for object in objects {
        unsafe { destroy_object(object) };
    }
}

#[test]
fn a_fresh_layer_is_the_shipped_zero_state() {
    let layer = Layer::new();

    assert_eq!(layer.count(), 0, "ActiveCount starts at 0");
    assert_eq!(
        layer.length(),
        0,
        "Length() is VectorMax, which starts at 0"
    );
    assert_eq!(
        layer.growth_step(),
        GROWTH_STEP,
        "GrowthStep is the shipped 10"
    );
    assert_eq!(layer.growth_step(), 10, "VECTOR.CPP:400 spells 10");
    assert!(!layer.is_allocated(), "IsAllocated starts false");
    assert!(layer.object_at(0).is_null(), "there is no element 0");
    assert_eq!(layer.sort_y_at(0), 0, "an absent element has no key");
}

#[test]
fn an_unsorted_submit_appends_and_grows_by_the_growth_step() {
    let (layer, objects) = build(&[30, 10, 20], false);

    assert_eq!(
        keys(&layer),
        vec![30, 10, 20],
        "unsorted order is the input order"
    );
    assert_eq!(layer.count(), 3, "three objects were accepted");
    assert_eq!(layer.length(), 10, "the first Add resizes 0+10");
    assert!(layer.is_allocated(), "the vector now owns its storage");

    cleanup(objects);
}

#[test]
fn a_sorted_submit_inserts_where_the_existing_key_is_strictly_greater() {
    let (layer, objects) = build(&[30, 10, 20, 15], true);

    assert_eq!(keys(&layer), vec![10, 15, 20, 30], "ascending by Sort_Y");
    assert_eq!(layer.count(), 4, "four objects were accepted");
    assert_eq!(layer.length(), 10, "still one growth step");

    cleanup(objects);
}

#[test]
fn equal_keys_land_after_their_equals() {
    let (layer, objects) = build(&[5, 5, 7], true);
    assert_eq!(
        keys(&layer),
        vec![5, 5, 7],
        "an equal key does not break the scan"
    );

    // `existing > object` is strict: inserting 5 into [5, 7] stops at 7.
    let (layer2, objects2) = build(&[5, 7, 5], true);
    assert_eq!(
        keys(&layer2),
        vec![5, 5, 7],
        "the second 5 follows the first"
    );

    cleanup(objects);
    cleanup(objects2);
}

#[test]
fn sort_is_the_shipped_single_incremental_pass() {
    let (mut layer, objects) = build(&[30, 20, 10], false);

    layer.sort();
    assert_eq!(
        keys(&layer),
        vec![20, 10, 30],
        "one pass: swap 30/20, then swap 30/10, and stop"
    );

    layer.sort();
    assert_eq!(
        keys(&layer),
        vec![10, 20, 30],
        "the second pass sorts the pair"
    );

    cleanup(objects);
}

#[test]
fn sort_does_not_swap_equal_keys() {
    let (mut layer, objects) = build(&[5, 5, 1], false);

    layer.sort();
    assert_eq!(
        keys(&layer),
        vec![5, 1, 5],
        "5 < 5 is false, so the leading pair stays and only 1 moves"
    );

    cleanup(objects);
}

#[test]
fn the_sort_key_is_the_unsigned_32_bit_coordinate() {
    let (mut layer, objects) = build(&[0x8000_0000, 1], false);

    layer.sort();
    assert_eq!(
        keys(&layer),
        vec![1, 0x8000_0000],
        "COORDINATE is unsigned, so 1 < 0x8000_0000"
    );

    let (sorted, objects2) = build(&[0x8000_0000, 1], true);
    assert_eq!(
        keys(&sorted),
        vec![1, 0x8000_0000],
        "the strict `>` scan also orders unsigned"
    );

    cleanup(objects);
    cleanup(objects2);
}

#[test]
fn the_vector_grows_in_growth_step_increments() {
    let input: Vec<u32> = (0..20).rev().collect();
    let (layer, objects) = build(&input, true);

    assert_eq!(layer.count(), 20, "twenty objects");
    assert_eq!(
        layer.length(),
        20,
        "0 -> 10 on the first Add, 10 -> 20 on the eleventh"
    );
    assert_eq!(keys(&layer), (0..20).collect::<Vec<u32>>(), "fully ordered");

    cleanup(objects);

    let input: Vec<u32> = (0..21).rev().collect();
    let (layer, objects) = build(&input, true);
    assert_eq!(layer.length(), 30, "the twenty-first Add grows 20 -> 30");
    cleanup(objects);
}

#[test]
fn init_is_the_shipped_clear() {
    let (mut layer, objects) = build(&[3, 1, 2], false);
    assert_eq!(layer.count(), 3, "three objects before Init");

    layer.init();
    assert_eq!(layer.count(), 0, "Clear resets ActiveCount");
    assert_eq!(layer.length(), 0, "Clear resets VectorMax");
    assert!(!layer.is_allocated(), "Clear drops the storage flag");
    assert!(layer.object_at(0).is_null(), "no element survives");

    let object = create_object(9);
    assert!(
        unsafe { layer.submit(object, true) },
        "the layer accepts after Init"
    );
    assert_eq!(keys(&layer), vec![9], "the new object is the only one");
    assert_eq!(layer.length(), 10, "the first Add grows again");

    cleanup(objects);
    unsafe { destroy_object(object) };
}

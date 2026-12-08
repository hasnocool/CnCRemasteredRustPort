use cnc_rect::Rect;

#[test]
fn origin_and_size() {
    let r = Rect::new(10, 20, 30, 40);
    assert_eq!((r.x, r.y, r.width, r.height), (10, 20, 30, 40));
    assert_eq!(r.size(), 30 * 40);
}

#[test]
fn validity_needs_positive_extent() {
    assert!(Rect::new(0, 0, 1, 1).is_valid());
    assert!(!Rect::new(0, 0, 0, 5).is_valid());
    assert!(!Rect::new(0, 0, 5, 0).is_valid());
    assert!(!Rect::new(0, 0, -5, 5).is_valid());
    assert!(!Rect::new(0, 0, 0, 0).is_valid());
}

#[test]
fn intersection_of_disjoint_is_empty() {
    let a = Rect::new(0, 0, 10, 10);
    let b = Rect::new(20, 20, 10, 10);
    assert_eq!(a.intersect(&b, None, None), Rect::new(0, 0, 0, 0));
}

#[test]
fn intersection_clips_and_offsets() {
    let a = Rect::new(0, 0, 10, 10);
    let b = Rect::new(5, 5, 10, 10);
    // The out-parameters are decremented by how far B's origin was pulled in.
    let (mut x, mut y) = (999i32, 999i32);
    let result = a.intersect(&b, Some(&mut x), Some(&mut y));
    assert_eq!(result, Rect::new(5, 5, 5, 5));
    assert_eq!((x, y), (994, 994));
}

#[test]
fn containment_is_a_full_intersection() {
    let a = Rect::new(0, 0, 100, 100);
    let b = Rect::new(40, 60, 10, 20);
    let (mut x, mut y) = (999i32, 999i32);
    let result = a.intersect(&b, Some(&mut x), Some(&mut y));
    assert_eq!(result, b);
    // Even with no clipping, the offsets shift by the other rectangle's origin
    // relative to this one. (The original C++ gives the same 959/939.)
    assert_eq!((x, y), (999 - 40, 999 - 60));
}

#[test]
fn invalid_input_leaves_the_offsets_alone() {
    let a = Rect::new(0, 0, 10, 10);
    let b = Rect::new(0, 0, 0, 0);
    let (mut x, mut y) = (42i32, 42i32);
    let result = a.intersect(&b, Some(&mut x), Some(&mut y));
    assert_eq!(result, Rect::new(0, 0, 0, 0));
    assert_eq!((x, y), (42, 42));

    let (mut x, mut y) = (42i32, 42i32);
    let result = b.intersect(&a, Some(&mut x), Some(&mut y));
    assert_eq!(result, Rect::new(0, 0, 0, 0));
    assert_eq!((x, y), (42, 42));
}

#[test]
fn clip_on_each_edge() {
    // Right edge.
    assert_eq!(
        Rect::new(0, 0, 100, 100).intersect(&Rect::new(90, 50, 40, 10), None, None),
        Rect::new(90, 50, 10, 10)
    );
    // Left edge.
    assert_eq!(
        Rect::new(10, 0, 100, 100).intersect(&Rect::new(0, 50, 40, 10), None, None),
        Rect::new(10, 50, 30, 10)
    );
    // Bottom edge.
    assert_eq!(
        Rect::new(0, 0, 100, 100).intersect(&Rect::new(50, 90, 10, 40), None, None),
        Rect::new(50, 90, 10, 10)
    );
    // Top edge.
    assert_eq!(
        Rect::new(0, 10, 100, 100).intersect(&Rect::new(50, 0, 10, 40), None, None),
        Rect::new(50, 10, 10, 30)
    );
}

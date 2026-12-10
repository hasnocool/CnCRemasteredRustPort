use cnc_regionsz_w32_td::*;

#[test]
fn shipped_products() {
    assert_eq!(size_of_region(3, 4), 12);
    assert_eq!(size_of_region(0, 5), 0);
    assert_eq!(size_of_region(5, 0), 0);
    assert_eq!(size_of_region(256, 256), 65536);
    assert_eq!(size_of_region(1, 1), 1);
}

#[test]
fn negative_dimensions() {
    assert_eq!(size_of_region(-2, 3), -6);
    assert_eq!(size_of_region(-2, -3), 6);
}

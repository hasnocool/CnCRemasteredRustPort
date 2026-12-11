pub unsafe fn Size_Of_Region(mut width: i32, mut height: i32) -> i64 {
    return ((width).wrapping_mul(height) as i64);
}
pub unsafe fn __cpp2rust_init_globals() {}

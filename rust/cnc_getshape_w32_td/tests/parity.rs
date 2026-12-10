use cnc_getshape_w32_td::*;
use std::ffi::c_void;
use std::mem::offset_of;

fn make_shape() -> Box<Shape_Type> {
    Box::new(Shape_Type {
        ShapeType: 2,
        Height: 24,
        Width: 40,
        OriginalHeight: 30,
        ShapeSize: 1234,
        DataLength: 1000,
        Colortable: [0; 16],
    })
}

#[test]
fn shape_header_fields_read_shipped_values() {
    let shp = make_shape();
    let p = &*shp as *const Shape_Type as *const c_void;
    assert_eq!(get_shape_size(p), 1234);
    assert_eq!(get_shape_uncomp_size(p), 1000);
    assert_eq!(get_shape_width(p), 40);
    assert_eq!(get_shape_height(p), 24);
    assert_eq!(get_shape_original_height(p), 30);
    assert_eq!(get_shape_size(std::ptr::null()), 0);
}

#[test]
fn set_and_restore_height_roundtrip() {
    let mut shp = make_shape();
    let p = &mut *shp as *mut Shape_Type as *mut c_void;
    assert_eq!(set_shape_height(p, 10), 24);
    assert_eq!(get_shape_height(p), 10);
    assert_eq!(get_shape_original_height(p), 30);
    assert_eq!(restore_shape_height(p), 10);
    assert_eq!(get_shape_height(p), 30);
}

#[test]
fn shape_data_reads_words_before_header() {
    // Words immediately before the shape header: index 0 is shape-2 bytes.
    let mut backing = vec![0u16; 32];
    backing[2] = 0x2222;
    backing[3] = 0x1111;
    let shape_ptr = unsafe { backing.as_mut_ptr().add(4) } as *mut Shape_Type;
    unsafe {
        (*shape_ptr).ShapeSize = 77;
    }
    let p = shape_ptr as *const c_void;
    assert_eq!(get_shape_data(p, 0), 0x1111);
    assert_eq!(get_shape_data(p, 1), 0x2222);
    assert_eq!(get_shape_size(p), 77);
}

#[test]
fn extract_shape_count_and_offsets() {
    let mut block = vec![0u8; 128];
    let base = block.as_mut_ptr();
    unsafe {
        let count_ptr = base as *mut u16;
        *count_ptr = 3;
        let off_ptr = base.add(offset_of!(ShapeBlock_Type, Offsets)) as *mut i64;
        *off_ptr = 0;
        *off_ptr.add(1) = 16;
        *off_ptr.add(2) = 32;
    }
    let bp = base as *const c_void;
    assert_eq!(extract_shape_count(bp), 3);
    assert_eq!(extract_shape(bp, 0) as usize - base as usize, 2);
    assert_eq!(extract_shape(bp, 1) as usize - base as usize, 18);
    assert_eq!(extract_shape(bp, 2) as usize - base as usize, 34);
    assert!(extract_shape(bp, 3).is_null());
    assert!(extract_shape(bp, -1).is_null());
    assert!(extract_shape(std::ptr::null(), 0).is_null());
}

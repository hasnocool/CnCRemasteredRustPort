use cnc_buffer_w32_td::*;
use std::ffi::c_void;

#[test]
fn user_buffer_ctor_keeps_pointer_and_marks_not_allocated() {
    let mut backing = [0u8; 42];
    let p = backing.as_mut_ptr() as *mut c_void;
    let b = new_buffer_user(p, 42);
    assert_eq!(buffer_ptr(b), p);
    assert_eq!(buffer_size(b), 42);
    assert_eq!(buffer_allocated(b), 0);
    // Destructor must not free the user buffer.
    buffer_destroy(b);
    backing[0] = 0xAB;
    assert_eq!(backing[0], 0xAB);
}

#[test]
fn size_ctor_allocates_and_marks_allocated() {
    let b = new_buffer_size(16);
    assert!(!buffer_ptr(b).is_null());
    assert_eq!(buffer_size(b), 16);
    assert_eq!(buffer_allocated(b), 1);
    // Contents roundtrip through the allocated buffer.
    unsafe {
        let bytes = std::slice::from_raw_parts_mut(buffer_ptr(b) as *mut u8, 16);
        for (i, v) in bytes.iter_mut().enumerate() {
            *v = (i as u8) + 1;
        }
        assert_eq!(bytes[0], 1);
        assert_eq!(bytes[15], 16);
    }
    buffer_destroy(b);
}

#[test]
fn null_user_buffer_allocates_like_size_ctor() {
    let b = new_buffer_user(std::ptr::null_mut(), 7);
    assert!(!buffer_ptr(b).is_null());
    assert_eq!(buffer_size(b), 7);
    assert_eq!(buffer_allocated(b), 1);
    buffer_destroy(b);
}

#[test]
fn default_ctor_is_null_zero() {
    let b = new_buffer_default();
    assert!(buffer_ptr(b).is_null());
    assert_eq!(buffer_size(b), 0);
    assert_eq!(buffer_allocated(b), 0);
    buffer_destroy(b);
}

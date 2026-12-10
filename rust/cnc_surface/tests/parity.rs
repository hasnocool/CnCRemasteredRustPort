//! Parity pins for `Surface` (`REDALERT/SURFACE.CPP`), read off the shipped
//! source. The C++ differential harness (`cpp/harness/surface_diff.cpp`)
//! compares the same values against the extraction.

use cnc_surface::{Buffer, Rect, Surface};

fn pattern(n: usize, seed: u8) -> Vec<u8> {
    (0..n).map(|i| ((i * 37 + seed as usize) & 0xFF) as u8).collect()
}

#[test]
fn buffer_ctor_shrinks_height_then_width() {
    let mut data = pattern(64, 3);
    let buf = unsafe { Buffer::from_raw(data.as_mut_ptr() as *mut _, 10) };
    let s = Surface::new(8, 4, Some(&buf), 0);
    assert_eq!((s.width(), s.height()), (8, 1)); // 10 / 8

    let buf5 = unsafe { Buffer::from_raw(data.as_mut_ptr() as *mut _, 5) };
    let s5 = Surface::new(8, 4, Some(&buf5), 0);
    assert_eq!((s5.width(), s5.height()), (5, 1)); // height 0 -> width = size

    let buf0 = unsafe { Buffer::from_raw(data.as_mut_ptr() as *mut _, 0) };
    let s0 = Surface::new(8, 4, Some(&buf0), 0);
    assert_eq!((s0.width(), s0.height()), (8, 4)); // unknown size: no shrink
}

#[test]
fn owned_ctor_sizes_from_logical_size() {
    let s = Surface::new(8, 4, None, 0);
    assert_eq!(s.size(), 32);
    assert!(!s.buffer_ptr().is_null());
    let sp = Surface::new(7, 3, None, 5);
    assert_eq!(sp.size(), (7 + 5) * 3);
}

#[test]
fn sub_surface_pitch_and_offset() {
    let mut data = pattern(256, 5);
    let buf = unsafe { Buffer::from_raw(data.as_mut_ptr() as *mut _, 0) };
    let parent = Surface::new(10, 10, Some(&buf), 0);
    let sub = Surface::sub_surface(&parent, 1, 1, 4, 4);
    assert_eq!(sub.pitch(), 10 % 4);
    let off = unsafe { (sub.buffer_ptr() as *const u8).offset_from(data.as_ptr()) };
    assert_eq!(off, 1 * 10 + 1);
}

#[test]
fn copy_fast_path_and_widening() {
    // Pitch 0: one-shot copy; unknown destination size keeps tocopy.
    let mut src = pattern(64, 7);
    let sbuf = unsafe { Buffer::from_raw(src.as_mut_ptr() as *mut _, 0) };
    let s = Surface::new(8, 4, Some(&sbuf), 0);
    let mut dst = vec![0u8; 64];
    let mut dbuf = unsafe { Buffer::from_raw(dst.as_mut_ptr() as *mut _, 0) };
    s.copy_to(&mut dbuf, 0, 0, -1, -1);
    assert_eq!(&dst[..32], &src[..32]);

    // Known, larger destination size widens tocopy to that size.
    let mut dst2 = vec![0u8; 64];
    let mut dbuf2 = unsafe { Buffer::from_raw(dst2.as_mut_ptr() as *mut _, 48) };
    s.copy_to(&mut dbuf2, 0, 0, -1, -1);
    assert_eq!(&dst2[..48], &src[..48]);
}

#[test]
fn copy_row_path_with_pitch() {
    let mut src = pattern(64, 7);
    let sbuf = unsafe { Buffer::from_raw(src.as_mut_ptr() as *mut _, 0) };
    let s = Surface::new(4, 3, Some(&sbuf), 2); // bytes per line 6
    let mut dst = vec![0u8; 64];
    let mut dbuf = unsafe { Buffer::from_raw(dst.as_mut_ptr() as *mut _, 0) };
    s.copy_to(&mut dbuf, 0, 0, -1, -1);
    for row in 0..3 {
        assert_eq!(
            &dst[row * 4..row * 4 + 4],
            &src[row * 6..row * 6 + 4],
            "row {row}"
        );
    }
}

#[test]
fn copy_rect_clips_to_surface() {
    let mut src = pattern(64, 11);
    let sbuf = unsafe { Buffer::from_raw(src.as_mut_ptr() as *mut _, 0) };
    let s = Surface::new(8, 4, Some(&sbuf), 0);
    let mut dst = vec![0u8; 64];
    let mut dbuf = unsafe { Buffer::from_raw(dst.as_mut_ptr() as *mut _, 0) };
    s.copy_to_rect(&Rect::new(6, 2, 8, 8), &mut dbuf);
    // Clipped to (6,2,2,2): 4 bytes from offset 2*8+6.
    assert_eq!(&dst[..4], &src[22..26]);
}

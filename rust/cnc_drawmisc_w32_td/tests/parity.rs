//! Parity pins for `cnc_drawmisc_w32_td` (TIBERIANDAWN/WIN32LIB/DrawMisc.cpp).
//!
//! Expected values are derived from the shipped MSVC assembly semantics
//! (see the per-block notes in `tools/prepare_drawmisc_w32_td.py`), not
//! from the Rust output. The differential harness
//! (`cpp/harness/drawmisc_w32_td_diff.cpp`) additionally compares both
//! sides over grids of inputs. Viewport buffers use MAP_32BIT because
//! the shipped `Offset` field is a 32-bit address.

use cnc_drawmisc_w32_td::*;
use std::ffi::c_void;
use std::sync::Mutex;

// Stamp globals and the palette recorder are process-global; serialize
// every test and reset both before each test (mirrors the
// cnc_dllinterface LOCK pattern).
static LOCK: Mutex<()> = Mutex::new(());

fn reset_globals() {
    set_stamp_globals(0, 0, 0, 0, 0, 0, 0, 0);
    reset_palette_state();
}

extern "C" {
    fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, off: i64)
        -> *mut c_void;
    fn munmap(addr: *mut c_void, len: usize) -> i32;
}

fn alloc32(len: usize) -> *mut u8 {
    let p = unsafe { mmap(std::ptr::null_mut(), len, 3, 0x22 | 0x40, -1, 0) };
    assert!(p as usize != usize::MAX && !p.is_null());
    p as *mut u8
}

fn make_vp(buf: *mut u8, width: i32, height: i32, xadd: i32) -> GraphicViewPortClass {
    GraphicViewPortClass {
        Offset: buf as u32 as i32,
        Width: width,
        Height: height,
        XAdd: xadd,
        Pitch: 0,
        ..Default::default()
    }
}

#[test]
fn clip_rect_pins() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_globals();
    // Fully inside: return 0, unchanged.
    let (mut x, mut y, mut w, mut h) = (10, 10, 20, 20);
    assert_eq!(
        unsafe { clip_rect(&mut x, &mut y, &mut w, &mut h, 100, 100) },
        0
    );
    assert_eq!((x, y, w, h), (10, 10, 20, 20));
    // Fully outside right: return -1, unchanged.
    let (mut x, mut y, mut w, mut h) = (200, 10, 20, 20);
    assert_eq!(
        unsafe { clip_rect(&mut x, &mut y, &mut w, &mut h, 100, 100) },
        -1
    );
    assert_eq!((x, y, w, h), (200, 10, 20, 20));
    // Left clip: width shrinks by the negative x, x becomes 0, return 1.
    let (mut x, mut y, mut w, mut h) = (-10, 10, 30, 20);
    assert_eq!(
        unsafe { clip_rect(&mut x, &mut y, &mut w, &mut h, 100, 100) },
        1
    );
    assert_eq!((x, y, w, h), (0, 10, 20, 20));
    // Right clip: width becomes width-x, return 1.
    let (mut x, mut y, mut w, mut h) = (90, 10, 30, 20);
    assert_eq!(
        unsafe { clip_rect(&mut x, &mut y, &mut w, &mut h, 100, 100) },
        1
    );
    assert_eq!((x, y, w, h), (90, 10, 10, 20));
    // Right clip to zero width: return -1 with w set to 0.
    let (mut x, mut y, mut w, mut h) = (100, 10, 30, 20);
    assert_eq!(
        unsafe { clip_rect(&mut x, &mut y, &mut w, &mut h, 100, 100) },
        -1
    );
    assert_eq!((x, y, w, h), (100, 10, 0, 20));
}

#[test]
fn confine_rect_pins() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_globals();
    let (mut x, mut y) = (10, 10);
    assert_eq!(unsafe { confine_rect(&mut x, &mut y, 20, 20, 100, 100) }, 0);
    assert_eq!((x, y), (10, 10));
    // Negative x: clamped to 0, return 1.
    let (mut x, mut y) = (-5, 10);
    assert_eq!(unsafe { confine_rect(&mut x, &mut y, 20, 20, 100, 100) }, 1);
    assert_eq!((x, y), (0, 10));
    // Right overflow: shifted left so x+w equals width, return 1.
    let (mut x, mut y) = (90, 10);
    assert_eq!(unsafe { confine_rect(&mut x, &mut y, 20, 20, 100, 100) }, 1);
    assert_eq!((x, y), (80, 10));
}

#[test]
fn bump_color_pins() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_globals();
    let mut pal = [10u8, 20, 30, 12, 18, 30];
    assert_eq!(
        unsafe { bump_color(pal.as_mut_ptr() as *mut c_void, 0, 1) },
        1
    );
    assert_eq!(pal, [11, 19, 30, 12, 18, 30]);
    // Toward itself: no change, return 0.
    assert_eq!(
        unsafe { bump_color(pal.as_mut_ptr() as *mut c_void, 0, 0) },
        0
    );
    assert_eq!(pal, [11, 19, 30, 12, 18, 30]);
    // Wrap direction: target below current decrements (sub carry path).
    let mut pal2 = [255u8, 0, 0, 0, 0, 0];
    assert_eq!(
        unsafe { bump_color(pal2.as_mut_ptr() as *mut c_void, 0, 1) },
        1
    );
    assert_eq!(pal2, [254, 0, 0, 0, 0, 0]);
}

#[test]
fn lcw_pins() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_globals();
    // Medium-length copy of 3 literal bytes, then end marker.
    let src = [0x83u8, b'A', b'B', b'C', 0x80];
    let mut dst = [0u8; 16];
    let n = unsafe {
        lcw_uncompress(
            src.as_ptr() as *mut c_void,
            dst.as_mut_ptr() as *mut c_void,
            100,
        )
    };
    assert_eq!(n, 3);
    assert_eq!(&dst[0..3], b"ABC");
    // Long run of 5 'X', then end marker.
    let src = [0xFEu8, 5, 0, b'X', 0x80];
    let mut dst = [0u8; 16];
    let n = unsafe {
        lcw_uncompress(
            src.as_ptr() as *mut c_void,
            dst.as_mut_ptr() as *mut c_void,
            100,
        )
    };
    assert_eq!(n, 5);
    assert_eq!(&dst[0..5], b"XXXXX");
    // Short run copying back 3 bytes after a literal run.
    let src = [0x83u8, b'A', b'B', b'C', 0x00, 3, 0x80];
    let mut dst = [0u8; 16];
    let n = unsafe {
        lcw_uncompress(
            src.as_ptr() as *mut c_void,
            dst.as_mut_ptr() as *mut c_void,
            100,
        )
    };
    assert_eq!(n, 6);
    assert_eq!(&dst[0..6], b"ABCABC");
    // Length clamping: literal run of 3 into a 2-byte budget.
    let src = [0x83u8, b'A', b'B', b'C', 0x80];
    let mut dst = [0u8; 16];
    let n = unsafe {
        lcw_uncompress(
            src.as_ptr() as *mut c_void,
            dst.as_mut_ptr() as *mut c_void,
            2,
        )
    };
    assert_eq!(n, 2);
    assert_eq!(&dst[0..2], b"AB");
}

#[test]
fn apply_xor_delta_pins() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_globals();
    // Shortdump 3, shortskip 5, shortrun 2 of 0xAA, long stop.
    let delta = [3u8, 0xFF, 0x0F, 0xF0, 0x85, 0, 2, 0xAA, 0x80, 0, 0];
    let mut target = [0u8; 16];
    let r = unsafe {
        apply_xor_delta(
            target.as_mut_ptr() as *mut std::ffi::c_char,
            delta.as_ptr() as *mut std::ffi::c_char,
        )
    };
    assert_eq!(r, 0);
    assert_eq!(
        target,
        [0xFF, 0x0F, 0xF0, 0, 0, 0, 0, 0, 0xAA, 0xAA, 0, 0, 0, 0, 0, 0]
    );
}

#[test]
fn fading_table_pins() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_globals();
    let mut pal = [0u8; 768];
    pal[15] = 100;
    let mut dest = [0xEEu8; 256];
    let r = unsafe {
        build_fading_table(
            pal.as_ptr() as *const c_void,
            dest.as_mut_ptr() as *const c_void,
            5,
            255,
        )
    };
    assert_eq!(r, dest.as_mut_ptr() as *mut c_void);
    assert_eq!(dest[0], 0);
    // Entry 1's ideal color is exactly entry 5: perfect match.
    assert_eq!(dest[1], 5);
    // Entry 5 matches every zero entry at distance 10000; the shipped
    // unsigned compare records on equal, so the last candidate wins.
    assert_eq!(dest[5], 255);
    // NULL palette returns dest untouched.
    let mut dest2 = [7u8; 4];
    let r =
        unsafe { build_fading_table(std::ptr::null(), dest2.as_mut_ptr() as *const c_void, 0, 0) };
    assert_eq!(r, dest2.as_mut_ptr() as *mut c_void);
    assert_eq!(dest2, [7, 7, 7, 7]);
}

#[test]
fn set_palette_range_pins() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_globals();
    reset_palette_state();
    let mut pal = [0u8; 768];
    for (i, b) in pal.iter_mut().enumerate() {
        *b = (i % 251) as u8;
    }
    unsafe { set_palette_range(pal.as_mut_ptr() as *mut c_void) };
    assert_eq!(set_dd_palette_calls(), 1);
    assert_eq!(set_dd_palette_last(), pal.as_mut_ptr() as usize);
    assert_eq!(unsafe { current_palette_byte(0) }, 0);
    assert_eq!(unsafe { current_palette_byte(250) }, 250);
    assert_eq!(unsafe { current_palette_byte(251) }, 0);
    assert_eq!(unsafe { current_palette_byte(767) }, (767 % 251) as u8);
}

#[test]
fn viewport_pixel_and_fill_pins() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_globals();
    let buf = alloc32(4096);
    let mut vp = make_vp(buf, 8, 8, 0);
    let vpp = &mut vp as *mut GraphicViewPortClass as *mut c_void;
    unsafe {
        buffer_put_pixel(vpp, 3, 2, 77);
        assert_eq!(buffer_get_pixel(vpp, 3, 2), 77);
        // Out-of-bounds returns the coordinate (shipped eax quirk).
        assert_eq!(buffer_get_pixel(vpp, 8, 2), 8);
        assert_eq!(buffer_get_pixel(vpp, 3, 9), 9);
        buffer_put_pixel(vpp, 8, 0, 55);
        assert_eq!(*buf.add(0), 0);
        buffer_fill_rect(vpp, 1, 1, 3, 2, 9);
        assert_eq!(*buf.add(8 + 1), 9);
        assert_eq!(*buf.add(8 + 3), 9);
        assert_eq!(*buf.add(2 * 8 + 2), 9);
        assert_eq!(*buf.add(0), 0);
        assert_eq!(*buf.add(3 * 8 + 1), 0);
        buffer_clear(vpp, 4);
        assert_eq!(*buf.add(63), 4);
        assert_eq!(*buf.add(0), 4);
    }
    unsafe { munmap(buf as *mut c_void, 4096) };
}

#[test]
fn draw_line_pins() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_globals();
    let buf = alloc32(4096);
    let mut vp = make_vp(buf, 16, 16, 0);
    let vpp = &mut vp as *mut GraphicViewPortClass as *mut c_void;
    unsafe {
        buffer_draw_line(vpp, 2, 3, 10, 3, 7);
        for c in 2..=10 {
            assert_eq!(*buf.add(3 * 16 + c), 7);
        }
        assert_eq!(*buf.add(3 * 16 + 1), 0);
        assert_eq!(*buf.add(3 * 16 + 11), 0);
        buffer_clear(vpp, 0);
        buffer_draw_line(vpp, 0, 0, 3, 3, 5);
        assert_eq!(*buf.add(0), 5);
        assert_eq!(*buf.add(16 + 1), 5);
        assert_eq!(*buf.add(32 + 2), 5);
        assert_eq!(*buf.add(48 + 3), 5);
        assert_eq!(*buf.add(1), 0);
        // Fully off-screen line draws nothing.
        buffer_clear(vpp, 0);
        buffer_draw_line(vpp, -20, -20, -5, -5, 9);
        assert_eq!(*buf.add(0), 0);
    }
    unsafe { munmap(buf as *mut c_void, 4096) };
}

#[test]
fn blit_scale_topage_pins() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_globals();
    let sbuf = alloc32(4096);
    let dbuf = alloc32(4096);
    let mut svp = make_vp(sbuf, 4, 4, 0);
    let mut dvp = make_vp(dbuf, 4, 4, 0);
    for i in 0..16 {
        unsafe { *sbuf.add(i) = i as u8 };
    }
    let sp = &mut svp as *mut GraphicViewPortClass as *mut c_void;
    let dp = &mut dvp as *mut GraphicViewPortClass as *mut c_void;
    unsafe {
        // Identity blit returns the width.
        assert_eq!(linear_blit_to_linear(sp, dp, 0, 0, 0, 0, 4, 4, 0), 4);
        for i in 0..16 {
            assert_eq!(*dbuf.add(i), i as u8);
        }
        // Identity scale returns the step low word (0 here).
        for i in 0..16 {
            *dbuf.add(i) = 0;
        }
        assert_eq!(
            linear_scale_to_linear(sp, dp, 0, 0, 0, 0, 4, 4, 4, 4, 0, std::ptr::null_mut()),
            0
        );
        for i in 0..16 {
            assert_eq!(*dbuf.add(i), i as u8);
        }
        // Buffer_To_Page into a wider viewport returns the width.
        let big = alloc32(4096);
        let mut bvp = make_vp(big, 8, 8, 0);
        let bp = &mut bvp as *mut GraphicViewPortClass as *mut c_void;
        assert_eq!(buffer_to_page(2, 1, 4, 4, sbuf as *mut c_void, bp), 4);
        assert_eq!(*big.add(8 + 2), 0);
        assert_eq!(*big.add(8 + 3), 1);
        assert_eq!(*big.add(4 * 8 + 5), 15);
        munmap(big as *mut c_void, 4096);
    }
    unsafe {
        munmap(sbuf as *mut c_void, 4096);
        munmap(dbuf as *mut c_void, 4096);
    }
}

#[test]
fn stamp_and_remap_pins() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    reset_globals();
    // Icon set head in low memory; Map offset wraps MapPtr to 0 (no map).
    let base = alloc32(4096);
    unsafe {
        let ctl = base as *mut IControl_Type;
        (*ctl).Width = 2;
        (*ctl).Height = 2;
        (*ctl).Count = 1;
        (*ctl).Icons = 32;
        (*ctl).TransFlag = 64;
        (*ctl).Map = (0u32.wrapping_sub(base as u32)) as i32;
        *base.add(32) = 1;
        *base.add(33) = 0;
        *base.add(34) = 0;
        *base.add(35) = 2;
        *base.add(64) = 1;
    }
    unsafe { init_stamps(base as u32) };
    assert_eq!(stamp_global(4), 2);
    assert_eq!(stamp_global(5), 2);
    assert_eq!(stamp_global(6), 4);
    assert_eq!(stamp_global(7), 1);
    assert_eq!(stamp_global(1), base as u32 + 32);
    assert_eq!(stamp_global(2), base as u32 + 64);
    assert_eq!(stamp_global(3), 0);
    let buf = alloc32(4096);
    let mut vp = make_vp(buf, 4, 4, 0);
    let vpp = &mut vp as *mut GraphicViewPortClass as *mut c_void;
    unsafe {
        buffer_draw_stamp(vpp, base as *const c_void, 0, 0, 0, std::ptr::null());
        assert_eq!(*buf.add(0), 1);
        assert_eq!(*buf.add(1), 0);
        assert_eq!(*buf.add(4), 0);
        assert_eq!(*buf.add(5), 2);
        // Region remap: 1 becomes 42, 2 stays 2.
        let mut table = [0u8; 256];
        for (i, b) in table.iter_mut().enumerate() {
            *b = i as u8;
        }
        table[1] = 42;
        buffer_remap(vpp, 0, 0, 4, 1, table.as_mut_ptr() as *mut c_void);
        assert_eq!(*buf.add(0), 42);
        assert_eq!(*buf.add(1), 0);
    }
    unsafe {
        munmap(base as *mut c_void, 4096);
        munmap(buf as *mut c_void, 4096);
    }
}

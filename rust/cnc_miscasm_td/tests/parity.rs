//! Parity pins for `cnc_miscasm_td` (TIBERIANDAWN/MiscAsm.cpp).
//!
//! Every expected value below was produced by simulating the shipped
//! MSVC inline assembly instruction for instruction (and, for the asm
//! functions as a set, by running the shipped sequences through GNU
//! assembly: 3,708,267 checks, 0 mismatches — see
//! `tools/prepare_miscasm.py`). The differential harness
//! (`cpp/harness/miscasm_diff.cpp`) additionally compares both sides
//! over grids of inputs.

use cnc_miscasm_td::*;
use std::ffi::c_void;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

fn with_lock<R>(body: impl FnOnce() -> R) -> R {
    let guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let out = body();
    drop(guard);
    out
}

#[test]
fn distance_coord_pins() {
    assert_eq!(distance_coord(0, 0), 0);
    assert_eq!(distance_coord(0x0001_0000, 0), 1);
    assert_eq!(distance_coord(0x0000_0100, 0), 256);
    // The overflow case: the wrapped dx is negative yet `jg` is taken,
    // so dx is not negated and the result is (0x8081 >> 1).
    assert_eq!(distance_coord(0x0000_0101, 0x0000_8080), 16448);
    assert_eq!(distance_coord(0x0002_0003, 0x0001_0005), 2);
}

#[test]
fn desired_facing_pins() {
    // Same position: index 0 of each table.
    assert_eq!(desired_facing16(0, 0, 0, 0), 48);
    assert_eq!(desired_facing8(0, 0, 0, 0), 32);
    assert_eq!(desired_facing256(0, 0, 0, 0), 255);
    // Cardinal directions (y grows downward, so north is -y).
    assert_eq!(desired_facing16(0, 0, 10, 0), 64);
    assert_eq!(desired_facing16(0, 0, 0, -10), 0);
    assert_eq!(desired_facing16(0, 0, 0, 10), 128);
    assert_eq!(desired_facing16(0, 0, -10, 0), 192);
    assert_eq!(desired_facing8(0, 0, 10, 0), 64);
    assert_eq!(desired_facing8(0, 0, 0, -10), 0);
    assert_eq!(desired_facing256(0, 0, 0, -10), 0);
    assert_eq!(desired_facing256(0, 0, 0, 10), 127);
    assert_eq!(desired_facing256(0, 0, -10, 0), 192);
    // Shipped quirk: due east at 256-resolution is 63, not 64 (the
    // quotient is 0 and the saved 0x40 is decremented to 0x3F).
    assert_eq!(desired_facing256(0, 0, 10, 0), 63);
    assert_eq!(desired_facing256(0, 0, 10, -10), 32);
    // Diagonals / arbitrary points.
    assert_eq!(desired_facing16(100, 100, 50, 80), 208);
    assert_eq!(desired_facing8(100, 100, 50, 80), 192);
    assert_eq!(desired_facing256(100, 100, 50, 80), 204);
    assert_eq!(desired_facing16(0, 0, 3, 4), 112);
    assert_eq!(desired_facing8(0, 0, 3, 4), 96);
    assert_eq!(desired_facing256(0, 0, 3, 4), 103);
    assert_eq!(desired_facing16(1000, 2000, 1500, 1200), 16);
    assert_eq!(desired_facing8(1000, 2000, 1500, 1200), 32);
    assert_eq!(desired_facing256(1000, 2000, 1500, 1200), 20);
}

#[test]
fn cardinal_fixed_pins() {
    // TD is 8.8 fixed point.
    assert_eq!(cardinal_to_fixed(0, 12345), 0xFFFF);
    assert_eq!(cardinal_to_fixed(1, 1), 256);
    assert_eq!(cardinal_to_fixed(3, 1), 85);
    assert_eq!(cardinal_to_fixed(256, 256), 256);
    assert_eq!(cardinal_to_fixed(100000, 100000), 256);
    assert_eq!(fixed_to_cardinal(1, 256), 1);
    assert_eq!(fixed_to_cardinal(0, 0xFFFF), 0);
    assert_eq!(fixed_to_cardinal(3, 85), 1);
    // High byte set after the +0x80 rounding: saturates to 0xFFFF.
    assert_eq!(fixed_to_cardinal(100000, 100000), 0xFFFF);
    assert_eq!(fixed_to_cardinal(65536, 65536), 0);
}

#[test]
fn coord_cell_pins() {
    assert_eq!(coord_cell(0), 0);
    assert_eq!(coord_cell(0x0000_0100), 1);
    assert_eq!(coord_cell(0x0100_0000), 64);
    assert_eq!(coord_cell(0x0100_0100), 65);
    assert_eq!(coord_cell(0x1234_5678), 1238);
}

#[test]
fn calculate_crc_pins() {
    // Sane-remainder values (see lib doc on the shipped quirk); the
    // FILE000.BIN/ONLY.TXT pins match cnc_mixfile_td's shipped values.
    let cases: &[(&[u8], i32)] = &[
        (b"", 0),
        (b"A", 65),
        (b"AB", 16961),
        (b"ABC", 4407873),
        (b"ABCD", 1145258561),
        (b"FILE000.BIN", 1910492859),
        (b"ONLY.TXT", 116453580),
        (b"The quick brown fox", 746590399),
    ];
    for (data, expect) in cases {
        let got =
            unsafe { calculate_crc(data.as_ptr().cast::<c_void>().cast_mut(), data.len() as i32) };
        assert_eq!(got, *expect, "crc of {data:?}");
    }
    // Length >= 256 exercises the documented sane remainder.
    let mut data: Vec<u8> = (0..256).map(|i| i as u8).collect();
    data.push(b'A');
    assert_eq!(
        unsafe { calculate_crc(data.as_ptr().cast::<c_void>().cast_mut(), data.len() as i32) },
        3794145965_u32 as i32
    );
    let ff = [0xFFu8; 257];
    assert_eq!(
        unsafe { calculate_crc(ff.as_ptr().cast::<c_void>().cast_mut(), 257) },
        2147483904_u32 as i32
    );
}

#[test]
fn bound_pins() {
    assert_eq!(bound(5, 0, 10), 5);
    assert_eq!(bound(-1, 0, 10), 0);
    assert_eq!(bound(11, 0, 10), 10);
    assert_eq!(bound(0, 0, 10), 0);
    assert_eq!(bound(10, 0, 10), 10);
    // Reversed limits are swapped first (shipped behaviour).
    assert_eq!(bound(5, 10, 0), 5);
    assert_eq!(bound(-1, 10, 0), 0);
    assert_eq!(bound(11, 10, 0), 10);
    assert_eq!(bound(7, 7, 7), 7);
}

#[test]
fn reversal_pins() {
    assert_eq!(reverse_long(0x0123_4567), 0x6745_2301_u32 as i32);
    assert_eq!(reverse_long(0), 0);
    assert_eq!(reverse_long(-1), -1);
    assert_eq!(reverse_short(0x0123), 0x2301);
    assert_eq!(reverse_short(0x00FF), -256);
    assert_eq!(swap_long(0x0123_4567), 0x4567_0123_u32 as i32);
    assert_eq!(swap_long(0x0000_FFFF), 0xFFFF_0000_u32 as i32);
}

#[test]
fn bit_array_pins() {
    let mut words = [0u32; 8];
    let ptr = words.as_mut_ptr().cast::<c_void>();
    unsafe {
        set_bit(ptr, 0, 1);
        set_bit(ptr, 31, 1);
        set_bit(ptr, 32, 1);
        set_bit(ptr, 65, 1);
        assert_eq!(get_bit(ptr, 0), 1);
        assert_eq!(get_bit(ptr, 1), 0);
        assert_eq!(get_bit(ptr, 31), 1);
        assert_eq!(get_bit(ptr, 32), 1);
        assert_eq!(get_bit(ptr, 65), 1);
        assert_eq!(first_true_bit(ptr), 0);
        assert_eq!(first_false_bit(ptr), 1);
        set_bit(ptr, 0, 0);
        assert_eq!(get_bit(ptr, 0), 0);
        assert_eq!(first_true_bit(ptr), 31);
        assert_eq!(first_false_bit(ptr), 0);
        // Clearing an already-clear bit changes nothing else.
        set_bit(ptr, 1, 0);
        assert_eq!(words[0], 0x8000_0000);
    }
}

#[test]
fn first_bit_scans_words() {
    let words: [u32; 4] = [0, 0, 0x0000_0010, 0xFFFF_FFFF];
    let ptr = words.as_ptr().cast::<c_void>();
    unsafe {
        assert_eq!(first_true_bit(ptr), 68);
        assert_eq!(first_false_bit(ptr), 0);
    }
    let words: [u32; 4] = [0xFFFF_FFFF, 0xFFFF_FFFF, 0xFFFF_FFFF, 0x7FFF_FFFF];
    let ptr = words.as_ptr().cast::<c_void>();
    unsafe {
        assert_eq!(first_false_bit(ptr), 127);
    }
}

#[test]
fn strtrim_pins() {
    let cases: &[(&[u8], &[u8])] = &[
        (b"hello\0", b"hello\0"),
        (b"  hello\0", b"hello\0"),
        (b"hello  \0", b"hello\0"),
        (b"\t hello \t\0", b"hello\0"),
        (b"a b\0", b"a b\0"),
        (b"  a b  \0", b"a b\0"),
        // Only space and tab are stripped (not the isspace set).
        (b"\x0bhello\x0b\0", b"\x0bhello\x0b\0"),
        (b"\x0chello\r\0", b"\x0chello\r\0"),
    ];
    for (input, expect) in cases {
        let mut buf = input.to_vec();
        unsafe { strtrim(buf.as_mut_ptr().cast::<std::ffi::c_char>()) };
        // Bytes past the new NUL are whatever the input left there (the
        // shipped code does not clear them); compare through the NUL.
        let nul = |v: &[u8]| {
            v.iter()
                .position(|&b| b == 0)
                .map(|i| i + 1)
                .unwrap_or(v.len())
        };
        assert_eq!(&buf[..nul(&buf)], &expect[..nul(expect)]);
    }
    // Null is a no-op.
    unsafe { strtrim(std::ptr::null_mut()) };
}

#[test]
fn mem_copy_and_shake_pins() {
    let src = [1u8, 2, 3, 4, 5];
    let mut dst = [0u8; 5];
    unsafe { mem_copy(src.as_ptr().cast(), dst.as_mut_ptr().cast(), 5) };
    assert_eq!(dst, src);
    shake_screen(100);
    shake_screen(-1);
}

#[test]
fn fading_table_pins() {
    with_lock(|| {
        // The (i*37+11) palette at color 5, frac 128: values simulated
        // from the shipped instructions (see module doc).
        let pal: Vec<u8> = (0..768).map(|i| ((i * 37 + 11) & 0xFF) as u8).collect();
        let mut out = [0xEEu8; 256];
        let ret = unsafe {
            conquer_build_fading_table(pal.as_ptr().cast(), out.as_mut_ptr().cast(), 5, 128)
        };
        assert_eq!(ret, out.as_mut_ptr().cast::<c_void>());
        assert_eq!(out[0], 0);
        assert_eq!(&out[1..9], &[252, 240, 245, 249, 254, 250, 247, 243]);
        assert_eq!(out[100], 252);
        assert_eq!(out[239], 250);
        for (i, &byte) in out.iter().enumerate().skip(240) {
            assert_eq!(byte as usize, i);
        }

        // All-zero palette: every ideal is (0,0,0); entry 240 is an exact
        // match, so entries 1..240 all remap to 240.
        let pal = [0u8; 768];
        let mut out = [0xEEu8; 256];
        unsafe {
            conquer_build_fading_table(pal.as_ptr().cast(), out.as_mut_ptr().cast(), 0, 255);
        };
        assert_eq!(&out[0..8], &[0, 240, 240, 240, 240, 240, 240, 240]);

        // frac above 255 clamps to 255 (unsigned compare in the asm).
        let mut a = [0u8; 256];
        let mut b = [0u8; 256];
        let pal: Vec<u8> = (0..768).map(|i| ((i * 91 + 7) & 0xFF) as u8).collect();
        unsafe {
            conquer_build_fading_table(pal.as_ptr().cast(), a.as_mut_ptr().cast(), 3, 255);
            conquer_build_fading_table(pal.as_ptr().cast(), b.as_mut_ptr().cast(), 3, 1000);
        }
        assert_eq!(a, b);

        // Null palette/dest returns dest unchanged.
        let mut out = [0xAB_u8; 256];
        let ret = unsafe {
            conquer_build_fading_table(std::ptr::null(), out.as_mut_ptr().cast(), 0, 128)
        };
        assert_eq!(ret, out.as_mut_ptr().cast::<c_void>());
        assert!(out.iter().all(|&v| v == 0xAB));
    });
}

#[test]
fn fat_put_pixel_pins() {
    // The shipped GraphicViewPortClass.Offset is a 32-bit long holding the
    // page address in a 32-bit process; the generated code reconstructs
    // the pointer from that 32-bit value, so the page must live below
    // 4 GiB. MAP_32BIT gives exactly the shipped address space.
    extern "C" {
        fn mmap(
            addr: *mut c_void,
            length: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            offset: i64,
        ) -> *mut c_void;
        fn munmap(addr: *mut c_void, length: usize) -> i32;
    }
    const PROT_READ: i32 = 1;
    const PROT_WRITE: i32 = 2;
    const MAP_PRIVATE: i32 = 0x02;
    const MAP_ANONYMOUS: i32 = 0x20;
    const MAP_32BIT: i32 = 0x40;
    let page = unsafe {
        mmap(
            std::ptr::null_mut(),
            4096,
            PROT_READ | PROT_WRITE,
            MAP_PRIVATE | MAP_ANONYMOUS | MAP_32BIT,
            -1,
            0,
        )
    };
    assert!(!page.is_null() && page as usize != usize::MAX);
    assert!(
        (page as usize) < 0x1_0000_0000,
        "page not in 32-bit space: {page:p}"
    );
    let mut gvp = GraphicViewPortClass {
        Offset: page as usize as i32,
        Width: 8,
        Height: 8,
        XAdd: 0,
        Pitch: 0,
    };
    unsafe { fat_put_pixel(2, 3, 0x1AB, 2, &mut gvp) };
    // stride = 8; block at (2,3) size 2x2, colour truncated to a byte.
    let expect = |x: usize, y: usize| unsafe { *(page as *const u8).add(y * 8 + x) };
    assert_eq!(expect(2, 3), 0xAB);
    assert_eq!(expect(3, 3), 0xAB);
    assert_eq!(expect(2, 4), 0xAB);
    assert_eq!(expect(3, 4), 0xAB);
    assert_eq!(expect(1, 3), 0);
    assert_eq!(expect(4, 4), 0);
    assert_eq!(expect(2, 5), 0);

    // siz == 0, y == Height, x == Width: all no-ops.
    unsafe {
        fat_put_pixel(0, 0, 9, 0, &mut gvp);
        fat_put_pixel(0, 8, 9, 2, &mut gvp);
        fat_put_pixel(8, 0, 9, 2, &mut gvp);
    }
    assert_eq!(expect(2, 3), 0xAB);
    let nines = (0..64)
        .filter(|&i| unsafe { *(page as *const u8).add(i) } == 9)
        .count();
    assert_eq!(nines, 0);
    unsafe { munmap(page, 4096) };
}

#[test]
fn set_palette_range_pins() {
    with_lock(|| {
        reset_palette_state_local();
        // Null palette: no copy, no install.
        unsafe { set_palette_range(std::ptr::null_mut()) };
        assert_eq!(set_dd_palette_calls(), 0);
        assert_eq!(unsafe { current_palette_byte(0) }, 0);

        let mut pal: Vec<u8> = (0..768).map(|i| ((i * 13 + 5) & 0xFF) as u8).collect();
        unsafe { set_palette_range(pal.as_mut_ptr().cast::<c_void>()) };
        assert_eq!(set_dd_palette_calls(), 1);
        assert_eq!(set_dd_palette_last(), pal.as_ptr() as usize);
        for (i, &byte) in pal.iter().enumerate() {
            assert_eq!(unsafe { current_palette_byte(i) }, byte);
        }
    });
}

fn reset_palette_state_local() {
    reset_current_palette();
    reset_set_dd_palette();
}

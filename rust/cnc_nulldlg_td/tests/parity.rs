//! Parity pins for `Smart_Printf` / `Hex_Dump_Data` / `itoh`
//! (`TIBERIANDAWN/NULLDLG.CPP:8225,8251,8335`), read off the shipped
//! source. The C++ differential harness
//! (`cpp/harness/nulldlg_td_diff.cpp`) compares the same calls
//! against the extraction, including exact `printf` stdout capture
//! and the mono recorder log.
//!
//! One sequential suite for everything that touches the debug
//! globals or the mono log (process-global, like `cnc_monoc_td`);
//! `itoh` is pure and pinned separately.

use cnc_nulldlg_td::*;
use std::ffi::{c_char, CString};

fn itoh_str(i: i32) -> [u8; 3] {
    let mut buf = [0u8; 8];
    unsafe { itoh(i, buf.as_mut_ptr() as *mut c_char) };
    [buf[0], buf[1], buf[2]]
}

/// `itoh` emits exactly two hex digits of the low byte, `"00"` for
/// zero (`NULLDLG.CPP:8343-8358`): the nibble loop masks with `0xF`,
/// so values above 255 wrap to their low byte and negatives read as
/// their two's-complement low byte.
#[test]
fn itoh_pins() {
    assert_eq!(itoh_str(0), *b"00\0");
    assert_eq!(itoh_str(1), *b"01\0");
    assert_eq!(itoh_str(9), *b"09\0");
    assert_eq!(itoh_str(10), *b"0A\0");
    assert_eq!(itoh_str(15), *b"0F\0");
    assert_eq!(itoh_str(16), *b"10\0");
    assert_eq!(itoh_str(0xAB), *b"AB\0");
    assert_eq!(itoh_str(0xFF), *b"FF\0");
    assert_eq!(itoh_str(0x100), *b"00\0");
    assert_eq!(itoh_str(0x1234), *b"34\0");
    assert_eq!(itoh_str(-1), *b"FF\0");
    assert_eq!(itoh_str(-16), *b"F0\0");
}

fn set_flags(smart: bool, heap: bool, mono: u32) {
    set_debug_smart_print(smart);
    set_debug_heap_dump(heap);
    set_special_mono_enabled(mono);
    mono_log_reset();
}

#[test]
fn parity_suite() {
    // --- the shipped defaults (GLOBALS.CPP:55-56, SPECIAL.H Init)
    set_flags(false, false, 0);
    assert!(!debug_smart_print());
    assert!(!debug_heap_dump());
    assert_eq!(special_mono_enabled(), 0);

    // --- Smart_Printf routing (NULLDLG.CPP:8235-8247)
    // Mono path: Debug_Smart_Print && IsMonoEnabled -> Mono_Printf.
    {
        set_flags(true, false, 1);
        let fmt = CString::new("%s-%d-%c").unwrap();
        let hi = CString::new("hi").unwrap();
        unsafe {
            smart_printf(
                fmt.as_ptr(),
                &[
                    VaArg::Str(hi.as_ptr()),
                    VaArg::Int(42),
                    VaArg::Int('A' as i64),
                ],
            )
        };
        assert_eq!(mono_log_bytes(), b"hi-42-A");
    }
    // Silent path: neither flag -> nothing anywhere.
    {
        set_flags(false, false, 1);
        let fmt = CString::new("never seen").unwrap();
        unsafe { smart_printf(fmt.as_ptr(), &[]) };
        assert_eq!(mono_log_bytes(), b"");
    }
    // Heap-only path: prints via printf, not mono (exact stdout bytes
    // are pinned by the C++ harness's fd capture).
    {
        set_flags(false, true, 1);
        let fmt = CString::new("heap %05lX").unwrap();
        unsafe { smart_printf(fmt.as_ptr(), &[VaArg::Int(0xAB)]) };
        assert_eq!(mono_log_bytes(), b"");
    }
    // printf path (smart on, mono off) also leaves the log alone.
    {
        set_flags(true, false, 0);
        let fmt = CString::new("plain %s").unwrap();
        let s = CString::new("text").unwrap();
        unsafe { smart_printf(fmt.as_ptr(), &[VaArg::Str(s.as_ptr())]) };
        assert_eq!(mono_log_bytes(), b"");
    }

    // --- Hex_Dump_Data, mono route (NULLDLG.CPP:8251-8332)
    set_flags(true, false, 1);
    // Length 0 prints nothing.
    {
        let mut buf = [b'A'; 32];
        unsafe { hex_dump_data(buf.as_mut_ptr() as *mut c_char, 0) };
        assert_eq!(mono_log_bytes(), b"");
    }
    // Tail (length < 16): offset line, two values, then the empty
    // slots -- "   " each, plus a "  " separator at i = 4, 8, 12 --
    // then the raw chars. Between "42" and "AB": 1 (from "%s ") +
    // 14*3 (empty slots) + 3*2 (separators) + 2 (final "  ") = 51
    // spaces.
    {
        let mut buf = [0u8; 32];
        buf[0] = b'A';
        buf[1] = b'B';
        unsafe { hex_dump_data(buf.as_mut_ptr() as *mut c_char, 2) };
        let expected = format!("00000  41 42{}AB\n", " ".repeat(51));
        assert_eq!(mono_log_bytes(), expected.as_bytes());
    }
    // Full line: bytes 0x00..0x0F. Separators are the shipped 0xB3
    // byte plus a space before i = 4, 8, 12; a byte prints raw when
    // nonzero and (< 7 or > 11) and != 13, else '.'.
    {
        mono_log_reset();
        let mut buf = [0u8; 32];
        for (i, b) in buf.iter_mut().enumerate().take(16) {
            *b = i as u8;
        }
        unsafe { hex_dump_data(buf.as_mut_ptr() as *mut c_char, 16) };
        let mut expected: Vec<u8> = Vec::new();
        expected.extend_from_slice(b"00000  ");
        for i in 0..16u8 {
            if i != 0 && i & 3 == 0 {
                expected.extend_from_slice(b"\xb3 ");
            }
            expected.extend_from_slice(format!("{:02X} ", i).as_bytes());
        }
        expected.extend_from_slice(b"  ");
        // 0 -> '.', 1..=6 raw, 7..=11 '.', 12 raw, 13 '.', 14,15 raw.
        expected.extend_from_slice(b".");
        expected.extend_from_slice(&[1, 2, 3, 4, 5, 6]);
        expected.extend_from_slice(b".....");
        expected.push(12);
        expected.push(b'.');
        expected.push(14);
        expected.push(15);
        expected.push(b'\n');
        assert_eq!(mono_log_bytes(), expected);
    }
    // Second line's offset: 16 bytes of 'A' then one more byte --
    // the "%05lX" zero-pad holds at "00010" on the tail line.
    {
        mono_log_reset();
        let mut buf = [b'A'; 48];
        unsafe { hex_dump_data(buf.as_mut_ptr() as *mut c_char, 17) };
        let log = mono_log_bytes();
        let text = String::from_utf8_lossy(&log);
        assert!(text.starts_with("00000  41 41 "), "line 1: {text:?}");
        assert!(text.contains("\n00010  41 "), "line 2 offset: {text:?}");
        assert!(text.ends_with("A\n"), "tail char: {text:?}");
    }

    // --- the C ABI agrees with the safe wrappers
    {
        set_flags(true, false, 1);
        let fmt = CString::new("cabi %s %d").unwrap();
        let s = CString::new("via").unwrap();
        let kinds = [2i32, 0];
        let ints = [0i64, 7];
        let strs = [s.as_ptr()];
        unsafe {
            cnc_nulldlg_td_smart_printf(
                fmt.as_ptr(),
                kinds.as_ptr(),
                ints.as_ptr(),
                strs.as_ptr(),
                2,
            )
        };
        assert_eq!(mono_log_bytes(), b"cabi via 7");

        assert_eq!(unsafe { cnc_nulldlg_td_get_debug_smart_print() }, 1);
        assert_eq!(unsafe { cnc_nulldlg_td_get_debug_heap_dump() }, 0);
        assert_eq!(unsafe { cnc_nulldlg_td_get_special_mono_enabled() }, 1);
        unsafe {
            cnc_nulldlg_td_set_debug_heap_dump(1);
            cnc_nulldlg_td_set_special_mono_enabled(0);
        }
        assert!(debug_heap_dump());
        assert_eq!(special_mono_enabled(), 0);

        let mut out = [0u8; 4];
        unsafe { cnc_nulldlg_td_itoh(0xAB, out.as_mut_ptr() as *mut c_char) };
        assert_eq!(&out[..3], b"AB\0");

        // Mono log copy-out: length returned, NUL-terminated.
        let mut copy = [0u8; 16];
        let n = unsafe { cnc_nulldlg_td_mono_log_copy(copy.as_mut_ptr() as *mut c_char, 16) };
        assert_eq!(n, 10);
        assert_eq!(&copy[..11], b"cabi via 7\0");
    }

    // Restore the shipped defaults for any later test.
    set_flags(false, false, 0);
}

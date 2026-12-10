//! Parity pins for `MonoClass` (`TIBERIANDAWN/MONOC.CPP` /
//! `MONOC.H`), read off the shipped source. The C++ differential
//! harness (`cpp/harness/monoc_td_diff.cpp`) compares the same
//! operations against the extraction, including full-page RAM
//! snapshots.
//!
//! One sequential suite: the page RAM and `PageUsage` are
//! process-global, so the cases run in a fixed order in a single
//! test.

use cnc_monoc_td::*;
use std::ffi::c_void;

fn cell(page: i32, row: usize, col: usize) -> (u8, u8) {
    page_cell(page, row, col)
}

#[test]
fn shipped_constants() {
    assert_eq!(MonoClass_MonoClassPortEnums_COLUMNS, 80);
    assert_eq!(MonoClass_MonoClassPortEnums_LINES, 25);
    assert_eq!(MonoClass_MonoClassPortEnums_SIZE_OF_PAGE, 4000);
    assert_eq!(MonoClass_MonoClassPortEnums_DEFAULT_ATTRIBUTE, 2);
    assert_eq!(MonoClass_MonoClassPortEnums_CONTROL_PORT, 0x03B4);
    assert_eq!(MonoClass_MonoClassPortEnums_DATA_PORT, 0x03B5);
    assert_eq!(MonoClass_MonoClassPageEnums_MAX_MONO_PAGES, 16);
    assert_eq!(MonoClass_MonoClassPageEnums_SEGMENT, 0xB000);
    assert_eq!(MonoClass_BoxStyleType_COUNT, 4);
}

#[test]
fn parity_suite() {
    reset_pages();
    Mono::disable();

    // --- constructor defaults + disabled gates (MONOC.CPP:100,291,163)
    {
        let mut a = Mono::new();
        assert_eq!(a.page(), 0);
        assert_eq!(a.get_x(), 0);
        assert_eq!(a.get_y(), 0);
        assert_eq!(a.attrib(), 2);
        assert!(!Mono::is_enabled());
        // The constructor claims slot 0, so Get_Current() is this
        // object even before any View() (MONOC.CPP:106-112).
        assert_eq!(Mono::current_page(), 0);

        a.print_str("Hi");
        assert_eq!(cell(0, 0, 0), (0, 0));
        a.clear();
        assert_eq!(cell(0, 0, 0), (0, 0));
        a.draw_box(0, 0, 5, 3, 2, 0);
        assert_eq!(cell(0, 0, 0), (0, 0));
        // TD Set_Cursor's live body is `x = y; y = x;`
        // (MONOC.CPP:270-271): a no-op, unlike the RA build.
        a.set_cursor(3, 4);
        assert_eq!((a.get_x(), a.get_y()), (0, 0));

        // --- basic print + tab/CR handling (MONOC.CPP:432-506)
        Mono::enable();
        a.print_str("Hi");
        assert_eq!(cell(0, 0, 0), (b'H', 2));
        assert_eq!(cell(0, 0, 1), (b'i', 2));
        assert_eq!((a.get_x(), a.get_y()), (2, 0));

        reset_pages();
        a.text_print_str("", 0, 0, 2);
        a.print_str("A\tB\rC");
        assert_eq!(cell(0, 0, 0).0, b'A');
        // TD Print has no '\t' case: the tab is stored verbatim.
        assert_eq!(cell(0, 0, 1).0, b'\t');
        assert_eq!(cell(0, 0, 2).0, b'B');
        assert_eq!(cell(0, 1, 0).0, b'C');
        assert_eq!((a.get_x(), a.get_y()), (1, 1));

        reset_pages();
        a.text_print_str("", 0, 0, 2);
        a.print_str("A\nB");
        assert_eq!(cell(0, 1, 0).0, b'B');
        assert_eq!((a.get_x(), a.get_y()), (1, 1));

        // --- printf (MONOC.CPP:371) at a Text_Print-placed cursor
        reset_pages();
        a.text_print_str("", 0, 10, 2);
        assert_eq!((a.get_x(), a.get_y()), (0, 10));
        a.printf_str(
            "%d-%s-%x",
            &[
                VaArg::Int(42),
                VaArg::Str(b"hi\0".as_ptr() as *const i8),
                VaArg::UInt(255),
            ],
        );
        let row: Vec<u8> = (0..8).map(|c| cell(0, 10, c).0).collect();
        assert_eq!(&row, b"42-hi-ff");
        assert_eq!(a.get_x(), 8);

        // --- Text_Print does NOT restore the cursor in TD: the
        // restore is a Set_Cursor call, which is a no-op
        // (MONOC.CPP:539). The attribute IS restored.
        a.text_print_str("XY", 5, 5, 0x70);
        assert_eq!(cell(0, 5, 5), (b'X', 0x70));
        assert_eq!(cell(0, 5, 6), (b'Y', 0x70));
        assert_eq!((a.get_x(), a.get_y()), (7, 5));
        assert_eq!(a.attrib(), 2);

        // --- Draw_Box corners/edges (MONOC.CPP:163, CharData:75-80)
        reset_pages();
        a.draw_box(2, 2, 5, 3, 2, 0);
        assert_eq!(cell(0, 2, 2).0, 0xDA);
        assert_eq!(cell(0, 2, 6).0, 0xBF);
        assert_eq!(cell(0, 4, 6).0, 0xD9);
        assert_eq!(cell(0, 4, 2).0, 0xC0);
        assert_eq!(cell(0, 2, 3).0, 0xC4);
        assert_eq!(cell(0, 3, 2).0, 0xB3);
        a.draw_box(10, 2, 5, 3, 2, 3);
        assert_eq!(cell(0, 2, 10).0, 0xC9);
        assert_eq!(cell(0, 2, 14).0, 0xBB);
        assert_eq!(cell(0, 4, 14).0, 0xBC);
        assert_eq!(cell(0, 4, 10).0, 0xC8);

        // --- Clear fills the whole page; its Set_Cursor(0,0) is a
        // no-op in TD, so the cursor stays where it was.
        reset_pages();
        a.set_default_attribute(0x70);
        a.clear();
        assert_eq!(cell(0, 0, 0), (b' ', 0x70));
        assert_eq!(cell(0, 24, 79), (b' ', 0x70));
        assert_eq!((a.get_x(), a.get_y()), (7, 5));
    }

    // --- Scroll via Print at the bottom edge (MONOC.CPP:329-351):
    // LF to Y=25 calls Scroll(1), which memmoves up, blanks the
    // last row and decrements Y back to 24.
    {
        let mut b = Mono::new();
        assert_eq!(b.page(), 0);
        b.text_print_str("", 0, 24, 2);
        b.print_str("AB\nC");
        assert_eq!(cell(0, 23, 0).0, b'A');
        assert_eq!(cell(0, 23, 1).0, b'B');
        assert_eq!(cell(0, 24, 0).0, b'C');
        assert_eq!(cell(0, 24, 1), (b' ', 2));
        assert_eq!((b.get_x(), b.get_y()), (1, 24));
        b.scroll(0);
        assert_eq!(cell(0, 23, 0).0, b'A');
    }

    // --- View swaps with page 0; operator= has swapped memcpy
    // args in TD (MONOC.CPP:583), so assign copies this -> src.
    {
        let mut x = Mono::new();
        let mut y = Mono::new();
        assert_eq!((x.page(), y.page()), (0, 1));
        x.print_str("AAA");
        y.print_str("BBB");
        x.view();
        assert!(x.is_current());
        y.view();
        assert_eq!((x.page(), y.page()), (1, 0));
        assert!(y.is_current());
        assert!(!x.is_current());
        assert_eq!(Mono::current_page(), 0);
        assert_eq!(cell(0, 0, 0).0, b'B');
        assert_eq!(cell(1, 0, 0).0, b'A');

        y.print_str("Z");
        x.assign(&y);
        // Swapped: x's imagery (AAA, page 1) overwrites y's page 0.
        assert_eq!(cell(0, 0, 0).0, b'A');
        assert_eq!(cell(0, 0, 2).0, b'A');
        assert_eq!(cell(1, 0, 0).0, b'A');
        // And the trailing Set_Cursor(src.X, src.Y) is a no-op:
        // x's cursor (3,0) is not replaced by y's (4,0).
        assert_eq!((x.get_x(), x.get_y()), (3, 0));
        assert_eq!((y.get_x(), y.get_y()), (4, 0));
    }

    // --- C wrappers (MONOC.CPP:656-777); Mono_Y returns Get_X (761)
    // and Mono_Set_Cursor is a no-op in TD.
    reset_pages();
    assert_eq!(Mono::current_page(), -1);
    unsafe {
        cnc_monoc_td_mono_print(b"WRAP\0".as_ptr() as *const c_void);
    }
    assert_eq!(Mono::current_page(), 0);
    assert_eq!(cell(0, 0, 0).0, b'W');
    assert_eq!(cnc_monoc_td_mono_x(), 4);
    cnc_monoc_td_mono_set_cursor(3, 7);
    assert_eq!(cnc_monoc_td_mono_x(), 4);
    assert_eq!(cnc_monoc_td_mono_y(), 4);

    let kinds = [0i32];
    let ints = [21i64];
    let strs: [*const i8; 1] = [std::ptr::null()];
    assert_eq!(
        unsafe {
            cnc_monoc_td_mono_printf(
                b"%d\0".as_ptr() as *const i8,
                kinds.as_ptr(),
                ints.as_ptr(),
                strs.as_ptr(),
                1,
            )
        },
        2
    );
    assert_eq!(cell(0, 0, 4).0, b'2');
    assert_eq!(cell(0, 0, 5).0, b'1');

    Mono::disable();
    assert_eq!(
        unsafe {
            cnc_monoc_td_mono_printf(
                b"%d\0".as_ptr() as *const i8,
                kinds.as_ptr(),
                ints.as_ptr(),
                strs.as_ptr(),
                1,
            )
        },
        0
    );
    Mono::enable();
}

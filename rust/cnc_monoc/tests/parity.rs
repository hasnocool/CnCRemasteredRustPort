//! Parity pins for `MonoClass` (`REDALERT/MONOC.CPP` / `MONOC.H`),
//! read off the shipped source. The C++ differential harness
//! (`cpp/harness/monoc_diff.cpp`) compares the same operations
//! against the extraction, including full-page RAM snapshots.
//!
//! One sequential suite: the page RAM, string table and `PageUsage`
//! are process-global, so the cases run in a fixed order in a
//! single test.

use cnc_monoc::*;
use std::ffi::c_void;

fn cell(page: i32, row: usize, col: usize) -> (u8, u8) {
    page_cell(page, row, col)
}

#[test]
fn shipped_constants() {
    assert_eq!(MonoClass_MonoClassPageEnums_COLUMNS, 80);
    assert_eq!(MonoClass_MonoClassPageEnums_LINES, 25);
    assert_eq!(MonoClass_MonoClassPageEnums_MAX_MONO_PAGES, 16);
    assert_eq!(MonoClass_MonoAttribute_INVISIBLE, 0);
    assert_eq!(MonoClass_MonoAttribute_UNDERLINE, 1);
    assert_eq!(MonoClass_MonoAttribute_BLINKING, 144);
    assert_eq!(MonoClass_MonoAttribute_NORMAL, 2);
    assert_eq!(MonoClass_MonoAttribute_INVERSE, 112);
    assert_eq!(MonoClass_MonoClassPortEnums_SIZE_OF_PAGE, 4000);
    assert_eq!(MonoClass_BoxStyleType_COUNT, 4);
}

#[test]
fn parity_suite() {
    clear_text_strings();
    reset_pages();
    Mono::disable();
    set_text_string(7, "SEVEN");
    set_text_string(9, "%d+%d");

    // --- constructor defaults + disabled gates (MONOC.CPP:120,420,618)
    {
        let mut a = Mono::new();
        assert_eq!(a.page(), 0);
        assert_eq!(a.get_x(), 0);
        assert_eq!(a.get_y(), 0);
        assert_eq!(a.attrib(), MonoClass_MonoAttribute_NORMAL);
        assert_eq!(a.sub_x(), 0);
        assert_eq!(a.sub_y(), 0);
        assert_eq!(a.sub_w(), 80);
        assert_eq!(a.sub_h(), 25);
        assert!(!Mono::is_enabled());
        // The constructor claims slot 0, so Get_Current() is this
        // object even before any View() (MONOC.CPP:120-128).
        assert_eq!(Mono::current_page(), 0);

        a.print_str("Hi");
        assert_eq!(cell(0, 0, 0), (0, 0));
        a.clear();
        assert_eq!(cell(0, 0, 0), (0, 0));
        a.draw_box(0, 0, 5, 3, MonoClass_MonoAttribute_NORMAL, 0);
        assert_eq!(cell(0, 0, 0), (0, 0));
        // Set_Cursor has no Enabled gate outside the #if (0) block.
        a.set_cursor(3, 4);
        assert_eq!((a.get_x(), a.get_y()), (3, 4));
        a.set_cursor(0, 0);

        // --- basic print + tab/CR handling (MONOC.CPP:618-688)
        Mono::enable();
        a.print_str("Hi");
        assert_eq!(cell(0, 0, 0), (b'H', 2));
        assert_eq!(cell(0, 0, 1), (b'i', 2));
        assert_eq!((a.get_x(), a.get_y()), (2, 0));

        reset_pages();
        a.set_cursor(0, 0);
        a.print_str("A\tB\rC");
        assert_eq!(cell(0, 0, 0).0, b'A');
        assert_eq!(cell(0, 0, 1).0, b' ');
        assert_eq!(cell(0, 0, 2).0, b'B');
        assert_eq!(cell(0, 1, 0).0, b'C');
        assert_eq!((a.get_x(), a.get_y()), (1, 1));

        // --- printf (MONOC.CPP:541,580) via both overloads
        reset_pages();
        a.set_cursor(0, 10);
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

        reset_pages();
        a.set_cursor(0, 11);
        a.printf_id(9, &[VaArg::Int(3), VaArg::Int(4)]);
        let row: Vec<u8> = (0..3).map(|c| cell(0, 11, c).0).collect();
        assert_eq!(&row, b"3+4");

        // --- Text_Print restores cursor + attribute (MONOC.CPP:710,744)
        a.set_cursor(1, 1);
        a.text_print_str("XY", 5, 5, MonoClass_MonoAttribute_INVERSE);
        assert_eq!(cell(0, 5, 5), (b'X', 0x70));
        assert_eq!(cell(0, 5, 6), (b'Y', 0x70));
        assert_eq!((a.get_x(), a.get_y()), (1, 1));
        assert_eq!(a.attrib(), MonoClass_MonoAttribute_NORMAL);
        a.text_print_id(0, 9, 9, MonoClass_MonoAttribute_INVERSE);
        assert_eq!(cell(0, 9, 9), (0, 0));
        a.text_print_id(7, 3, 3, MonoClass_MonoAttribute_NORMAL);
        assert_eq!(cell(0, 3, 3).0, b'S');
        assert_eq!(cell(0, 3, 7).0, b'N');

        // --- Fill_Attrib guard quirk: h >= SubH rejects (MONOC.CPP:460)
        reset_pages();
        a.set_cursor(0, 0);
        a.print_str("ABC");
        a.fill_attrib(0, 0, 3, 25, MonoClass_MonoAttribute_INVERSE);
        assert_eq!(cell(0, 0, 0), (b'A', 2));
        a.fill_attrib(0, 0, 3, 24, MonoClass_MonoAttribute_INVERSE);
        assert_eq!(cell(0, 0, 0), (b'A', 0x70));
        assert_eq!(cell(0, 0, 2), (b'C', 0x70));
        assert_eq!(cell(0, 0, 3), (0, 0));

        // --- Draw_Box corners/edges (MONOC.CPP:303, CharData:82-87)
        reset_pages();
        a.draw_box(2, 2, 5, 3, MonoClass_MonoAttribute_NORMAL, 0);
        assert_eq!(cell(0, 2, 2).0, 0xDA);
        assert_eq!(cell(0, 2, 6).0, 0xBF);
        assert_eq!(cell(0, 4, 6).0, 0xD9);
        assert_eq!(cell(0, 4, 2).0, 0xC0);
        assert_eq!(cell(0, 2, 3).0, 0xC4);
        assert_eq!(cell(0, 3, 2).0, 0xB3);
        a.draw_box(10, 2, 5, 3, MonoClass_MonoAttribute_NORMAL, 3);
        assert_eq!(cell(0, 2, 10).0, 0xC9);
        assert_eq!(cell(0, 2, 14).0, 0xBB);
        assert_eq!(cell(0, 4, 14).0, 0xBC);
        assert_eq!(cell(0, 4, 10).0, 0xC8);

        // --- Clear's transposed sub-window offsets (MONOC.CPP:432)
        reset_pages();
        a.sub_window(2, 3, 10, 5);
        a.set_default_attribute(MonoClass_MonoAttribute_INVERSE);
        a.clear();
        assert_eq!(cell(0, 2, 3), (b' ', 0x70));
        assert_eq!(cell(0, 6, 12), (b' ', 0x70));
        assert_eq!(cell(0, 3, 2), (0, 0));
        assert_eq!(cell(0, 7, 3), (0, 0));
        assert_eq!((a.get_x(), a.get_y()), (0, 0));

        // --- Sub_Window / Set_Cursor clamps (MONOC.CPP:241,379)
        a.sub_window(100, 100, -1, -1);
        assert_eq!((a.sub_x(), a.sub_y(), a.sub_w(), a.sub_h()), (79, 24, 1, 1));
        a.sub_window(-5, -5, 10, 10);
        assert_eq!((a.sub_x(), a.sub_y(), a.sub_w(), a.sub_h()), (0, 0, 10, 10));
        a.sub_window(0, 0, -1, -1);
        a.set_cursor(1000, -3);
        assert_eq!((a.get_x(), a.get_y()), (80, 0));
        a.set_cursor(5, 100);
        assert_eq!((a.get_x(), a.get_y()), (5, 25));
    }

    // --- destructor releases the page; Scroll/Pan (MONOC.CPP:130,487,191)
    {
        let mut b = Mono::new();
        assert_eq!(b.page(), 0);
        b.print_str("L1\nL2\nL3");
        assert_eq!((b.get_x(), b.get_y()), (2, 2));
        b.scroll(1);
        assert_eq!(cell(0, 0, 0).0, b'L');
        assert_eq!(cell(0, 0, 1).0, b'2');
        assert_eq!(cell(0, 1, 1).0, b'3');
        assert_eq!(cell(0, 2, 0), (0, 0));
        assert_eq!(cell(0, 24, 0), (b' ', 2));
        assert_eq!(b.get_y(), 1);
        b.scroll(0);
        assert_eq!(cell(0, 0, 1).0, b'2');

        reset_pages();
        b.set_cursor(0, 0);
        b.sub_window(0, 0, -1, -1);
        b.set_cursor(0, 0);
        b.print_str("ABCDE");
        b.pan(2);
        assert_eq!(cell(0, 0, 0).0, b'C');
        assert_eq!(cell(0, 0, 2).0, b'E');
        assert_eq!(cell(0, 0, 78), (b' ', 2));
        assert_eq!(cell(0, 0, 79), (b' ', 2));
        assert_eq!(b.get_x(), 3);
        b.pan(0);
        assert_eq!(cell(0, 0, 0).0, b'C');
    }

    // --- View swaps with page 0; operator= copies imagery (MONOC.CPP:796,823)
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

        x.assign(&y);
        assert_eq!(cell(1, 0, 0).0, b'B');
        assert_eq!(cell(1, 0, 2).0, b'B');
        assert_eq!((x.get_x(), x.get_y()), (y.get_x(), y.get_y()));
    }

    // --- C wrappers (MONOC.CPP:867-1130); Mono_Y returns Get_X (1091)
    reset_pages();
    assert_eq!(Mono::current_page(), -1);
    unsafe {
        cnc_monoc_mono_print(b"WRAP\0".as_ptr() as *const c_void);
    }
    assert_eq!(Mono::current_page(), 0);
    assert_eq!(cell(0, 0, 0).0, b'W');
    assert_eq!(cnc_monoc_mono_x(), 4);
    cnc_monoc_mono_set_cursor(3, 7);
    assert_eq!(cnc_monoc_mono_x(), 3);
    assert_eq!(cnc_monoc_mono_y(), 3);

    let kinds = [0i32];
    let ints = [21i64];
    let strs: [*const i8; 1] = [std::ptr::null()];
    assert_eq!(
        unsafe {
            cnc_monoc_mono_printf(
                b"%d\0".as_ptr() as *const i8,
                kinds.as_ptr(),
                ints.as_ptr(),
                strs.as_ptr(),
                1,
            )
        },
        2
    );
    assert_eq!(cell(0, 7, 3).0, b'2');
    assert_eq!(cell(0, 7, 4).0, b'1');

    let ints2 = [5i64, 6];
    let kinds2 = [0i32, 0];
    assert_eq!(
        unsafe { cnc_monoc_mono_printf_id(9, kinds2.as_ptr(), ints2.as_ptr(), strs.as_ptr(), 2) },
        3
    );

    Mono::disable();
    assert_eq!(
        unsafe {
            cnc_monoc_mono_printf(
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

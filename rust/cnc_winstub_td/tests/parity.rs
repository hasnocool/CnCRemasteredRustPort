//! Parity pins for `WINSTUB.CPP` (shipped defines), read off the
//! shipped source. The C++ differential harness
//! (`cpp/harness/winstub_td_diff.cpp`) runs the same sequences on the
//! extraction and compares the 86-cell snapshot plus PCX buffers.

use cnc_winstub_td::*;
use std::ffi::c_void;
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

fn snap() -> Vec<i64> {
    snapshot()
}

fn cell(v: &[i64], i: usize) -> i64 {
    v[i]
}

#[test]
fn focus_loss_and_restore() {
    let _g = LOCK.lock().unwrap();
    reset_recorders();
    unsafe {
        cnc_winstub_td_set_mouse(1);
        cnc_winstub_td_set_sound_on(1);
        cnc_winstub_td_set_theme_playing(7);
        cnc_winstub_td_set_old_theme(-1);
        cnc_winstub_td_focus_loss();
    }
    let s = snap();
    assert_eq!(cell(&s, 34), 1); // Theme.Stop
    assert_eq!(cell(&s, 80), 1); // Theme.What_Is_Playing
    assert_eq!(cell(&s, 81), 7); // OldTheme saved
    assert_eq!(cell(&s, 51), 1); // Stop_Primary_Sound_Buffer
    assert_eq!(cell(&s, 38), 1); // WWMouse Clear_Cursor_Clip

    cnc_winstub_td_focus_restore();

    let s = snap();
    assert_eq!(cell(&s, 54), 1); // Restore_Cached_Icons
    assert_eq!(cell(&s, 35), 1); // Map.Flag_To_Redraw
    assert_eq!(cell(&s, 36), 1); // flag == true
    assert_eq!(cell(&s, 52), 1); // Start_Primary_Sound_Buffer
    assert_eq!(cell(&s, 53), 1); // TRUE == 1
    assert_eq!(cell(&s, 39), 1); // WWMouse Set_Cursor_Clip
    assert_eq!(cell(&s, 40), 1); // VisiblePage.Clear
    assert_eq!(cell(&s, 41), 1); // HiddenPage.Clear

    // Without a mouse the clip calls are skipped.
    reset_recorders();
    unsafe {
        cnc_winstub_td_set_mouse(0);
        cnc_winstub_td_focus_loss();
        cnc_winstub_td_focus_restore();
    }
    let s = snap();
    assert_eq!(cell(&s, 37), 0);
    assert_eq!(cell(&s, 38), -1);
    assert_eq!(cell(&s, 39), -1);
}

#[test]
fn any_locked_reads_both_pages() {
    let _g = LOCK.lock().unwrap();
    unsafe {
        cnc_winstub_td_set_lock_counts(0, 0);
        assert_eq!(cnc_winstub_td_any_locked(), 0);
        cnc_winstub_td_set_lock_counts(1, 0);
        assert_eq!(cnc_winstub_td_any_locked(), 1);
        cnc_winstub_td_set_lock_counts(0, 2);
        assert_eq!(cnc_winstub_td_any_locked(), 1);
    }
}

#[test]
fn vq_palette_flag_check_and_mask() {
    let _g = LOCK.lock().unwrap();
    reset_recorders();
    unsafe { cnc_winstub_td_set_palettes_read(0) };
    let mut pal = vec![0xFFu8; 768];
    unsafe {
        cnc_winstub_td_flag_to_set_palette(pal.as_mut_ptr(), 768, 42);
        assert_eq!(cnc_winstub_td_vq_palette(), pal.as_mut_ptr());
        cnc_winstub_td_check_vq_palette_set();
    }
    let s = snap();
    assert_eq!(cell(&s, 4), 768);
    assert_eq!(cell(&s, 5), 42);
    assert_eq!(cell(&s, 6), 0); // consumed
    assert!(pal.iter().all(|&b| b == 63)); // &= 63 mask
    assert_eq!(cell(&s, 55), 1); // Increase_Palette_Luminance
    assert_eq!(s[56..60].to_vec(), vec![15, 15, 15, 63]);
    assert_eq!(cell(&s, 61), 1); // Set_Palette recorder
    assert_eq!(
        unsafe { cnc_winstub_td_increase_palette() },
        pal.as_mut_ptr()
    );
    assert_eq!(
        unsafe { cnc_winstub_td_set_palette_last() },
        pal.as_mut_ptr()
    );

    // Second check is a no-op (flag cleared).
    cnc_winstub_td_check_vq_palette_set();
    assert_eq!(cell(&snap(), 55), 1);
}

#[test]
fn set_palette_copies_interp_table() {
    let _g = LOCK.lock().unwrap();
    reset_recorders();
    let mut src = vec![0u8; 65536];
    for (i, b) in src.iter_mut().enumerate() {
        *b = (i % 251) as u8;
    }
    unsafe {
        cnc_winstub_td_set_interp(5, src.as_mut_ptr());
        cnc_winstub_td_set_palette_counter(5);
        cnc_winstub_td_set_palettes_read(1);
        let mut pal = vec![0xC0u8; 768];
        cnc_winstub_td_set_palette(pal.as_mut_ptr(), 0, 0);
        assert_eq!(cnc_winstub_td_get_palette_counter(), 6);
        let mut table = vec![0u8; 65536];
        assert_eq!(
            cnc_winstub_td_interp_table_copy(table.as_mut_ptr(), 65536),
            65536
        );
        assert_eq!(table, src);
        cnc_winstub_td_set_palettes_read(0);
    }
}

#[test]
fn globals_and_noop_stubs() {
    let _g = LOCK.lock().unwrap();
    reset_recorders();
    let s = snap();
    assert_eq!(cell(&s, 0), 0x400 + 50); // CCFocusMessage = WM_USER+50
    assert_eq!(cell(&s, 1), -1); // DebugFile = INVALID_HANDLE_VALUE
    assert_eq!(cell(&s, 2), 1); // DebugColour
                                // ColourLookup (9 entries, RGB bytes as shipped).
    let expect: [i64; 27] = [
        0, 0, 0, 63, 0, 0, 0, 63, 0, 0, 0, 63, 63, 0, 63, 63, 63, 0, 0, 63, 63, 32, 32, 32, 63, 63,
        63,
    ];
    assert_eq!(&s[7..34], &expect[..]);

    // Create_Main_Window nulls MainWindow and returns.
    unsafe {
        cnc_winstub_td_set_main_window(0x1234usize as *mut c_void);
        assert_eq!(cell(&snap(), 48), 1);
        cnc_winstub_td_create_main_window(std::ptr::null_mut(), 1, 640, 480);
    }
    assert_eq!(cell(&snap(), 48), 0);

    // The compiled-out bodies stay no-ops.
    let before = snap();
    unsafe {
        cnc_winstub_td_output(1, 2);
        cnc_winstub_td_check_for_focus_loss();
        cnc_winstub_td_ccdebug_string(c"hi".as_ptr() as *mut i8);
        cnc_winstub_td_window_dialog_box(
            std::ptr::null_mut(),
            c"x".as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        );
        cnc_winstub_td_colour_debug(3);
    }
    assert_eq!(snap(), before);
}

#[test]
fn memory_error_handler_sequence() {
    let _g = LOCK.lock().unwrap();
    reset_recorders();
    let mut gamepal = vec![0u8; 768];
    unsafe {
        cnc_winstub_td_set_keyboard(1);
        cnc_winstub_td_set_game_palette(gamepal.as_mut_ptr());
        cnc_winstub_td_set_mouse_true_remaining(3);
        cnc_winstub_td_memory_error_handler();
    }
    let s = snap();
    assert_eq!(cell(&s, 83), 1); // GlyphX_Debug_Print
    assert_eq!(cell(&s, 40), 1); // VisiblePage.Clear
    assert_eq!(cell(&s, 61), 1); // Set_Palette(GamePalette)
    assert_eq!(
        unsafe { cnc_winstub_td_set_palette_last() },
        gamepal.as_mut_ptr()
    );
    assert_eq!(cell(&s, 63), 4); // Get_Mouse_State: 3 true + 1 false
    assert_eq!(cell(&s, 65), 3); // Show_Mouse
    assert_eq!(cell(&s, 74), 1); // CCMessageBox.Process
    assert_eq!(cell(&s, 75), 0); // third arg false
    assert_eq!(cell(&s, 84), 1); // Invalidate_Cached_Icons
    assert_eq!(cell(&s, 47), 0); // ReadyToQuit untouched (TD handler)
    assert_eq!(cell(&s, 46), 0); // Keyboard.Check never called
    assert_eq!(cell(&s, 66), 0); // PostMessage never called
    assert_eq!(cell(&s, 72), 0); // ExitProcess never called

    let mut a = [0i8; 128];
    let mut b = [0i8; 128];
    let mut gr = [0i8; 128];
    unsafe {
        cnc_winstub_td_msgbox_copy_a(a.as_mut_ptr(), 128);
        cnc_winstub_td_msgbox_copy_b(b.as_mut_ptr(), 128);
        cnc_winstub_td_glyph_copy(gr.as_mut_ptr(), 128);
    }
    let sa = unsafe { std::ffi::CStr::from_ptr(a.as_ptr()) }
        .to_str()
        .unwrap()
        .to_owned();
    let sb = unsafe { std::ffi::CStr::from_ptr(b.as_ptr()) }
        .to_str()
        .unwrap()
        .to_owned();
    let sg = unsafe { std::ffi::CStr::from_ptr(gr.as_ptr()) }
        .to_str()
        .unwrap()
        .to_owned();
    assert_eq!(sa, "Error - out of memory.");
    assert_eq!(sb, "Abort");
    assert_eq!(sg, "Error - out of memory.");
}

#[allow(clippy::self_named_constructors)]
#[allow(clippy::too_many_arguments)]
fn pcx_header(
    id: u8,
    version: u8,
    pixelsize: u8,
    x: i16,
    y: i16,
    w: i16,
    h: i16,
    bpl: i16,
) -> Vec<u8> {
    let hdr = PCX_HEADER {
        id: id as i8,
        version: version as i8,
        encoding: 1,
        pixelsize: pixelsize as i8,
        x,
        y,
        width: w,
        height: h,
        xres: 0,
        yres: 0,
        ega_palette: [<RGB>::default(); 16],
        nothing: 0,
        color_planes: 1,
        byte_per_line: bpl,
        palette_type: 0,
        filler: [0; 58],
    };
    let size = std::mem::size_of::<PCX_HEADER>();
    let mut v = vec![0u8; size];
    unsafe {
        std::ptr::copy_nonoverlapping(&hdr as *const PCX_HEADER as *const u8, v.as_mut_ptr(), size);
    }
    v
}

#[test]
fn pcx_equal_width_rle_and_palette() {
    let _g = LOCK.lock().unwrap();
    let mut data = pcx_header(10, 5, 8, 0, 0, 3, 1, 4);
    // 8 pixels: AA BB | CC CC CC DD EE FF (RLE + literal runs via RLE)
    data.extend_from_slice(&[
        0xC1, 0xAA, 0xC1, 0xBB, 0xC3, 0xCC, 0xC1, 0xDD, 0xC1, 0xEE, 0xC1, 0xFF,
    ]);
    // Palette at end: 768 bytes, values (i%32)*4 -> after >>2: i%32.
    let pal_start = data.len();
    for i in 0..768 {
        data.push(((i % 32) * 4) as u8);
    }
    register_file("parity_eq.pcx", data.clone());

    let mut palette = vec![0u8; 768];
    let pic = unsafe {
        cnc_winstub_td_read_pcx_file(
            c"parity_eq.pcx".as_ptr() as *mut i8,
            palette.as_mut_ptr() as *mut i8,
            std::ptr::null_mut(),
            0,
        )
    };
    assert!(!pic.is_null());
    assert_eq!(unsafe { cnc_winstub_td_pic_width(pic) }, 4);
    assert_eq!(unsafe { cnc_winstub_td_pic_height(pic) }, 2);
    let buf = unsafe { cnc_winstub_td_pic_buffer(pic) };
    let pixels = unsafe { std::slice::from_raw_parts(buf, 8) };
    assert_eq!(pixels, [0xAA, 0xBB, 0xCC, 0xCC, 0xCC, 0xDD, 0xEE, 0xFF]);
    for (i, &byte) in palette.iter().enumerate() {
        assert_eq!(byte, (i % 32) as u8, "palette byte {i}");
    }
    assert!(pal_start > 0);
    unsafe { cnc_winstub_td_pic_destroy(pic) };
}

#[test]
fn pcx_unequal_width_and_buff_branch() {
    let _g = LOCK.lock().unwrap();
    // byte_per_line (8) != width (4): per-row literals, then the
    // shipped trailing reads (i == width -> one byte, consumed if
    // <= 192). RLE markers are avoided here: this branch never masks
    // the signed-char read with 0xff (the equal branch does), so a
    // 0xC4 marker sign-extends into a huge count -- shipped behaviour
    // on this host, exercised only via literals.
    let mut data = pcx_header(10, 5, 8, 0, 0, 3, 1, 8);
    data.extend_from_slice(&[0x11, 0x12, 0x13, 0x14, 0x21, 0x22, 0x23, 0x24, 0x05]);
    register_file("parity_uneq.pcx", data);
    let pic = unsafe {
        cnc_winstub_td_read_pcx_file(
            c"parity_uneq.pcx".as_ptr() as *mut i8,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
        )
    };
    assert!(!pic.is_null());
    let buf = unsafe { cnc_winstub_td_pic_buffer(pic) };
    assert_eq!(
        unsafe { std::slice::from_raw_parts(buf, 8) },
        [0x11, 0x12, 0x13, 0x14, 0x21, 0x22, 0x23, 0x24]
    );
    unsafe { cnc_winstub_td_pic_destroy(pic) };

    // Buff branch: caller buffer + Size caps height at Size/width - 1.
    let mut data = pcx_header(10, 5, 8, 0, 0, 3, 8, 4);
    for i in 0..36u8 {
        data.push(0xC1);
        data.push(i);
    }
    register_file("parity_buff.pcx", data);
    let mut buff = vec![0u8; 64];
    let pic = unsafe {
        cnc_winstub_td_read_pcx_file(
            c"parity_buff.pcx".as_ptr() as *mut i8,
            std::ptr::null_mut(),
            buff.as_mut_ptr() as *mut c_void,
            64,
        )
    };
    assert!(!pic.is_null());
    // height = min(64/4 - 1, 9) = 9 -> wait: i = 16, min(15, 9) = 9.
    assert_eq!(unsafe { cnc_winstub_td_pic_height(pic) }, 9);
    assert_eq!(unsafe { cnc_winstub_td_pic_buffer(pic) }, buff.as_mut_ptr());
    assert_eq!(&buff[..4], [0, 1, 2, 3]);
    unsafe { cnc_winstub_td_pic_destroy(pic) };
}

#[test]
fn pcx_validation_and_load_title_screen() {
    let _g = LOCK.lock().unwrap();
    // All three magic fields wrong -> NULL (the shipped && chain).
    let mut bad = pcx_header(9, 4, 7, 0, 0, 3, 1, 4);
    bad.extend_from_slice(&[0xC8, 0x55]);
    register_file("parity_bad.pcx", bad);
    let pic = unsafe {
        cnc_winstub_td_read_pcx_file(
            c"parity_bad.pcx".as_ptr() as *mut i8,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
        )
    };
    assert!(pic.is_null());

    // Missing file -> NULL.
    let pic = unsafe {
        cnc_winstub_td_read_pcx_file(
            c"parity_missing.pcx".as_ptr() as *mut i8,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
        )
    };
    assert!(pic.is_null());

    // id wrong but version/pixelsize right: && chain passes, decodes.
    let mut data = pcx_header(9, 5, 8, 0, 0, 1, 0, 2);
    data.extend_from_slice(&[0xC2, 0x77]);
    register_file("parity_and.pcx", data);
    let pic = unsafe {
        cnc_winstub_td_read_pcx_file(
            c"parity_and.pcx".as_ptr() as *mut i8,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
        )
    };
    assert!(!pic.is_null());
    unsafe { cnc_winstub_td_pic_destroy(pic) };

    // Load_Title_Screen blits onto the viewport.
    let mut data = pcx_header(10, 5, 8, 0, 0, 3, 1, 4);
    data.extend_from_slice(&[0xC8, 0x99]);
    register_file("parity_title.pcx", data);
    let vp = unsafe { cnc_winstub_td_viewport_new(4, 2) };
    let mut palette = vec![0u8; 768];
    unsafe {
        cnc_winstub_td_load_title_screen(
            c"parity_title.pcx".as_ptr() as *mut i8,
            vp,
            palette.as_mut_ptr(),
        );
    }
    assert_eq!(unsafe { cnc_winstub_td_viewport_blit_calls(vp) }, 1);
    let vbuf = unsafe { cnc_winstub_td_viewport_buffer(vp) };
    assert_eq!(unsafe { std::slice::from_raw_parts(vbuf, 8) }, [0x99u8; 8]);
    unsafe { cnc_winstub_td_viewport_destroy(vp) };
}

//! Parity pins for `cnc_dllinterfaceeditor_td`
//! (TIBERIANDAWN/DLLInterfaceEditor.cpp).
//!
//! Every expected value below is the shipped behaviour read off the
//! pristine source (the differential harness
//! `cpp/harness/dllinterfaceeditor_td_diff.cpp` additionally compares
//! both sides over the same batteries). The stub recorders are the
//! translated closure, so recorder reads here are the same reads the
//! harness makes.

use cnc_dllinterfaceeditor_td::*;
use std::ffi::{c_char, CString};
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

fn with_lock<R>(body: impl FnOnce() -> R) -> R {
    let guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let out = body();
    drop(guard);
    out
}

fn reset() {
    stub_reset();
    stub_set_ccfile_available(0);
    stub_set_safe_array_fail_access(0);
    stub_set_editor_map_initialized(0);
    stub_set_map_fields(0, 0, 0, 0, 0);
    stub_set_palette_pointers_null();
    unsafe {
        stub_set_file_read_data(b"\0".as_ptr().cast(), 0);
        stub_set_scen_name_script(b"\0".as_ptr().cast());
        for which in 0..6 {
            stub_set_movie_name(which, b"\0".as_ptr().cast());
        }
    }
    stub_set_map_read_binary_ok(0);
    stub_set_map_read_binary_crc(0);
    stub_set_read_movies_ok(0);
}

fn cstr(s: &str) -> CString {
    CString::new(s).unwrap()
}

fn read_buf(buf: &[c_char]) -> String {
    let mut out = String::new();
    for &c in buf {
        if c == 0 {
            break;
        }
        out.push(c as u8 as char);
    }
    out
}

fn get_recorder(f: unsafe fn(*mut c_char, usize)) -> String {
    let mut buf = [0 as c_char; 4096];
    unsafe { f(buf.as_mut_ptr(), buf.len()) };
    read_buf(&buf)
}

fn get_scenario_name() -> String {
    let mut buf = [0 as c_char; 512];
    unsafe { stub_get_scenario_name(buf.as_mut_ptr(), buf.len()) };
    read_buf(&buf)
}

#[test]
fn startup_cleanup_pins() {
    with_lock(|| {
        reset();
        // Cleanup with everything null is a no-op SUCCESS.
        assert_eq!(cleanup(), 0);

        assert_eq!(startup(), 0);
        assert_eq!(stub_get_black_palette_null(), 0);
        assert_eq!(stub_get_game_palette_null(), 0);
        assert_eq!(stub_get_original_palette_null(), 0);
        assert_eq!(stub_get_white_palette_null(), 0);
        // MEM_CLEAR zero-fill; WhitePalette then memset to 63.
        assert_eq!(stub_get_white_palette_byte(0), 63);
        assert_eq!(stub_get_white_palette_byte(767), 63);
        assert_eq!(stub_get_game_palette_byte(0), 0);
        assert_eq!(stub_get_game_palette_byte(767), 0);
        assert_eq!(stub_get_set_palette_count(), 1);
        assert_eq!(stub_get_theater_data_null(), 1);
        assert_eq!(stub_get_low_theater_data_null(), 1);
        assert_eq!(stub_get_theater_icons_null(), 1);

        assert_eq!(cleanup(), 0);
    });
}

#[test]
fn setup_content_directory_pins() {
    with_lock(|| {
        reset();
        let dir = cstr("C:\\CNC");
        let cd = cstr("CONSOLE_1");
        unsafe { setup_content_directory_named(dir.as_ptr().cast_mut(), cd.as_ptr().cast_mut()) };
        assert_eq!(
            get_recorder(stub_get_set_search_drives_last),
            "C:\\CNC\\TIBERIAN_DAWN\\CONSOLE_1\\"
        );
        assert_eq!(stub_get_clear_search_drives_count(), 1);
        assert_eq!(stub_get_reset_raw_path_count(), 1);
        assert_eq!(stub_get_set_search_drives_count(), 1);

        // Index overload formats "CD<i>" then delegates.
        stub_reset();
        unsafe { setup_content_directory(dir.as_ptr().cast_mut(), 3) };
        assert_eq!(
            get_recorder(stub_get_set_search_drives_last),
            "C:\\CNC\\TIBERIAN_DAWN\\CD3\\"
        );
    });
}

#[test]
fn load_mix_files_pins() {
    with_lock(|| {
        reset();
        load_mix_files();
        // 6 shipped names: freed in reverse, then constructed+cached forward.
        assert_eq!(stub_get_mixfile_free_count(), 6);
        assert_eq!(stub_get_mixfile_ctor_count(), 6);
        assert_eq!(stub_get_mixfile_cache_count(), 6);
        assert_eq!(
            get_recorder(stub_get_mixfile_free_log),
            "WINTER.MIX;TEMPERAT.MIX;DESERT.MIX;SC-001.MIX;SC-000.MIX;GENERAL.MIX;"
        );
        assert_eq!(get_recorder(stub_get_mixfile_last_ctor), "WINTER.MIX");
    });
}

#[test]
fn cell_packing_pins() {
    with_lock(|| {
        // TD FUNCTION.H: XY_Cell ((y<<6)|(x)) truncated to short;
        // Cell_X (unsigned)cell & 0x3F; Cell_Y (unsigned)cell >> 6.
        assert_eq!(xy_cell(0, 0), 0);
        assert_eq!(xy_cell(3, 5), 323);
        assert_eq!(cell_x(323), 3);
        assert_eq!(cell_y(323), 5);
        assert_eq!(xy_cell(65, 66), 4289);
        assert_eq!(cell_x(4289), 1);
        assert_eq!(cell_y(4289), 67);
        assert_eq!(cell_x(-1), 63);
        assert_eq!(cell_y(-1), 67108863);
    });
}

#[test]
fn map_stats_and_clear_pins() {
    with_lock(|| {
        reset();
        let (mut w, mut h, mut t) = (0, 0, 0);
        assert_eq!(unsafe { get_map_stats(&mut w, &mut h, &mut t) }, 1);
        assert_eq!((w, h, t), (-1, -1, -1));
        assert_eq!(clear_map(), 1);
        assert_eq!(stub_get_mixfile_free_count(), 0);

        stub_set_map_fields(0, 0, 30, 40, 3);
        stub_set_editor_map_initialized(1);
        assert_eq!(unsafe { get_map_stats(&mut w, &mut h, &mut t) }, 0);
        assert_eq!((w, h, t), (31, 41, 3)); // theater is Map.Theater in TD

        assert_eq!(clear_map(), 0);
        assert_eq!(stub_get_map_init_clear_count(), 1);
        assert_eq!(stub_get_mixfile_free_count(), 6);
        assert_eq!(stub_get_editor_map_initialized(), 0);
        assert_eq!(stub_get_theater_data_null(), 1);
        assert_eq!(stub_get_theater_icons_null(), 1);
        assert_eq!(clear_map(), 1);
    });
}

#[test]
fn cell_data_pins() {
    with_lock(|| {
        reset();
        let mut name = [b'x' as c_char; 64];
        let (mut tt, mut icon) = (-7, -7);
        unsafe {
            stub_set_cell(323, 0, b"\0".as_ptr().cast(), 0, 42, std::ptr::null());
            assert_eq!(
                get_cell_data_by_index(323, name.as_mut_ptr(), 64, &mut tt, &mut icon),
                1
            );
        }
        assert_eq!(name[0], 0);
        assert_eq!((tt, icon), (-7, -7));

        unsafe {
            stub_set_cell(323, 1, b"CLEAR1\0".as_ptr().cast(), 7, 42, std::ptr::null());
            assert_eq!(
                get_cell_data_by_index(323, name.as_mut_ptr(), 64, &mut tt, &mut icon),
                0
            );
        }
        assert_eq!(read_buf(&name), "CLEAR1-0007");
        assert_eq!((tt, icon), (42, 7));

        let mut small = [b'x' as c_char; 5];
        unsafe {
            assert_eq!(
                get_cell_data_by_index(323, small.as_mut_ptr(), 5, &mut tt, &mut icon),
                0
            );
        }
        assert_eq!(read_buf(&small), "CLEA");

        assert_eq!(
            unsafe { get_cell_data(3, 5, name.as_mut_ptr(), 64, &mut tt, &mut icon) },
            1
        );

        stub_set_editor_map_initialized(1);
        stub_set_map_fields(0, 0, 10, 10, 0);
        unsafe {
            assert_eq!(
                get_cell_data(3, 5, name.as_mut_ptr(), 64, &mut tt, &mut icon),
                0
            );
        }
        assert_eq!(read_buf(&name), "CLEAR1-0007");

        // Origin (5,6) size 127x128: origin (4,5), (1,1) -> XY_Cell(5,6)=389.
        stub_set_map_fields(5, 6, 127, 128, 0);
        unsafe {
            stub_set_cell(389, 1, b"WALL01\0".as_ptr().cast(), 3, 9, std::ptr::null());
            assert_eq!(
                get_cell_data(1, 1, name.as_mut_ptr(), 64, &mut tt, &mut icon),
                0
            );
        }
        assert_eq!(read_buf(&name), "WALL01-0003");
        assert_eq!((tt, icon), (9, 3));
    });
}

#[test]
fn template_data_pins() {
    with_lock(|| {
        reset();
        let mut points: *mut tagSAFEARRAY = std::ptr::null_mut();
        assert_eq!(unsafe { get_template_data(216, &mut points) }, 1);
        assert_eq!(unsafe { get_template_data(255, &mut points) }, 1);
        assert_eq!(stub_get_template_ref_count(), 0);
        assert_eq!(stub_get_safe_array_create_count(), 0);

        let occupy: [i16; 4] = [0, 1, 64, 32767];
        unsafe {
            stub_set_template(std::ptr::null(), occupy.as_ptr());
            assert_eq!(get_template_data(5, &mut points), 1);
        }
        assert_eq!(stub_get_safe_array_create_count(), 0);

        // TD 6-bit packing: 64 -> X=0,Y=1.
        unsafe {
            stub_set_template(0x1234 as *const std::ffi::c_void, occupy.as_ptr());
            assert_eq!(get_template_data(5, &mut points), 0);
            assert_eq!(safearray_vt(points), 3);
            assert_eq!(safearray_elements(points), 6);
            let got: Vec<i32> = (0..6).map(|i| safearray_int(points, i)).collect();
            assert_eq!(got, vec![0, 0, 1, 0, 0, 1]);
        }
        assert_eq!(stub_get_safe_array_access_count(), 1);
        assert_eq!(stub_get_safe_array_unaccess_count(), 1);

        let empty: [i16; 1] = [32767];
        unsafe {
            stub_set_template(0x1234 as *const std::ffi::c_void, empty.as_ptr());
            assert_eq!(get_template_data(5, &mut points), 0);
            assert_eq!(safearray_elements(points), 0);
        }

        stub_reset();
        stub_set_safe_array_fail_access(1);
        unsafe {
            stub_set_template(0x1234 as *const std::ffi::c_void, occupy.as_ptr());
            assert_eq!(get_template_data(5, &mut points), 1);
        }
        assert_eq!(stub_get_safe_array_create_count(), 1);
        assert_eq!(stub_get_safe_array_unaccess_count(), 0);
    });
}

#[test]
fn texture_buffer_pins() {
    with_lock(|| {
        reset();
        stub_set_map_fields(0, 0, 10, 10, 0);
        stub_set_editor_map_initialized(1);
        // Cell (0,0) icon 5: Draw_Stamp byte i = (35 + 3i) & 0xFF; pixel
        // (0,0) reads palette index 35 -> flat bytes 105,106,107 << 2.
        unsafe {
            stub_set_cell(0, 1, b"CLEAR1\0".as_ptr().cast(), 5, 42, std::ptr::null());
        }
        stub_set_palette_byte(105, 10);
        stub_set_palette_byte(106, 20);
        stub_set_palette_byte(107, 30);
        stub_set_palette_byte(114, 63); // pixel (1,0): index 38 -> 114..
        let (mut w, mut h) = (0, 0);
        let mut arr: *mut tagSAFEARRAY = std::ptr::null_mut();
        assert_eq!(
            unsafe { get_cell_texture_buffer(0, 0, &mut w, &mut h, &mut arr) },
            0
        );
        assert_eq!((w, h), (24, 24));
        assert_eq!(unsafe { safearray_vt(arr) }, 17);
        assert_eq!(unsafe { safearray_elements(arr) }, 24 * 24 * 3);
        let px0: Vec<i32> = (0..3).map(|i| unsafe { safearray_byte(arr, i) }).collect();
        let px1: Vec<i32> = (3..6).map(|i| unsafe { safearray_byte(arr, i) }).collect();
        assert_eq!(px0, vec![40, 80, 120]);
        assert_eq!(px1, vec![252, 0, 0]);
        assert_eq!(stub_get_draw_stamp_count(), 1);
        // WINDOW_CUSTOM is 6 in TD.
        assert_eq!(stub_get_window_list(6, 0), 0);
        assert_eq!(stub_get_window_list(6, 1), 0);
        assert_eq!(stub_get_window_list(6, 2), 24);
        assert_eq!(stub_get_window_list(6, 3), 24);

        stub_reset();
        unsafe {
            stub_set_cell(0, 0, b"\0".as_ptr().cast(), 0, 42, std::ptr::null());
            assert_eq!(get_cell_texture_buffer(0, 0, &mut w, &mut h, &mut arr), 1);
        }
        assert_eq!(stub_get_safe_array_create_count(), 0);
    });
}

#[test]
fn load_map_by_scenario_name_pins() {
    with_lock(|| {
        reset();
        let dir = cstr("C:\\CNC");
        let name = cstr("scg01ea");
        // TD shipped stub: always FAILURE, no recorder activity.
        assert_eq!(
            unsafe { load_map_by_scenario_name(dir.as_ptr().cast_mut(), name.as_ptr().cast_mut()) },
            1
        );
        assert_eq!(stub_get_set_scenario_name_count(), 0);
        assert_eq!(stub_get_set_search_drives_count(), 0);
    });
}

fn load_map_ok(house: &str, idx: i32, ew: &str, var: &str) -> i32 {
    let dir = cstr("C:\\CNC");
    let house = cstr(house);
    let ew = cstr(ew);
    let var = cstr(var);
    unsafe {
        load_map(
            dir.as_ptr().cast_mut(),
            house.as_ptr().cast_mut(),
            idx,
            ew.as_ptr().cast_mut(),
            var.as_ptr().cast_mut(),
        )
    }
}

fn setup_load_map_success() {
    reset();
    stub_set_ccfile_available(1);
    unsafe {
        stub_set_file_read_data(b"ABC\0".as_ptr().cast(), 3);
        stub_set_scen_name_script(b"scg21ea\0".as_ptr().cast());
    }
    stub_set_map_read_binary_ok(1);
    stub_set_map_read_binary_crc(0xDEAD_BEEF);
}

#[test]
fn load_map_pins() {
    with_lock(|| {
        // GDI 30 -> CD5 (CONSOLE_2), player GDI (0), GAME_NORMAL (0).
        setup_load_map_success();
        assert_eq!(load_map_ok("GDI", 30, "w", "b"), 0);
        assert_eq!(stub_get_scen_player(), 0);
        assert_eq!(stub_get_game_to_play(), 0);
        assert_eq!(stub_get_scenario(), 30);
        assert_eq!(stub_get_build_level(), 7);
        assert_eq!(stub_get_scen_dir(), 1); // WEST
        assert_eq!(stub_get_set_scenario_name_last_player(), 0);
        assert_eq!(stub_get_set_scenario_name_last_var(), 1); // B
        assert_eq!(get_scenario_name(), "scg21ea");
        assert_eq!(
            get_recorder(stub_get_set_search_drives_last),
            "C:\\CNC\\TIBERIAN_DAWN\\CONSOLE_2\\"
        );
        assert_eq!(stub_get_mixfile_ctor_count(), 6);
        assert_eq!(get_recorder(stub_get_ccfile_last_name), "scg21ea.INI");
        assert_eq!(stub_get_file_read_count(), 1);
        assert_eq!(stub_get_file_read_last_size(), 131072 - 1);
        assert_eq!(stub_get_map_one_time_editor_count(), 1);
        assert_eq!(stub_get_map_read_ini_count(), 1);
        assert_eq!(stub_get_map_read_ini_checksum(), 65 + 66 + 67);
        assert_eq!(stub_get_map_read_binary_count(), 1);
        assert_eq!(get_recorder(stub_get_map_read_binary_last_root), "scg21ea");
        assert_eq!(stub_get_scenario_crc(), 0xDEAD_BEEF);
        assert_eq!(stub_get_editor_map_initialized(), 1);

        // GDI 60..72 -> CD4 (CONSOLE_1); GDI 20 -> CD3 default arm.
        setup_load_map_success();
        assert_eq!(load_map_ok("GDI", 60, "e", "x"), 0);
        assert_eq!(
            get_recorder(stub_get_set_search_drives_last),
            "C:\\CNC\\TIBERIAN_DAWN\\CONSOLE_1\\"
        );
        assert_eq!(stub_get_scen_dir(), 0); // EAST
        assert_eq!(stub_get_set_scenario_name_last_var(), 0); // A

        setup_load_map_success();
        assert_eq!(load_map_ok("GDI", 20, "e", "c"), 0);
        assert_eq!(
            get_recorder(stub_get_set_search_drives_last),
            "C:\\CNC\\TIBERIAN_DAWN\\CD3\\"
        );
        assert_eq!(stub_get_set_scenario_name_last_var(), 2); // C

        // NOD 81 -> CD5 and the index is rewritten to 21.
        setup_load_map_success();
        assert_eq!(load_map_ok("NOD", 81, "w", "d"), 0);
        assert_eq!(stub_get_scen_player(), 1);
        assert_eq!(stub_get_scenario(), 21);
        assert_eq!(stub_get_set_scenario_name_last_scenario(), 21);
        assert_eq!(stub_get_set_scenario_name_last_var(), 3); // D
        assert_eq!(
            get_recorder(stub_get_set_search_drives_last),
            "C:\\CNC\\TIBERIAN_DAWN\\CONSOLE_2\\"
        );

        // NOD 22 -> CD5 without rewrite; NOD 62 -> CD2 default.
        setup_load_map_success();
        assert_eq!(load_map_ok("NOD", 22, "w", "a"), 0);
        assert_eq!(stub_get_scenario(), 22);
        setup_load_map_success();
        assert_eq!(load_map_ok("NOD", 62, "w", "a"), 0);
        assert_eq!(
            get_recorder(stub_get_set_search_drives_last),
            "C:\\CNC\\TIBERIAN_DAWN\\CD2\\"
        );

        // MULTI -> player MPLAYER (4), GAME_GLYPHX_MULTIPLAYER (5), CD1.
        setup_load_map_success();
        assert_eq!(load_map_ok("MULTI", 5, "w", "a"), 0);
        assert_eq!(stub_get_scen_player(), 4);
        assert_eq!(stub_get_game_to_play(), 5);
        assert_eq!(
            get_recorder(stub_get_set_search_drives_last),
            "C:\\CNC\\TIBERIAN_DAWN\\CD1\\"
        );

        // JUR -> player JP (2), CD1.
        setup_load_map_success();
        assert_eq!(load_map_ok("JUR", 5, "w", "a"), 0);
        assert_eq!(stub_get_scen_player(), 2);
        assert_eq!(stub_get_game_to_play(), 0);

        // File unavailable: FAILURE before Read_INI/Read_Binary.
        reset();
        stub_set_ccfile_available(0);
        unsafe { stub_set_scen_name_script(b"scg21ea\0".as_ptr().cast()) };
        assert_eq!(load_map_ok("GDI", 30, "w", "b"), 1);
        assert_eq!(stub_get_map_read_ini_count(), 0);
        assert_eq!(stub_get_map_read_binary_count(), 0);
        assert_eq!(stub_get_editor_map_initialized(), 0);

        // Read_Binary failure: FAILURE, CRC still written by the stub.
        setup_load_map_success();
        stub_set_map_read_binary_ok(0);
        assert_eq!(load_map_ok("GDI", 30, "w", "b"), 1);
        assert_eq!(stub_get_map_read_binary_count(), 1);
        assert_eq!(stub_get_scenario_crc(), 0xDEAD_BEEF);
        assert_eq!(stub_get_editor_map_initialized(), 0);
    });
}

#[test]
fn get_scenario_names_pins() {
    with_lock(|| {
        reset();
        stub_set_ccfile_available(0);
        let dir = cstr("C:\\CNC");
        assert_eq!(unsafe { get_scenario_names(dir.as_ptr().cast_mut(), 2) }, 0);
        assert_eq!(stub_get_set_shape_buffer_count(), 1);
        assert_eq!(stub_get_set_shape_buffer_last_size(), 131072);
        assert_eq!(stub_get_mixfile_ctor_count(), 6);
        assert_eq!(
            get_recorder(stub_get_set_search_drives_last),
            "C:\\CNC\\TIBERIAN_DAWN\\CD2\\"
        );
        // 26 teams x 99 scenarios x 2 directions x 4 variants.
        assert_eq!(stub_get_ccfile_is_available_count(), 26 * 99 * 2 * 4);
        assert_eq!(stub_get_read_movies_count(), 0);
        let _ = std::fs::remove_file("d:\\TD_Disk2_Names.txt");
    });
}

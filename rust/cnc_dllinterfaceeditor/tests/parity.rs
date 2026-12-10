//! Parity pins for `cnc_dllinterfaceeditor` (REDALERT/DLLInterfaceEditor.cpp).
//!
//! Every expected value below is the shipped behaviour read off the
//! pristine source (the differential harness
//! `cpp/harness/dllinterfaceeditor_diff.cpp` additionally compares both
//! sides over the same batteries). The stub recorders are the translated
//! closure, so recorder reads here are the same reads the harness makes.

use cnc_dllinterfaceeditor::*;
use std::ffi::{c_char, c_void, CString};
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
    stub_set_ini_load_result(1);
    stub_set_ini_get_int(-999);
    stub_set_dll_startup_result(0);
    stub_set_safe_array_fail_access(0);
    stub_set_editor_map_initialized(0);
    stub_set_map_fields(0, 0, 0, 0);
    stub_set_scen_theater(0);
    stub_set_scen_scenario(0);
    stub_set_build_level(0);
    unsafe {
        stub_set_scen_name_script(b"\0".as_ptr().cast());
        stub_set_scen_name(b"\0".as_ptr().cast());
    }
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

fn get_scen_name() -> String {
    let mut buf = [0 as c_char; 512];
    unsafe { stub_get_scen_name(buf.as_mut_ptr(), buf.len()) };
    read_buf(&buf)
}

fn get_redalert_ini() -> String {
    let mut buf = [0 as c_char; 512];
    unsafe { stub_get_redalert_ini(buf.as_mut_ptr(), buf.len()) };
    read_buf(&buf)
}

fn get_recorder(f: unsafe fn(*mut c_char, usize)) -> String {
    let mut buf = [0 as c_char; 4096];
    unsafe { f(buf.as_mut_ptr(), buf.len()) };
    read_buf(&buf)
}

#[test]
fn startup_cleanup_pins() {
    with_lock(|| {
        reset();
        // RA shipped quirk: Startup returns FAILURE (1) with the body
        // commented out, but RunningFromEditor is set.
        assert_eq!(startup(), 1);
        assert_eq!(stub_get_running_from_editor(), 1);
        assert_eq!(cleanup(), 0);
    });
}

#[test]
fn setup_content_directory_pins() {
    with_lock(|| {
        reset();
        let dir = cstr("C:\\CNC");
        let mut out = [0 as c_char; 260];
        // CD 1 (and the default arm for any other value).
        unsafe { setup_content_directory(dir.as_ptr().cast_mut(), 1, out.as_mut_ptr()) };
        assert_eq!(read_buf(&out), "C:\\CNC\\RED_ALERT\\CD1\\");
        assert_eq!(get_redalert_ini(), "C:\\CNC\\RED_ALERT\\CD1\\REDALERT.INI");
        assert_eq!(stub_get_clear_search_drives_count(), 1);
        assert_eq!(stub_get_reset_raw_path_count(), 1);
        assert_eq!(stub_get_set_search_drives_count(), 1);
        assert_eq!(
            get_recorder(stub_get_set_search_drives_last),
            "C:\\CNC\\RED_ALERT\\CD1\\"
        );

        stub_reset();
        unsafe { setup_content_directory(dir.as_ptr().cast_mut(), 2, out.as_mut_ptr()) };
        assert_eq!(read_buf(&out), "C:\\CNC\\RED_ALERT\\COUNTERSTRIKE\\");
        assert_eq!(
            get_redalert_ini(),
            "C:\\CNC\\RED_ALERT\\COUNTERSTRIKE\\REDALERT.INI"
        );

        stub_reset();
        unsafe { setup_content_directory(dir.as_ptr().cast_mut(), 3, out.as_mut_ptr()) };
        assert_eq!(read_buf(&out), "C:\\CNC\\RED_ALERT\\AFTERMATH\\");

        stub_reset();
        unsafe { setup_content_directory(dir.as_ptr().cast_mut(), 0, out.as_mut_ptr()) };
        assert_eq!(read_buf(&out), "C:\\CNC\\RED_ALERT\\CD1\\");
    });
}

#[test]
fn load_mix_files_pins() {
    with_lock(|| {
        reset();
        load_mix_files();
        // 15 shipped names: freed in reverse order, then constructed and
        // cached in forward order.
        assert_eq!(stub_get_mfcd_free_count(), 15);
        assert_eq!(stub_get_mfcd_ctor_count(), 15);
        assert_eq!(stub_get_mfcd_cache_count(), 15);
        assert_eq!(
            get_recorder(stub_get_mfcd_free_log),
            "INTERIOR.MIX;TEMPERAT.MIX;SNOW.MIX;ALLIES.MIX;RUSSIAN.MIX;CONQUER.MIX;\
             NCHIRES.MIX;HIRES.MIX;LOCAL.MIX;GENERAL.MIX;HIRES1.MIX;EXPAND.MIX;\
             EXPAND2.MIX;REDALERT.MIX;MAIN.MIX;"
        );
        assert_eq!(get_recorder(stub_get_mfcd_last_ctor), "INTERIOR.MIX");
    });
}

#[test]
fn cell_packing_pins() {
    with_lock(|| {
        // RA CELL_COMPOSITE: 7-bit X low, 7-bit Y above; assignments
        // truncate to 7 bits.
        assert_eq!(xy_cell(0, 0), 0);
        assert_eq!(xy_cell(3, 5), 643);
        assert_eq!(cell_x(643), 3);
        assert_eq!(cell_y(643), 5);
        assert_eq!(xy_cell(200, 300), 5704); // (200&0x7F) | ((300&0x7F)<<7)
        assert_eq!(cell_x(-1), 127);
        assert_eq!(cell_y(-1), 127);
        assert_eq!(cell_x(128), 0);
        assert_eq!(cell_y(128), 1);
    });
}

#[test]
fn map_stats_and_clear_pins() {
    with_lock(|| {
        reset();
        let (mut w, mut h, mut t) = (0, 0, 0);
        // Not initialized: -1/-1/-1 and FAILURE.
        assert_eq!(unsafe { get_map_stats(&mut w, &mut h, &mut t) }, 1);
        assert_eq!((w, h, t), (-1, -1, -1));
        assert_eq!(clear_map(), 1);

        stub_set_map_fields(0, 0, 30, 40);
        stub_set_scen_theater(2);
        stub_set_editor_map_initialized(1);
        assert_eq!(unsafe { get_map_stats(&mut w, &mut h, &mut t) }, 0);
        assert_eq!((w, h, t), (31, 41, 2));

        assert_eq!(clear_map(), 0);
        assert_eq!(stub_get_map_init_clear_count(), 1);
        assert_eq!(stub_get_editor_map_initialized(), 0);
        assert_eq!(clear_map(), 1);
        assert_eq!(stub_get_map_init_clear_count(), 1);
    });
}

#[test]
fn cell_data_pins() {
    with_lock(|| {
        reset();
        let mut name = [b'x' as c_char; 64];
        let (mut tt, mut icon) = (-7, -7);
        // By index, no template info: FAILURE, name[0] cleared, outs untouched.
        unsafe {
            stub_set_cell(643, 0, b"\0".as_ptr().cast(), 0, 42, std::ptr::null());
            assert_eq!(
                get_cell_data_by_index(643, name.as_mut_ptr(), 64, &mut tt, &mut icon),
                1
            );
        }
        assert_eq!(name[0], 0);
        assert_eq!((tt, icon), (-7, -7));

        // Hit: "CLEAR1" icon 7 -> "CLEAR1-0007", ttype from the cell.
        unsafe {
            stub_set_cell(643, 1, b"CLEAR1\0".as_ptr().cast(), 7, 42, std::ptr::null());
            assert_eq!(
                get_cell_data_by_index(643, name.as_mut_ptr(), 64, &mut tt, &mut icon),
                0
            );
        }
        assert_eq!(read_buf(&name), "CLEAR1-0007");
        assert_eq!((tt, icon), (42, 7));

        // Truncation to the caller's buffer size (snprintf semantics).
        let mut small = [b'x' as c_char; 5];
        unsafe {
            assert_eq!(
                get_cell_data_by_index(643, small.as_mut_ptr(), 5, &mut tt, &mut icon),
                0
            );
        }
        assert_eq!(read_buf(&small), "CLEA");

        // By XY: not initialized -> FAILURE before any cell read.
        assert_eq!(
            unsafe { get_cell_data(3, 5, name.as_mut_ptr(), 64, &mut tt, &mut icon) },
            1
        );

        // Initialized, origin (0,0), size 10x10 (both grow by the cap rule,
        // which does not move the origin): (3,5) -> cell 643.
        stub_set_editor_map_initialized(1);
        stub_set_map_fields(0, 0, 10, 10);
        unsafe {
            assert_eq!(
                get_cell_data(3, 5, name.as_mut_ptr(), 64, &mut tt, &mut icon),
                0
            );
        }
        assert_eq!(read_buf(&name), "CLEAR1-0007");

        // Origin (5,6) size 127x128: origin steps back to (4,5); width grows
        // to the 128 cap, height already at cap. (1,1) -> XY_Cell(5,6)=773.
        stub_set_map_fields(5, 6, 127, 128);
        unsafe {
            stub_set_cell(773, 1, b"WALL01\0".as_ptr().cast(), 3, 9, std::ptr::null());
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
        // Bounds: TEMPLATE_COUNT 401 and TEMPLATE_NONE 65535 rejected
        // before any template lookup.
        assert_eq!(unsafe { get_template_data(401, &mut points) }, 1);
        assert_eq!(unsafe { get_template_data(65535, &mut points) }, 1);
        assert_eq!(stub_get_template_ref_count(), 0);
        assert_eq!(stub_get_safe_array_create_count(), 0);

        // Null image data: lookup happens, no array created.
        let occupy: [i16; 4] = [0, 1, 128, 32767];
        unsafe {
            stub_set_template(std::ptr::null(), occupy.as_ptr());
            assert_eq!(get_template_data(5, &mut points), 1);
        }
        assert_eq!(stub_get_template_ref_count(), 1);
        assert_eq!(stub_get_template_last_index(), 5);
        assert_eq!(stub_get_safe_array_create_count(), 0);

        // Hit: occupy {0, 1, 128} -> VT_I4 array of 6 ints (x,y pairs);
        // 128 packs to X=0,Y=1 under the RA 7+7 composite.
        unsafe {
            stub_set_template(0x1234 as *const c_void, occupy.as_ptr());
            assert_eq!(get_template_data(5, &mut points), 0);
            assert_eq!(safearray_vt(points), 3);
            assert_eq!(safearray_elements(points), 6);
            let got: Vec<i32> = (0..6).map(|i| safearray_int(points, i)).collect();
            assert_eq!(got, vec![0, 0, 1, 0, 0, 1]);
        }
        assert_eq!(stub_get_safe_array_create_count(), 1);
        assert_eq!(stub_get_safe_array_last_vt(), 3);
        assert_eq!(stub_get_safe_array_last_elements(), 6);
        assert_eq!(stub_get_safe_array_access_count(), 1);
        assert_eq!(stub_get_safe_array_unaccess_count(), 1);

        // Empty occupy list: zero elements, still created and accessed.
        let empty: [i16; 1] = [32767];
        unsafe {
            stub_set_template(0x1234 as *const c_void, empty.as_ptr());
            assert_eq!(get_template_data(5, &mut points), 0);
            assert_eq!(safearray_elements(points), 0);
        }

        // Access failure: array created, FAILURE returned, no unaccess.
        stub_reset();
        stub_set_safe_array_fail_access(1);
        unsafe {
            stub_set_template(0x1234 as *const c_void, occupy.as_ptr());
            assert_eq!(get_template_data(5, &mut points), 1);
        }
        assert_eq!(stub_get_safe_array_create_count(), 1);
        assert_eq!(stub_get_safe_array_access_count(), 1);
        assert_eq!(stub_get_safe_array_unaccess_count(), 0);
    });
}

#[test]
fn texture_buffer_pins() {
    with_lock(|| {
        reset();
        stub_set_map_fields(0, 0, 10, 10);
        stub_set_editor_map_initialized(1);
        // Cell (0,0) icon 5: the stub Draw_Stamp fills byte i with
        // (5*7 + 3*i) & 0xFF, so pixel (0,0) reads palette index 35 and
        // pixel (1,0) reads 38.
        unsafe {
            stub_set_cell(0, 1, b"CLEAR1\0".as_ptr().cast(), 5, 42, std::ptr::null());
        }
        stub_set_palette_rgb(35, 10, 20, 30);
        stub_set_palette_rgb(38, 63, 63, 63);
        let (mut w, mut h) = (0, 0);
        let mut arr: *mut tagSAFEARRAY = std::ptr::null_mut();
        assert_eq!(
            unsafe { get_cell_texture_buffer(0, 0, &mut w, &mut h, &mut arr) },
            0
        );
        assert_eq!((w, h), (24, 24));
        assert_eq!(unsafe { safearray_vt(arr) }, 17);
        assert_eq!(unsafe { safearray_elements(arr) }, 24 * 24 * 3);
        // RGBClass components expand (v<<2)|(v>>6): 10->40, 20->80, 30->120.
        let px0: Vec<i32> = (0..3).map(|i| unsafe { safearray_byte(arr, i) }).collect();
        let px1: Vec<i32> = (3..6).map(|i| unsafe { safearray_byte(arr, i) }).collect();
        assert_eq!(px0, vec![40, 80, 120]);
        assert_eq!(px1, vec![252, 252, 252]);
        assert_eq!(stub_get_draw_stamp_count(), 1);
        assert_eq!(stub_get_draw_stamp_last_icon(), 5);
        // WINDOW_CUSTOM is 7 in RA; the editor writes the 24x24 rect there.
        assert_eq!(stub_get_window_list(7, 0), 0);
        assert_eq!(stub_get_window_list(7, 1), 0);
        assert_eq!(stub_get_window_list(7, 2), 24);
        assert_eq!(stub_get_window_list(7, 3), 24);

        // No template info on the cell: FAILURE, no array created.
        stub_reset();
        unsafe {
            stub_set_cell(0, 0, b"\0".as_ptr().cast(), 0, 42, std::ptr::null());
            assert_eq!(get_cell_texture_buffer(0, 0, &mut w, &mut h, &mut arr), 1);
        }
        assert_eq!(stub_get_safe_array_create_count(), 0);
        assert_eq!(stub_get_draw_stamp_count(), 0);
    });
}

#[test]
fn load_scenario_pins() {
    with_lock(|| {
        reset();
        unsafe { stub_set_scen_name(b"scg15ea.ini\0".as_ptr().cast()) };
        // File unavailable: FAILURE before any INI load.
        assert_eq!(load_scenario(), 1);
        assert_eq!(stub_get_ini_load_count(), 0);

        stub_set_ccfile_available(1);
        // INI result 0: FAILURE.
        stub_set_ini_load_result(0);
        assert_eq!(load_scenario(), 1);
        assert_eq!(stub_get_ini_load_count(), 1);
        assert_eq!(stub_get_map_one_time_count(), 0);

        // INI result 2 (digest warning): accepted only for 'M' maps < 25.
        stub_set_ini_load_result(2);
        unsafe { stub_set_scen_name(b"scg15ea.ini\0".as_ptr().cast()) };
        stub_set_scen_scenario(10);
        assert_eq!(load_scenario(), 1);
        unsafe { stub_set_scen_name(b"scM10ea.ini\0".as_ptr().cast()) };
        assert_eq!(load_scenario(), 0);
        assert_eq!(stub_get_editor_map_initialized(), 1);
        stub_set_scen_scenario(25);
        assert_eq!(load_scenario(), 1);

        // Result 1: success path; NewINIFormat comes from Get_Int
        // ("Basic"/"NewINIFormat", default 0 passthrough when unscripted).
        stub_reset();
        stub_set_ccfile_available(1);
        stub_set_ini_load_result(1);
        unsafe { stub_set_scen_name(b"scg15ea.ini\0".as_ptr().cast()) };
        assert_eq!(load_scenario(), 0);
        assert_eq!(stub_get_new_ini_format(), 0);
        assert_eq!(stub_get_ini_get_int_last_def(), 0);
        assert_eq!(get_recorder(stub_get_ini_get_int_last_section), "Basic");
        assert_eq!(get_recorder(stub_get_ini_get_int_last_key), "NewINIFormat");
        assert_eq!(stub_get_map_one_time_count(), 1);
        assert_eq!(stub_get_map_read_ini_count(), 1);

        stub_set_ini_get_int(7);
        assert_eq!(load_scenario(), 0);
        assert_eq!(stub_get_new_ini_format(), 7);
    });
}

#[test]
fn load_map_pins() {
    with_lock(|| {
        reset();
        stub_set_ccfile_available(1);
        stub_set_ini_load_result(1);
        unsafe { stub_set_scen_name_script(b"scg15ea\0".as_ptr().cast()) };
        let dir = cstr("C:\\CNC");
        let house = cstr("SPAIN");
        let west = cstr("w");
        let varb = cstr("b");
        // SPAIN 15 -> CD2 (COUNTERSTRIKE), HOUSE_GOOD (8), player SPAIN (0),
        // dir WEST (1), variant B (1); LoadScenario succeeds off the script.
        assert_eq!(
            unsafe {
                load_map(
                    dir.as_ptr().cast_mut(),
                    house.as_ptr().cast_mut(),
                    15,
                    west.as_ptr().cast_mut(),
                    varb.as_ptr().cast_mut(),
                )
            },
            0
        );
        assert_eq!(stub_get_whom(), 8);
        assert_eq!(stub_get_scen_set_name_count(), 1);
        assert_eq!(stub_get_scen_set_name_last_scenario(), 15);
        assert_eq!(stub_get_scen_set_name_last_player(), 0);
        assert_eq!(stub_get_scen_set_name_last_dir(), 1);
        assert_eq!(stub_get_scen_set_name_last_var(), 1);
        assert_eq!(stub_get_build_level(), 7);
        assert_eq!(get_scen_name(), "scg15ea");
        assert_eq!(
            get_recorder(stub_get_set_search_drives_last),
            "C:\\CNC\\RED_ALERT\\COUNTERSTRIKE\\"
        );
        assert_eq!(
            get_recorder(stub_get_dll_startup_last),
            "-CDC:\\CNC\\RED_ALERT\\COUNTERSTRIKE\\"
        );
        assert_eq!(stub_get_editor_map_initialized(), 1);

        // USSR 40 -> CD3 (AFTERMATH), HOUSE_BAD (9), player USSR (2),
        // east -> SCEN_DIR_EAST (0), variant x -> A (0).
        reset();
        stub_set_ccfile_available(1);
        stub_set_ini_load_result(1);
        unsafe { stub_set_scen_name_script(b"scs40ea\0".as_ptr().cast()) };
        let house = cstr("USSR");
        let east = cstr("e");
        let varx = cstr("x");
        assert_eq!(
            unsafe {
                load_map(
                    dir.as_ptr().cast_mut(),
                    house.as_ptr().cast_mut(),
                    40,
                    east.as_ptr().cast_mut(),
                    varx.as_ptr().cast_mut(),
                )
            },
            0
        );
        assert_eq!(stub_get_whom(), 9);
        assert_eq!(stub_get_scen_set_name_last_player(), 2);
        assert_eq!(stub_get_scen_set_name_last_dir(), 0);
        assert_eq!(stub_get_scen_set_name_last_var(), 0);
        assert_eq!(
            get_recorder(stub_get_dll_startup_last),
            "-CDC:\\CNC\\RED_ALERT\\AFTERMATH\\"
        );

        // MULTI 25 -> CD3, HOUSE_MULTI1 (12), player MPLAYER (5).
        reset();
        stub_set_ccfile_available(1);
        stub_set_ini_load_result(1);
        unsafe { stub_set_scen_name_script(b"scm25ea\0".as_ptr().cast()) };
        let house = cstr("MULTI");
        assert_eq!(
            unsafe {
                load_map(
                    dir.as_ptr().cast_mut(),
                    house.as_ptr().cast_mut(),
                    25,
                    east.as_ptr().cast_mut(),
                    varx.as_ptr().cast_mut(),
                )
            },
            0
        );
        assert_eq!(stub_get_whom(), 12);
        assert_eq!(stub_get_scen_set_name_last_player(), 5);
        assert_eq!(
            get_recorder(stub_get_dll_startup_last),
            "-CDC:\\CNC\\RED_ALERT\\AFTERMATH\\"
        );

        // GREECE 14 -> CD1 default, HOUSE_GOOD, player GREECE (1).
        reset();
        stub_set_ccfile_available(1);
        stub_set_ini_load_result(1);
        unsafe { stub_set_scen_name_script(b"scg14ea\0".as_ptr().cast()) };
        let house = cstr("GREECE");
        assert_eq!(
            unsafe {
                load_map(
                    dir.as_ptr().cast_mut(),
                    house.as_ptr().cast_mut(),
                    14,
                    east.as_ptr().cast_mut(),
                    varx.as_ptr().cast_mut(),
                )
            },
            0
        );
        assert_eq!(stub_get_whom(), 8);
        assert_eq!(stub_get_scen_set_name_last_player(), 1);
        assert_eq!(
            get_recorder(stub_get_dll_startup_last),
            "-CDC:\\CNC\\RED_ALERT\\CD1\\"
        );
    });
}

#[test]
fn load_map_by_scenario_name_pins() {
    with_lock(|| {
        reset();
        stub_set_ccfile_available(0);
        let dir = cstr("C:\\CNC");
        let name = cstr("scg01ea");
        // name[2] != 'a': CD3 (AFTERMATH); the name gains ".ini" via
        // snprintf into Scen.ScenarioName; LoadScenario then fails on the
        // unavailable file.
        assert_eq!(
            unsafe { load_map_by_scenario_name(dir.as_ptr().cast_mut(), name.as_ptr().cast_mut()) },
            1
        );
        assert_eq!(get_scen_name(), "scg01ea.ini");
        assert_eq!(
            get_recorder(stub_get_dll_startup_last),
            "-CDC:\\CNC\\RED_ALERT\\AFTERMATH\\"
        );

        // name[2] == 'a' (Ant missions): CD2 (COUNTERSTRIKE).
        reset();
        stub_set_ccfile_available(0);
        let name = cstr("sca01ea");
        assert_eq!(
            unsafe { load_map_by_scenario_name(dir.as_ptr().cast_mut(), name.as_ptr().cast_mut()) },
            1
        );
        assert_eq!(
            get_recorder(stub_get_dll_startup_last),
            "-CDC:\\CNC\\RED_ALERT\\COUNTERSTRIKE\\"
        );
    });
}

#[test]
fn get_scenario_names_pins() {
    with_lock(|| {
        reset();
        stub_set_ccfile_available(0);
        let dir = cstr("C:\\CNC");
        assert_eq!(unsafe { get_scenario_names(dir.as_ptr().cast_mut()) }, 0);
        // false -> CD 0 -> switch default CD1.
        assert_eq!(
            get_recorder(stub_get_dll_startup_last),
            "-CDC:\\CNC\\RED_ALERT\\CD1\\"
        );
        // 26 teams x 99 scenarios x 2 directions x 26 variants.
        assert_eq!(stub_get_ccfile_is_available_count(), 26 * 99 * 2 * 26);
        assert_eq!(stub_get_ccfile_ctor_count(), 26 * 99 * 2 * 26);
        // The sweep fopen()s d:\RA_Disk2.txt in the cwd; remove it.
        let _ = std::fs::remove_file("d:\\RA_Disk2.txt");
    });
}

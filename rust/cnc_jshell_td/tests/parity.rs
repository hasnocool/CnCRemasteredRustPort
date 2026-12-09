// Minimal reference tests for the jshell_td translation.
// All values are read off the shipped function, not guessed.

use cnc_jshell_td::{SMALL_ICON_OFFSETS, translucent_table_size, set_window, window_entry, running_as_dll, set_running_as_dll};

#[test]
fn the_small_icon_offsets_are_the_shipped_nine() {
    assert_eq!(SMALL_ICON_OFFSETS, [100, 108, 116, 292, 300, 308, 484, 492, 500]);
}

#[test]
fn set_window_truncates_x_and_width() {
    reset_window_list();
    set_window(1, 17, 9, 23, 11);
    assert_eq!(window_entry(1, WINDOWX), 17 >> 3);
    assert_eq!(window_entry(1, WINDOWWIDTH), 23 >> 3);
    assert_eq!(window_entry(1, WINDOWY), 9);
    assert_eq!(window_entry(1, WINDOWHEIGHT), 11);
}

#[test]
fn translucent_table_size_is_256_plus_256_count() {
    assert_eq!(translucent_table_size(0), 256);
    assert_eq!(translucent_table_size(1), 512);
    assert_eq!(translucent_table_size(3), 1024);
    assert_eq!(translucent_table_size(-1), 0);
}

#[test]
fn running_as_dll_defaults_false() {
    assert!(!running_as_dll());
    set_running_as_dll(true);
    assert!(running_as_dll());
    set_running_as_dll(false);
    assert!(!running_as_dll());
}

#[test]
fn load_alloc_data_reads_whole_file() {
    let data: Vec<u8> = vec![1, 2, 3, 4, 5, 6, 7];
    let out = cnc_jshell_td::load_alloc_data(&data);
    assert_eq!(out, data);
}

#[test]
fn the_allocation_path_for_translucent_tables() {
    use cnc_jshell_td::{build_translucent_table, conquer_build_translucent_table, palette_t, TLucentType};
    // These three checks are enough to verify the seam without re-implementing the full algorithm.
    // With palette all zeros and Fading==0, the first fade table is identity.
    let palette: Vec<u8> = vec![0u8; 768];
    let mut controls = [
        TLucentType { SourceColor: 0, DestColor: 1, Fading: 0, reserved: 0 },
        TLucentType { SourceColor: 5, DestColor: 17, Fading: 255, reserved: 0 },
        TLucentType { SourceColor: 255, DestColor: 3, Fading: 128, reserved: 0 },
    ];
    let built = build_translucent_table_alloc(&palette, &controls);
    assert_eq!(built.len(), translucent_table_size(controls.len() as i32) as usize);
    assert_eq!(built[0], 0);
    assert_eq!(built[256 + 0], 0);
    assert_eq!(built[256 + 1], 1);

    let conquered = conquer_build_translucent_table_alloc(&palette, &controls);
    assert_eq!(conquered[0], 0);
    assert_eq!(conquered[1], 240);
    assert_eq!(conquered[240], 240);
    assert_eq!(conquered[255], 255);
}

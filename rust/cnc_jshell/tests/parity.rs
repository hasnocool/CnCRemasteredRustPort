// Parity tests for REDALERT/JSHELL.CPP.
//
// Every expectation is read off the shipped source, with the line cited. The
// arithmetic is the risk: the icon offsets, the 256-entry fade table and the
// 32-bit file positions all still compile when wrong.
use cnc_jshell::*;
use std::ffi::{c_void, CStr};

fn palette_from_shipped_ramp() -> PaletteClass {
    let mut palette = zeroed_palette();
    for i in 0..COLOR_COUNT {
        palette_set(
            &mut palette,
            i as u32,
            i as u8,
            (255 - i) as u8,
            (i * 3) as u8,
        );
    }
    palette
}

#[test]
fn the_icon_offsets_are_the_shipped_nine_centres() {
    // JSHELL.CPP:60-95: 4+4*24 through 20+20*24.
    assert_eq!(
        SMALL_ICON_OFFSETS,
        [100, 108, 116, 292, 300, 308, 484, 492, 500,]
    );

    // A mounted set: Map at 256, Icons at 512.
    let mut set = vec![0u8; 1024];
    for i in 0..1024 {
        set[i] = (i * 7 + 1) as u8;
    }
    set[256] = 0;
    let mut set = set;
    let map = 256u32;
    let icons = 512u32;
    set[map as usize + 0] = 0;
    // Write the two 32-bit offsets at their shipped positions.
    let icon_type = set.as_mut_ptr() as *mut IControl_Type;
    unsafe {
        (*icon_type).Map = map as i32;
        (*icon_type).Icons = icons as i32;
    }
    let small = small_icon(&set, 0);
    let data = &set[icons as usize..];
    for (i, offset) in SMALL_ICON_OFFSETS.iter().enumerate() {
        assert_eq!(small[i], data[*offset], "centre {i}");
    }
}

#[test]
fn set_window_stores_the_four_values_unchanged() {
    // JSHELL.CPP:110-116.
    reset_window_list();
    set_window(2, 9, 4, 19, 7);
    assert_eq!(window_entry(2, WINDOWWIDTH), 19);
    assert_eq!(window_entry(2, WINDOWHEIGHT), 7);
    assert_eq!(window_entry(2, WINDOWX), 9);
    assert_eq!(window_entry(2, WINDOWY), 4);
    // Nothing else in the table moved.
    assert_eq!(window_entry(1, WINDOWWIDTH), 0);
    assert_eq!(window_entry(3, WINDOWX), 0);
}

#[test]
fn the_translucent_table_size_is_256_plus_256_per_entry() {
    // JSHELL.CPP:330-340.
    assert_eq!(translucent_table_size(0), 256);
    assert_eq!(translucent_table_size(3), 1024);
    assert_eq!(translucent_table_size(7), 2048);
}

#[test]
fn the_translucent_table_keeps_the_shipped_remap_and_fade_bytes() {
    // JSHELL.CPP:349-400 and :423-470.
    let palette = palette_from_shipped_ramp();
    let controls = [
        TLucentType {
            SourceColor: 7,
            DestColor: 200,
            Fading: 128,
            reserved: 0,
        },
        TLucentType {
            SourceColor: 9,
            DestColor: 240,
            Fading: 64,
            reserved: 0,
        },
    ];
    let mut table = vec![0u8; 256 + 256 * 2];
    let size = build_translucent_table(&palette, &controls, &mut table);
    assert_eq!(size, 768);
    assert_eq!(table[0], 0xFF);
    assert_eq!(table[7], 0);
    assert_eq!(table[9], 1);
    assert_eq!(table[8], 0xFF);
    assert_eq!(table[256], 100);
    assert_eq!(table[257], 100);
    assert_eq!(
        (table[300], table[400], table[500], table[511]),
        (123, 207, 223, 228)
    );

    let mut conquered = vec![0u8; 256 + 256 * 2];
    let size = conquer_build_translucent_table(&palette, &controls, &mut conquered);
    assert_eq!(size, 768);
    assert_eq!(conquered[0], 0xFF);
    assert_eq!(conquered[1], 0xFF);
    assert_eq!(conquered[7], 0);
    assert_eq!(conquered[239], 0xFF);
    assert_eq!(conquered[240], 0xFF);
    assert_eq!(
        (
            conquered[300],
            conquered[400],
            conquered[500],
            conquered[511]
        ),
        (240, 240, 244, 255)
    );
}

#[test]
fn the_two_fading_tables_keep_their_shipped_bodies() {
    // JSHELL.CPP:391-420 and :487-560.
    let palette = palette_from_shipped_ramp();
    let mut fade = [0u8; 256];
    make_fading_table(&palette, &mut fade, 200, 128);
    assert_eq!(
        (fade[0], fade[1], fade[128], fade[255]),
        (100, 100, 199, 228)
    );

    let mut shadow = [0u8; 256];
    conquer_build_fading_table(&palette, &mut shadow, 240, 64);
    assert_eq!(
        (shadow[0], shadow[1], shadow[239], shadow[255]),
        (0, 240, 240, 255)
    );
}

#[test]
fn load_uncompress_reads_the_declared_bytes_and_closes() {
    // JSHELL.CPP:225-258.
    let payload = [0xA0u8, 0xA1, 0xA2, 0xA3, 0xA4];
    let file_bytes = nocompress_file(&payload);
    let mut file = file_over(&file_bytes);
    let mut scratch = vec![0u8; 32];
    let mut dest = vec![0u8; 32];
    let mut sb = BufferClass {
        Buffer: scratch.as_mut_ptr() as *mut c_void,
        Size: 32,
    };
    let mut db = BufferClass {
        Buffer: dest.as_mut_ptr() as *mut c_void,
        Size: 32,
    };
    let size = load_uncompress(&mut file, &mut sb, &mut db, std::ptr::null_mut());
    assert_eq!(size, 5);
    assert_eq!(&dest[..5], &payload);
    assert_eq!(file.OpenFlag, 0, "the shipped close");
}

#[test]
fn load_picture_divides_the_decompressed_size_by_8000() {
    // JSHELL.CPP:269-272.
    let payload = [0xA0u8, 0xA1, 0xA2, 0xA3, 0xA4];
    let file_bytes = nocompress_file(&payload);
    set_test_file(file_bytes.as_ptr(), file_bytes.len() as i32);
    let mut scratch = vec![0u8; 32];
    let mut dest = vec![0u8; 32];
    let mut sb = BufferClass {
        Buffer: scratch.as_mut_ptr() as *mut c_void,
        Size: 32,
    };
    let mut db = BufferClass {
        Buffer: dest.as_mut_ptr() as *mut c_void,
        Size: 32,
    };
    let answer = load_picture(
        CStr::from_bytes_with_nul(b"anything\0").unwrap(),
        &mut sb,
        &mut db,
        std::ptr::null_mut(),
    );
    assert_eq!(answer, 0);
    assert_eq!(&dest[..5], &payload);
}

#[test]
fn load_alloc_data_answers_the_whole_file() {
    // JSHELL.CPP:302-311.
    let payload = [1u8, 2, 3, 4, 5, 6];
    let mut file = file_over(&payload);
    let ptr = load_alloc_data(&mut file) as *const u8;
    assert!(!ptr.is_null());
    let got = unsafe { std::slice::from_raw_parts(ptr, payload.len()) };
    assert_eq!(got, &payload);
}

#[test]
fn the_32_bit_layouts_are_the_shipped_ones() {
    // WIN32LIB/TILE.H:71-87, IFF.H, FUNCTION.H, BUFFER.H, RGB.H, PALETC.H.
    assert_eq!(std::mem::size_of::<IControl_Type>(), 40);
    assert_eq!(std::mem::size_of::<CompHeaderType>(), 12);
    assert_eq!(std::mem::size_of::<TLucentType>(), 4);
    assert_eq!(std::mem::size_of::<BufferClass>(), 16);
    assert_eq!(std::mem::size_of::<RGBClass>(), 3);
    assert_eq!(std::mem::size_of::<PaletteClass>(), 768);
    assert_eq!(std::mem::size_of::<FileClass>(), 24);
}

#[test]
fn running_as_dll_is_the_fatal_path_switch() {
    // FUNCTION.H:1021.
    set_running_as_dll(true);
    assert!(running_as_dll());
    set_running_as_dll(false);
    assert!(!running_as_dll());
}

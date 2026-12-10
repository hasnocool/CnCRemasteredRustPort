//! The keyframe builder's reference tests — Tiberian Dawn twin.
//!
//! Every value below is **read off the shipped function, not guessed**: the
//! extraction in `cpp/extracted/keyframe_td/` was compiled and asked, and the
//! differential harness (`cpp/harness/keyframe_td_diff.cpp`) drives the same
//! inputs through the C++ and this translation to prove they answer alike.
//!
//! The hazard this twin exists for is the Red Alert copy's constants. The
//! shipped Tiberian Dawn buffer lengths are `12000*1024` and `1000*1024`
//! (`KEYFRAME.CPP:56-57`), not Red Alert's `8000000`/`4000000`, and the
//! `Get_Build_Frame_*` readers answer the header field or `0` for a null
//! pointer (`KEYFRAME.CPP:559-608`).
use cnc_keyframe_td::{
    build_frame, build_frame_count, build_frame_height, build_frame_palette, build_frame_width,
    build_frame_x, build_frame_y, check_use_compressed_shapes, disable_uncompressed_shapes,
    enable_uncompressed_shapes, last_frame_length, BigShapeBufferLength_3_get, KeyFrameHeaderType,
    TheaterShapeBufferLength_4_get, UseBigShapeBuffer_5_get,
};

/// Construct a header with the shipped field order; `x`, `y`, `width`,
/// `height` are the values the readers must hand back.
fn header(
    frames: u16,
    x: u16,
    y: u16,
    width: u16,
    height: u16,
    largest: u16,
    flags: i16,
) -> KeyFrameHeaderType {
    KeyFrameHeaderType {
        frames,
        x,
        y,
        width,
        height,
        largest_frame_size: largest,
        flags,
    }
}

/// The Tiberian Dawn constants are the whole point of this twin: Red Alert's
/// buffer sizes compile and run and are wrong.
#[test]
fn the_buffer_constants_are_the_tiberian_dawn_values() {
    unsafe {
        assert_eq!(*BigShapeBufferLength_3_get(), 12000 * 1024);
        assert_eq!(*TheaterShapeBufferLength_4_get(), 1000 * 1024);
    }
}

/// `Get_Build_Frame_Count` answers the header's frame count, or `0` for a null
/// pointer (`KEYFRAME.CPP:559-565`).
#[test]
fn the_frame_count_reader_returns_the_header_field() {
    let h = header(5, 1, 2, 320, 200, 64000, 0);
    assert_eq!(build_frame_count(&h as *const _ as *const _,), 5);
    assert_eq!(build_frame_count(std::ptr::null()), 0);
}

/// The four offset/size readers answer their header fields, or `0` for a null
/// pointer (`KEYFRAME.CPP:568-608`).
#[test]
fn the_geometry_readers_return_the_header_fields() {
    let h = header(7, 11, 22, 320, 200, 64000, 0);
    let p = &h as *const _ as *const _;
    assert_eq!(build_frame_x(p), 11);
    assert_eq!(build_frame_y(p), 22);
    assert_eq!(build_frame_width(p), 320);
    assert_eq!(build_frame_height(p), 200);
    assert_eq!(build_frame_x(std::ptr::null()), 0);
    assert_eq!(build_frame_y(std::ptr::null()), 0);
    assert_eq!(build_frame_width(std::ptr::null()), 0);
    assert_eq!(build_frame_height(std::ptr::null()), 0);
}

/// `Get_Build_Frame_Palette` returns false for a null pointer and for a block
/// whose flag bit is clear (`KEYFRAME.CPP:611-626`).
#[test]
fn the_palette_reader_only_fires_on_the_flag_bit() {
    let h = header(1, 0, 0, 1, 1, 1, 0);
    let mut palette = [0u8; 768];
    assert!(!build_frame_palette(
        std::ptr::null(),
        palette.as_mut_ptr() as *mut _
    ));
    assert!(!build_frame_palette(
        &h as *const _ as *const _,
        palette.as_mut_ptr() as *mut _
    ));
}

/// `Build_Frame` refuses a null data or destination pointer before touching
/// the header, and clears `Length` first (`KEYFRAME.CPP:229-235`).
#[test]
fn build_frame_rejects_null_pointers() {
    let h = header(1, 0, 0, 1, 1, 1, 0);
    let mut out = [0u8; 16];
    assert_eq!(
        build_frame(std::ptr::null(), 0, out.as_mut_ptr() as *mut _),
        0
    );
    assert_eq!(
        build_frame(&h as *const _ as *const _, 0, std::ptr::null_mut()),
        0
    );
    assert_eq!(last_frame_length(), 0);
}

/// `Build_Frame` refuses a frame number at or past the header's frame count
/// (`KEYFRAME.CPP:243-245`).
#[test]
fn build_frame_rejects_an_out_of_range_frame() {
    let h = header(1, 0, 0, 1, 1, 1, 0);
    let mut out = [0u8; 16];
    assert_eq!(
        build_frame(&h as *const _ as *const _, 1, out.as_mut_ptr() as *mut _),
        0
    );
}

/// `Disable_Uncompressed_Shapes` turns the cache off and
/// `Enable_Uncompressed_Shapes` restores whatever it was before
/// (`KEYFRAME.CPP:183-207`). `Check_Use_Compressed_Shapes` records the initial
/// decision first.
#[test]
fn the_disable_enable_pair_restores_the_cache_state() {
    unsafe {
        check_use_compressed_shapes();
        let original = *UseBigShapeBuffer_5_get();
        disable_uncompressed_shapes();
        assert_eq!(*UseBigShapeBuffer_5_get(), 0);
        enable_uncompressed_shapes();
        assert_eq!(*UseBigShapeBuffer_5_get(), original);
    }
}

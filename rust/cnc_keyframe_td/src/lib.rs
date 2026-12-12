//! The keyframe shape builder — `TIBERIANDAWN/KEYFRAME.CPP`, translated.
//!
//! A keyframe shape is a compressed animation block: a header, a table of
//! sub-frame offsets, and LCW-compressed frames. `Build_Frame` walks that
//! block, uncompresses the requested frame, applies any delta chain, and — when
//! the big-shape cache is on — stores the uncompressed frames so the next draw
//! skips the work. The rest of the unit manages those caches, the small
//! header-field readers, and the palette slice.
//!
//! **This is the Tiberian Dawn twin, and its constants are the hazard.** The
//! Red Alert copy (`REDALERT/2KEYFRAM.CPP`) is the same functions with
//! **different buffer sizes** — `8000000`/`4000000` rather than this source's
//! `12000*1024`/`1000*1024` — and its `Check_Use_Compressed_Shapes` hardcodes
//! the cache on under `#if (1)` instead of asking `GlobalMemoryStatus`. A
//! constant carried over from Red Alert still compiles and still returns
//! plausible-looking frames, which is why `tools/patch_keyframe_td_output.py`
//! asserts every value and fails naming the constant that disagrees.
//!
//! The closure that used to come from the umbrella `function.h` is in
//! `cpp/extracted/keyframe_td/keyframestub.h`: the scalar spellings, the
//! `KeyFrameType` flag bits, `LOW_WORD`/`HIGH_WORD`/`MAKE_LONG`,
//! `Add_Long_To_Pointer`, `Mem_Copy`, `LCW_Uncompress`, `Apply_XOR_Delta`, the
//! `MEMORYSTATUS` struct, `Alloc`/`Resize_Alloc`, the memory-error hook,
//! `CCDebugString` and the frame counter. Measured, no class reaches a live
//! line.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

// ---------------------------------------------------------------------------
// Safe wrappers over the translated unit.
// ---------------------------------------------------------------------------

/// The number of frames in a keyframe block, or `0` for a null pointer.
pub fn build_frame_count(dataptr: *const std::ffi::c_void) -> u16 {
    unsafe { Get_Build_Frame_Count_37(dataptr) }
}

/// The X offset stored in the block header.
pub fn build_frame_x(dataptr: *const std::ffi::c_void) -> u16 {
    unsafe { Get_Build_Frame_X_38(dataptr) }
}

/// The Y offset stored in the block header.
pub fn build_frame_y(dataptr: *const std::ffi::c_void) -> u16 {
    unsafe { Get_Build_Frame_Y_39(dataptr) }
}

/// The shape width in pixels.
pub fn build_frame_width(dataptr: *const std::ffi::c_void) -> u16 {
    unsafe { Get_Build_Frame_Width_40(dataptr) }
}

/// The shape height in pixels.
pub fn build_frame_height(dataptr: *const std::ffi::c_void) -> u16 {
    unsafe { Get_Build_Frame_Height_41(dataptr) }
}

/// Copy the palette out of a keyframe block when its flag bit is set.
pub fn build_frame_palette(
    dataptr: *const std::ffi::c_void,
    palette: *mut std::ffi::c_void,
) -> bool {
    unsafe { Get_Build_Frame_Palette_42(dataptr, palette) }
}

/// Build one frame from a compressed keyframe block.
pub fn build_frame(
    dataptr: *const std::ffi::c_void,
    framenumber: u16,
    buffptr: *mut std::ffi::c_void,
) -> u32 {
    unsafe { Build_Frame_29(dataptr, framenumber, buffptr) }
}

/// The length the last `Build_Frame` produced.
pub fn last_frame_length() -> i32 {
    unsafe { Get_Last_Frame_Length_20() }
}

/// The current big-shape buffer length (the Tiberian Dawn constant until a
/// reallocation grows it).
pub fn big_shape_buffer_length() -> u32 {
    unsafe { *BigShapeBufferLength_3_get() }
}

/// The current theater-shape buffer length.
pub fn theater_shape_buffer_length() -> u32 {
    unsafe { *TheaterShapeBufferLength_4_get() }
}

/// Whether the uncompressed-shape cache is on.
pub fn use_big_shape_buffer() -> bool {
    unsafe { *UseBigShapeBuffer_5_get() != 0 }
}

/// `Disable_Uncompressed_Shapes`: turn the cache off.
pub fn disable_uncompressed_shapes() {
    unsafe { Disable_Uncompressed_Shapes_27() }
}

/// `Enable_Uncompressed_Shapes`: restore the cache to its pre-disable state.
pub fn enable_uncompressed_shapes() {
    unsafe { Enable_Uncompressed_Shapes_28() }
}

/// `Check_Use_Compressed_Shapes`: decide the cache from physical memory.
pub fn check_use_compressed_shapes() {
    unsafe { Check_Use_Compressed_Shapes_25() }
}

/// `Reset_Theater_Shapes`: drop the theater slots and rewind the buffer.
pub fn reset_theater_shapes() {
    unsafe { Reset_Theater_Shapes_21() }
}

/// `Reallocate_Big_Shape_Buffer`: grow the cache when the flag says so.
pub fn reallocate_big_shape_buffer() {
    unsafe { Reallocate_Big_Shape_Buffer_22() }
}

/// `Get_Shape_Header_Data`: resolve a cached header pointer into real data.
pub fn shape_header_data(ptr: *mut std::ffi::c_void) -> *mut std::ffi::c_void {
    unsafe { Get_Shape_Header_Data_19(ptr) }
}

// ---------------------------------------------------------------------------
// C ABI for the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_build_frame(
    dataptr: *const std::ffi::c_void,
    framenumber: u16,
    buffptr: *mut std::ffi::c_void,
) -> u64 {
    // Pinned: Build_Frame returns cnc_ulong (u32); harness ABI stays u64.
    Build_Frame_29(dataptr, framenumber, buffptr) as u64
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_frame_count(dataptr: *const std::ffi::c_void) -> i32 {
    Get_Build_Frame_Count_37(dataptr) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_frame_x(dataptr: *const std::ffi::c_void) -> i32 {
    Get_Build_Frame_X_38(dataptr) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_frame_y(dataptr: *const std::ffi::c_void) -> i32 {
    Get_Build_Frame_Y_39(dataptr) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_frame_width(dataptr: *const std::ffi::c_void) -> i32 {
    Get_Build_Frame_Width_40(dataptr) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_frame_height(dataptr: *const std::ffi::c_void) -> i32 {
    Get_Build_Frame_Height_41(dataptr) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_frame_palette(
    dataptr: *const std::ffi::c_void,
    palette: *mut std::ffi::c_void,
) -> i32 {
    Get_Build_Frame_Palette_42(dataptr, palette) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_last_frame_length() -> i32 {
    Get_Last_Frame_Length_20()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_big_shape_buffer_length() -> u32 {
    *BigShapeBufferLength_3_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_theater_shape_buffer_length() -> u32 {
    *TheaterShapeBufferLength_4_get()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_use_big_shape_buffer() -> i32 {
    (*UseBigShapeBuffer_5_get() != 0) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_disable_uncompressed_shapes() {
    Disable_Uncompressed_Shapes_27()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_enable_uncompressed_shapes() {
    Enable_Uncompressed_Shapes_28()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_check_use_compressed_shapes() {
    Check_Use_Compressed_Shapes_25()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_keyframe_td_show_info_reset() {
    // No exported state; the show_info tracker is function-local.
}

#[test]
fn the_crate_is_wired() {
    // The translated unit must answer its own constants.
    assert_eq!(big_shape_buffer_length(), 12000 * 1024);
    assert_eq!(theater_shape_buffer_length(), 1000 * 1024);
}

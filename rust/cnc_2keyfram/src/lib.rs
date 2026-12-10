//! The keyframe shape builder — `REDALERT/2KEYFRAM.CPP`, translated.
//!
//! This is the unit that turns one frame of a keyframe-compressed shape into
//! pixels. The format is a 14-byte header (frame count, two scratch words, the
//! width and height, the largest frame, and a palette flag), followed by an
//! eight-byte offset entry per frame. The high byte of the first entry is the
//! frame's flags (`KF_KEYFRAME` 0x80, `KF_DELTA` 0x20, ...) and the low 24 bits
//! are an offset into the same block.
//!
//! A key frame is LCW-compressed. A delta frame is a key frame plus one or more
//! XOR deltas: `offset[1]` is the key frame's offset and the following entries
//! are the deltas, applied in order. The shipped arithmetic is pinned here:
//!
//! * `unsigned long` is the Win32 four-byte width. The pre-pass pins it to
//!   `uint32_t` in the extraction, so the offsets array is `[u32; 7]` and
//!   `Build_Frame` answers a `u32`. Read as the host's eight-byte `unsigned
//!   long`, every offset entry is 8 bytes and the header arithmetic is wrong.
//! * `buffsize` is `unsigned short`: `width * height` truncates to 16 bits.
//! * the frame count check is `framenumber >= keyfr->frames`, so a frame number
//!   equal to the count is the first invalid one and answers 0.
//! * the pointer answered by `Build_Frame` when the big-shape cache is off is
//!   the caller's own buffer, truncated to 32 bits, not a length. The length is
//!   `Get_Last_Frame_Length`, which is 0 for a key or delta frame here.
//!
//! **The closure.** The live code reaches `LCW_Uncompress` (already migrated as
//! `cnc_lcwuncmp`), `Apply_XOR_Delta` (the shipped MASM state machine, re-spelled
//! in `generated.rs`), and the C-heap `Alloc`/`Resize_Alloc`/`Mem_Copy`. The
//! object-model umbrella `function.h` is never reached: the measurement is
//! `classes: []`, and the live names are the keyframe structures and those
//! helpers alone.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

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
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

use std::ffi::c_void;

/// `KeyFrameType` from `DEFINES.H`: the high byte of an offset entry.
pub const KF_NUMBER: u8 = 0x08;
pub const KF_LCW: u8 = 0x10;
pub const KF_DELTA: u8 = 0x20;
pub const KF_KEYDELTA: u8 = 0x40;
pub const KF_KEYFRAME: u8 = 0x80;
pub const KF_MASK: u8 = 0xF0;

/// The header the keyframe block starts with, 14 bytes wide.
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyFrameHeader {
    pub frames: u16,
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
    pub largest_frame_size: u16,
    pub flags: i16,
}

/// The per-shape bookkeeping the big-shape cache writes before the pixels.
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ShapeHeader {
    pub draw_flags: u32,
    pub shape_data: *mut i8,
    pub shape_buffer: i32,
}

/// Whether the uncompressed-shape cache is enabled.
pub fn use_big_shape_buffer() -> bool {
    unsafe { *generated::UseBigShapeBuffer_7_get_mut() != 0 }
}

/// Enable or disable the uncompressed-shape cache.
pub fn set_use_big_shape_buffer(enabled: bool) {
    unsafe { *generated::UseBigShapeBuffer_7_get_mut() = enabled as i32 }
}

/// The length of the last frame built, or 0 after a key/delta frame with the
/// cache disabled.
pub fn last_frame_length() -> i32 {
    unsafe { generated::Get_Last_Frame_Length_20() }
}

/// `Get_Shape_Header_Data`: the raw pixels behind a cached shape header.
pub unsafe fn shape_header_data(ptr: *mut c_void) -> *mut c_void {
    generated::Get_Shape_Header_Data_19(ptr)
}

/// `Reset_Theater_Shapes`.
pub fn reset_theater_shapes() {
    unsafe { generated::Reset_Theater_Shapes_21() }
}

/// `Reallocate_Big_Shape_Buffer`.
pub fn reallocate_big_shape_buffer() {
    unsafe { generated::Reallocate_Big_Shape_Buffer_22() }
}

/// `Disable_Uncompressed_Shapes`.
pub fn disable_uncompressed_shapes() {
    unsafe { generated::Disable_Uncompressed_Shapes_25() }
}

/// `Enable_Uncompressed_Shapes`.
pub fn enable_uncompressed_shapes() {
    unsafe { generated::Enable_Uncompressed_Shapes_26() }
}

/// `Check_Use_Compressed_Shapes`.
pub fn check_use_compressed_shapes() {
    unsafe { generated::Check_Use_Compressed_Shapes_27() }
}

/// The number of frames in the block, 0 for a null pointer.
pub unsafe fn frame_count(data: *const c_void) -> u16 {
    generated::Get_Build_Frame_Count_33(data)
}

/// The header's first scratch word.
pub unsafe fn frame_x(data: *const c_void) -> u16 {
    generated::Get_Build_Frame_X_34(data)
}

/// The header's second scratch word.
pub unsafe fn frame_y(data: *const c_void) -> u16 {
    generated::Get_Build_Frame_Y_35(data)
}

/// The shape width.
pub unsafe fn frame_width(data: *const c_void) -> u16 {
    generated::Get_Build_Frame_Width_36(data)
}

/// The shape height.
pub unsafe fn frame_height(data: *const c_void) -> u16 {
    generated::Get_Build_Frame_Height_37(data)
}

/// The 768-byte palette, when the header's palette flag is set.
pub unsafe fn frame_palette(data: *const c_void, palette: *mut c_void) -> bool {
    generated::Get_Build_Frame_Palette_38(data, palette)
}

/// Build one frame into `buffptr`.
///
/// Returns the shipped `unsigned long`: the caller's buffer truncated to 32
/// bits when the shape cache is off, the cache slot's address when it is on.
pub unsafe fn build_frame(dataptr: *const c_void, framenumber: u16, buffptr: *mut c_void) -> u32 {
    generated::Build_Frame_28(dataptr, framenumber, buffptr)
}

/// Build one frame from a byte slice into `out`.
///
/// # Safety
/// The block must be a well-formed keyframe shape and `out` at least
/// `width * height` bytes.
pub unsafe fn build_frame_slice(data: &[u8], framenumber: u16, out: &mut [u8]) -> u32 {
    build_frame(data.as_ptr().cast(), framenumber, out.as_mut_ptr().cast())
}

// ---------------------------------------------------------------------------
// C ABI
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_set_use_big_shape_buffer(enabled: i32) {
    set_use_big_shape_buffer(enabled != 0)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_use_big_shape_buffer() -> i32 {
    use_big_shape_buffer() as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_build_frame(
    dataptr: *const c_void,
    framenumber: u16,
    buffptr: *mut c_void,
) -> u32 {
    build_frame(dataptr, framenumber, buffptr)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_last_frame_length() -> i32 {
    last_frame_length()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_shape_header_data(ptr: *mut c_void) -> *mut c_void {
    shape_header_data(ptr)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_frame_count(data: *const c_void) -> u32 {
    frame_count(data) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_frame_x(data: *const c_void) -> u32 {
    frame_x(data) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_frame_y(data: *const c_void) -> u32 {
    frame_y(data) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_frame_width(data: *const c_void) -> u32 {
    frame_width(data) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_frame_height(data: *const c_void) -> u32 {
    frame_height(data) as u32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_frame_palette(
    data: *const c_void,
    palette: *mut c_void,
) -> i32 {
    frame_palette(data, palette) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_reset_theater_shapes() {
    reset_theater_shapes()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_disable_uncompressed_shapes() {
    disable_uncompressed_shapes()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_enable_uncompressed_shapes() {
    enable_uncompressed_shapes()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_2keyfram_check_use_compressed_shapes() {
    check_use_compressed_shapes()
}

#[test]
fn the_crate_is_wired() {
    assert_eq!(KF_KEYFRAME, 0x80);
    assert_eq!(std::mem::size_of::<KeyFrameHeader>(), 14);
}

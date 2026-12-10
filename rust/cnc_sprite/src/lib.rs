//! `GraphicBufferClass::Scale_Rotate` from `REDALERT/SPRITE.CPP`.
//!
//! One member: the bilinear interpolation that draws a scaled and rotated
//! bitmap into a graphic buffer (`SPRITE.CPP:134-324`). The file also owns the
//! two 256-entry fixed-point tables the rotation reads — `_SineTab`
//! (`SPRITE.CPP:63-86`) and `_CosineTab` (`SPRITE.CPP:89-116`) — and nothing
//! else.
//!
//! **The wall the disposition recorded is the vendor library, not the
//! algorithm.** The unit includes `<wwlib32.h>` for three plain classes:
//! `BitmapClass` (width, height, pixel bytes), `TPoint2D` (the centre), and
//! `GraphicBufferClass` (width and `Get_Buffer()`). None of them is virtual,
//! none reaches the object model, and the function's whole output is the
//! destination buffer. `spritestub.h` is that de-virtualised closure, and the
//! differential harness gives both sides the same buffers, so what is compared
//! is `Scale_Rotate`'s own arithmetic and writes.
//!
//! One width pin is part of the translation, not a choice: the shipped target
//! is Windows, where `long` is 32 bits, and the fixed-point corner arithmetic
//! is written against that width. On this 64-bit host a bare `long` would widen
//! and the corners would drift, so `prepare_sprite.py` pins every `long` in the
//! extraction to `int32_t` and both halves compile that spelling.
//!
//! The source's `#ifndef WIN32` class definitions are skipped: the extraction
//! is compiled with `-DWIN32`, as the shipped build is, and the classes come
//! from the stub instead.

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

/// The two tables are 256 entries, one per 8-bit angle.
pub const TABLE_ENTRIES: usize = 256;

/// `_SineTab[angle]` (`SPRITE.CPP:63-86`), a fixed-point sine scaled by 256.
pub fn sine(angle: u8) -> i32 {
    unsafe { generated::_SineTab_0_get()[angle as usize] }
}

/// `_CosineTab[angle]` (`SPRITE.CPP:89-116`), a fixed-point cosine scaled by
/// 256.
pub fn cosine(angle: u8) -> i32 {
    unsafe { generated::_CosineTab_1_get()[angle as usize] }
}

/// `GraphicBufferClass::Scale_Rotate` (`SPRITE.CPP:134-324`).
///
/// `dst` is the destination buffer, `dst_width` its row stride, `src` the
/// bitmap's pixel bytes (`src_width * src_height`), `pt` the centre, `scale`
/// the 24.8 fixed-point scale, and `angle` the 8-bit rotation (0 = 0°, 255 =
/// 360°). The shipped function does no clipping, so the caller owns the
/// buffers' bounds exactly as the game's callers do.
pub fn scale_rotate(
    dst: &mut [u8],
    dst_width: i32,
    src: &[u8],
    src_width: i32,
    src_height: i32,
    pt_x: i32,
    pt_y: i32,
    scale: i32,
    angle: u8,
) {
    let mut bmp = generated::BitmapClass {
        Width: src_width,
        Height: src_height,
        Data: src.as_ptr() as *mut u8,
    };
    let pt = generated::TPoint2D { x: pt_x, y: pt_y };
    let mut dst_obj = generated::GraphicBufferClass {
        Width: dst_width,
        Height: dst.len() as i32 / dst_width.max(1),
        Data: dst.as_mut_ptr(),
    };
    unsafe {
        generated::GraphicBufferClass::Scale_Rotate(&mut dst_obj, &mut bmp, &pt, scale, angle);
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// Force the two table initialisers before a caller reads them.
#[no_mangle]
pub extern "C" fn cnc_sprite_init_globals() {
    unsafe {
        generated::__cpp2rust_init_globals();
    }
}

/// `_SineTab[angle]`, as the harness compares it.
#[no_mangle]
pub extern "C" fn cnc_sprite_sine(angle: u8) -> i32 {
    sine(angle)
}

/// `_CosineTab[angle]`.
#[no_mangle]
pub extern "C" fn cnc_sprite_cosine(angle: u8) -> i32 {
    cosine(angle)
}

/// `Scale_Rotate`, driven on the harness's own buffers.
///
/// # Safety
/// `dst` must be writable for `dst_width * dst_height` bytes and `src` readable
/// for `src_width * src_height` bytes, exactly as the shipped call's buffers
/// must be.
#[no_mangle]
pub unsafe extern "C" fn cnc_sprite_scale_rotate(
    dst_width: i32,
    dst_height: i32,
    dst: *mut u8,
    src_width: i32,
    src_height: i32,
    src: *const u8,
    pt_x: i32,
    pt_y: i32,
    scale: i32,
    angle: u8,
) {
    let mut bmp = generated::BitmapClass {
        Width: src_width,
        Height: src_height,
        Data: src as *mut u8,
    };
    let pt = generated::TPoint2D { x: pt_x, y: pt_y };
    let mut dst_obj = generated::GraphicBufferClass {
        Width: dst_width,
        Height: dst_height,
        Data: dst,
    };
    generated::GraphicBufferClass::Scale_Rotate(&mut dst_obj, &mut bmp, &pt, scale, angle);
}

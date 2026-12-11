//! The WIN32LIB DrawMisc pixel routines — `TIBERIANDAWN/WIN32LIB/DrawMisc.cpp`,
//! translated.
//!
//! This TU holds the software-rendering blitters over `GraphicViewPortClass`:
//! line/rect/clear fills, linear blit and scale, icon stamps (plain, clipped,
//! remapped), region remap, the XOR/copy delta decoders, the fading-table
//! builder, palette helpers, pixel get/put, rectangle clipping, the LCW
//! decompressor and `Buffer_To_Page`.
//!
//! **This module was recorded as blocked by MSVC inline assembly (lane H4).**
//! Every shipped `__asm` block is a whole pixel routine, but each one
//! re-spells statement for statement in C (`tools/prepare_drawmisc_w32_td.py`
//! carries the bodies and the per-block notes); the extraction TU compiles
//! clean and cpp2rust translates it. Details that are not obvious from
//! reading the code:
//!
//! * `Buffer_Draw_Line`'s label-address clip table becomes a direct
//!   dispatch on the Sutherland bits, table order preserved.
//! * `Linear_Blit_To_Linear` / `Linear_Scale_To_Linear` jump into unrolled
//!   32-pixel blocks through a label-address entry point; spelled as a
//!   per-pixel loop over the full clipped width (the shipped byte-offset
//!   entry arithmetic does not survive the ST loop conversion). B5's
//!   adc-chain accumulator becomes a uint64 accumulator.
//! * `Apply_XOR_Delta_To_Page_Or_Viewport` sets up registers that
//!   `XOR_Delta_Buffer` / `Copy_Delta_Buffer` read; spelled as file-static
//!   state the caller stores before the call, exactly as shipped.
//! * Return values replicate the shipped eax at each exit where the
//!   shipped code sets it (B4 width / width>>5, B5 step low word or the
//!   remap pointer, B20 copied width, B21 the out-of-bounds coordinate);
//!   paths where the shipped eax is never set spell 0.
//! * Viewport `Offset` fields hold 32-bit addresses (the shipped `long`
//!   pin); buffers handed to these routines must live below 4 GiB, as on
//!   the shipped target. The harness allocates with MAP_32BIT.
//!
//! `Set_DD_Palette` (WIN32LIB/MISC.H) is supplied here as the recorder the
//! differential harness reads, mirroring `drawmiscstub.cpp` on the C++ side.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Once;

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

pub use generated::{tIconSetType, GraphicViewPortClass, IControl_Type, IconCacheClass};

static INIT_GLOBALS: Once = Once::new();

/// Force the generated statics' lazy initializers (idempotent).
pub fn init_globals() {
    INIT_GLOBALS.call_once(|| unsafe {
        generated::__cpp2rust_init_globals();
    });
}

// ---------------------------------------------------------------------------
// The Set_DD_Palette recorder seam.
// ---------------------------------------------------------------------------

static SET_DD_PALETTE_CALLS: AtomicUsize = AtomicUsize::new(0);
static SET_DD_PALETTE_LAST: AtomicUsize = AtomicUsize::new(0);

/// `Set_DD_Palette` (WIN32LIB/MISC.H): install a palette with the display
/// driver. Here it is the recorder the differential harness reads: it
/// counts installs and remembers the last palette pointer.
///
/// # Safety
/// `palette` is recorded, never dereferenced.
#[allow(non_snake_case)]
pub unsafe fn Set_DD_Palette(palette: *mut c_void) {
    SET_DD_PALETTE_CALLS.fetch_add(1, Ordering::SeqCst);
    SET_DD_PALETTE_LAST.store(palette as usize, Ordering::SeqCst);
}

/// How many times `Set_DD_Palette` was called.
pub fn set_dd_palette_calls() -> usize {
    SET_DD_PALETTE_CALLS.load(Ordering::SeqCst)
}

/// The palette pointer the last `Set_DD_Palette` call recorded.
pub fn set_dd_palette_last() -> usize {
    SET_DD_PALETTE_LAST.load(Ordering::SeqCst)
}

/// Reset the `Set_DD_Palette` recorder (harness/test seam).
pub fn reset_set_dd_palette() {
    SET_DD_PALETTE_CALLS.store(0, Ordering::SeqCst);
    SET_DD_PALETTE_LAST.store(0, Ordering::SeqCst);
}

// ---------------------------------------------------------------------------
// Rust-facing wrappers over the generated bodies.
// ---------------------------------------------------------------------------

/// `Buffer_Draw_Line`: draw a clipped line on a viewport.
///
/// # Safety
/// `this_object` must point at a valid `GraphicViewPortClass` whose
/// `Offset` buffer is large enough for the clipped line.
pub unsafe fn buffer_draw_line(
    this_object: *mut c_void,
    sx: i32,
    sy: i32,
    dx: i32,
    dy: i32,
    color: u8,
) {
    init_globals();
    generated::Buffer_Draw_Line_26(this_object, sx, sy, dx, dy, color)
}

/// `Buffer_Fill_Rect`: fill the inclusive rectangle between two corners.
///
/// # Safety
/// `thisptr` must point at a valid viewport.
pub unsafe fn buffer_fill_rect(
    thisptr: *mut c_void,
    sx: i32,
    sy: i32,
    dx: i32,
    dy: i32,
    color: u8,
) {
    init_globals();
    generated::Buffer_Fill_Rect_29(thisptr, sx, sy, dx, dy, color)
}

/// `Buffer_Clear`: fill the whole viewport with one color.
///
/// # Safety
/// `this_object` must point at a valid viewport.
pub unsafe fn buffer_clear(this_object: *mut c_void, color: u8) {
    init_globals();
    generated::Buffer_Clear_30(this_object, color)
}

/// `Linear_Blit_To_Linear`: copy a rectangle between viewports.
///
/// # Safety
/// Both viewports must be valid; `trans` bit 0 skips zero source bytes.
pub unsafe fn linear_blit_to_linear(
    this_object: *mut c_void,
    dest: *mut c_void,
    x_pixel: i32,
    y_pixel: i32,
    dest_x0: i32,
    dest_y0: i32,
    pixel_width: i32,
    pixel_height: i32,
    trans: i32,
) -> i32 {
    init_globals();
    generated::Linear_Blit_To_Linear_31(
        this_object,
        dest,
        x_pixel,
        y_pixel,
        dest_x0,
        dest_y0,
        pixel_width,
        pixel_height,
        trans,
    )
}

/// `Linear_Scale_To_Linear`: nearest-neighbour scale between viewports.
///
/// # Safety
/// Both viewports must be valid; `remap` may be null.
pub unsafe fn linear_scale_to_linear(
    this_object: *mut c_void,
    dest: *mut c_void,
    src_x: i32,
    src_y: i32,
    dst_x: i32,
    dst_y: i32,
    src_width: i32,
    src_height: i32,
    dst_width: i32,
    dst_height: i32,
    trans: i32,
    remap: *mut std::ffi::c_char,
) -> i32 {
    init_globals();
    generated::Linear_Scale_To_Linear_32(
        this_object,
        dest,
        src_x,
        src_y,
        dst_x,
        dst_y,
        src_width,
        src_height,
        dst_width,
        dst_height,
        trans,
        remap,
    )
}

/// `Init_Stamps`: record an icon set's geometry and sub-pointers.
///
/// # Safety
/// `icondata` must be a 32-bit address of a loaded icon set head.
pub unsafe fn init_stamps(icondata: u32) {
    init_globals();
    generated::Init_Stamps_36(icondata)
}

/// `Buffer_Draw_Stamp`: draw one icon, unclipped.
///
/// # Safety
/// `this_object` must be a valid viewport; `icondata` a loaded icon set.
pub unsafe fn buffer_draw_stamp(
    this_object: *const c_void,
    icondata: *const c_void,
    icon: i32,
    x_pixel: i32,
    y_pixel: i32,
    remap: *const c_void,
) {
    init_globals();
    generated::Buffer_Draw_Stamp_37(this_object, icondata, icon, x_pixel, y_pixel, remap)
}

/// `Buffer_Draw_Stamp_Clip`: draw one icon clipped to a window.
///
/// # Safety
/// `this_object` must be a valid viewport; `icondata` a loaded icon set.
pub unsafe fn buffer_draw_stamp_clip(
    this_object: *const c_void,
    icondata: *const c_void,
    icon: i32,
    x_pixel: i32,
    y_pixel: i32,
    remap: *const c_void,
    min_x: i32,
    min_y: i32,
    max_x: i32,
    max_y: i32,
) {
    init_globals();
    generated::Buffer_Draw_Stamp_Clip_38(
        this_object,
        icondata,
        icon,
        x_pixel,
        y_pixel,
        remap,
        min_x,
        min_y,
        max_x,
        max_y,
    )
}

/// `Buffer_Remap`: remap a viewport region through a 256-byte table.
///
/// # Safety
/// `this_object` must be a valid viewport; `remap` a 256-byte table.
pub unsafe fn buffer_remap(
    this_object: *mut c_void,
    sx: i32,
    sy: i32,
    width: i32,
    height: i32,
    remap: *mut c_void,
) {
    init_globals();
    generated::Buffer_Remap_39(this_object, sx, sy, width, height, remap)
}

/// `Apply_XOR_Delta`: apply XOR delta data to a linear buffer.
///
/// # Safety
/// Both buffers must be valid for the delta stream's extent.
pub unsafe fn apply_xor_delta(target: *mut std::ffi::c_char, delta: *mut std::ffi::c_char) -> u32 {
    init_globals();
    generated::Apply_XOR_Delta_40(target, delta)
}

/// `Apply_XOR_Delta_To_Page_Or_Viewport`: delta-apply with row wrapping.
///
/// # Safety
/// Both buffers must be valid; `copy` selects copy (nonzero) or XOR (zero).
pub unsafe fn apply_xor_delta_to_page_or_viewport(
    target: *mut c_void,
    delta: *mut c_void,
    width: i32,
    nextrow: i32,
    copy: i32,
) {
    init_globals();
    generated::Apply_XOR_Delta_To_Page_Or_Viewport_44(target, delta, width, nextrow, copy)
}

/// `XOR_Delta_Buffer`: register-convention entry; state is set by
/// `apply_xor_delta_to_page_or_viewport`.
///
/// # Safety
/// Only meaningful immediately after the state-setting call above.
pub unsafe fn xor_delta_buffer(nextrow: i32) {
    init_globals();
    generated::XOR_Delta_Buffer_45(nextrow)
}

/// `Copy_Delta_Buffer`: register-convention entry; see `xor_delta_buffer`.
///
/// # Safety
/// Only meaningful immediately after the state-setting call above.
pub unsafe fn copy_delta_buffer(nextrow: i32) {
    init_globals();
    generated::Copy_Delta_Buffer_46(nextrow)
}

/// `Build_Fading_Table`: build the 256-entry closest-match fading table.
///
/// # Safety
/// `palette` must hold 256 RGB triples; `dest` 256 bytes.
pub unsafe fn build_fading_table(
    palette: *const c_void,
    dest: *const c_void,
    color: i32,
    frac: i32,
) -> *mut c_void {
    init_globals();
    generated::Build_Fading_Table_47(palette, dest, color, frac)
}

/// `Set_Palette_Range`: install a palette range and notify the driver.
///
/// # Safety
/// `palette` must hold 768 bytes.
pub unsafe fn set_palette_range(palette: *mut c_void) {
    init_globals();
    generated::Set_Palette_Range_48(palette)
}

/// `Bump_Color`: bend one palette color one step toward another.
///
/// # Safety
/// `pal` must hold the referenced palette entries.
pub unsafe fn bump_color(pal: *mut c_void, color: i32, desired: i32) -> i32 {
    init_globals();
    generated::Bump_Color_50(pal, color, desired)
}

/// `Buffer_Put_Pixel`: write one pixel if inside the viewport.
///
/// # Safety
/// `this_object` must point at a valid viewport.
pub unsafe fn buffer_put_pixel(this_object: *mut c_void, x_pixel: i32, y_pixel: i32, color: u8) {
    init_globals();
    generated::Buffer_Put_Pixel_51(this_object, x_pixel, y_pixel, color)
}

/// `Clip_Rect`: clip a rectangle against a window (Sutherland codes).
///
/// # Safety
/// All four pointers must be valid.
pub unsafe fn clip_rect(
    x: *mut i32,
    y: *mut i32,
    w: *mut i32,
    h: *mut i32,
    width: i32,
    height: i32,
) -> i32 {
    init_globals();
    generated::Clip_Rect_52(x, y, w, h, width, height)
}

/// `Confine_Rect`: shift a rectangle inside a window.
///
/// # Safety
/// Both pointers must be valid.
pub unsafe fn confine_rect(
    x: *mut i32,
    y: *mut i32,
    w: i32,
    h: i32,
    width: i32,
    height: i32,
) -> i32 {
    init_globals();
    generated::Confine_Rect_53(x, y, w, h, width, height)
}

/// `LCW_Uncompress`: decompress an LCW block.
///
/// # Safety
/// `source`/`dest` must be valid for the stream and `length_` bytes.
pub unsafe fn lcw_uncompress(source: *mut c_void, dest: *mut c_void, length_: u32) -> u32 {
    init_globals();
    generated::LCW_Uncompress_54(source, dest, length_)
}

/// `Buffer_To_Page`: copy a rectangle from a linear buffer to a viewport.
///
/// # Safety
/// `dest` must point at a valid viewport; `src` must hold the rectangle.
pub unsafe fn buffer_to_page(
    x_pixel: i32,
    y_pixel: i32,
    pixel_width: i32,
    pixel_height: i32,
    src: *mut c_void,
    dest: *mut c_void,
) -> i32 {
    init_globals();
    generated::Buffer_To_Page_55(x_pixel, y_pixel, pixel_width, pixel_height, src, dest)
}

/// `Buffer_Get_Pixel`: read one pixel (coordinate returned out of bounds).
///
/// # Safety
/// `this_object` must point at a valid viewport.
pub unsafe fn buffer_get_pixel(this_object: *mut c_void, x_pixel: i32, y_pixel: i32) -> i32 {
    init_globals();
    generated::Buffer_Get_Pixel_56(this_object, x_pixel, y_pixel)
}

// ---------------------------------------------------------------------------
// Stamp-global and palette seams for the harness.
// ---------------------------------------------------------------------------

/// Set the eight stamp globals (harness/test seam).
pub fn set_stamp_globals(
    last: u32,
    stamp: u32,
    trans: u32,
    map: u32,
    width: u32,
    height: u32,
    size: u32,
    count: u32,
) {
    init_globals();
    unsafe {
        *generated::LastIconset_33_get_mut() = last;
        *generated::StampPtr_34_get_mut() = stamp;
        *generated::IsTrans_35_get_mut() = trans;
        *generated::MapPtr_8_get_mut() = map;
        *generated::IconWidth_9_get_mut() = width;
        *generated::IconHeight_10_get_mut() = height;
        *generated::IconSize_11_get_mut() = size;
        *generated::IconCount_12_get_mut() = count;
    }
}

/// Read one stamp global by index: 0 LastIconset, 1 StampPtr, 2 IsTrans,
/// 3 MapPtr, 4 IconWidth, 5 IconHeight, 6 IconSize, 7 IconCount.
pub fn stamp_global(which: i32) -> u32 {
    init_globals();
    unsafe {
        match which {
            0 => *generated::LastIconset_33_get(),
            1 => *generated::StampPtr_34_get(),
            2 => *generated::IsTrans_35_get(),
            3 => *generated::MapPtr_8_get(),
            4 => *generated::IconWidth_9_get(),
            5 => *generated::IconHeight_10_get(),
            6 => *generated::IconSize_11_get(),
            _ => *generated::IconCount_12_get(),
        }
    }
}

/// One `CurrentPalette` byte.
///
/// # Safety
/// `index` must be below 768.
pub unsafe fn current_palette_byte(index: usize) -> u8 {
    init_globals();
    generated::CurrentPalette_13_get()[index]
}

/// Restore `CurrentPalette` to its shipped initializer and reset the
/// recorder (harness/test seam).
pub fn reset_palette_state() {
    init_globals();
    unsafe {
        let pal = generated::CurrentPalette_13_get_mut();
        for (i, b) in pal.iter_mut().enumerate() {
            *b = if i == 0 { 255 } else { 0 };
        }
    }
    reset_set_dd_palette();
}

// ---------------------------------------------------------------------------
// C ABI for the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// See `buffer_draw_line`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_buffer_draw_line(
    this_object: *mut c_void,
    sx: i32,
    sy: i32,
    dx: i32,
    dy: i32,
    color: u8,
) {
    buffer_draw_line(this_object, sx, sy, dx, dy, color)
}

/// # Safety
/// See `buffer_fill_rect`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_buffer_fill_rect(
    thisptr: *mut c_void,
    sx: i32,
    sy: i32,
    dx: i32,
    dy: i32,
    color: u8,
) {
    buffer_fill_rect(thisptr, sx, sy, dx, dy, color)
}

/// # Safety
/// See `buffer_clear`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_buffer_clear(this_object: *mut c_void, color: u8) {
    buffer_clear(this_object, color)
}

/// # Safety
/// See `linear_blit_to_linear`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_linear_blit_to_linear(
    this_object: *mut c_void,
    dest: *mut c_void,
    x_pixel: i32,
    y_pixel: i32,
    dest_x0: i32,
    dest_y0: i32,
    pixel_width: i32,
    pixel_height: i32,
    trans: i32,
) -> i32 {
    linear_blit_to_linear(
        this_object,
        dest,
        x_pixel,
        y_pixel,
        dest_x0,
        dest_y0,
        pixel_width,
        pixel_height,
        trans,
    )
}

/// # Safety
/// See `linear_scale_to_linear`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_linear_scale_to_linear(
    this_object: *mut c_void,
    dest: *mut c_void,
    src_x: i32,
    src_y: i32,
    dst_x: i32,
    dst_y: i32,
    src_width: i32,
    src_height: i32,
    dst_width: i32,
    dst_height: i32,
    trans: i32,
    remap: *mut std::ffi::c_char,
) -> i32 {
    linear_scale_to_linear(
        this_object,
        dest,
        src_x,
        src_y,
        dst_x,
        dst_y,
        src_width,
        src_height,
        dst_width,
        dst_height,
        trans,
        remap,
    )
}

/// # Safety
/// See `init_stamps`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_init_stamps(icondata: u32) {
    init_stamps(icondata)
}

/// # Safety
/// See `buffer_draw_stamp`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_buffer_draw_stamp(
    this_object: *const c_void,
    icondata: *const c_void,
    icon: i32,
    x_pixel: i32,
    y_pixel: i32,
    remap: *const c_void,
) {
    buffer_draw_stamp(this_object, icondata, icon, x_pixel, y_pixel, remap)
}

/// # Safety
/// See `buffer_draw_stamp_clip`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_buffer_draw_stamp_clip(
    this_object: *const c_void,
    icondata: *const c_void,
    icon: i32,
    x_pixel: i32,
    y_pixel: i32,
    remap: *const c_void,
    min_x: i32,
    min_y: i32,
    max_x: i32,
    max_y: i32,
) {
    buffer_draw_stamp_clip(
        this_object,
        icondata,
        icon,
        x_pixel,
        y_pixel,
        remap,
        min_x,
        min_y,
        max_x,
        max_y,
    )
}

/// # Safety
/// See `buffer_remap`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_buffer_remap(
    this_object: *mut c_void,
    sx: i32,
    sy: i32,
    width: i32,
    height: i32,
    remap: *mut c_void,
) {
    buffer_remap(this_object, sx, sy, width, height, remap)
}

/// # Safety
/// See `apply_xor_delta`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_apply_xor_delta(
    target: *mut std::ffi::c_char,
    delta: *mut std::ffi::c_char,
) -> u32 {
    apply_xor_delta(target, delta)
}

/// # Safety
/// See `apply_xor_delta_to_page_or_viewport`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_apply_xor_delta_to_page_or_viewport(
    target: *mut c_void,
    delta: *mut c_void,
    width: i32,
    nextrow: i32,
    copy: i32,
) {
    apply_xor_delta_to_page_or_viewport(target, delta, width, nextrow, copy)
}

/// # Safety
/// See `build_fading_table`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_build_fading_table(
    palette: *const c_void,
    dest: *const c_void,
    color: i32,
    frac: i32,
) -> *mut c_void {
    build_fading_table(palette, dest, color, frac)
}

/// # Safety
/// See `set_palette_range`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_set_palette_range(palette: *mut c_void) {
    set_palette_range(palette)
}

/// # Safety
/// See `bump_color`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_bump_color(
    pal: *mut c_void,
    color: i32,
    desired: i32,
) -> i32 {
    bump_color(pal, color, desired)
}

/// # Safety
/// See `buffer_put_pixel`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_buffer_put_pixel(
    this_object: *mut c_void,
    x_pixel: i32,
    y_pixel: i32,
    color: u8,
) {
    buffer_put_pixel(this_object, x_pixel, y_pixel, color)
}

/// # Safety
/// See `clip_rect`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_clip_rect(
    x: *mut i32,
    y: *mut i32,
    w: *mut i32,
    h: *mut i32,
    width: i32,
    height: i32,
) -> i32 {
    clip_rect(x, y, w, h, width, height)
}

/// # Safety
/// See `confine_rect`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_confine_rect(
    x: *mut i32,
    y: *mut i32,
    w: i32,
    h: i32,
    width: i32,
    height: i32,
) -> i32 {
    confine_rect(x, y, w, h, width, height)
}

/// # Safety
/// See `lcw_uncompress`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_lcw_uncompress(
    source: *mut c_void,
    dest: *mut c_void,
    length_: u32,
) -> u32 {
    lcw_uncompress(source, dest, length_)
}

/// # Safety
/// See `buffer_to_page`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_buffer_to_page(
    x_pixel: i32,
    y_pixel: i32,
    pixel_width: i32,
    pixel_height: i32,
    src: *mut c_void,
    dest: *mut c_void,
) -> i32 {
    buffer_to_page(x_pixel, y_pixel, pixel_width, pixel_height, src, dest)
}

/// # Safety
/// See `buffer_get_pixel`.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_buffer_get_pixel(
    this_object: *mut c_void,
    x_pixel: i32,
    y_pixel: i32,
) -> i32 {
    buffer_get_pixel(this_object, x_pixel, y_pixel)
}

/// Set the stamp globals (harness seam).
#[no_mangle]
pub extern "C" fn cnc_drawmisc_w32_td_set_stamp_globals(
    last: u32,
    stamp: u32,
    trans: u32,
    map: u32,
    width: u32,
    height: u32,
    size: u32,
    count: u32,
) {
    set_stamp_globals(last, stamp, trans, map, width, height, size, count)
}

/// Read one stamp global by index (see `stamp_global`).
#[no_mangle]
pub extern "C" fn cnc_drawmisc_w32_td_stamp_global(which: i32) -> u32 {
    stamp_global(which)
}

/// One `CurrentPalette` byte (harness seam).
///
/// # Safety
/// `index` must be below 768.
#[no_mangle]
pub unsafe extern "C" fn cnc_drawmisc_w32_td_current_palette_byte(index: i32) -> i32 {
    current_palette_byte(index as usize) as i32
}

/// Reset palette state and the recorder (harness seam).
#[no_mangle]
pub extern "C" fn cnc_drawmisc_w32_td_reset_palette_state() {
    reset_palette_state();
}

/// Recorder call count (harness seam).
#[no_mangle]
pub extern "C" fn cnc_drawmisc_w32_td_set_dd_palette_calls() -> usize {
    set_dd_palette_calls()
}

/// Recorder last palette pointer (harness seam).
#[no_mangle]
pub extern "C" fn cnc_drawmisc_w32_td_set_dd_palette_last() -> usize {
    set_dd_palette_last()
}

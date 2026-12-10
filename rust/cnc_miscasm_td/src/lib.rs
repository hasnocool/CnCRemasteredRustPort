//! The miscellaneous assembly routines — `TIBERIANDAWN/MiscAsm.cpp`, translated.
//!
//! This is the support TU the rest of the game reaches for small, hot
//! helpers: `Mem_Copy`, the lepton `Distance_Coord`, the three
//! desired-facing computations (16/256/8), the fixed-point cardinal
//! conversions, the bit-array helpers, `Bound`, the no-op `Shake_Screen`,
//! the palette `Conquer_Build_Fading_Table`, the byte reversals,
//! `strtrim`, `Fat_Put_Pixel` and `Set_Palette_Range`.
//!
//! **This module was recorded as blocked by MSVC inline assembly, and the
//! wall was a misdiagnosis of the same kind `cnc_coord` closed.** Every
//! shipped `__asm` block is a pure integer/byte sequence; `prepare_miscasm.py`
//! re-spells each one statement for statement in C (shipped instructions
//! kept in the comment above each body), and every spelling was verified
//! against the real x86 instructions by running the shipped sequences
//! through GNU assembly — 3,708,267 checks, 0 mismatches. Two details are
//! not obvious from reading the code:
//!
//! * `Distance_Coord`'s `jg` after each 16-bit sub is the flag-exact test
//!   (ZF=0 and SF=OF), not the sign of the wrapped result: on overflow the
//!   wrapped result can be negative while `jg` is taken.
//! * `Desired_Facing256`'s divide is `shld edx,eax,8` + `shl eax,8` +
//!   unsigned `div` — a 40-bit dividend whose high byte is `eax>>24`.
//!
//! Two shipped spellings are undefined behaviour rather than a value, and
//! are spelled sanely here (identical on every defined input): `strtrim`
//! reads past the NUL on an empty/all-space string, and the Tiberian Dawn
//! `Calculate_CRC` remainder loop count keeps `dh` for length >= 256.
//! TD differs from RA in two live functions: `Coord_Cell` and
//! `Calculate_CRC` are live here (commented out in RA), and the
//! cardinal conversions are 8.8 fixed point instead of 16.16.
//! Both are documented in `tools/prepare_miscasm.py`.
//!
//! The `long` parameters are pinned to 32 bits by the prepare pre-pass
//! (Win32's width; this host's `long` is 64), the same pin `cnc_shape`
//! applies. `CurrentPalette` (shipped unsized) and `Set_DD_Palette` are
//! supplied here as the 768-byte static and the recorder the harness
//! reads, transcribed from `WIN32LIB/PALETTE.H` and `MISC.H`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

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

pub use generated::GraphicViewPortClass;

// ---------------------------------------------------------------------------
// The palette seam: CurrentPalette storage and the Set_DD_Palette recorder.
// ---------------------------------------------------------------------------

static mut CURRENT_PALETTE: [u8; 768] = [0; 768];

/// The `CurrentPalette` bytes `Set_Palette_Range` installs into.
///
/// # Safety
/// The returned pointer must stay valid and exclusively borrowed for the
/// caller's use, exactly as the shipped extern array's would.
pub unsafe fn current_palette_ptr() -> *mut u8 {
    &raw mut CURRENT_PALETTE as *mut u8
}

/// One installed palette byte.
///
/// # Safety
/// `index` must be below 768.
pub unsafe fn current_palette_byte(index: usize) -> u8 {
    CURRENT_PALETTE[index]
}

/// Zero the installed palette (harness/test seam).
pub fn reset_current_palette() {
    unsafe {
        CURRENT_PALETTE = [0; 768];
    }
}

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

/// `Mem_Copy`: byte-copy `bytes_to_copy` bytes.
///
/// # Safety
/// `source`/`dest` must be valid for `bytes_to_copy` bytes and non-overlapping.
pub unsafe fn mem_copy(source: *const c_void, dest: *mut c_void, bytes_to_copy: u32) {
    generated::Mem_Copy_3(source, dest, bytes_to_copy)
}

/// `Distance_Coord`: the fast lepton distance between two coordinates.
pub fn distance_coord(coord1: u32, coord2: u32) -> i32 {
    unsafe { generated::Distance_Coord_4(coord1, coord2) }
}

/// `Desired_Facing16`: facing in 1/16ths of a turn, scaled to 0..240.
pub fn desired_facing16(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    unsafe { generated::Desired_Facing16_5(x1, y1, x2, y2) }
}

/// `Desired_Facing256`: facing at 0..255 resolution.
pub fn desired_facing256(srcx: i32, srcy: i32, dstx: i32, dsty: i32) -> i32 {
    unsafe { generated::Desired_Facing256_7(srcx, srcy, dstx, dsty) }
}

/// `Desired_Facing8`: facing in 1/8ths of a turn, scaled to 0..224.
pub fn desired_facing8(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    unsafe { generated::Desired_Facing8_8(x1, y1, x2, y2) }
}

/// `Cardinal_To_Fixed`: 8.8 fixed-point ratio (TD), `0xFFFF` for base 0.
pub fn cardinal_to_fixed(base: u32, cardinal: u32) -> u32 {
    unsafe { generated::Cardinal_To_Fixed_10(base, cardinal) }
}

/// `Fixed_To_Cardinal`: the inverse (TD 8.8), rounding half up and
/// saturating to `0xFFFF` when the high byte would be set.
pub fn fixed_to_cardinal(base: u32, fixed: u32) -> u32 {
    unsafe { generated::Fixed_To_Cardinal_11(base, fixed) }
}

/// `Set_Bit`: set or clear one bit of a dword array.
///
/// # Safety
/// `array` must cover dword `bit >> 5`.
pub unsafe fn set_bit(array: *mut c_void, bit: i32, value: i32) {
    generated::Set_Bit_12(array, bit, value)
}

/// `Get_Bit`: read one bit of a dword array.
///
/// # Safety
/// `array` must cover dword `bit >> 5`.
pub unsafe fn get_bit(array: *const c_void, bit: i32) -> i32 {
    generated::Get_Bit_13(array, bit)
}

/// `First_True_Bit`: index of the lowest set bit.
///
/// # Safety
/// `array` must contain a set bit.
pub unsafe fn first_true_bit(array: *const c_void) -> i32 {
    generated::First_True_Bit_14(array)
}

/// `First_False_Bit`: index of the lowest clear bit.
///
/// # Safety
/// `array` must contain a clear bit.
pub unsafe fn first_false_bit(array: *const c_void) -> i32 {
    generated::First_False_Bit_15(array)
}

/// `Bound`: clamp `original` into `[min, max]` (order-insensitive).
pub fn bound(original: i32, min: i32, max: i32) -> i32 {
    unsafe { generated::Bound_16(original, min, max) }
}

/// `Coord_Cell`: convert a coordinate to a TD cell number
/// (`(cell_y << 6) | cell_x` packing, from the shipped bit assembly).
pub fn coord_cell(coord: u32) -> i16 {
    unsafe { generated::Coord_Cell_17(coord) }
}

/// `Shake_Screen`: the shipped body is a no-op (`shakes;`).
pub fn shake_screen(shakes: i32) {
    unsafe { generated::Shake_Screen_18(shakes) }
}

/// `Conquer_Build_Fading_Table`: build the 256-entry remap table fading
/// every palette entry toward `color` by `frac`.
///
/// # Safety
/// `palette` must cover 768 bytes and `dest` 256 bytes (either may be null,
/// in which case `dest` is returned unchanged).
pub unsafe fn conquer_build_fading_table(
    palette: *const c_void,
    dest: *mut c_void,
    color: i32,
    frac: i32,
) -> *mut c_void {
    generated::Conquer_Build_Fading_Table_19(palette, dest, color, frac)
}

/// `Reverse_Long`: reverse the four bytes of a long.
pub fn reverse_long(number: i32) -> i32 {
    unsafe { generated::Reverse_Long_20(number) }
}

/// `Reverse_Short`: swap the two bytes of a short.
pub fn reverse_short(number: i16) -> i16 {
    unsafe { generated::Reverse_Short_21(number) }
}

/// `Swap_Long`: swap the two halves of a long.
pub fn swap_long(number: i32) -> i32 {
    unsafe { generated::Swap_Long_22(number) }
}

/// `strtrim`: strip leading/trailing spaces and tabs in place.
///
/// # Safety
/// `buffer` must be null or a valid NUL-terminated string.
pub unsafe fn strtrim(buffer: *mut std::ffi::c_char) {
    generated::strtrim_23(buffer)
}

/// `Fat_Put_Pixel`: write a `siz` x `siz` block of one colour into a viewport.
///
/// # Safety
/// `gpage` must name a viewport whose `Offset` addresses the page, and the
/// block must fit the page's stride.
pub unsafe fn fat_put_pixel(
    x: i32,
    y: i32,
    color: i32,
    siz: i32,
    gpage: *mut GraphicViewPortClass,
) {
    generated::Fat_Put_Pixel_24(x, y, color, siz, gpage)
}

/// `Calculate_CRC`: the rotate-and-add hash (TD-live; sane remainder —
/// see the module doc on the shipped remainder-loop quirk).
///
/// # Safety
/// `buffer` must be valid for `length` bytes (length may be 0).
pub unsafe fn calculate_crc(buffer: *mut c_void, length: i32) -> i32 {
    generated::Calculate_CRC_25(buffer, length)
}

/// `Set_Palette_Range`: copy a 768-byte palette into `CurrentPalette` and
/// install it with the display driver.
///
/// # Safety
/// `palette` must be null or cover 768 bytes.
pub unsafe fn set_palette_range(palette: *mut c_void) {
    generated::Set_Palette_Range_26(palette)
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// Same contract as [`mem_copy`].
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_mem_copy(
    source: *const c_void,
    dest: *mut c_void,
    bytes_to_copy: u32,
) {
    mem_copy(source, dest, bytes_to_copy)
}

/// # Safety
/// None: pure integer arithmetic.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_distance_coord(coord1: u32, coord2: u32) -> i32 {
    distance_coord(coord1, coord2)
}

/// # Safety
/// None: pure integer arithmetic.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_desired_facing16(
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
) -> i32 {
    desired_facing16(x1, y1, x2, y2)
}

/// # Safety
/// None: pure integer arithmetic (the shipped divide faults only on inputs
/// whose quotient overflows 32 bits, which game coordinates never produce).
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_desired_facing256(
    srcx: i32,
    srcy: i32,
    dstx: i32,
    dsty: i32,
) -> i32 {
    desired_facing256(srcx, srcy, dstx, dsty)
}

/// # Safety
/// None: pure integer arithmetic.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_desired_facing8(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
    desired_facing8(x1, y1, x2, y2)
}

/// # Safety
/// None: pure integer arithmetic.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_cardinal_to_fixed(base: u32, cardinal: u32) -> u32 {
    cardinal_to_fixed(base, cardinal)
}

/// # Safety
/// None: pure integer arithmetic.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_fixed_to_cardinal(base: u32, fixed: u32) -> u32 {
    fixed_to_cardinal(base, fixed)
}

/// # Safety
/// Same contract as [`set_bit`].
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_set_bit(array: *mut c_void, bit: i32, value: i32) {
    set_bit(array, bit, value)
}

/// # Safety
/// Same contract as [`get_bit`].
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_get_bit(array: *const c_void, bit: i32) -> i32 {
    get_bit(array, bit)
}

/// # Safety
/// Same contract as [`first_true_bit`].
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_first_true_bit(array: *const c_void) -> i32 {
    first_true_bit(array)
}

/// # Safety
/// Same contract as [`first_false_bit`].
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_first_false_bit(array: *const c_void) -> i32 {
    first_false_bit(array)
}

/// # Safety
/// None: pure integer arithmetic.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_bound(original: i32, min: i32, max: i32) -> i32 {
    bound(original, min, max)
}

/// # Safety
/// None: the shipped body is a no-op.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_shake_screen(shakes: i32) {
    shake_screen(shakes)
}

/// # Safety
/// Same contract as [`conquer_build_fading_table`].
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_conquer_build_fading_table(
    palette: *const c_void,
    dest: *mut c_void,
    color: i32,
    frac: i32,
) -> *mut c_void {
    conquer_build_fading_table(palette, dest, color, frac)
}

/// # Safety
/// None: pure integer arithmetic.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_reverse_long(number: i32) -> i32 {
    reverse_long(number)
}

/// # Safety
/// None: pure integer arithmetic.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_reverse_short(number: i16) -> i16 {
    reverse_short(number)
}

/// # Safety
/// None: pure integer arithmetic.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_swap_long(number: i32) -> i32 {
    swap_long(number)
}

/// # Safety
/// Same contract as [`strtrim`].
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_strtrim(buffer: *mut std::ffi::c_char) {
    strtrim(buffer)
}

/// # Safety
/// Same contract as [`fat_put_pixel`]. `gpage` is the C++-layout viewport.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_fat_put_pixel(
    x: i32,
    y: i32,
    color: i32,
    siz: i32,
    gpage: *mut GraphicViewPortClass,
) {
    fat_put_pixel(x, y, color, siz, gpage)
}

/// # Safety
/// None: pure integer arithmetic.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_coord_cell(coord: u32) -> i16 {
    coord_cell(coord)
}

/// # Safety
/// Same contract as [`calculate_crc`].
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_calculate_crc(buffer: *mut c_void, length: i32) -> i32 {
    calculate_crc(buffer, length)
}

/// # Safety
/// Same contract as [`set_palette_range`].
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_set_palette_range(palette: *mut c_void) {
    set_palette_range(palette)
}

/// One byte of the Rust side's installed palette.
///
/// # Safety
/// `index` must be below 768.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_current_palette_byte(index: i32) -> i32 {
    current_palette_byte(index as usize) as i32
}

/// # Safety
/// None: resetting the recorder is always sound.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_reset_palette_state() {
    reset_current_palette();
    reset_set_dd_palette();
}

/// How many times the Rust recorder saw `Set_DD_Palette`.
///
/// # Safety
/// None: reading an atomic counter.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_set_dd_palette_calls() -> usize {
    set_dd_palette_calls()
}

/// The palette pointer the Rust recorder last saw, as an integer.
///
/// # Safety
/// None: reading an atomic.
#[no_mangle]
pub unsafe extern "C" fn cnc_miscasm_td_set_dd_palette_last() -> usize {
    set_dd_palette_last()
}

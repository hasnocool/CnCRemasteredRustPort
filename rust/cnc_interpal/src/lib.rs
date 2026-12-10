//! The Red Alert interpolation-palette unit, translated from
//! `REDALERT/INTERPAL.CPP`.
//!
//! The shipped unit includes only `function.h`, the umbrella that pulls in the
//! whole object model. Measured (`tools/measure_units.py`), the unit is 126
//! own live lines and its `*Class` set is `CCFileClass` (the palette file
//! I/O); `GraphicBufferClass` and `GraphicViewPortClass` remain only as the
//! dead parameter types of `Interpolate_2X_Scale`, which sits whole inside
//! `#ifdef WIN32` and is therefore not in the live TU.
//!
//! The four live functions:
//!
//! * `Read_Interpolation_Palette` loads a 256x256 colour-match table through
//!   `CCFileClass` -- but only when the file is available, and it clears
//!   `InterpolationPaletteChanged` only on that path. A missing file leaves
//!   both the table and the flag alone.
//! * `Write_Interpolation_Palette` writes the table back -- but only when the
//!   file does *not* already exist (`Is_Available` is the guard), and it
//!   never touches the flag.
//! * `Create_Palette_Interpolation_Table` is live in the Red Alert copy: the
//!   O(n^3) matcher walks `InterpolationPalette` for every ordered palette
//!   pair, picks the closest colour to the midpoint and stores the index in
//!   `PaletteInterpolationTable`, then clears the flag. Initial
//!   `closest_distance` is 500000.
//! * `Increase_Palette_Luminance` walks the 256*3 palette bytes, adds each
//!   channel's own percentage (integer division truncates) and clamps at
//!   `cap`.
//!
//! The file layer is the stub's de-virtualised `CCFileClass` over real files,
//! so a table the crate writes through `write_interpolation_palette` is
//! readable by the C++ side of the differential and vice versa.
use std::ffi::c_char;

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

/// The palette size, the unit's own `SIZE_OF_PALETTE`.
pub const SIZE_OF_PALETTE: usize = 256;

/// One RGB palette: 256 entries of three bytes each.
pub const PALETTE_BYTES: usize = SIZE_OF_PALETTE * 3;

/// The interpolation table: for every ordered pair of palette indices, the
/// palette index that best matches their midpoint.
pub type InterpolationTable = [[u8; SIZE_OF_PALETTE]; SIZE_OF_PALETTE];

/// The access modes `Open` takes, as `WWFILE.H:42-43` spells them.
pub const READ: i32 = 1;
/// Write access.
pub const WRITE: i32 = 2;

/// Reset the unit's globals to the shipped initial state: the flag FALSE,
/// `CopyType` 0, the palette pointer null and the table zeroed.
pub fn reset() {
    unsafe { cnc_interpal_reset() }
}

/// `Read_Interpolation_Palette`: fill the table from `name` when it exists.
pub fn read_interpolation_palette(name: &std::ffi::CStr) {
    unsafe { cnc_interpal_read(name.as_ptr()) }
}

/// `Write_Interpolation_Palette`: write the table to `name` when absent.
pub fn write_interpolation_palette(name: &std::ffi::CStr) {
    unsafe { cnc_interpal_write(name.as_ptr()) }
}

/// `Create_Palette_Interpolation_Table`: the live O(n^3) matcher over
/// `InterpolationPalette`, then the flag clear.
pub fn create_palette_interpolation_table() {
    unsafe { cnc_interpal_create_table() }
}

/// `Increase_Palette_Luminance`: add each channel's percentage, clamp at
/// `cap`, in place.
pub fn increase_palette_luminance(
    palette: &mut [u8; PALETTE_BYTES],
    red_percentage: i32,
    green_percentage: i32,
    blue_percentage: i32,
    cap: i32,
) {
    unsafe {
        cnc_interpal_increase_luminance(
            palette.as_mut_ptr(),
            red_percentage,
            green_percentage,
            blue_percentage,
            cap,
        )
    }
}

/// `InterpolationPaletteChanged`.
pub fn interpolation_palette_changed() -> bool {
    unsafe { cnc_interpal_changed() != 0 }
}

/// `CopyType` -- the dead switch the WIN32-only path used.
pub fn copy_type() -> i32 {
    unsafe { cnc_interpal_copy_type() }
}

/// `InterpolationPalette` -- the palette the matcher walks.
pub fn interpolation_palette() -> *mut u8 {
    unsafe { cnc_interpal_interpolation_palette() }
}

/// Point the matcher at a caller-owned 768-byte palette.
///
/// # Safety
/// `value` must point to 768 readable palette bytes for as long as the
/// matcher runs.
pub unsafe fn set_interpolation_palette(value: *mut u8) {
    cnc_interpal_set_interpolation_palette(value)
}

/// The table, as a mutable 256x256 view.
pub fn table() -> &'static mut InterpolationTable {
    unsafe { &mut *cnc_interpal_table().cast::<InterpolationTable>() }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// Nothing the harness does not already guarantee.
#[no_mangle]
pub unsafe extern "C" fn cnc_interpal_reset_abi() {
    cnc_interpal_reset()
}

/// # Safety
/// `name` must be a NUL-terminated string.
#[no_mangle]
pub unsafe extern "C" fn cnc_interpal_read_abi(name: *const c_char) {
    cnc_interpal_read(name)
}

/// # Safety
/// `name` must be a NUL-terminated string.
#[no_mangle]
pub unsafe extern "C" fn cnc_interpal_write_abi(name: *const c_char) {
    cnc_interpal_write(name)
}

#[no_mangle]
pub extern "C" fn cnc_interpal_create_table_abi() {
    unsafe { cnc_interpal_create_table() }
}

/// # Safety
/// `palette` must be writable for 768 bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_interpal_increase_luminance_abi(
    palette: *mut u8,
    red_percentage: i32,
    green_percentage: i32,
    blue_percentage: i32,
    cap: i32,
) {
    cnc_interpal_increase_luminance(
        palette,
        red_percentage,
        green_percentage,
        blue_percentage,
        cap,
    )
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_interpal_changed_abi() -> i32 {
    cnc_interpal_changed()
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_interpal_set_changed_abi(value: i32) {
    cnc_interpal_set_changed(value)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_interpal_copy_type_abi() -> i32 {
    cnc_interpal_copy_type()
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_interpal_set_copy_type_abi(value: i32) {
    cnc_interpal_set_copy_type(value)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_interpal_interpolation_palette_abi() -> *mut u8 {
    cnc_interpal_interpolation_palette()
}

/// # Safety
/// `value` must outlive the matcher's use of it, as the shipped pointer would.
#[no_mangle]
pub unsafe extern "C" fn cnc_interpal_set_interpolation_palette_abi(value: *mut u8) {
    cnc_interpal_set_interpolation_palette(value)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_interpal_table_abi() -> *mut u8 {
    cnc_interpal_table()
}

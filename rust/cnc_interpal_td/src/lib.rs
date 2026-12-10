//! The Tiberian Dawn interpolation-palette unit, translated from
//! `TIBERIANDAWN/INTERPAL.CPP`.
//!
//! The shipped unit includes only `function.h`, the umbrella that pulls in the
//! whole object model. Measured (`tools/measure_units.py --defines shipped`),
//! the unit is 70 own live lines and its `*Class` set is `CCFileClass` (the
//! palette file I/O), `GraphicBufferClass` and `GraphicViewPortClass` -- the
//! last two only as the dead parameters of `Interpolate_2X_Scale`, whose
//! entire body the shipped file carries under `#if (0)`.
//! `cpp/extracted/interpal_td/` supplies exactly that closure, and this crate
//! wraps the translation.
//!
//! The five functions:
//!
//! * `Read_Interpolation_Palette` loads a 256x256 colour-match table through
//!   `CCFileClass` -- but only when the file is available, and it clears
//!   `InterpolationPaletteChanged` only on that path. A missing file leaves
//!   both the table and the flag alone.
//! * `Write_Interpolation_Palette` writes the table back -- but only when the
//!   file does *not* already exist (`Is_Available` is the guard), and it
//!   never touches the flag.
//! * `Create_Palette_Interpolation_Table` is, live, only
//!   `InterpolationPaletteChanged = FALSE; return;` -- the shipped O(n^3)
//!   matcher sits whole inside `#if (0)` (`ST - 12/20/2018 2:25PM`).
//! * `Increase_Palette_Luminance` walks the 256*3 palette bytes, adds each
//!   channel's own percentage (integer division truncates) and clamps at
//!   `cap`.
//! * `Interpolate_2X_Scale` compiles to an empty body.
//!
//! The file layer is the stub's de-virtualised `CCFileClass` over real files,
//! so a table the crate writes through `write_interpolation_palette` is
//! readable by the C++ side of the differential and vice versa.
use std::ffi::{c_char, c_void};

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
    use cnc_support::libcshim::*;
    include!("generated.rs");
}

pub use generated::*;

/// The palette size, `FUNCTION.H:394`'s `SIZE_OF_PALETTE`.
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
    unsafe { cnc_interpal_td_reset() }
}

/// `Read_Interpolation_Palette`: fill the table from `name` when it exists.
pub fn read_interpolation_palette(name: &std::ffi::CStr) {
    unsafe { cnc_interpal_td_read(name.as_ptr()) }
}

/// `Write_Interpolation_Palette`: write the table to `name` when absent.
pub fn write_interpolation_palette(name: &std::ffi::CStr) {
    unsafe { cnc_interpal_td_write(name.as_ptr()) }
}

/// `Create_Palette_Interpolation_Table`: the live body only clears the flag.
pub fn create_palette_interpolation_table() {
    cnc_interpal_td_create_table()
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
        cnc_interpal_td_increase_luminance(
            palette.as_mut_ptr(),
            red_percentage,
            green_percentage,
            blue_percentage,
            cap,
        )
    }
}

/// `Interpolate_2X_Scale`: the shipped body is `#if (0)`'d out; calling it
/// does nothing.
pub fn interpolate_2x_scale(name: Option<&std::ffi::CStr>) {
    let name = match name {
        Some(n) => n.as_ptr(),
        None => std::ptr::null(),
    };
    unsafe { cnc_interpal_td_interpolate(std::ptr::null_mut(), std::ptr::null_mut(), name) }
}

/// `InterpolationPaletteChanged`.
pub fn interpolation_palette_changed() -> bool {
    unsafe { cnc_interpal_td_changed() != 0 }
}

/// `CopyType` -- the dead switch the compiled-out body used.
pub fn copy_type() -> i32 {
    unsafe { cnc_interpal_td_copy_type() }
}

/// `InterpolationPalette` -- the palette pointer the compiled-out matcher
/// would have read; the live unit never assigns it.
pub fn interpolation_palette() -> *mut u8 {
    unsafe { cnc_interpal_td_interpolation_palette() }
}

/// The table, as a mutable 256x256 view.
pub fn table() -> &'static mut InterpolationTable {
    unsafe { &mut *cnc_interpal_td_table().cast::<InterpolationTable>() }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// # Safety
/// Nothing the harness does not already guarantee.
#[no_mangle]
pub unsafe extern "C" fn cnc_interpal_td_reset() {
    generated::cnc_interpal_td_reset()
}

/// # Safety
/// `name` must be a NUL-terminated string.
#[no_mangle]
pub unsafe extern "C" fn cnc_interpal_td_read(name: *const c_char) {
    generated::cnc_interpal_td_read(name)
}

/// # Safety
/// `name` must be a NUL-terminated string.
#[no_mangle]
pub unsafe extern "C" fn cnc_interpal_td_write(name: *const c_char) {
    generated::cnc_interpal_td_write(name)
}

#[no_mangle]
pub extern "C" fn cnc_interpal_td_create_table() {
    unsafe { generated::cnc_interpal_td_create_table() }
}

/// # Safety
/// `palette` must be writable for 768 bytes.
#[no_mangle]
pub unsafe extern "C" fn cnc_interpal_td_increase_luminance(
    palette: *mut u8,
    red_percentage: i32,
    green_percentage: i32,
    blue_percentage: i32,
    cap: i32,
) {
    generated::cnc_interpal_td_increase_luminance(
        palette,
        red_percentage,
        green_percentage,
        blue_percentage,
        cap,
    )
}

/// # Safety
/// `source`/`dest` are the dead parameters the shipped body never touches.
#[no_mangle]
pub unsafe extern "C" fn cnc_interpal_td_interpolate(
    source: *mut c_void,
    dest: *mut c_void,
    name: *const c_char,
) {
    generated::cnc_interpal_td_interpolate(source.cast(), dest.cast(), name)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_interpal_td_changed() -> i32 {
    generated::cnc_interpal_td_changed()
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_interpal_td_set_changed(value: i32) {
    generated::cnc_interpal_td_set_changed(value)
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_interpal_td_copy_type() -> i32 {
    generated::cnc_interpal_td_copy_type()
}

#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_interpal_td_set_copy_type(value: i32) {
    generated::cnc_interpal_td_set_copy_type(value)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_interpal_td_interpolation_palette() -> *mut u8 {
    generated::cnc_interpal_td_interpolation_palette()
}

/// # Safety
/// `value` must outlive the unit's use of it, as the shipped pointer would.
#[no_mangle]
pub unsafe extern "C" fn cnc_interpal_td_set_interpolation_palette(value: *mut u8) {
    generated::cnc_interpal_td_set_interpolation_palette(value)
}

#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_interpal_td_table() -> *mut u8 {
    generated::cnc_interpal_td_table()
}

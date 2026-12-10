//! `REDALERT/JSHELL.CPP` translated.
//!
//! The unit is the small graphics/file shell the rest of the game links
//! against:
//!
//! * `Small_Icon` — extract the 3x3 radar representation of one 24x24 icon
//!   from a loaded `IControl_Type` set. The Red Alert layout stores `Icons`
//!   and `Map` as 32-bit offsets, not pointers.
//! * `Set_Window` — store a window rectangle in `WindowList`. Unlike the
//!   Tiberian Dawn twin, Red Alert stores the four values unchanged.
//! * `Load_Uncompress` / `Load_Picture` / `Load_Alloc_Data` — read a file,
//!   skip the reserved bytes into the caller's buffer, and decompress through
//!   `Uncompress_Data`; or allocate the whole file.
//! * `Translucent_Table_Size`, `Build_Translucent_Table`,
//!   `Conquer_Build_Translucent_Table`, `Make_Fading_Table`,
//!   `Conquer_Build_Fading_Table` — the 256-entry remap table plus one
//!   256-byte fade table per control entry.
//! * `Fatal` — the never-returning error path.
//!
//! **The Win32 widths are the hazard.** `tools/prepare_jshell.py` pins `long`
//! to `int32_t` in the extraction and `tools/patch_jshell_output.py` asserts
//! the translation carries the same width — the table size, the file
//! positions and the icon-set offsets all depend on it.
//!
//! The closure the umbrella `function.h` used to supply is in
//! `cpp/extracted/jshell/jshellstub.h`/`.cpp`: `IControl_Type`,
//! `CompHeaderType`, `TLucentType`, the de-virtualised `FileClass`/
//! `CCFileClass`/`BufferClass`/`PaletteClass`/`RGBClass` seams,
//! `Uncompress_Data` and the plain fading-table builder.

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

use std::ffi::{c_char, c_void};

/// `WW_WIN.H`'s window element indices, re-exported under the shipped names.
pub const WINDOWX: i32 = 0;
pub const WINDOWY: i32 = 1;
pub const WINDOWWIDTH: i32 = 2;
pub const WINDOWHEIGHT: i32 = 3;
pub const WINDOWFCOL: i32 = 4;
pub const WINDOWBCOL: i32 = 5;
pub const WINDOWCURSORX: i32 = 6;
pub const WINDOWCURSORY: i32 = 7;

/// The number of windows `GLOBALS.CPP:913` initialises.
pub const WINDOW_COUNT: usize = 16;

/// `Small_Icon`'s answer is exactly nine bytes.
pub const SMALL_ICON_BYTES: usize = 9;

/// One icon is 24x24 bytes in the set's icon data.
pub const ICON_BYTES: usize = 24 * 24;

/// `PaletteClass::COLOR_COUNT`.
pub const COLOR_COUNT: usize = 256;

/// `Small_Icon`'s nine source offsets, in the shipped order (row-major 3x3 at
/// the centres of the 24x24 icon). Read off the shipped function.
pub const SMALL_ICON_OFFSETS: [usize; 9] = [
    4 + 4 * 24,
    12 + 4 * 24,
    20 + 4 * 24,
    4 + 12 * 24,
    12 + 12 * 24,
    20 + 12 * 24,
    4 + 20 * 24,
    12 + 20 * 24,
    20 + 20 * 24,
];

/// A zeroed palette, the state `PaletteClass(void)` leaves.
pub fn zeroed_palette() -> PaletteClass {
    unsafe { std::mem::zeroed() }
}

/// Fill one palette entry through the shipped 6-bit constructor.
pub fn palette_set(palette: &mut PaletteClass, index: u32, r: u8, g: u8, b: u8) {
    unsafe {
        let entry = generated::PaletteClass::operator_index_2(palette, index);
        generated::RGBClass::construct_1(entry, r, g, b);
    }
}

/// `Small_Icon`: the shipped static buffer, copied out.
pub fn small_icon(set: &[u8], iconnum: i32) -> [u8; SMALL_ICON_BYTES] {
    let mut out = [0u8; SMALL_ICON_BYTES];
    unsafe {
        generated::Small_Icon_8(set.as_ptr() as *const c_void, iconnum);
        std::ptr::copy_nonoverlapping(
            generated::_icon_9_get_mut().as_ptr(),
            out.as_mut_ptr(),
            SMALL_ICON_BYTES,
        );
    }
    out
}

/// `Set_Window`: the four stored values, unchanged.
pub fn set_window(window: i32, x: i32, y: i32, w: i32, h: i32) {
    unsafe { generated::Set_Window_10(window, x, y, w, h) }
}

/// Read one stored `WindowList` element.
pub fn window_entry(window: i32, index: i32) -> i32 {
    unsafe { generated::WindowList_0[window as usize][index as usize] }
}

pub fn reset_window_list() {
    unsafe {
        generated::WindowList_0 = [[0i32; 8]; WINDOW_COUNT];
    }
}

/// `RunningAsDLL`, read and written by the fatal path.
pub fn running_as_dll() -> bool {
    unsafe { generated::RunningAsDLL_7 }
}

pub fn set_running_as_dll(value: bool) {
    unsafe { generated::RunningAsDLL_7 = value }
}

/// Mount the bytes `CCFileClass(filename)` will see.
pub fn set_test_file(data: *const u8, size: i32) {
    unsafe {
        generated::CCFile_Test_Data_2 = data;
        generated::CCFile_Test_Size_3 = size;
    }
}

/// `Translucent_Table_Size`: 256 remap bytes plus 256 per control entry.
pub fn translucent_table_size(count: i32) -> i32 {
    unsafe { generated::Translucent_Table_Size_20(count) }
}

/// `Build_Translucent_Table` into `out`, which must be at least
/// [`translucent_table_size`]`(controls.len())` bytes.
pub fn build_translucent_table(
    palette: &PaletteClass,
    controls: &[TLucentType],
    out: &mut [u8],
) -> usize {
    unsafe {
        generated::Build_Translucent_Table_21(
            palette,
            controls.as_ptr(),
            controls.len() as i32,
            out.as_mut_ptr() as *mut c_void,
        );
    }
    translucent_table_size(controls.len() as i32) as usize
}

pub fn conquer_build_translucent_table(
    palette: &PaletteClass,
    controls: &[TLucentType],
    out: &mut [u8],
) -> usize {
    unsafe {
        generated::Conquer_Build_Translucent_Table_23(
            palette,
            controls.as_ptr(),
            controls.len() as i32,
            out.as_mut_ptr() as *mut c_void,
        );
    }
    translucent_table_size(controls.len() as i32) as usize
}

pub fn make_fading_table(palette: &PaletteClass, out: &mut [u8; 256], color: i32, frac: i32) {
    unsafe {
        generated::Make_Fading_Table_25(palette, out.as_mut_ptr() as *mut c_void, color, frac);
    }
}

pub fn conquer_build_fading_table(
    palette: &PaletteClass,
    out: &mut [u8; 256],
    color: i32,
    frac: i32,
) {
    unsafe {
        generated::Conquer_Build_Fading_Table_24(
            palette,
            out.as_mut_ptr() as *mut c_void,
            color,
            frac,
        );
    }
}

/// A de-virtualised `FileClass` over a byte slice.
pub fn file_over(data: &[u8]) -> FileClass {
    FileClass {
        Data: data.as_ptr(),
        DataSize: data.len() as i32,
        Position: 0,
        OpenFlag: 0,
        Rights: 0,
    }
}

/// `Load_Uncompress` over caller-provided buffers.
pub fn load_uncompress(
    file: &mut FileClass,
    scratch: &mut BufferClass,
    dest: &mut BufferClass,
    reserved: *mut c_void,
) -> i32 {
    unsafe { generated::Load_Uncompress_16(file, scratch, dest, reserved) }
}

/// `Load_Alloc_Data`: the caller owns the returned block.
pub fn load_alloc_data(file: &mut FileClass) -> *mut c_void {
    unsafe { generated::Load_Alloc_Data_19(file) }
}

/// `Load_Picture` over the mounted bytes; the answer is the decompressed size
/// divided by 8000.
pub fn load_picture(
    filename: &std::ffi::CStr,
    scratch: &mut BufferClass,
    dest: &mut BufferClass,
    palette: *mut u8,
) -> i32 {
    unsafe { generated::Load_Picture_18(filename.as_ptr(), scratch, dest, palette, 1) }
}

/// A 12-byte `CompHeaderType` followed by the raw bytes, the NOCOMPRESS file
/// `Load_Uncompress` expects (two leading declared-size bytes + header +
/// payload).
pub fn nocompress_file(payload: &[u8]) -> Vec<u8> {
    let header_size = std::mem::size_of::<CompHeaderType>();
    let declared = (header_size + payload.len()) as u16;
    let mut file = vec![0u8; 2 + header_size + payload.len()];
    file[0..2].copy_from_slice(&declared.to_le_bytes());
    let header = unsafe { file.as_mut_ptr().add(2) as *mut CompHeaderType };
    unsafe {
        header.write_unaligned(CompHeaderType {
            Method: 0, // NOCOMPRESS
            pad: 0,
            Size: payload.len() as i32,
            Skip: 0,
        });
    }
    file[2 + header_size..].copy_from_slice(payload);
    file
}

// ---------------------------------------------------------------------------
// C ABI the differential harness links against.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_small_icon(set: *const c_void, iconnum: i32) -> *const u8 {
    generated::Small_Icon_8(set, iconnum);
    generated::_icon_9_get().as_ptr()
}

#[no_mangle]
pub extern "C" fn cnc_jshell_set_window(window: i32, x: i32, y: i32, w: i32, h: i32) {
    unsafe { generated::Set_Window_10(window, x, y, w, h) }
}

#[no_mangle]
pub extern "C" fn cnc_jshell_window_entry(window: i32, index: i32) -> i32 {
    unsafe { generated::WindowList_0[window as usize][index as usize] }
}

#[no_mangle]
pub extern "C" fn cnc_jshell_translucent_table_size(count: i32) -> i32 {
    unsafe { generated::Translucent_Table_Size_20(count) }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_build_translucent_table(
    palette: *const PaletteClass,
    controls: *const TLucentType,
    count: i32,
    buffer: *mut c_void,
) -> *mut c_void {
    generated::Build_Translucent_Table_21(palette, controls, count, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_conquer_build_translucent_table(
    palette: *const PaletteClass,
    controls: *const TLucentType,
    count: i32,
    buffer: *mut c_void,
) -> *mut c_void {
    generated::Conquer_Build_Translucent_Table_23(palette, controls, count, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_make_fading_table(
    palette: *const PaletteClass,
    dest: *mut c_void,
    color: i32,
    frac: i32,
) -> *mut c_void {
    generated::Make_Fading_Table_25(palette, dest, color, frac)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_conquer_build_fading_table(
    palette: *const PaletteClass,
    dest: *mut c_void,
    color: i32,
    frac: i32,
) -> *mut c_void {
    generated::Conquer_Build_Fading_Table_24(palette, dest, color, frac)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_load_uncompress(
    file: *mut FileClass,
    scratch: *mut BufferClass,
    dest: *mut BufferClass,
    reserved: *mut c_void,
) -> i32 {
    generated::Load_Uncompress_16(file, scratch, dest, reserved)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_load_alloc_data(file: *mut FileClass) -> *mut c_void {
    if file.is_null() {
        // C++ FileClass methods have no null-check; guard before deref.
        return std::ptr::null_mut();
    }
    // SAFETY: caller must ensure file pointer is valid.
    generated::Load_Alloc_Data_19(file)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_load_picture(
    filename: *const c_char,
    scratch: *mut BufferClass,
    dest: *mut BufferClass,
    palette: *mut u8,
) -> i32 {
    generated::Load_Picture_18(filename, scratch, dest, palette, 1)
}

#[no_mangle]
pub extern "C" fn cnc_jshell_set_test_file(data: *const u8, size: i32) {
    unsafe {
        generated::CCFile_Test_Data_2 = data;
        generated::CCFile_Test_Size_3 = size;
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_palette_set(
    palette: *mut PaletteClass,
    index: u32,
    r: u8,
    g: u8,
    b: u8,
) {
    let entry = generated::PaletteClass::operator_index_2(palette, index);
    generated::RGBClass::construct_1(entry, r, g, b);
}

#[no_mangle]
pub extern "C" fn cnc_jshell_running_as_dll() -> i32 {
    unsafe { generated::RunningAsDLL_7 as i32 }
}

#[no_mangle]
pub extern "C" fn cnc_jshell_set_running_as_dll(value: i32) {
    unsafe {
        generated::RunningAsDLL_7 = value != 0;
    }
}

#[no_mangle]
pub extern "C" fn cnc_jshell_sizeof_icon_type() -> usize {
    std::mem::size_of::<IControl_Type>()
}
#[no_mangle]
pub extern "C" fn cnc_jshell_sizeof_file_class() -> usize {
    std::mem::size_of::<FileClass>()
}
#[no_mangle]
pub extern "C" fn cnc_jshell_sizeof_buffer_class() -> usize {
    std::mem::size_of::<BufferClass>()
}
#[no_mangle]
pub extern "C" fn cnc_jshell_sizeof_palette_class() -> usize {
    std::mem::size_of::<PaletteClass>()
}
#[no_mangle]
pub extern "C" fn cnc_jshell_sizeof_rgb_class() -> usize {
    std::mem::size_of::<RGBClass>()
}
#[no_mangle]
pub extern "C" fn cnc_jshell_sizeof_comp_header() -> usize {
    std::mem::size_of::<CompHeaderType>()
}
#[no_mangle]
pub extern "C" fn cnc_jshell_sizeof_tlucent() -> usize {
    std::mem::size_of::<TLucentType>()
}

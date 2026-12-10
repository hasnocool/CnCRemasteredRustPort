//! `TIBERIANDAWN/JSHELL.CPP` translated.
//!
//! The unit is the small graphics/file shell the rest of the game links
//! against:
//!
//! * `Small_Icon` — extract the 3x3 radar representation of one 24x24 icon
//!   from a loaded `IControl_Type` set. It always answers the same nine-byte
//!   static buffer; a null set leaves the previous contents and answers the
//!   buffer.
//! * `Set_Window` — store a window rectangle in `WindowList`; the X and width
//!   are truncated to a byte boundary (`>> 3`), Y and height are not.
//! * `Load_Uncompress` / `Load_Alloc_Data` — read a file, skip the reserved
//!   bytes into the caller's buffer, and decompress through
//!   `Uncompress_Data`; or allocate the whole file.
//! * `Translucent_Table_Size`, `Build_Translucent_Table`,
//!   `Conquer_Build_Translucent_Table` — the 256-entry remap table plus one
//!   256-byte fade table per control entry.
//! * `Fatal` — the never-returning error path.
//!
//! **The Win32 widths are the hazard.** The shipped file is a Win32 unit:
//! `long` and `unsigned long` are four bytes there. `tools/prepare_jshell_td.py`
//! pins them to `int32_t`/`uint32_t` in the extraction and
//! `tools/patch_jshell_td_output.py` asserts the translation carries the same
//! width — the `Translucent_Table_Size` answer, the file positions and the
//! icon-set offsets all depend on it.
//!
//! The closure the umbrella `function.h` used to supply is in
//! `cpp/extracted/jshell_td/jshellstub.h`/`.cpp`: `IControl_Type`,
//! `CompHeaderType`, `TLucentType`, `WindowList`, the de-virtualised
//! `FileClass`/`BufferClass` seams, `Uncompress_Data` and the two fading-table
//! builders (MASM in the tree). Measured `*Class` set: `['FileClass']`, and it
//! is only a reference parameter — no vtable work reaches a live line.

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

/// `Small_Icon`'s nine source offsets, in the shipped order (row-major 3x3 at
/// the centres of the 24x24 icon). Read off the shipped function, not guessed.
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

/// Extract the 3x3 icon `iconnum` from an `IControl_Type` set held in `set`.
///
/// `set` must be the raw `IControl_Type` bytes (the same layout the stub
/// header carries) followed by whatever `Map` and `Icons` point at. The answer
/// is the shipped static buffer, copied out.
pub fn small_icon(set: &[u8], iconnum: i32) -> [u8; SMALL_ICON_BYTES] {
    let mut out = [0u8; SMALL_ICON_BYTES];
    unsafe {
        generated::Small_Icon_4(set.as_ptr() as *const c_void, iconnum);
        std::ptr::copy_nonoverlapping(
            generated::_icon_5_get_mut().as_ptr(),
            out.as_mut_ptr(),
            SMALL_ICON_BYTES,
        );
    }
    out
}

/// `Set_Window`: store the four rectangle fields, truncating X and width.
pub fn set_window(window: i32, x: i32, y: i32, w: i32, h: i32) {
    unsafe { generated::Set_Window_6(window, x, y, w, h) }
}

/// Read one stored `WindowList` element.
pub fn window_entry(window: i32, index: i32) -> i32 {
    unsafe { generated::WindowList_0[window as usize][index as usize] }
}

/// Zero the whole `WindowList` (the shipped global starts zeroed).
pub fn reset_window_list() {
    unsafe {
        generated::WindowList_0 = [[0i32; 8]; WINDOW_COUNT];
    }
}

/// `RunningAsDLL`, read and written by the fatal path.
pub fn running_as_dll() -> bool {
    unsafe { generated::RunningAsDLL_3 }
}

/// Set `RunningAsDLL`. The translator keeps it private, so this is the one
/// writer besides the default.
pub fn set_running_as_dll(value: bool) {
    unsafe { generated::RunningAsDLL_3 = value }
}

/// `Translucent_Table_Size`: 256 remap bytes plus 256 per control entry.
pub fn translucent_table_size(count: i32) -> i32 {
    unsafe { generated::Translucent_Table_Size_15(count) }
}

/// `Build_Translucent_Table` into `out`, which must be at least
/// [`translucent_table_size`]`(controls.len())` bytes. Answers that size.
///
/// The first 256 bytes are filled with `0xFF` and the `SourceColor` of each
/// control is stamped with its index; then one fade table per control follows.
pub fn build_translucent_table(palette: &[u8], controls: &[TLucentType], out: &mut [u8]) -> i32 {
    unsafe {
        generated::Build_Translucent_Table_16(
            palette.as_ptr() as *const c_void,
            controls.as_ptr(),
            controls.len() as i32,
            out.as_mut_ptr() as *mut c_void,
        );
    }
    translucent_table_size(controls.len() as i32)
}

/// `Conquer_Build_Translucent_Table`, same shape.
pub fn conquer_build_translucent_table(
    palette: &[u8],
    controls: &[TLucentType],
    out: &mut [u8],
) -> i32 {
    unsafe {
        generated::Conquer_Build_Translucent_Table_18(
            palette.as_ptr() as *const c_void,
            controls.as_ptr(),
            controls.len() as i32,
            out.as_mut_ptr() as *mut c_void,
        );
    }
    translucent_table_size(controls.len() as i32)
}

/// A de-virtualised `FileClass` over a byte slice, the same seam the stub's
/// C++ class is.
unsafe fn file_over(data: &[u8]) -> FileClass {
    FileClass {
        Data: data.as_ptr(),
        DataSize: data.len() as i32,
        Position: 0,
        OpenFlag: 0,
        Rights: 0,
    }
}

/// `Load_Uncompress` with separate uncompression and destination buffers.
///
/// The file body is the shipped shape: a little-endian `u16` size, then a
/// `CompHeaderType`, then the reserved (`Skip`) bytes, then the compressed
/// body. `reserved` receives those `Skip` bytes. Answers the decompressed
/// size.
pub fn load_uncompress(
    file_data: &[u8],
    uncomp: &mut [u8],
    dest: &mut [u8],
    reserved: Option<&mut [u8]>,
) -> i32 {
    unsafe {
        let mut file = file_over(file_data);
        let mut uncomp_buff = BufferClass {
            Buffer: uncomp.as_mut_ptr() as *mut c_void,
            Size: uncomp.len() as i32,
        };
        let mut dest_buff = BufferClass {
            Buffer: dest.as_mut_ptr() as *mut c_void,
            Size: dest.len() as i32,
        };
        let reserved_ptr = match reserved {
            Some(slice) => slice.as_mut_ptr() as *mut c_void,
            None => std::ptr::null_mut(),
        };
        generated::Load_Uncompress_12(&mut file, &mut uncomp_buff, &mut dest_buff, reserved_ptr)
    }
}

/// `Load_Uncompress` where both buffers are the same storage, the shipped
/// same-buffer path: the header is copied to the end of the buffer and the
/// decompressed data lands at its start.
pub fn load_uncompress_same_buffer(
    file_data: &[u8],
    buffer: &mut [u8],
    reserved: Option<&mut [u8]>,
) -> i32 {
    unsafe {
        let mut file = file_over(file_data);
        let ptr = buffer.as_mut_ptr() as *mut c_void;
        let len = buffer.len() as i32;
        let mut uncomp_buff = BufferClass {
            Buffer: ptr,
            Size: len,
        };
        let mut dest_buff = BufferClass {
            Buffer: ptr,
            Size: len,
        };
        let reserved_ptr = match reserved {
            Some(slice) => slice.as_mut_ptr() as *mut c_void,
            None => std::ptr::null_mut(),
        };
        generated::Load_Uncompress_12(&mut file, &mut uncomp_buff, &mut dest_buff, reserved_ptr)
    }
}

/// `Load_Alloc_Data`: allocate the whole file and read it.
///
/// The shipped routine leaks if the caller does not free the block; the
/// returned `Vec` owns the bytes, so the translation's own allocation is copied
/// out and released through the C ABI's `free` path in `cnc_jshell_td_load_alloc_data`.
pub fn load_alloc_data(file_data: &[u8]) -> Vec<u8> {
    unsafe {
        let mut file = file_over(file_data);
        let ptr = generated::Load_Alloc_Data_14(&mut file) as *const u8;
        if ptr.is_null() {
            return Vec::new();
        }
        let mut out = vec![0u8; file_data.len()];
        std::ptr::copy_nonoverlapping(ptr, out.as_mut_ptr(), out.len());
        // The translation's block was a leaked `Vec<c_char>`; give it back.
        drop(Vec::from_raw_parts(
            ptr as *mut c_char,
            file_data.len(),
            file_data.len(),
        ));
        out
    }
}

/// `Build_Translucent_Table` with the shipped allocation path (`buffer` is
/// null): the translation allocates a leaked `Vec` block; copy it out and give
/// the block back.
pub fn build_translucent_table_alloc(palette: &[u8], controls: &[TLucentType]) -> Vec<u8> {
    unsafe {
        let size = generated::Translucent_Table_Size_15(controls.len() as i32) as usize;
        let ptr = generated::Build_Translucent_Table_16(
            palette.as_ptr() as *const c_void,
            controls.as_ptr(),
            controls.len() as i32,
            std::ptr::null_mut(),
        ) as *mut u8;
        let mut out = vec![0u8; size];
        std::ptr::copy_nonoverlapping(ptr, out.as_mut_ptr(), size);
        drop(Vec::from_raw_parts(ptr as *mut c_char, size, size));
        out
    }
}

/// `Conquer_Build_Translucent_Table` with the shipped allocation path.
pub fn conquer_build_translucent_table_alloc(palette: &[u8], controls: &[TLucentType]) -> Vec<u8> {
    unsafe {
        let size = generated::Translucent_Table_Size_15(controls.len() as i32) as usize;
        let ptr = generated::Conquer_Build_Translucent_Table_18(
            palette.as_ptr() as *const c_void,
            controls.as_ptr(),
            controls.len() as i32,
            std::ptr::null_mut(),
        ) as *mut u8;
        let mut out = vec![0u8; size];
        std::ptr::copy_nonoverlapping(ptr, out.as_mut_ptr(), size);
        drop(Vec::from_raw_parts(ptr as *mut c_char, size, size));
        out
    }
}

// ---------------------------------------------------------------------------
// C ABI for the differential harness.
// ---------------------------------------------------------------------------

/// `Small_Icon`. Answers the shipped static nine-byte buffer.
#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_td_small_icon(
    iconptr: *const c_void,
    iconnum: i32,
) -> *mut c_void {
    generated::Small_Icon_4(iconptr, iconnum)
}

/// `Set_Window`.
#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_td_set_window(window: i32, x: i32, y: i32, w: i32, h: i32) {
    generated::Set_Window_6(window, x, y, w, h);
}

/// One `WindowList` element.
#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_td_window_entry(window: i32, index: i32) -> i32 {
    generated::WindowList_0[window as usize][index as usize]
}

/// Zero `WindowList`.
#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_td_reset_window_list() {
    generated::WindowList_0 = [[0i32; 8]; WINDOW_COUNT];
}

/// `Translucent_Table_Size`.
#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_td_translucent_table_size(count: i32) -> i32 {
    generated::Translucent_Table_Size_15(count)
}

/// `Build_Translucent_Table`. `buffer` must hold at least
/// `translucent_table_size(count)` bytes. Answers that size.
#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_td_build_translucent_table(
    palette: *const c_void,
    control: *const TLucentType,
    count: i32,
    buffer: *mut c_void,
) -> i32 {
    generated::Build_Translucent_Table_16(palette, control, count, buffer);
    generated::Translucent_Table_Size_15(count)
}

/// `Conquer_Build_Translucent_Table`.
#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_td_conquer_build_translucent_table(
    palette: *const c_void,
    control: *const TLucentType,
    count: i32,
    buffer: *mut c_void,
) -> i32 {
    generated::Conquer_Build_Translucent_Table_18(palette, control, count, buffer);
    generated::Translucent_Table_Size_15(count)
}

/// `Load_Uncompress` with two separate buffers.
#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_td_load_uncompress(
    file_data: *const u8,
    file_len: i32,
    uncomp: *mut u8,
    uncomp_len: i32,
    dest: *mut u8,
    dest_len: i32,
    reserved: *mut u8,
    _reserved_len: i32,
) -> i32 {
    let mut file = FileClass {
        Data: file_data,
        DataSize: file_len,
        Position: 0,
        OpenFlag: 0,
        Rights: 0,
    };
    let mut uncomp_buff = BufferClass {
        Buffer: uncomp as *mut c_void,
        Size: uncomp_len,
    };
    let mut dest_buff = BufferClass {
        Buffer: dest as *mut c_void,
        Size: dest_len,
    };
    generated::Load_Uncompress_12(
        &mut file,
        &mut uncomp_buff,
        &mut dest_buff,
        reserved as *mut c_void,
    )
}

/// `Load_Uncompress` with the same buffer for both arguments.
#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_td_load_uncompress_same_buffer(
    file_data: *const u8,
    file_len: i32,
    buffer: *mut u8,
    buffer_len: i32,
    reserved: *mut u8,
    _reserved_len: i32,
) -> i32 {
    let mut file = FileClass {
        Data: file_data,
        DataSize: file_len,
        Position: 0,
        OpenFlag: 0,
        Rights: 0,
    };
    let mut uncomp_buff = BufferClass {
        Buffer: buffer as *mut c_void,
        Size: buffer_len,
    };
    let mut dest_buff = BufferClass {
        Buffer: buffer as *mut c_void,
        Size: buffer_len,
    };
    generated::Load_Uncompress_12(
        &mut file,
        &mut uncomp_buff,
        &mut dest_buff,
        reserved as *mut c_void,
    )
}

/// `Load_Alloc_Data`. `out_len` receives the byte count; the answer is freed
/// with [`cnc_jshell_td_free`].
#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_td_load_alloc_data(
    file_data: *const u8,
    file_len: i32,
    out_len: *mut i32,
) -> *mut u8 {
    let mut file = FileClass {
        Data: file_data,
        DataSize: file_len,
        Position: 0,
        OpenFlag: 0,
        Rights: 0,
    };
    let ptr = generated::Load_Alloc_Data_14(&mut file) as *mut u8;
    *out_len = if ptr.is_null() { 0 } else { file_len };
    ptr
}

/// Release a block answered by [`cnc_jshell_td_load_alloc_data`].
#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_td_free(ptr: *mut u8, len: i32) {
    if !ptr.is_null() && len > 0 {
        drop(Vec::from_raw_parts(
            ptr as *mut c_char,
            len as usize,
            len as usize,
        ));
    }
}

/// `RunningAsDLL`, for the harness to prove the fatal path's read.
#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_td_running_as_dll() -> i32 {
    generated::RunningAsDLL_3 as i32
}

/// Set `RunningAsDLL`.
#[no_mangle]
pub unsafe extern "C" fn cnc_jshell_td_set_running_as_dll(value: i32) {
    generated::RunningAsDLL_3 = value != 0;
}

//! The private-profile API — `REDALERT/PROFILE.CPP`, translated.
//!
//! This is the in-memory INI scanner the Red Alert game reads its settings
//! through, plus the `Read_Bin_*` / `Write_Bin_*` serialisation helpers that
//! walk a caller-owned byte buffer.
//!
//! **The one object-model function is carved out.** `Read_Private_Config_Struct`
//! builds an `INIClass` over a `FileClass` and loads the file through it; that
//! layer stays in the C++ core. Everything translated here is standalone code
//! over a caller's buffer. Measured with `tools/measure_units.py`: 388 own live
//! lines, and the carve removes the only `INIClass` / `FileClass` reach.
//!
//! The scan itself is the shipped one, including its quirks, because the
//! differential harness compares every buffer byte for byte:
//!
//! * `WWGetPrivateProfileString` builds `[section]` in a 50-byte stack buffer;
//! * it looks for a `\n` before the bracket and a `\n` + `\r` pair around the
//!   entry, so the buffer is the CRLF dialect the game writes;
//! * a read of a whole section returns every entry name, each NUL-terminated,
//!   with a double NUL at the end;
//! * `WWGetPrivateProfileHex` pre-fills its staging buffer with `'0'`, so the
//!   default is the numeric zero the shipped code then parses;
//! * `WWWritePrivateProfileString` appends, erases and re-inserts in place, and
//!   the caller's buffer is the database;
//! * the `Read_Bin_*` / `Write_Bin_*` helpers keep their file-static cursors,
//!   so a call sequence is stateful and the harness drives both sides in step.
//!
//! The CRT calls the support shim does not carry are spelled out in
//! `src/generated.rs`: a NUL-stopping `strncasecmp` (glibc's, which both sides
//! call), a `%x` parse, `strcspn`, `strcat`, and an overlap-safe `memmove`.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

use std::ffi::{c_char, c_void, CStr};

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
    use cnc_support::libcshim::*;
    include!("generated.rs");
}

pub use generated::*;

/// Read `[section] entry` as a hexadecimal integer.
pub fn get_private_profile_hex(section: &CStr, entry: &CStr, profile: &mut [u8]) -> u32 {
    unsafe {
        generated::WWGetPrivateProfileHex(
            section.as_ptr(),
            entry.as_ptr(),
            profile.as_mut_ptr() as *mut c_char,
        )
    }
}

/// Read `[section] entry` as a decimal integer, `def` when the entry is absent.
pub fn get_private_profile_int(section: &CStr, entry: &CStr, def: i32, profile: &mut [u8]) -> i32 {
    unsafe {
        generated::WWGetPrivateProfileInt(
            section.as_ptr(),
            entry.as_ptr(),
            def,
            profile.as_mut_ptr() as *mut c_char,
        )
    }
}

/// The used length of a NUL-terminated working buffer.
fn used(profile: &[u8]) -> usize {
    profile
        .iter()
        .position(|b| *b == 0)
        .expect("the profile buffer must be NUL-terminated")
}

/// The writers shift and append in place; a slice with no room past its NUL
/// would let the generated code write past the end. Refuse that with a panic
/// instead of corrupting memory.
fn require_room(profile: &[u8], extra: usize) {
    let need = used(profile) + extra + 1;
    assert!(
        profile.len() >= need,
        "profile buffer needs {need} bytes, has {}",
        profile.len()
    );
}

/// List every entry name in `[section]`, NUL-separated with a double NUL.
///
/// This is the shipped `WWGetPrivateProfileString(section, NULL, NULL, ...)`
/// call; the safe entry-based wrapper cannot express a NULL entry, so the
/// listing gets its own function.
pub fn list_private_profile_section(
    section: &CStr,
    retbuffer: &mut [u8],
    profile: &mut [u8],
) -> bool {
    assert!(!retbuffer.is_empty(), "the listing buffer must have room");
    unsafe {
        !generated::WWGetPrivateProfileString(
            section.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            retbuffer.as_mut_ptr() as *mut c_char,
            retbuffer.len() as i32,
            profile.as_mut_ptr() as *mut c_char,
        )
        .is_null()
    }
}

/// Write a decimal integer to `[section] entry`, in place.
pub fn write_private_profile_int(
    section: &CStr,
    entry: &CStr,
    value: i32,
    profile: &mut [u8],
) -> bool {
    // A 32-bit decimal, its '=', and CRLF; the section may also be appended.
    require_room(
        profile,
        section.to_bytes().len() + entry.to_bytes().len() + 16,
    );
    unsafe {
        generated::WWWritePrivateProfileInt(
            section.as_ptr(),
            entry.as_ptr(),
            value,
            profile.as_mut_ptr() as *mut c_char,
        )
    }
}

/// Read `[section] entry` into `retbuffer`, returning `true` when it was found.
///
/// The shipped function returns a pointer either at the entry, at the section,
/// or at `retbuffer`; the safe wrapper reports only whether an entry was found,
/// which is what its callers use it for.
pub fn get_private_profile_string(
    section: &CStr,
    entry: &CStr,
    def: Option<&CStr>,
    retbuffer: &mut [u8],
    profile: &mut [u8],
) -> bool {
    assert!(!retbuffer.is_empty(), "retbuffer must have room for a NUL");
    unsafe {
        !generated::WWGetPrivateProfileString(
            section.as_ptr(),
            entry.as_ptr(),
            def.map_or(std::ptr::null(), |d| d.as_ptr()),
            retbuffer.as_mut_ptr() as *mut c_char,
            retbuffer.len() as i32,
            profile.as_mut_ptr() as *mut c_char,
        )
        .is_null()
    }
}

/// Write a string to `[section] entry`, appending the section or the entry when
/// either is absent, and erasing the old entry first. In place.
pub fn write_private_profile_string(
    section: &CStr,
    entry: &CStr,
    string: &CStr,
    profile: &mut [u8],
) -> bool {
    require_room(
        profile,
        section.to_bytes().len() + entry.to_bytes().len() + string.to_bytes().len() + 16,
    );
    unsafe {
        generated::WWWritePrivateProfileString(
            section.as_ptr(),
            entry.as_ptr(),
            string.as_ptr(),
            profile.as_mut_ptr() as *mut c_char,
        )
    }
}

/// Delete `[section] entry`, as `WWWritePrivateProfileString(section, entry,
/// NULL, ...)` does.
pub fn delete_private_profile_entry(section: &CStr, entry: &CStr, profile: &mut [u8]) -> bool {
    unsafe {
        generated::WWWritePrivateProfileString(
            section.as_ptr(),
            entry.as_ptr(),
            std::ptr::null(),
            profile.as_mut_ptr() as *mut c_char,
        )
    }
}

/// Delete the whole `[section]`, as `WWWritePrivateProfileString(section, NULL,
/// NULL, ...)` does. The section header itself stays; its body and the gap up to
/// the next section are removed.
pub fn delete_private_profile_section(section: &CStr, profile: &mut [u8]) -> bool {
    unsafe {
        generated::WWWritePrivateProfileString(
            section.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            profile.as_mut_ptr() as *mut c_char,
        )
    }
}

// ---------------------------------------------------------------------------
// The binary serialisation helpers.
//
// The shipped API keeps one read cursor and one write cursor as file statics;
// the wrappers hand the same buffer pointer back to the generated code so its
// pointer-identity checks (`buffer != ReadBinBuffer`) still decide what the
// shipped code decided.
// ---------------------------------------------------------------------------

/// `Read_Bin_Buffer`: the buffer the read cursor is bound to, or null.
pub fn read_bin_buffer() -> *mut c_char {
    unsafe { generated::Read_Bin_Buffer() }
}

/// `Read_Bin_Init`: bind the read cursor to `buffer` and reset it.
pub fn read_bin_init(buffer: &mut [u8]) -> bool {
    unsafe { generated::Read_Bin_Init(buffer.as_mut_ptr() as *mut c_char, buffer.len() as i32) }
}

/// `Read_Bin_Length`: the furthest position the cursor has reached, or -1 when
/// `buffer` is not the bound buffer.
pub fn read_bin_length(buffer: &mut [u8]) -> i32 {
    unsafe { generated::Read_Bin_Length(buffer.as_mut_ptr() as *mut c_char) }
}

/// `Read_Bin_Num`: read `length` bytes into `num`.
pub fn read_bin_num(buffer: &mut [u8], num: &mut [u8], length: usize) -> bool {
    assert!(
        length <= num.len(),
        "the destination is shorter than {length}"
    );
    unsafe {
        generated::Read_Bin_Num(
            num.as_mut_ptr() as *mut c_void,
            length as i32,
            buffer.as_mut_ptr() as *mut c_char,
        )
    }
}

/// `Read_Bin_Pos`: the read cursor, or -1 when `buffer` is not the bound buffer.
pub fn read_bin_pos(buffer: &mut [u8]) -> i32 {
    unsafe { generated::Read_Bin_Pos(buffer.as_mut_ptr() as *mut c_char) }
}

/// `Read_Bin_PosSet`: move the read cursor and return its new position.
pub fn read_bin_pos_set(buffer: &mut [u8], pos: u32) -> i32 {
    unsafe { generated::Read_Bin_PosSet(pos, buffer.as_mut_ptr() as *mut c_char) }
}

/// `Read_Bin_String`: read a length-prefixed string into `string`.
///
/// The length byte is read from the buffer, so `string` must hold the
/// protocol's maximum: 255 bytes plus the NUL the shipped code copies.
pub fn read_bin_string(buffer: &mut [u8], string: &mut [u8]) -> bool {
    assert!(
        string.len() >= 256,
        "a length-prefixed string can carry 256 bytes"
    );
    unsafe {
        generated::Read_Bin_String(
            string.as_mut_ptr() as *mut c_char,
            buffer.as_mut_ptr() as *mut c_char,
        )
    }
}

/// `Write_Bin_Buffer`: the buffer the write cursor is bound to, or null.
pub fn write_bin_buffer() -> *mut c_char {
    unsafe { generated::Write_Bin_Buffer() }
}

/// `Write_Bin_Init`: bind the write cursor to `buffer` and reset it.
pub fn write_bin_init(buffer: &mut [u8]) -> bool {
    unsafe { generated::Write_Bin_Init(buffer.as_mut_ptr() as *mut c_char, buffer.len() as i32) }
}

/// `Write_Bin_Length`: the furthest position the cursor has reached, or -1 when
/// `buffer` is not the bound buffer.
pub fn write_bin_length(buffer: &mut [u8]) -> i32 {
    unsafe { generated::Write_Bin_Length(buffer.as_mut_ptr() as *mut c_char) }
}

/// `Write_Bin_Num`: write `length` bytes from `num`.
pub fn write_bin_num(buffer: &mut [u8], num: &[u8], length: usize) -> bool {
    assert!(length <= num.len(), "the source is shorter than {length}");
    unsafe {
        generated::Write_Bin_Num(
            num.as_ptr() as *mut c_void,
            length as i32,
            buffer.as_mut_ptr() as *mut c_char,
        )
    }
}

/// `Write_Bin_Pos`: the write cursor, or -1 when `buffer` is not the bound
/// buffer.
pub fn write_bin_pos(buffer: &mut [u8]) -> i32 {
    unsafe { generated::Write_Bin_Pos(buffer.as_mut_ptr() as *mut c_char) }
}

/// `Write_Bin_PosSet`: move the write cursor and return its new position.
pub fn write_bin_pos_set(buffer: &mut [u8], pos: u32) -> i32 {
    unsafe { generated::Write_Bin_PosSet(pos, buffer.as_mut_ptr() as *mut c_char) }
}

/// `Write_Bin_String`: write a length-prefixed string of `length` bytes.
pub fn write_bin_string(buffer: &mut [u8], string: &[u8], length: usize) -> bool {
    assert!(
        string.len() > length,
        "the shipped code copies the byte after the payload as the NUL"
    );
    unsafe {
        generated::Write_Bin_String(
            string.as_ptr() as *mut c_char,
            length as i32,
            buffer.as_mut_ptr() as *mut c_char,
        )
    }
}

// ---------------------------------------------------------------------------
// C ABI
//
// The differential harness owns its buffers on the C++ side and hands the Rust
// side the same bytes. `cnc_profile_get_string` returns a small code rather
// than a raw pointer: `-1` = NULL (not found), `-2` = `retbuffer` (the profile
// or section was missing, or a whole-section listing was written), otherwise
// the byte offset of the entry inside `profile` -- so both sides can compare a
// pointer answer without comparing unrelated addresses.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_get_hex(
    section: *const c_char,
    entry: *const c_char,
    profile: *mut c_char,
) -> u32 {
    generated::WWGetPrivateProfileHex(section, entry, profile)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_get_int(
    section: *const c_char,
    entry: *const c_char,
    def: i32,
    profile: *mut c_char,
) -> i32 {
    generated::WWGetPrivateProfileInt(section, entry, def, profile)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_write_int(
    section: *const c_char,
    entry: *const c_char,
    value: i32,
    profile: *mut c_char,
) -> bool {
    generated::WWWritePrivateProfileInt(section, entry, value, profile)
}

/// See the ABI note above for the return code's meaning.
#[no_mangle]
pub unsafe extern "C" fn cnc_profile_get_string(
    section: *const c_char,
    entry: *const c_char,
    def: *const c_char,
    retbuffer: *mut c_char,
    retlen: i32,
    profile: *mut c_char,
) -> i64 {
    let answer =
        generated::WWGetPrivateProfileString(section, entry, def, retbuffer, retlen, profile);
    if answer.is_null() {
        -1
    } else if !retbuffer.is_null() && answer == retbuffer {
        -2
    } else {
        (answer as usize).wrapping_sub(profile as usize) as i64
    }
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_write_string(
    section: *const c_char,
    entry: *const c_char,
    string: *const c_char,
    profile: *mut c_char,
) -> bool {
    generated::WWWritePrivateProfileString(section, entry, string, profile)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_read_bin_buffer() -> *mut c_char {
    generated::Read_Bin_Buffer()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_read_bin_init(buffer: *mut c_char, length: i32) -> bool {
    generated::Read_Bin_Init(buffer, length)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_read_bin_length(buffer: *mut c_char) -> i32 {
    generated::Read_Bin_Length(buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_read_bin_num(
    num: *mut c_void,
    length: i32,
    buffer: *mut c_char,
) -> bool {
    generated::Read_Bin_Num(num, length, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_read_bin_pos(buffer: *mut c_char) -> i32 {
    generated::Read_Bin_Pos(buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_read_bin_pos_set(pos: u32, buffer: *mut c_char) -> i32 {
    generated::Read_Bin_PosSet(pos, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_read_bin_string(
    string: *mut c_char,
    buffer: *mut c_char,
) -> bool {
    generated::Read_Bin_String(string, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_write_bin_buffer() -> *mut c_char {
    generated::Write_Bin_Buffer()
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_write_bin_init(buffer: *mut c_char, length: i32) -> bool {
    generated::Write_Bin_Init(buffer, length)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_write_bin_length(buffer: *mut c_char) -> i32 {
    generated::Write_Bin_Length(buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_write_bin_num(
    num: *mut c_void,
    length: i32,
    buffer: *mut c_char,
) -> bool {
    generated::Write_Bin_Num(num, length, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_write_bin_pos(buffer: *mut c_char) -> i32 {
    generated::Write_Bin_Pos(buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_write_bin_pos_set(pos: u32, buffer: *mut c_char) -> i32 {
    generated::Write_Bin_PosSet(pos, buffer)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_profile_write_bin_string(
    string: *mut c_char,
    length: i32,
    buffer: *mut c_char,
) -> bool {
    generated::Write_Bin_String(string, length, buffer)
}

#[test]
fn the_crate_is_wired() {
    let mut profile = b"[Sound]\r\nCard=0x220\r\nIRQ=0\r\nDMA=0\r\n\0".to_vec();
    assert_eq!(
        get_private_profile_hex(c"Sound", c"Card", &mut profile),
        0x220
    );
    assert_eq!(
        get_private_profile_int(c"Sound", c"IRQ", 0, &mut profile),
        0
    );
}
